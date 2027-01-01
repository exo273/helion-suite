use super::*;
impl Library {
    // Page slots are append-only. The loader rejects forward references and cycles.
    pub fn visible_parent(&self, i: usize) -> Option<usize> {
        let p = &self.pages[i];
        p.parent
            .filter(|&j| !p.trash && !self.pages[j].trash && self.pages[j].space == p.space)
    }
    pub fn align_children(&mut self) {
        let root = self.current;
        if let Some(parent) = self.pages[root].parent
            && (self.pages[parent].folder != self.pages[root].folder
                || self.pages[parent].space != self.pages[root].space)
        {
            self.pages[root].parent = None;
        }
        let mut branch = vec![false; self.pages.len()];
        branch[root] = true;
        for i in root + 1..self.pages.len() {
            if self.pages[i].parent.is_some_and(|p| branch[p]) {
                branch[i] = true;
                if self.pages[i].space != self.pages[root].space
                    || self.pages[i].folder != self.pages[root].folder
                {
                    self.pages[i].space = self.pages[root].space;
                    self.pages[i].folder = self.pages[root].folder.clone();
                    self.pages[i].pinned_cover = false;
                }
            }
        }
    }
    fn append_child(&mut self, card: bool) {
        let p = &self.pages[self.current];
        let page = Page {
            parent: Some(self.current),
            card,
            space: p.space,
            folder: p.folder.clone(),
            theme: p.theme,
            colors: p.colors.clone(),
            font: p.font,
            font_size: p.font_size,
            leading: p.leading,
            backdrop: p.backdrop,
            wide: p.wide,
            cover: card,
            landscape: self.pages.len() % 4,
            modified: glib::real_time(),
            ..Default::default()
        };
        self.current = self.pages.len();
        self.pages.push(page);
    }
}
fn clear(row: &Row) {
    while let Some(w) = row.first_child() {
        row.remove(&w)
    }
}
fn short(text: &str, css: &str) -> Label {
    let t = label(text, css);
    t.set_ellipsize(gtk::pango::EllipsizeMode::End);
    t.set_hexpand(true);
    t.set_max_width_chars(22);
    t
}
impl Ui {
    pub fn ascend(self: &Rc<Self>) {
        if self.home.property::<bool>("visible") {
            return;
        }
        let parent = {
            let l = self.lib.borrow();
            l.visible_parent(l.current)
        };
        if let Some(i) = parent {
            self.open(i)
        }
    }
    pub fn create_child(self: &Rc<Self>, card: bool) {
        if !self.save() {
            return;
        }
        if self.current().trash {
            self.status.set_text(tr("Restaura la página primero"));
            return;
        }
        self.link_child(card, String::new());
    }
    pub fn convert(self: &Rc<Self>, card: bool) {
        if self.current().trash {
            return;
        }
        let b = self.view.buffer();
        let (mut a, mut z) = editor::line(&b);
        let title = b.slice(&a, &z, true).to_string();
        if title.contains(['\u{fffc}', '\n']) {
            self.status
                .set_text(tr("Selecciona un único párrafo de texto"));
            return;
        }
        if !self.save() {
            return;
        }
        self.checkpoint(true);
        b.delete(&mut a, &mut z);
        b.place_cursor(&a);
        self.link_child(card, title)
    }
    fn link_child(self: &Rc<Self>, card: bool, title: String) {
        let i = self.lib.borrow().pages.len();
        self.insert_block(blocks::Block::Link(i, title.clone()));
        {
            let mut l = self.lib.borrow_mut();
            let parent = l.current;
            let mut p = l.pages[parent].clone();
            self.capture_body(&mut p);
            p.modified = glib::real_time();
            l.pages[parent] = p;
            l.append_child(card);
            l.pages[i].title = title;
        }
        self.query.set_text("");
        self.load();
        self.title.grab_focus();
    }
    pub fn render_tree(self: &Rc<Self>, lib: &Library) {
        clear(&self.outline);
        clear(&self.children);
        self.outline.append(&label(tr("Índice"), "section"));
        let mut root = lib.current;
        while let Some(i) = lib.visible_parent(root) {
            root = i
        }
        let mut children = vec![vec![]; lib.pages.len()];
        for i in 0..lib.pages.len() {
            if let Some(j) = lib.visible_parent(i) {
                children[j].push(i)
            }
        }
        let mut stack = vec![(root, 0)];
        while let Some((i, depth)) = stack.pop() {
            let p = &lib.pages[i];
            let b = item(
                if p.card {
                    "view-grid-symbolic"
                } else {
                    "text-x-generic-symbolic"
                },
                p.name(),
            );
            b.set_margin_start(12 * depth.min(5));
            b.set_tooltip_text(Some(p.name()));
            if i == lib.current {
                b.add_css_class("chosen")
            }
            bind(&b, self, move |u| u.open(i));
            self.outline.append(&b);
            for &j in children[i].iter().rev() {
                stack.push((j, depth + 1))
            }
        }
        let p = &lib.pages[lib.current];
        let mut headers = p
            .styles
            .iter()
            .filter(|(tag, _, _)| matches!(tag.as_str(), "h1" | "h2" | "h3"))
            .collect::<Vec<_>>();
        headers.sort_by_key(|e| e.1);
        if !headers.is_empty() {
            self.outline.append(&label(tr("En esta página"), "section"))
        }
        for (_, start, end) in headers {
            let offset = *start;
            if offset < 0 || *end <= offset || *end > self.view.buffer().char_count() {
                continue;
            }
            let buf = self.view.buffer();
            let text = buf.slice(&buf.iter_at_offset(offset), &buf.iter_at_offset(*end), true);
            let b = item("go-next-symbolic", text.lines().next().unwrap_or(""));
            bind(&b, self, move |u| {
                let buf = u.view.buffer();
                let at = buf.iter_at_offset(offset.min(buf.char_count()));
                u.view.grab_focus();
                buf.place_cursor(&at);
                let pos = u.view.iter_location(&at);
                if let Some(pt) = u
                    .view
                    .compute_point(&u.paper, &gtk::graphene::Point::new(0., pos.y() as f32))
                {
                    let adj = u.paper.vadjustment();
                    adj.set_value(adj.value() + pt.y() as f64 - 24.)
                }
            });
            self.outline.append(&b)
        }
        self.backlinks(lib);
        let linked = |i: usize| {
            p.blocks
                .iter()
                .any(|(_, x)| matches!(x,blocks::Block::Link(j,_) if *j==i))
        };
        self.children
            .set_visible(children[lib.current].iter().any(|i| !linked(*i)));
        let mut line = Row::new(Horizontal, 12);
        let mut pair = false;
        for &i in &children[lib.current] {
            let p = &lib.pages[i];
            if linked(i) {
                continue;
            }
            let btn = self.child_button(i, p);
            if p.card {
                if !pair {
                    line = Row::new(Horizontal, 12);
                    line.set_homogeneous(true);
                    self.children.append(&line)
                }
                line.append(&btn);
                pair = !pair;
            } else {
                self.children.append(&btn);
                pair = false;
            }
        }
        self.design.cards(lib, &children[lib.current]);
    }
    pub fn child_button(self: &Rc<Self>, i: usize, p: &Page) -> Button {
        let desc = Row::new(Vertical, 4);
        desc.add_css_class("synopsis");
        desc.append(&short(p.name(), "heading"));
        let body = p
            .text
            .replace('\u{fffc}', " ")
            .split_whitespace()
            .take(24)
            .collect::<Vec<_>>()
            .join(" ");
        let summary = short(
            if body.is_empty() {
                tr("Abrir para escribir…")
            } else {
                &body
            },
            "excerpt",
        );
        summary.set_wrap(true);
        summary.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        summary.set_lines(if p.card { 2 } else { 1 });
        desc.append(&summary);
        let content = Row::new(if p.card { Vertical } else { Horizontal }, 0);
        if p.card && p.cover {
            let frame = gtk::Overlay::new();
            frame.set_height_request(74);
            frame.set_overflow(gtk::Overflow::Hidden);
            let pic = cover::Cover::new(p);
            frame.add_overlay(&pic);
            content.append(&frame);
        } else {
            let img = gtk::Image::from_icon_name(if p.card {
                "view-grid-symbolic"
            } else {
                "text-x-generic-symbolic"
            });
            img.set_pixel_size(22);
            img.set_margin_start(12);
            if p.card {
                img.set_margin_top(12);
                img.set_halign(gtk::Align::Start)
            }
            content.append(&img);
        }
        content.append(&desc);
        let btn = Button::builder()
            .child(&content)
            .css_classes(["childlink"])
            .hexpand(true)
            .build();
        btn.set_overflow(gtk::Overflow::Hidden);
        btn.set_widget_name(&format!("child{i}"));
        btn.set_tooltip_text(Some(p.name()));
        bind(&btn, self, move |u| u.open(i));
        btn
    }
    pub fn demo_tree(&self) {
        let mut l = self.lib.borrow_mut();
        let root = l.current;
        l.pages[root]=Page{title:"Bitácora de viaje".into(),folder:"Patagonia".into(),text:"Ruta por el sur\nReservar el primer día para recorrer la costa y dejar la tarde libre para fotografiar el atardecer.\n\n☐  Confirmar los horarios del ferry\n☐  Preparar el equipo de montaña".into(),styles:vec![("h2".into(),0,15)],theme:4,..Default::default()};
        for (id, (title, text)) in [
            (
                "Itinerario",
                "Puerto Varas, Chiloé y el parque nacional Pumalín.",
            ),
            (
                "Bosques y lagos",
                "Senderos, refugios y miradores junto al lago.",
            ),
            (
                "Cielo austral",
                "Lugares para observar las estrellas lejos de la ciudad.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            l.current = root;
            l.append_child(id != 0);
            let i = l.current;
            let p = &mut l.pages[i];
            p.title = title.into();
            p.text = text.into();
            p.landscape = if id == 1 { 1 } else { 3 };
            p.theme = if id == 1 { 3 } else { 2 };
            if id == 0 {
                l.append_child(false);
                let i = l.current;
                l.pages[i].title = "Día 1 · Puerto Varas".into()
            }
        }
        l.current = root;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nesting() {
        let f = std::env::temp_dir()
            .join(format!("helion-tree-{}", std::process::id()))
            .join("db.json");
        let mut l = Library::load(&f).unwrap();
        l.append_child(true);
        l.append_child(false);
        l.pages[1].colors[0] = Some("#132333".into());
        l.appearance = 2;
        l.current = 1;
        l.spaces.push("Otro".into());
        l.pages[1].space = 1;
        l.align_children();
        assert_eq!(l.pages[1].parent, None);
        assert_eq!(l.pages[2].space, 1);
        assert_eq!(l.visible_parent(2), Some(1));
        l.pages[1].trash = true;
        assert_eq!(l.visible_parent(2), None);
        l.pages[1].trash = false;
        l.save(&f).unwrap();
        let mut copy = Library::load(&f).unwrap();
        assert!(l.pages == copy.pages);
        assert_eq!(copy.appearance, 2);
        copy.pages[1].parent = Some(2);
        copy.save(&f).unwrap();
        assert!(Library::load(&f).is_err());
        std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
}
