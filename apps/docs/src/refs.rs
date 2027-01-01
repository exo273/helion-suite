use super::*;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Field {
    Note(bool, String, String),
    Cite(String, String),
    Cross(String, bool),
}
pub fn uid() -> String {
    format!("M{}", glib::uuid_string_random().replace('-', ""))
}
#[derive(Clone)]
pub struct Target {
    pub i: usize,
    pub at: usize,
    pub name: String,
    pub title: String,
    pub level: u8,
}
impl Doc {
    pub fn ranges(&self) -> Vec<Range<usize>> {
        self.text
            .split('\n')
            .scan(0, |pos, t| {
                let r = *pos..*pos + t.len();
                *pos = r.end + 1;
                Some(r)
            })
            .collect()
    }
    pub fn targets(&self) -> Vec<Target> {
        self.ranges()
            .into_iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let p = &self.paras[i];
                if p.level == 0 && p.bookmark.is_empty() {
                    return None;
                }
                let title = self
                    .runs(r.clone())
                    .filter(|(_, f)| f.field.is_none())
                    .map(|(a, _)| &self.text[a])
                    .collect::<String>()
                    .replace(['\t', '\u{2028}', '\u{fffc}'], " ");
                Some(Target {
                    i,
                    at: r.start,
                    name: p.bookmark.clone(),
                    title: if title.trim().is_empty() {
                        "Sin título".into()
                    } else {
                        title
                    },
                    level: p.level,
                })
            })
            .collect()
    }
    fn ensure_targets(&mut self) {
        let mut names = HashSet::new();
        for p in &mut self.paras {
            if (p.level > 0 && p.bookmark.is_empty())
                || (!p.bookmark.is_empty() && !names.insert(p.bookmark.clone()))
            {
                p.bookmark = uid();
            }
        }
    }
    fn shell(&self) -> Doc {
        Doc {
            styles: self.styles.clone(),
            language: self.language.clone(),
            warnings: self.warnings.clone(),
            initial: self.initial.clone(),
            paras: vec![],
            ..Default::default()
        }
    }
    fn begin(&mut self, p: Para) {
        if !self.paras.is_empty() {
            self.append("\n", &Font::default())
        }
        self.paras.push(p)
    }
    fn copy_row(&mut self, src: &Doc, i: usize, r: Range<usize>) {
        self.begin(src.paras[i].clone());
        let pos = self.text.len();
        for (part, font) in src.runs(r.clone()) {
            self.append(&src.text[part], font)
        }
        self.images.extend(
            src.images
                .range(r.clone())
                .map(|(&k, v)| (pos + (k - r.start), v.clone())),
        );
    }
    fn numbered(&mut self) {
        let mut counts = [0; 2];
        let mut updates = vec![];
        for (i, r) in self.ranges().into_iter().enumerate() {
            let kind = &self.paras[i].role;
            if matches!(kind.as_str(), "Figura" | "Tabla") {
                let count = &mut counts[usize::from(kind == "Tabla")];
                *count += 1;
                let text = &self.text[r.clone()];
                let prefix = format!("{kind} {count} · ");
                let end = text.find(" · ").map_or(0, |k| k + " · ".len());
                if !text.starts_with(&prefix) {
                    updates.push((r.start..r.start + end, prefix, self.font(r.start)))
                }
            }
        }
        for (r, t, f) in updates.into_iter().rev() {
            self.replace(r, &t, &f)
        }
    }
    fn regenerate(&self, pages: &HashMap<String, u32>) -> Self {
        let targets = self.targets();
        let mut next = self.shell();
        let mut citations: Vec<String> = vec![];
        for span in &self.spans {
            if let Some(Field::Cite(source, _)) = &span.style.field
                && !citations.contains(source)
            {
                citations.push(source.clone())
            }
        }
        let mut remap = vec![];
        let mut notes = [0; 2];
        for (i, r) in self.ranges().into_iter().enumerate() {
            let p = &self.paras[i];
            if matches!(p.role.as_str(), "tocrow" | "bibrow") {
                continue;
            }
            next.begin(p.clone());
            if r.is_empty() {
                remap.push((r.clone(), next.text.len()..next.text.len()))
            }
            for (part, f) in self.runs(r) {
                let mut style = f.clone();
                let value = match &f.field {
                    Some(Field::Note(end, _, _)) => {
                        let n = &mut notes[usize::from(*end)];
                        *n += 1;
                        format!("[{n}]")
                    }
                    Some(Field::Cite(source, _)) => format!(
                        "[{}]",
                        1 + citations.iter().position(|t| t == source).unwrap()
                    ),
                    Some(Field::Cross(name, page)) => {
                        style.link = Some(format!("#{name}"));
                        targets.iter().find(|t| t.name == *name).map_or_else(
                            || "Referencia perdida".into(),
                            |t| {
                                if *page {
                                    format!("pág. {}", pages.get(name).copied().unwrap_or(1))
                                } else {
                                    t.title.clone()
                                }
                            },
                        )
                    }
                    None => self.text[part.clone()].into(),
                };
                let pos = next.text.len();
                if f.field.is_none() {
                    next.images.extend(
                        self.images
                            .range(part.clone())
                            .map(|(&k, v)| (pos + (k - part.start), v.clone())),
                    )
                }
                next.append(&value, &style);
                remap.push((part, pos..next.text.len()));
            }
            if p.role == "toc" {
                for t in targets.iter().filter(|t| t.level > 0) {
                    let indent = 12. * (t.level - 1) as f64;
                    let w = self.section(i).geometry().0;
                    next.begin(Para {
                        role: "tocrow".into(),
                        indent,
                        tabs: vec![(w - indent - 36.).max(20.)],
                        after: 4.,
                        ..Default::default()
                    });
                    let f = Font {
                        size: 11.,
                        ink: 0x235585,
                        bold: t.level == 1,
                        link: Some(format!("#{}", t.name)),
                        ..Default::default()
                    };
                    next.append(
                        &format!("{}\t{}", t.title, pages.get(&t.name).copied().unwrap_or(1)),
                        &f,
                    );
                }
            } else if p.role == "bib" {
                for (k, source) in citations.iter().enumerate() {
                    next.begin(Para {
                        role: "bibrow".into(),
                        indent: 22.,
                        first: -22.,
                        ..Default::default()
                    });
                    next.append(&format!("[{}]   {}", k + 1, source), &Font::default())
                }
            }
        }
        next.review.remap(self, &remap, &next.text);
        next
    }
}
impl State {
    pub fn refresh_fields(&mut self) {
        let index = self.doc.index(self.pos);
        let col = self.pos - self.doc.paragraph(self.pos).start;
        let original = self.doc.paras[..=index]
            .iter()
            .filter(|p| !matches!(p.role.as_str(), "tocrow" | "bibrow"))
            .count()
            .saturating_sub(1);
        self.doc().ensure_targets();
        self.doc().numbered();
        // An index can push its own destinations to a later page.
        let mut pages = HashMap::new();
        for _ in 0..8 {
            let next = self.doc.regenerate(&pages);
            let book = layout::Book::new(&next);
            let updated = next
                .targets()
                .into_iter()
                .map(|t| (t.name, book.number_at(t.at)))
                .collect();
            self.doc = Rc::new(next);
            if pages == updated {
                break;
            }
            pages = updated;
        }
        let i = self
            .doc
            .paras
            .iter()
            .enumerate()
            .filter(|(_, p)| !matches!(p.role.as_str(), "tocrow" | "bibrow"))
            .nth(original)
            .map_or(0, |(i, _)| i);
        let r = self.doc.ranges()[i].clone();
        let at = (r.start + col).min(r.end);
        self.go(self.doc.text.floor_char_boundary(at), false)
    }
    pub fn insert_field(&mut self, field: Field) {
        self.replace("[1]");
        let pos = self.pos - 3;
        self.doc().format(pos..pos + 3, |f| {
            f.field = Some(field.clone());
            f.ink = 0x235585;
            f.link = None;
        });
        self.refresh_fields();
        if let Some(end) = self
            .doc
            .spans
            .iter()
            .find(|s| s.style.field.is_some() && s.range.contains(&self.pos))
            .map(|s| s.range.end)
        {
            self.go(end, false)
        }
    }
    pub fn generated(&mut self, role: &str, text: &str) {
        if matches!(role, "toc" | "bib")
            && let Some(i) = self.doc.paras.iter().position(|p| p.role == role)
        {
            self.go(self.doc.ranges()[i].start, false);
            self.refresh_fields();
            return;
        }
        let at = self.doc.paragraph(self.pos).start;
        self.go(at, false);
        let i = self.doc.index(at);
        let original = self.doc.paras[i].clone();
        let mut font = Font {
            bold: true,
            ink: 0x183d70,
            size: 19.,
            ..Default::default()
        };
        let caption = matches!(role, "Figura" | "Tabla");
        if caption {
            font.size = 10.;
            font.bold = false;
            font.italic = true
        }
        self.doc().replace(at..at, &format!("{text}\n"), &font);
        self.doc().paras[i + 1] = original;
        self.doc().paras[i] = Para {
            role: role.into(),
            bookmark: if caption { uid() } else { String::new() },
            font,
            keep_next: !caption,
            ..Default::default()
        };
        self.refresh_fields()
    }
    pub fn move_heading(&mut self, i: usize, down: bool) -> bool {
        let d = &self.doc;
        let n = d.paras.len();
        let level = d.paras[i].level;
        let boundary = |k: usize| {
            matches!(d.paras[k].role.as_str(), "bib" | "toc")
                || d.paras[k].level > 0 && d.paras[k].level <= level
        };
        let end = (i + 1..n).find(|&k| boundary(k)).unwrap_or(n);
        let (a, m, b) = if down {
            if end == n || d.paras[end].level != level {
                return false;
            }
            (i, end, (end + 1..n).find(|&k| boundary(k)).unwrap_or(n))
        } else {
            let Some(prev) = (0..i).rev().find(|&k| boundary(k)) else {
                return false;
            };
            if d.paras[prev].level != level {
                return false;
            }
            (prev, i, end)
        };
        self.swap_blocks(a, m, b, down);
        true
    }
    pub fn move_paragraphs(&mut self, down: bool) {
        let r = self.selection();
        let first = self.doc.index(r.start);
        let end = 1 + self.doc.index(if r.is_empty() {
            r.end
        } else {
            self.doc.prev(r.end)
        });
        let (a, m, b) = if down && end < self.doc.paras.len() {
            (first, end, end + 1)
        } else if !down && first > 0 {
            (first - 1, first, end)
        } else {
            return;
        };
        let slice = &self.doc.paras[a..b];
        if slice
            .iter()
            .any(|p| p.section.is_some() || !p.role.is_empty())
        {
            return;
        }
        if slice.iter().any(|p| p.table.is_some())
            && (slice.iter().any(|p| p.table.is_none())
                || (a + 1..b).any(|i| self.doc.table_start(i)))
        {
            return;
        }
        self.swap_blocks(a, m, b, down);
    }
    fn swap_blocks(&mut self, a: usize, m: usize, b: usize, down: bool) {
        let d = &self.doc;
        let n = d.paras.len();
        let mut next = d.shell();
        let ranges = d.ranges();
        let mut remap = vec![];
        for k in (0..a).chain(m..b).chain(a..m).chain(b..n) {
            next.copy_row(d, k, ranges[k].clone());
            let end = next.text.len();
            remap.push((ranges[k].clone(), end - ranges[k].len()..end))
        }
        remap.sort_by_key(|v| v.0.start);
        next.review.remap(d, &remap, &next.text);
        for (new, old) in next.paras[a..b].iter_mut().zip(&d.paras[a..b]) {
            if let (Some(x), Some(y)) = (&mut new.table, &old.table) {
                x.start = y.start;
                x.repeat = y.repeat;
            }
        }
        next.paras[a].page = d.paras[a].page;
        next.paras[a + b - m].page = d.paras[m].page;
        self.doc = Rc::new(next);
        self.go(
            self.doc.ranges()[if down { a + b - m } else { a }].start,
            false,
        );
        self.refresh_fields();
    }
}
impl Ui {
    pub fn follow_link(self: &Rc<Self>, pos: usize) -> bool {
        let goto = {
            let e = self.e.borrow();
            let d = &e.now.doc;
            d.spans
                .iter()
                .find(|s| s.range.contains(&pos) || s.range.end == pos && s.style.link.is_some())
                .and_then(|s| s.style.link.as_deref())
                .and_then(|t| t.strip_prefix('#'))
                .and_then(|key| d.targets().into_iter().find(|t| t.name == key))
        };
        if let Some(t) = goto {
            self.go(t.at, false);
            true
        } else {
            false
        }
    }
    pub fn switch_outline(self: &Rc<Self>, show: bool) {
        self.show_outline.set(show);
        self.side.set_visible(true);
        if show {
            self.populate_outline(&self.e.borrow().now.doc)
        }
        self.side
            .set_child(Some(if show { &self.outline } else { &self.rail }));
    }
    pub fn populate_outline(self: &Rc<Self>, d: &Doc) {
        let panel = &self.outline;
        while let Some(child) = panel.first_child() {
            panel.remove(&child)
        }
        panel.set_width_request(268);
        panel.append(&button(self, "Volver a páginas", "", |u| {
            u.switch_outline(false)
        }));
        let targets = d.targets();
        if targets.is_empty() {
            panel.append(&Label::new(Some(tr("Aplica un estilo de título."))))
        }
        let mut collapsed = 0;
        for (idx, t) in targets.iter().enumerate() {
            let level = if t.level == 0 { 4 } else { t.level };
            if collapsed > 0 && level > collapsed {
                continue;
            }
            collapsed = 0;
            let i = t.i;
            let at = t.at;
            let row = Row::new(Horizontal, 0);
            row.set_margin_start(8 * (level.min(4) - 1) as i32);
            let folded = self.folded.borrow().contains(&i);
            if level < 4
                && targets
                    .get(idx + 1)
                    .is_some_and(|n| n.level == 0 || n.level > level)
            {
                if folded {
                    collapsed = level
                }
                row.append(&button(
                    self,
                    "Contraer o expandir",
                    if folded {
                        "pan-end-symbolic"
                    } else {
                        "pan-down-symbolic"
                    },
                    move |u| {
                        let mut set = u.folded.borrow_mut();
                        if !set.remove(&i) {
                            set.insert(i);
                        }
                        drop(set);
                        u.populate_outline(&u.e.borrow().now.doc)
                    },
                ))
            }
            let name = if t.level == 0 && !matches!(d.paras[i].role.as_str(), "Figura" | "Tabla") {
                &t.name
            } else {
                &t.title
            };
            let b = button(self, name, "", move |u| {
                u.area.grab_focus();
                u.go(at, false)
            });
            let text = Label::new(Some(name));
            text.set_xalign(0.);
            text.set_ellipsize(gtk::pango::EllipsizeMode::End);
            text.set_max_width_chars(17);
            b.set_child(Some(&text));
            b.set_tooltip_text(Some(name));
            b.update_property(&[gtk::accessible::Property::Label(name)]);
            b.set_hexpand(true);
            row.append(&b);
            if t.level > 0 {
                for (down, icon, title) in [
                    (false, "go-up-symbolic", "Subir apartado"),
                    (true, "go-down-symbolic", "Bajar apartado"),
                ] {
                    row.append(&button(self, title, icon, move |u| {
                        u.folded.borrow_mut().clear();
                        let mut moved = false;
                        u.change(false, |s| moved = s.move_heading(i, down));
                        if !moved {
                            u.hint
                                .set_text(tr("No hay otro apartado del mismo nivel en esa dirección."))
                        }
                    }))
                }
            }
            panel.append(&row)
        }
    }
    pub fn reference_command(self: &Rc<Self>, key: &str) {
        match key {
            "Esquema" => {
                self.switch_outline(!self.show_outline.get());
                return;
            }
            "Actualizar · F9" => {
                self.change(false, State::refresh_fields);
                self.hint.set_text(tr("Índice y referencias actualizados."));
                return;
            }
            "Índice" => {
                self.change(false, |s| s.generated("toc", "Índice"));
                return;
            }
            "Bibliografía" => {
                self.change(false, |s| s.generated("bib", "Bibliografía"));
                return;
            }
            _ => {}
        }
        let (win, b) = self.dialog(key);
        if key == "Referencia cruzada" {
            let targets = self.e.borrow().now.doc.targets();
            if targets.is_empty() {
                self.error("Crea primero un título o un marcador.");
                return;
            }
            let names: Vec<_> = targets
                .iter()
                .map(|t| {
                    if t.name.is_empty() || t.name.starts_with('M') && t.name.len() == 33 {
                        t.title.clone()
                    } else {
                        format!("{} · {}", t.name, t.title)
                    }
                })
                .collect();
            let list =
                gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
            let mode = gtk::DropDown::from_strings(&["Texto del destino", "Número de página"].map(tr));
            b.append(&list);
            b.append(&picker::diagram(
                &mode,
                &["Texto del destino", "Número de página"],
                |i, c| {
                    picker::rect(c, 0., 15., 72., 3., false);
                    picker::rect(c, 0., 36., 64., 3., false);
                    picker::rect(c, 0., 24., if i == 0 { 56. } else { 10. }, 5., true)
                },
            ));
            self.apply(&win, &b, move |u| {
                u.change(false, |s| {
                    let i = targets[list.selected() as usize].i;
                    s.doc().ensure_targets();
                    let name = s.doc.paras[i].bookmark.clone();
                    s.insert_field(Field::Cross(name, mode.selected() == 1))
                });
                true
            });
            return;
        }
        let entry = gtk::Entry::builder().max_length(1000).hexpand(true).build();
        let mode = gtk::DropDown::from_strings(&["Figura", "Tabla"].map(tr));
        if key == "Numerar pie" {
            b.append(&picker::diagram(&mode, &["Figura", "Tabla"], |i, c| {
                if i == 0 {
                    picker::rect(c, 4., 3., 64., 36., true);
                    c.set_source_rgb(1., 1., 1.);
                    c.move_to(8., 35.);
                    c.line_to(29., 12.);
                    c.line_to(54., 35.);
                    let _ = c.fill();
                } else {
                    for x in 0..3 {
                        for y in 0..3 {
                            picker::rect(
                                c,
                                4. + x as f64 * 22.,
                                3. + y as f64 * 12.,
                                20.,
                                10.,
                                y == 0,
                            )
                        }
                    }
                }
                picker::rect(c, 12., 45., 48., 3., false)
            }))
        }
        let existing = {
            let e = self.e.borrow();
            let pos = e.now.pos;
            e.now
                .doc
                .spans
                .iter()
                .find(|s| {
                    s.range.start <= pos
                        && s.range.end >= pos
                        && matches!(s.style.field, Some(Field::Note(..) | Field::Cite(..)))
                })
                .cloned()
        };
        if key == "Editar nota o cita" {
            if let Some(Field::Note(_, t, _) | Field::Cite(t, _)) =
                existing.as_ref().and_then(|v| v.style.field.as_ref())
            {
                entry.set_text(t)
            } else {
                self.error("Coloca el cursor en la llamada de una nota o cita.");
                return;
            }
        }
        entry.set_placeholder_text(Some(tr(match key {
            "Marcador" => "Nombre único sin espacios",
            "Numerar pie" => "Descripción",
            "Cita" => "Autor, título, editorial y año",
            _ => "Contenido de la nota",
        })));
        b.append(&entry);
        let error = Label::new(None);
        error.add_css_class("error");
        b.append(&error);
        let key = key.to_owned();
        self.apply(&win, &b, move |u| {
            let text = entry.text().trim().to_owned();
            if text.is_empty() {
                error.set_text(tr("Escribe un valor."));
                return false;
            }
            if key == "Marcador" {
                let e = u.e.borrow();
                let d = &e.now.doc;
                if text.len() > 40
                    || !text.starts_with(|c: char| c.is_ascii_alphabetic())
                    || !text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    || d.paras.iter().any(|p| p.bookmark == text)
                {
                    error.set_text(tr("Usa un nombre único como Capitulo_1."));
                    return false;
                }
            }
            u.change(false, |s| match key.as_str() {
                "Marcador" => {
                    let i = s.doc.index(s.pos);
                    let old = std::mem::replace(&mut s.doc().paras[i].bookmark, text.clone());
                    if !old.is_empty() {
                        for span in &mut s.doc().spans {
                            if let Some(Field::Cross(name, _)) = &mut span.style.field
                                && *name == old
                            {
                                *name = text.clone()
                            }
                            if span.style.link == Some(format!("#{old}")) {
                                span.style.link = Some(format!("#{text}"))
                            }
                        }
                    }
                    s.refresh_fields()
                }
                "Numerar pie" => {
                    let i = s.doc.index(s.pos);
                    let mut last = i;
                    if s.doc.paras[i].table.is_some() {
                        while !s.doc.table_end(last) {
                            last += 1
                        }
                    }
                    let end = s.doc.ranges()[last].end;
                    if end == s.doc.text.len() {
                        s.go(end, false);
                        s.replace("\n");
                        let idx = s.doc.index(s.pos);
                        s.doc().paras[idx] = Para::default()
                    } else {
                        s.go(end + 1, false)
                    }
                    s.generated(
                        if mode.selected() == 0 {
                            "Figura"
                        } else {
                            "Tabla"
                        },
                        &format!("0 · {text}"),
                    )
                }
                "Editar nota o cita" => {
                    let span = existing.as_ref().unwrap();
                    s.doc().format(span.range.clone(), |f| {
                        if let Some(Field::Note(_, t, _) | Field::Cite(t, _)) = &mut f.field {
                            t.clone_from(&text)
                        }
                    });
                    s.refresh_fields()
                }
                "Cita" => s.insert_field(Field::Cite(text, uid())),
                _ => s.insert_field(Field::Note(key == "Nota al final", text, uid())),
            });
            true
        })
    }
}
