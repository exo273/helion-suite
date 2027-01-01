use super::*;
use gtk::TextChildAnchor as Anchor;
use serde::{Deserialize, Serialize};
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum Block {
    Table(table::Cells),
    Diagram(String),
    Code(String, String),
    Media(studio::Media),
    Collection(collection::Collection),
    Link(usize, String),
}
impl Block {
    pub fn table() -> Self {
        Self::Table(vec![
            vec![
                tr("Concepto").into(),
                tr("Detalle").into(),
                tr("Estado").into(),
            ],
            vec!["".into(); 3],
            vec!["".into(); 3],
        ])
    }
    pub fn plain(&self) -> String {
        match self {
            Self::Table(rows) => rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("\t")
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Diagram(s) | Self::Code(_, s) => s.clone(),
            Self::Media(m) => m.source.to_string(),
            Self::Collection(c) => Self::Table(c.rows()).plain(),
            Self::Link(_, s) => s.clone(),
        }
    }
    pub fn html(&self) -> String {
        use glib::markup_escape_text as esc;
        match self {
            Self::Table(rows) => {
                let mut out = String::from("<table>");
                for (i, r) in rows.iter().enumerate() {
                    let tag = if i == 0 { "th" } else { "td" };
                    out += "<tr>";
                    for cell in r {
                        out += &format!(
                            "<{tag} style='{}'>{}</{tag}>",
                            cell.css(),
                            esc(&cell.display())
                        );
                    }
                    out += "</tr>"
                }
                out + "</table>"
            }
            Self::Code(_, s) => format!("<pre><code>{}</code></pre>", esc(s)),
            Self::Media(m) => m.html(),
            Self::Collection(c) => {
                format!("<h3>{}</h3>{}", esc(&c.title), Self::Table(c.rows()).html())
            }
            Self::Link(_, s) => format!("<strong>{}</strong>", esc(s)),
            Self::Diagram(s) => match diagram::render(s) {
                Ok(svg) => format!(
                    "<img alt='{}' style='max-width:100%' src='data:image/svg+xml;base64,{}'>",
                    esc(s),
                    glib::base64_encode(&svg)
                ),
                Err(_) => format!("<pre>{}</pre>", esc(s)),
            },
        }
    }
}
pub type Data = Rc<RefCell<Block>>;
pub struct Live {
    anchor: Anchor,
    data: Data,
    pub container: Row,
}
#[derive(Default)]
pub struct History {
    past: Vec<(Page, i32)>,
    future: Vec<(Page, i32)>,
    last: i64,
}
impl Ui {
    pub fn capture_body(&self, p: &mut Page) {
        let b = self.view.buffer();
        self.live.borrow_mut().retain(|x| !x.anchor.is_deleted());
        editor::capture(&b, p);
        p.blocks = self
            .live
            .borrow()
            .iter()
            .filter(|x| !x.anchor.is_deleted())
            .map(|x| {
                (
                    b.iter_at_child_anchor(&x.anchor).offset(),
                    x.data.borrow().clone(),
                )
            })
            .collect();
        p.blocks.sort_by_key(|x| x.0);
    }
    fn snapshot(&self) -> (Page, i32) {
        let mut p = Page::default();
        self.capture_body(&mut p);
        (p, self.view.buffer().cursor_position())
    }
    pub fn checkpoint(&self, force: bool) {
        if self.loading.get() {
            return;
        }
        let mut h = self.history.borrow_mut();
        let now = glib::monotonic_time();
        if !force && now - h.last < 600_000 && h.future.is_empty() {
            return;
        }
        h.last = if force { 0 } else { now };
        let s = self.snapshot();
        if h.past.last().is_none_or(|x| x.0 != s.0) {
            h.past.push(s)
        }
        if h.past.len() > 80 {
            h.past.remove(0);
        }
        h.future.clear();
    }
    pub fn travel(self: &Rc<Self>, redo: bool) {
        let mut h = self.history.borrow_mut();
        let now = self.snapshot();
        let from = if redo { &mut h.future } else { &mut h.past };
        while from.last().is_some_and(|x| x.0 == now.0) {
            from.pop();
        }
        let Some((p, offset)) = from.pop() else {
            return;
        };
        if redo {
            h.past.push(now)
        } else {
            h.future.push(now)
        }
        h.last = 0;
        drop(h);
        self.loading.set(true);
        self.restore_body(&p);
        let b = self.view.buffer();
        b.place_cursor(&b.iter_at_offset(offset.min(b.char_count())));
        self.loading.set(false);
        self.dirty.set(true);
        self.view.grab_focus();
    }
    pub fn restore_body(self: &Rc<Self>, p: &Page) {
        self.live.borrow_mut().clear();
        let b = self.view.buffer();
        b.set_text(&p.text);
        for (at, data) in &p.blocks {
            if *at < 0 || *at >= b.char_count() {
                continue;
            }
            let mut a = b.iter_at_offset(*at);
            if a.char() != '\u{fffc}' || a.child_anchor().is_some() {
                continue;
            }
            let mut z = a;
            z.forward_char();
            b.delete(&mut a, &mut z);
            self.mount(&mut a, data.clone());
        }
        editor::styles(&b, p);
    }
    fn mount(self: &Rc<Self>, at: &mut gtk::TextIter, block: Block) {
        let b = self.view.buffer();
        let anchor = b.create_child_anchor(at);
        let data = Rc::new(RefCell::new(block));
        let outer = Row::new(Vertical, 6);
        outer.add_css_class("embedded");
        let header = Row::new(Horizontal, 4);
        outer.append(&header);
        let body = Row::new(Vertical, 0);
        outer.append(&body);
        let initial = data.borrow().clone();
        let text = label(
            match &initial {
                Block::Collection(_) => tr("Colección"),
                Block::Link(..) => tr("Subpágina"),
                Block::Table(_) => tr("Tabla"),
                Block::Code(..) => tr("Código"),
                Block::Media(m) => tr(&m.kind),
                Block::Diagram(_) => tr("Diagrama"),
            },
            "heading",
        );
        header.append(&text);
        let tools = Row::new(Horizontal, 3);
        tools.set_hexpand(true);
        header.append(&tools);
        for (name, hint, down) in [
            ("go-up-symbolic", tr("Subir bloque"), false),
            ("go-down-symbolic", tr("Bajar bloque"), true),
        ] {
            let btn = icon(name, hint);
            header.append(&btn);
            let a = anchor.clone();
            bind(&btn, self, move |u| {
                if !a.is_deleted() {
                    let line = u.view.buffer().iter_at_child_anchor(&a).line();
                    u.shift_line(line, down)
                }
            });
        }
        let copy = icon("edit-copy-symbolic", tr("Copiar contenido"));
        header.append(&copy);
        let del = icon(
            "edit-delete-symbolic",
            tr("Eliminar bloque · Ctrl+Z para recuperar"),
        );
        header.append(&del);
        let d = data.clone();
        bind(&copy, self, move |u| {
            u.view.clipboard().set_text(&d.borrow().plain())
        });
        let mark = anchor.clone();
        bind(&del, self, move |u| {
            if mark.is_deleted() {
                return;
            }
            u.checkpoint(true);
            let b = u.view.buffer();
            let mut a = b.iter_at_child_anchor(&mark);
            let mut z = a;
            z.forward_char();
            if z.ends_line() {
                z.forward_char();
            }
            b.delete(&mut a, &mut z);
            u.view.grab_focus();
        });
        match &initial {
            Block::Collection(c) => collection::build(self, &tools, &body, &data, c.mode),
            Block::Link(i, old) => {
                let l = self.lib.borrow();
                if let Some(p) = l.pages.get(*i).filter(|p| !p.trash && p.space == l.active) {
                    let btn = self.child_button(*i, p);
                    body.append(&btn);
                    *data.borrow_mut() = Block::Link(*i, p.name().into());
                    text.set_text(if p.card { tr("Tarjeta") } else { tr("Página") });
                    copy.set_visible(false);
                } else {
                    body.append(&label(
                        &format!("{old} · {}", tr("Página no disponible")),
                        "subdued",
                    ))
                }
                del.set_tooltip_text(Some(tr(
                    "Quitar el enlace. Se conserva la página en el índice.",
                )));
            }
            Block::Table(_) => table::build(self, &tools, &body, &data),
            Block::Diagram(_) => diagram::build(self, &tools, &body, &data),
            Block::Media(m) => studio::build(self, &tools, &body, &data, m),
            Block::Code(k, s) => code::build(self, &tools, &body, &data, k, s),
        }
        outer.set_width_request((self.view.width() - 12).max(300));
        self.view.add_child_at_anchor(&outer, &anchor);
        self.live.borrow_mut().push(Live {
            anchor,
            data,
            container: outer,
        });
    }
    pub fn insert_block(self: &Rc<Self>, block: Block) {
        self.checkpoint(true);
        let b = self.view.buffer();
        let mut a = b.iter_at_offset(b.cursor_position());
        if !a.starts_line() {
            b.insert(&mut a, "\n")
        }
        self.mount(&mut a, block);
        b.insert(&mut a, "\n");
        b.place_cursor(&a);
        self.dirty.set(true);
        self.view.grab_focus();
    }
}
pub fn wire(u: &Rc<Ui>) {
    let weak = Rc::downgrade(u);
    u.view.buffer().connect_begin_user_action(move |_| {
        if let Some(u) = weak.upgrade() {
            u.checkpoint(false)
        }
    });
    let weak = Rc::downgrade(u);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, k, _, m| {
        if let Some(u) = weak.upgrade()
            && u.view.is_focus()
            && m.contains(gdk::ModifierType::CONTROL_MASK)
            && matches!(k, gdk::Key::z | gdk::Key::Z | gdk::Key::y)
        {
            u.travel(k == gdk::Key::y || m.contains(gdk::ModifierType::SHIFT_MASK));
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    u.view.add_controller(keys);
}
pub fn resize(u: &Ui) {
    let w = (u.view.width() - 12).max(300);
    u.live.borrow_mut().retain(|x| {
        if x.anchor.is_deleted() {
            return false;
        }
        if x.container.width_request() != w {
            x.container.set_width_request(w)
        }
        true
    });
}
pub fn demo(u: &Rc<Ui>) {
    let mut p = Page {
        title: "Plan de lanzamiento".into(),
        folder: "Proyectos".into(),
        text: "☑  Revisar los bocetos\n☐  Validar la navegación con el equipo\n\n".into(),
        ..Default::default()
    };
    let rows = table::parse("Etapa\tResponsable\tEstado\nDiseño\tClara\tListo\nDesarrollo\tMario\tEn curso\nPruebas\tJulia\tPendiente").unwrap();
    p.styles.push(("bold".into(), 3, 22));
    {
        let mut l = u.lib.borrow_mut();
        let i = l.current;
        l.pages[i] = p
    }
    u.load();
    let b = u.view.buffer();
    b.place_cursor(&b.end_iter());
    u.insert_block(Block::Table(rows));
    u.insert_block(Block::Diagram(
        "LR\nDiseño -> Desarrollo -> Pruebas -> Lanzamiento".into(),
    ));
    assert!(u.save());
    let first = u.current();
    assert_eq!(first.blocks.len(), 2);
    u.travel(false);
    assert_eq!(u.live.borrow().len(), 1);
    u.travel(true);
    assert_eq!(u.live.borrow().len(), 2);
    assert!(u.save());
    assert_eq!(u.current().blocks, first.blocks);
    let loaded = Library::load(&u.file).unwrap();
    assert_eq!(loaded.pages[loaded.current].blocks, first.blocks);
    u.load();
    fn first_entry(w: &gtk::Widget) -> Option<Entry> {
        if let Some(e) = w.downcast_ref::<Entry>() {
            return Some(e.clone());
        }
        let mut n = w.first_child();
        while let Some(x) = n {
            if let Some(e) = first_entry(&x) {
                return Some(e);
            }
            n = x.next_sibling()
        }
        None
    }
    let outer = u.live.borrow()[0].container.clone();
    let cell = first_entry(outer.upcast_ref()).unwrap();
    cell.set_text("Cambio temporal");
    assert!(u.save());
    assert!(u.current().blocks[0].1.plain().contains("Cambio temporal"));
    u.travel(false);
    assert!(u.save());
    assert_eq!(u.current().blocks, first.blocks);
    let html = first.html();
    assert!(
        html.contains("<table>") && html.contains("image/svg+xml") && html.contains("Desarrollo")
    );
    let firstpos = first.blocks[0].0;
    b.insert(&mut b.start_iter(), "ñ");
    assert!(u.save());
    assert_eq!(u.current().blocks[0].0, firstpos + 1);
    b.delete(&mut b.start_iter(), &mut b.iter_at_offset(1));
    assert!(u.save());
    u.load();
}
// Swap two adjacent ranges of complete paragraphs. All offsets in the document are character offsets.
fn swap(p: &mut Page, lo: i32, mid: i32, end: i32) {
    let mut chars: Vec<char> = p.text.chars().collect();
    chars[lo as usize..end as usize].rotate_left((mid - lo) as usize);
    chars[(lo + end - mid) as usize..end as usize].rotate_right(1);
    p.text = chars.into_iter().collect();
    let offset = |n: i32| {
        if n < lo || n >= end {
            n
        } else if n < mid - 1 {
            n + end - mid + 1
        } else if n == mid - 1 {
            lo + end - mid
        } else {
            n - mid + lo
        }
    };
    for (i, _) in &mut p.blocks {
        *i = offset(*i)
    }
    p.blocks.sort_by_key(|x| x.0);
    let mut spans = Vec::new();
    for (tag, a, z) in p.styles.drain(..) {
        let mut start = a;
        for cut in [lo, mid - 1, mid, end, z] {
            let stop = cut.min(z);
            if start < stop {
                spans.push((tag.clone(), offset(start), offset(start) + stop - start));
                start = stop
            }
        }
    }
    p.styles = spans;
}
impl Ui {
    pub fn shift_line(self: &Rc<Self>, line: i32, down: bool) {
        self.move_line(line, line + if down { 1 } else { -1 });
    }
    pub fn move_line(self: &Rc<Self>, line: i32, to: i32) {
        let b = self.view.buffer();
        let first = line.min(to);
        let last = line.max(to);
        if first < 0 || last >= b.line_count() || line == to {
            return;
        }
        self.checkpoint(true);
        let (mut p, _) = self.snapshot();
        let start = b.iter_at_line(first).unwrap().offset();
        let mid = b
            .iter_at_line(if line < to { line + 1 } else { line })
            .unwrap()
            .offset();
        let mut end = b.iter_at_line(last).unwrap();
        if !end.ends_line() {
            end.forward_to_line_end();
        }
        swap(&mut p, start, mid, end.offset());
        self.loading.set(true);
        self.restore_body(&p);
        lists::normalize(&b, (first - 1).max(0), last + 1);
        b.place_cursor(&b.iter_at_line(to).unwrap());
        self.loading.set(false);
        self.dirty.set(true);
        self.view.grab_focus();
    }
    pub fn duplicate_line(self: &Rc<Self>, line: i32) {
        let b = self.view.buffer();
        let Some(a) = b.iter_at_line(line) else {
            return;
        };
        let mut z = a;
        if !z.ends_line() {
            z.forward_to_line_end();
        }
        self.checkpoint(true);
        let (mut p, _) = self.snapshot();
        let start = a.offset();
        let end = z.offset();
        let size = end - start + 1;
        let byte = p
            .text
            .char_indices()
            .nth(end as usize)
            .map_or(p.text.len(), |(i, _)| i);
        p.text
            .insert_str(byte, &format!("\n{}", b.slice(&a, &z, true)));
        let mut extra = vec![];
        for (at, data) in &mut p.blocks {
            if *at >= end {
                *at += size
            } else if *at >= start {
                extra.push((*at + size, data.clone()))
            }
        }
        p.blocks.extend(extra);
        p.blocks.sort_by_key(|x| x.0);
        let mut styles = vec![];
        for (tag, x, y) in p.styles {
            if x < end {
                styles.push((tag.clone(), x, y.min(end)))
            }
            if x.max(start) < y.min(end) {
                styles.push((tag.clone(), x.max(start) + size, y.min(end) + size))
            }
            if y > end {
                styles.push((tag, x.max(end) + size, y + size))
            }
        }
        p.styles = styles;
        self.loading.set(true);
        self.restore_body(&p);
        lists::normalize(&b, line, line + 1);
        b.place_cursor(&b.iter_at_line(line + 1).unwrap());
        self.loading.set(false);
        self.dirty.set(true);
        self.view.grab_focus();
    }
}
#[test]
fn move_paragraph() {
    let mut p = Page {
        text: "á🪻\n\u{fffc}\nfin".into(),
        blocks: vec![(3, Block::table())],
        styles: vec![("bold".into(), 0, 2)],
        ..Default::default()
    };
    swap(&mut p, 0, 3, 4);
    assert_eq!(p.text, "\u{fffc}\ná🪻\nfin");
    assert_eq!(p.blocks[0].0, 0);
    assert_eq!(p.styles[0].1, 2);
    swap(&mut p, 0, 2, 4);
    assert_eq!(p.text, "á🪻\n\u{fffc}\nfin");
}

#[test]
fn move_across_multiple_lines() {
    let mut p = Page {
        text: "á\n\n🪻\n\u{fffc}".into(),
        blocks: vec![(5, Block::table())],
        styles: vec![("bold".into(), 0, 1), ("italic".into(), 3, 4)],
        ..Default::default()
    };
    swap(&mut p, 0, 5, 6);
    assert_eq!(p.text, "\u{fffc}\ná\n\n🪻");
    assert_eq!(p.blocks[0].0, 0);
    assert_eq!(p.styles[1].1, 5);
    swap(&mut p, 0, 2, 6);
    assert_eq!(p.text, "á\n\n🪻\n\u{fffc}");
    assert_eq!(p.blocks[0].0, 5);
    assert_eq!(p.styles[0].1, 0);
}
