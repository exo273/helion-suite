use super::*;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct By {
    pub author: String,
    pub date: String,
}
impl By {
    pub fn now() -> Self {
        Self {
            author: author(),
            date: glib::DateTime::now_utc()
                .unwrap()
                .format("%FT%TZ")
                .unwrap()
                .into(),
        }
    }
}
fn author() -> String {
    fs::read_to_string(data().join("reviewer"))
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| glib::real_name().to_string_lossy().into_owned())
}
#[derive(Clone, Debug, PartialEq)]
pub struct Post {
    pub by: By,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub range: Range<usize>,
    pub posts: Vec<Post>,
    pub resolved: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub(crate) odt_frames: Vec<(usize, crate::odt::textbox::TextBox)>,
    pub source_id: Option<String>,
    pub range: Range<usize>,
    pub by: By,
    pub removed: String,
    pub font: Font,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Review {
    pub track: bool,
    pub comments: Vec<Thread>,
    pub changes: Vec<Change>,
}
impl Review {
    pub fn empty(&self) -> bool {
        self.comments.is_empty() && self.changes.is_empty()
    }
    // Anchors are byte offsets into the final text. A deletion occupies a point.
    pub fn shift(&mut self, r: Range<usize>, n: usize) {
        if self.empty() {
            return;
        }
        let a = r.start;
        let b = r.end;
        let map = |x: usize| {
            if x <= a {
                x
            } else if x >= b {
                x - r.len() + n
            } else {
                a
            }
        };
        for t in &mut self.comments {
            let old = t.range.clone();
            t.range = if old.start >= b && !old.is_empty() {
                old.start - r.len() + n..old.end - r.len() + n
            } else if old.end <= a {
                old
            } else {
                old.start.min(a)..if old.end <= b { a + n } else { map(old.end) }
            };
        }
        let mut out = vec![];
        for mut c in self.changes.drain(..) {
            let x = c.range.start;
            let y = c.range.end;
            if !c.removed.is_empty() {
                let p = map(x);
                c.range = p..p;
                out.push(c);
                continue;
            }
            if y <= a {
                out.push(c);
                continue;
            }
            if x < a {
                let mut left = c.clone();
                left.range.end = a;
                out.push(left)
            }
            if y > b {
                c.range = x.max(b) - r.len() + n..y - r.len() + n;
                out.push(c)
            }
        }
        self.changes = out;
    }
    pub fn normalize(&mut self) {
        self.changes
            .sort_by_key(|c| (c.range.start, c.removed.is_empty()));
        let mut out: Vec<Change> = vec![];
        for c in self.changes.drain(..) {
            if let Some(last) = out.last_mut()
                && last.by.author == c.by.author
                && last.source_id == c.source_id
                && last.range.end == c.range.start
                && last.removed.is_empty()
                && c.removed.is_empty()
            {
                last.range.end = c.range.end;
            } else {
                out.push(c)
            }
        }
        self.changes = out
    }
    pub fn remap(&mut self, src: &Doc, map: &[(Range<usize>, Range<usize>)], text: &str) {
        self.track = src.review.track;
        if src.review.empty() {
            return;
        }
        let point = |x: usize| {
            let idx = map.partition_point(|(a, _)| a.end < x);
            let Some((old, new)) = map.get(idx).or_else(|| map.last()) else {
                return 0;
            };
            let pos = if x >= old.end {
                new.end
            } else {
                new.start + x.saturating_sub(old.start).min(new.len())
            };
            text.floor_char_boundary(pos.min(text.len()))
        };
        let shift = |r: &Range<usize>| {
            let a = point(r.start);
            let b = if r.is_empty() { a } else { point(r.end) };
            a.min(b)..a.max(b)
        };
        self.comments = src
            .review
            .comments
            .iter()
            .cloned()
            .map(|mut t| {
                t.range = shift(&t.range);
                t
            })
            .collect();
        self.changes = src
            .review
            .changes
            .iter()
            .cloned()
            .filter_map(|mut c| {
                c.range = shift(&c.range);
                (!c.removed.is_empty() || !c.range.is_empty()).then_some(c)
            })
            .collect();
        self.normalize();
    }
}
impl Doc {
    pub fn revised_replace(&mut self, r: Range<usize>, value: &str, f: &Font) {
        if !self.review.track {
            self.replace(r, value, f);
            return;
        }
        let by = By::now();
        // Keep the old offsets until existing and new deletions are interleaved.
        let pos = r.start;
        let mut deleted = vec![];
        self.review.changes.retain(|c| {
            if !c.removed.is_empty() && (pos..=r.end).contains(&c.range.start) {
                deleted.push(c.clone());
                false
            } else {
                true
            }
        });
        let cuts: Vec<_> = deleted.iter().map(|c| c.range.start).collect();
        for (part, font) in self.runs(r.clone()) {
            if font.field.is_some() {
                continue;
            }
            let mut active = false;
            for (k, ch) in self.text[part.clone()].char_indices() {
                let at = part.start + k;
                if matches!(ch, '\n' | '\u{fffc}' | '\u{2029}' | '\t')
                    || self.review.changes.iter().any(|v| v.range.contains(&at))
                {
                    active = false;
                    continue;
                }
                if !active || cuts.binary_search(&at).is_ok() {
                    deleted.push(Change {
                        odt_frames: Vec::new(),
                        source_id: None,
                        range: at..at,
                        by: by.clone(),
                        removed: String::new(),
                        font: font.clone(),
                    });
                    active = true;
                }
                deleted.last_mut().unwrap().removed.push(ch);
            }
        }
        let end = r.end;
        self.replace(r, value, f);
        deleted.sort_by_key(|c| c.range.start);
        for mut c in deleted {
            let p = if c.range.start == end && end > pos {
                pos + value.len()
            } else {
                pos
            };
            c.range = p..p;
            self.review.changes.push(c);
        }
        let mut a = pos;
        for part in value.split_inclusive(['\n', '\t', '\u{2029}', '\u{fffc}']) {
            let len = part
                .trim_end_matches(['\n', '\t', '\u{2029}', '\u{fffc}'])
                .len();
            if len > 0 {
                self.review.changes.push(Change {
                    odt_frames: Vec::new(),
                    source_id: None,
                    range: a..a + len,
                    by: by.clone(),
                    removed: String::new(),
                    font: f.clone(),
                })
            }
            a += part.len();
        }
        self.review.normalize()
    }
    pub fn decide(&mut self, index: usize, accept: bool, markup: bool) {
        let change = self.review.changes.remove(index);
        let r = change.range;
        if change.removed.is_empty() {
            if markup {
                self.format(r, |f| {
                    f.ink = 0x087453;
                    f.underline = true
                })
            } else if !accept {
                self.replace(r, "", &change.font)
            }
        } else if !accept || markup {
            let mut font = change.font;
            if markup {
                font.strike = true;
                font.ink = 0xb62f3d;
            }
            self.replace(r, &change.removed, &font)
        }
    }
    pub fn decide_all(&mut self, accept: bool, markup: bool) {
        while !self.review.changes.is_empty() {
            self.decide(self.review.changes.len() - 1, accept, markup)
        }
    }
}
impl State {
    pub fn resolve_edit(&mut self, index: Option<usize>, accept: bool) {
        let at = index.map_or(self.pos, |k| self.doc.review.changes[k].range.start);
        if let Some(k) = index {
            self.doc().decide(k, accept, false)
        } else {
            self.doc().decide_all(accept, false)
        }
        self.go(
            self.doc
                .text
                .floor_char_boundary(at.min(self.doc.text.len())),
            false,
        )
    }
}

pub(crate) fn version_dir(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let key = glib::compute_checksum_for_data(
        glib::ChecksumType::Sha256,
        canonical.as_os_str().as_encoded_bytes(),
    )
    .unwrap();
    data().join("versions").join(key.as_str())
}
pub fn snapshot(path: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let time = glib::DateTime::now_local()
        .map_err(|e| e.to_string())?
        .format("%Y-%m-%d %H-%M-%S")
        .map_err(|e| e.to_string())?;
    let dest = version_dir(path).join(format!(
        "{time} {}.{}",
        glib::uuid_string_random(),
        save_format::extension(path, &["odt"]).unwrap_or("docx")
    ));
    files::atomic(&dest, bytes)?;
    Ok(dest)
}
fn list_panel(b: &Row) -> Row {
    let items = Row::new(Vertical, 10);
    b.append(
        &ScrolledWindow::builder()
            .min_content_width(510)
            .min_content_height(355)
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&items)
            .build(),
    );
    items
}
fn line(text: &str) -> Label {
    let l = Label::new(Some(text));
    l.set_xalign(0.);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    l.set_max_width_chars(62);
    l
}
fn close_action(
    u: &Rc<Ui>,
    win: &gtk::Window,
    title: &str,
    action: impl Fn(&Rc<Ui>) + 'static,
) -> Button {
    let weak = win.downgrade();
    button(u, title, "", move |u| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
        action(u)
    })
}
impl Ui {
    pub fn revisions(self: &Rc<Self>, key: &str) {
        match key {
            "Control de cambios" => {
                self.change(false, |s| s.doc().review.track = !s.doc.review.track)
            }
            "Autor" => self.post_editor(None, None, true),
            "Comentar" => self.post_editor(None, None, false),
            "Comentarios" => self.threads(),
            "Cambios" => self.changes(),
            "Comparar vistas" => self.views(),
            "Versiones" => self.versions(),
            _ => {}
        }
    }
    fn post_editor(self: &Rc<Self>, thread: Option<usize>, post: Option<usize>, identity: bool) {
        let title = if identity {
            "Autor de la revisión"
        } else if post.is_some() {
            "Editar comentario"
        } else if thread.is_some() {
            "Responder"
        } else {
            "Nuevo comentario"
        };
        let (w, b) = self.dialog(title);
        let entry = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .left_margin(10)
            .right_margin(10)
            .top_margin(9)
            .bottom_margin(9)
            .build();
        let buf = entry.buffer();
        let selected = self.e.borrow().now.selection();
        if identity {
            buf.set_text(&author())
        } else {
            let who = Label::new(Some(&author()));
            who.add_css_class("heading");
            b.append(&who);
            if let (Some(i), Some(j)) = (thread, post) {
                buf.set_text(&self.e.borrow().now.doc.review.comments[i].posts[j].text)
            }
        }
        b.append(
            &ScrolledWindow::builder()
                .min_content_width(400)
                .min_content_height(if identity { 48 } else { 120 })
                .child(&entry)
                .build(),
        );
        let error = line("");
        error.add_css_class("error");
        b.append(&error);
        self.apply(&w, &b, move |u| {
            let text = buf
                .text(&buf.start_iter(), &buf.end_iter(), false)
                .trim()
                .to_string();
            if text.is_empty() {
                error.set_text(tr("Escribe un texto."));
                return false;
            }
            if identity {
                if text.contains('\n') || text.chars().count() > 100 {
                    error.set_text(tr("Usa una línea de hasta 100 caracteres."));
                    return false;
                }
                if let Err(e) = files::atomic(&data().join("reviewer"), text.as_bytes()) {
                    error.set_text(tr(&e));
                    return false;
                }
            } else {
                u.change(false, |s| {
                    let comments = &mut s.doc().review.comments;
                    let msg = Post {
                        by: By::now(),
                        text,
                    };
                    if let Some(i) = thread {
                        let t = &mut comments[i];
                        if let Some(j) = post {
                            t.posts[j].text = msg.text
                        } else {
                            t.posts.push(msg);
                            t.resolved = false
                        }
                    } else {
                        comments.push(Thread {
                            range: selected.clone(),
                            posts: vec![msg],
                            resolved: false,
                        })
                    }
                });
                u.threads()
            }
            true
        })
    }
    fn threads(self: &Rc<Self>) {
        let (w, b) = self.dialog("Comentarios");
        let e = self.e.borrow();
        let d = &e.now.doc;
        b.append(&close_action(self, &w, "Añadir comentario", |u| {
            u.revisions("Comentar")
        }));
        let list = list_panel(&b);
        if d.review.comments.is_empty() {
            list.append(&line(
                tr("Selecciona texto o coloca el cursor donde quieras comentar."),
            ))
        }
        for (i, t) in d.review.comments.iter().enumerate() {
            let range = t.range.clone();
            let quote = d.text[range.clone()].chars().take(56).collect::<String>();
            let title = if t.resolved {
                "✓ Resuelto"
            } else {
                "Abierto"
            };
            let header = close_action(
                self,
                &w,
                &format!("{}   ·   {}", tr(title), quote.replace('\n', " ")),
                move |u| {
                    u.go(range.start, false);
                    u.go(range.end, true)
                },
            );
            header.add_css_class("tile");
            list.append(&header);
            for (j, p) in t.posts.iter().enumerate() {
                let row = Row::new(Horizontal, 6);
                row.set_margin_start(if j == 0 { 6 } else { 24 });
                let by = line(&format!("{}   ·   {}", p.by.author, p.by.date));
                by.add_css_class("caption");
                by.set_hexpand(true);
                row.append(&by);
                row.append(&close_action(self, &w, "Editar", move |u| {
                    u.post_editor(Some(i), Some(j), false)
                }));
                list.append(&row);
                let l = line(&p.text);
                l.set_margin_start(if j == 0 { 6 } else { 24 });
                list.append(&l)
            }
            let actions = Row::new(Horizontal, 6);
            actions.append(&close_action(self, &w, "Responder", move |u| {
                u.post_editor(Some(i), None, false)
            }));
            actions.append(&close_action(
                self,
                &w,
                if t.resolved { "Reabrir" } else { "Resolver" },
                move |u| {
                    u.change(false, |s| {
                        let t = &mut s.doc().review.comments[i];
                        t.resolved = !t.resolved
                    });
                    u.threads()
                },
            ));
            list.append(&actions);
            list.append(&gtk::Separator::new(Horizontal))
        }
        w.present()
    }
    fn changes(self: &Rc<Self>) {
        let (w, b) = self.dialog("Cambios pendientes");
        let d = self.e.borrow().now.doc.clone();
        let all = Row::new(Horizontal, 8);
        for accept in [true, false] {
            let item = close_action(
                self,
                &w,
                if accept {
                    "Aceptar todos"
                } else {
                    "Rechazar todos"
                },
                move |u| u.change(false, |s| s.resolve_edit(None, accept)),
            );
            item.set_sensitive(!d.review.changes.is_empty());
            all.append(&item)
        }
        b.append(&all);
        let list = list_panel(&b);
        if d.review.changes.is_empty() {
            list.append(&line(tr("Sin cambios pendientes. Activa Control de cambios para registrar las próximas ediciones.")))
        }
        for (i, c) in d.review.changes.iter().enumerate() {
            let r = c.range.clone();
            let (kind, text) = if c.removed.is_empty() {
                ("Inserción", &d.text[r.clone()])
            } else {
                ("Eliminación", c.removed.as_str())
            };
            let title = line(&format!("{}   ·   {}   ·   {}", tr(kind), c.by.author, c.by.date));
            title.add_css_class("heading");
            list.append(&title);
            list.append(&line(text));
            let row = Row::new(Horizontal, 6);
            row.append(&close_action(self, &w, "Ir al texto", move |u| {
                u.go(r.start, false);
                u.go(r.end, true)
            }));
            for accept in [true, false] {
                row.append(&close_action(
                    self,
                    &w,
                    if accept { "Aceptar" } else { "Rechazar" },
                    move |u| {
                        u.change(false, |s| s.resolve_edit(Some(i), accept));
                        u.changes()
                    },
                ))
            }
            list.append(&row);
            list.append(&gtk::Separator::new(Horizontal))
        }
        w.present()
    }
    fn views(self: &Rc<Self>) {
        let (w, b) = self.dialog("Vista de revisión");
        w.set_default_size(770, 660);
        let modes = gtk::DropDown::from_strings(&[
            "Original",
            "Marcas · inserciones en verde, eliminaciones en rojo",
            "Final",
        ].map(tr));
        modes.set_selected(1);
        b.append(&picker::diagram(
            &modes,
            &["Original", "Marcas", "Final"],
            |i, c| {
                for j in 0..6 {
                    if j == 2 && i != 2 {
                        c.set_source_rgb(0.95, 0.36, 0.3);
                        c.rectangle(0., 20., 54., 4.);
                        let _ = c.fill();
                    } else if j == 3 && i != 0 {
                        c.set_source_rgb(0.21, 0.74, 0.49);
                        c.rectangle(0., 28., 62., 4.);
                        let _ = c.fill();
                    } else {
                        picker::rect(c, 0., 4. + 8. * j as f64, 72., 4., false)
                    }
                }
            },
        ));
        let pages = Row::new(Vertical, 14);
        pages.set_halign(gtk::Align::Center);
        b.append(
            &ScrolledWindow::builder()
                .vexpand(true)
                .child(&pages)
                .build(),
        );
        let doc = self.e.borrow().now.doc.clone();
        let render = move |m: &gtk::DropDown| {
            while let Some(ch) = pages.first_child() {
                pages.remove(&ch)
            }
            let mut d = (*doc).clone();
            d.decide_all(m.selected() == 2, m.selected() == 1);
            let d = Rc::new(d);
            let book = Rc::new(layout::Book::new(&d));
            for i in 0..book.len() {
                let paper = book.paper(i);
                let k = 660. / paper.w;
                let a = DrawingArea::builder()
                    .content_width(660)
                    .content_height((paper.h * k).ceil() as i32)
                    .build();
                let book = book.clone();
                let d = d.clone();
                a.set_draw_func(move |_, c, _, _| {
                    c.scale(k, k);
                    book.paint(c, &d, i, 0..0, None)
                });
                pages.append(&a)
            }
        };
        render(&modes);
        modes.connect_selected_notify(render);
        w.present()
    }
    fn versions(self: &Rc<Self>) {
        let Some(path) = self.path.borrow().clone().or_else(|| self.original.clone()) else {
            self.error("Guarda primero el documento en formato DOCX.");
            return;
        };
        let (w, b) = self.dialog("Versiones locales");
        b.append(&line(tr("Las versiones se abren como copias independientes. Usa Guardar como para conservar la copia.")));
        b.append(&close_action(
            self,
            &w,
            "Guardar versión actual",
            move |u| {
                let result =
                    word::encode(&u.e.borrow().now.doc).and_then(|bytes| snapshot(&path, &bytes));
                if let Err(e) = result {
                    u.error(&e)
                } else {
                    u.versions()
                }
            },
        ));
        let list = list_panel(&b);
        let current = self
            .path
            .borrow()
            .clone()
            .or_else(|| self.original.clone())
            .unwrap();
        let mut versions: Vec<_> = fs::read_dir(version_dir(&current))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| save_format::extension(p, &["docx", "odt"]).is_some())
            .collect();
        versions.sort_by_key(|p| p.metadata().and_then(|v| v.modified()).ok());
        if versions.is_empty() {
            list.append(&line(tr("Todavía no hay versiones anteriores.")))
        }
        for p in versions.into_iter().rev() {
            let time = p
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .chars()
                .take(19)
                .collect::<String>();
            let item = close_action(
                self,
                &w,
                &format!("{time}     ·     {}", tr("Abrir copia")),
                move |u| match word::open(&p) {
                    Ok(doc) => {
                        let copy = build(&u.app(), doc, None);
                        copy.recovered.set(true);
                        copy.sync(true);
                        copy.hint
                            .set_text(tr("Copia restaurada · Guarda con otro nombre."));
                    }
                    Err(e) => u.error(&e),
                },
            );
            item.add_css_class("tile");
            list.append(&item)
        }
        w.present()
    }
}
