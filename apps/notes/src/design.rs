use super::*;
pub fn appearance(mode: u32) {
    adw::StyleManager::default().set_color_scheme(match mode {
        1 => adw::ColorScheme::ForceLight,
        2 => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    });
}
const NAMES: [&str; 12] = [
    "Sistema", "Crema", "Noche", "Salvia", "Lavanda", "Cielo", "Grafito", "Coral", "Tinta",
    "Matcha", "Ciruela", "Arena",
];
// Paper, border, ink, surrounding canvas.
fn palette(i: usize) -> [&'static str; 4] {
    match i {
        1 => ["#fff6e4", "#d3ac76", "#413527", "#e9d9bf"],
        2 => ["#20243b", "#626bab", "#eef0ff", "#121526"],
        3 => ["#e4f2e9", "#84b39c", "#193d34", "#c3d9cf"],
        4 => ["#f7f4ff", "#af98e8", "#342b50", "#dcd5ef"],
        5 => ["#f6fbff", "#7fb1d7", "#1b3754", "#c5ddf0"],
        6 => ["#222224", "#796944", "#f3d693", "#393735"],
        7 => ["#fff3ef", "#e6a7a2", "#632f3a", "#efcbc5"],
        8 => ["#142733", "#508695", "#daf1f4", "#091921"],
        9 => ["#f6f6e9", "#98ac72", "#384126", "#d4dec2"],
        10 => ["#322437", "#9f7296", "#f6e0ef", "#1b1421"],
        11 => ["#fcf3e9", "#c18162", "#513429", "#e7c7b6"],
        _ if adw::StyleManager::default().is_dark() => ["#242428", "#414147", "#f3f3f5", "#18181b"],
        _ => ["#ffffff", "#dcdce4", "#242429", "#efeff4"],
    }
}
fn colors(p: &Page) -> [String; 4] {
    let base = palette(p.theme);
    std::array::from_fn(|i| {
        p.colors[i]
            .as_ref()
            .and_then(|v| gdk::RGBA::parse(v).ok())
            .map(|c| c.to_string())
            .unwrap_or_else(|| base[i].into())
    })
}
fn provider() -> gtk::CssProvider {
    let css = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 3,
    );
    css
}
pub struct Design {
    page: gtk::CssProvider,
    page_css: RefCell<String>,
    links_css: RefCell<String>,
    links: gtk::CssProvider,
    custom: Row,
    preview: Row,
    pub zoom: RefCell<Option<(Row, gtk::Scale)>>,
}
impl Design {
    pub fn new() -> Self {
        Self {
            zoom: Default::default(),
            page: provider(),
            page_css: Default::default(),
            links_css: Default::default(),
            links: provider(),
            preview: Row::new(Vertical, 0),
            custom: Row::new(Vertical, 4),
        }
    }
    pub fn apply(&self, p: &Page) {
        let values = colors(p);
        let [bg, edge, ink, canvas] = &values;
        let canvas = background(canvas, edge, p.backdrop);
        let mut css = format!(
            ".canvas,.canvas viewport{{background:{canvas};}} .canvas .paper{{background:{bg};color:{ink};border:2px solid {edge};}} .canvas .entrytitle,.canvas .entrytitle text,.canvas .editor,.canvas .editor text{{background:transparent;color:{ink};caret-color:{ink};}} .canvas .entrytitle{{border-bottom:1px solid alpha({ink},.15);}}"
        );
        for (i, c) in values.iter().enumerate() {
            css += &format!("#sw{i}{{background:{c};}}")
        }
        let size = match p.font_size {
            11 => 11,
            15 => 15,
            _ => 12,
        };
        css += &format!(".canvas .editor,.canvas .editor text{{font-size:{size}pt;}}");
        let active = [
            p.font,
            match size {
                11 => 0,
                15 => 2,
                _ => 1,
            },
            match p.leading {
                1 => 0,
                2 => 2,
                _ => 1,
            },
            p.backdrop as usize,
        ];
        for (i, v) in active.iter().enumerate() {
            css += &format!(
                "#reading-{i}-{v}{{background:alpha(@accent_color,.18);color:@accent_color;font-weight:bold;}}"
            );
        }
        css += &sample_css("theme-preview", &values, p.backdrop);
        while let Some(w) = self.preview.first_child() {
            self.preview.remove(&w);
        }
        let name = if p.colors.iter().any(Option::is_some) {
            tr("Personalizado")
        } else {
            tr(NAMES.get(p.theme).copied().unwrap_or("Sistema"))
        };
        self.preview
            .append(&miniature("theme-preview", name, p.name()));
        if *self.page_css.borrow() != css {
            self.page.load_from_string(&css);
            self.page_css.replace(css);
        }
    }
    pub fn cards(&self, l: &Library, ids: &[usize]) {
        let mut s = String::new();
        for &i in ids {
            let [bg, edge, ink, _] = colors(&l.pages[i]);
            s += &format!(
                "button#child{i}{{background:{bg};border:1px solid {edge};color:{ink};}} button#child{i} label{{color:{ink};}} button#child{i}:hover{{border-color:@accent_color;box-shadow:0 2px 6px rgba(0,0,0,.16);}}"
            );
        }
        if *self.links_css.borrow() != s {
            self.links.load_from_string(&s);
            self.links_css.replace(s);
        }
    }
    fn saved(&self, u: &Rc<Ui>) {
        while let Some(w) = self.custom.first_child() {
            self.custom.remove(&w)
        }
        for (i, (name, colors)) in u.lib.borrow().palettes.iter().enumerate() {
            let row = Row::new(Horizontal, 4);
            let b = item("applications-graphics-symbolic", name);
            let del = icon("edit-delete-symbolic", tr("Quitar estilo guardado"));
            let values = colors.clone();
            bind(&b, u, move |u| {
                u.change(|p| p.colors = values.clone().map(Some));
                u.sync()
            });
            bind(&del, u, move |u| {
                if u.save() {
                    u.lib.borrow_mut().palettes.remove(i);
                    u.persist();
                    u.design.saved(u)
                }
            });
            row.append(&b);
            row.append(&del);
            self.custom.append(&row);
        }
    }
    pub fn controls(&self, u: &Rc<Ui>, parent: &Row) {
        let tile = Button::builder()
            .child(&self.preview)
            .css_classes(["open-themes"])
            .tooltip_text(tr("Ver galería de temas"))
            .build();
        parent.append(&tile);
        bind(&tile, u, gallery);
        let open = item("view-grid-symbolic", tr("Galería de temas"));
        open.add_css_class("insert");
        bind(&open, u, gallery);
        parent.append(&open);
        typography(u, parent);
        let parent = &details(parent, tr("Colores y temas guardados"));
        for (i, name) in [tr("Papel"), tr("Borde"), tr("Texto"), tr("Fondo exterior")]
            .into_iter()
            .enumerate()
        {
            let row = Row::new(Horizontal, 6);
            let l = Label::new(Some(name));
            l.set_hexpand(true);
            l.set_xalign(0.);
            row.append(&l);
            let b = Button::builder()
                .tooltip_text(name)
                .css_classes(["paint"])
                .build();
            b.set_widget_name(&format!("sw{i}"));
            let reset = icon("edit-undo-symbolic", tr("Restaurar color del tema"));
            bind(&reset, u, move |u| {
                u.change(|p| p.colors[i] = None);
                u.sync()
            });
            bind(&b, u, move |u| {
                let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
                    return;
                };
                let color = gdk::RGBA::parse(&colors(&u.current())[i]).unwrap();
                let chooser = gtk::ColorDialog::builder()
                    .title(name)
                    .with_alpha(false)
                    .modal(true)
                    .build();
                let weak = Rc::downgrade(u);
                let index = u.lib.borrow().current;
                chooser.choose_rgba(
                    Some(&win),
                    Some(&color),
                    gio::Cancellable::NONE,
                    move |answer| {
                        if let (Some(u), Ok(c)) = (weak.upgrade(), answer) {
                            if u.lib.borrow().current != index {
                                return;
                            }
                            u.change(|p| p.colors[i] = Some(c.to_string()));
                            u.sync()
                        }
                    },
                );
            });
            row.append(&b);
            row.append(&reset);
            parent.append(&row);
        }
        let line = Row::new(Horizontal, 6);
        let name = Entry::builder()
            .placeholder_text(tr("Nombre del tema"))
            .max_length(32)
            .hexpand(true)
            .build();
        let save = icon("document-save-symbolic", tr("Guardar estos colores"));
        line.append(&name);
        line.append(&save);
        parent.append(&line);
        bind(&save, u, move |u| {
            let n = name.text().trim().to_string();
            if n.is_empty() {
                name.grab_focus();
                return;
            }
            if !u.save() {
                return;
            }
            let values = colors(&u.current());
            {
                let mut l = u.lib.borrow_mut();
                if let Some(p) = l.palettes.iter_mut().find(|p| p.0 == n) {
                    p.1 = values
                } else {
                    l.palettes.push((n, values))
                }
            }
            u.persist();
            name.set_text("");
            u.design.saved(u);
        });
        parent.append(&self.custom);
        self.saved(u);
    }
}
fn background(canvas: &str, edge: &str, mode: u8) -> String {
    match mode {
        1 => format!(
            "linear-gradient(135deg,mix({canvas},{edge},.62),{canvas} 55%,mix({canvas},white,.18))"
        ),
        2 => format!(
            "radial-gradient(circle,alpha(mix({edge},black,.24),.45) 1px,transparent 1.4px) 0 0 / 16px 16px,{canvas}"
        ),
        _ => canvas.into(),
    }
}
fn sample_css(id: &str, values: &[String; 4], mode: u8) -> String {
    let [paper, edge, ink, canvas] = values;
    let field = background(canvas, edge, mode);
    format!(
        "#{id}{{background:{field};}} #{id} .mini-paper{{background:{paper};color:{ink};border:1px solid {edge};}} #{id} .mini-paper label{{color:{ink};}} #{id} .mini-line{{background:alpha({ink},.22);}} #{id} .mini-mark{{background:{edge};}}"
    )
}
fn miniature(id: &str, title: &str, body: &str) -> Row {
    let field = Row::new(Vertical, 0);
    field.set_widget_name(id);
    field.add_css_class("mini-field");
    field.set_overflow(gtk::Overflow::Hidden);
    let paper = Row::new(Vertical, 5);
    paper.add_css_class("mini-paper");
    paper.set_halign(gtk::Align::Center);
    paper.set_width_request(150);
    let accent = Row::new(Horizontal, 0);
    accent.add_css_class("mini-mark");
    accent.set_halign(gtk::Align::Start);
    accent.set_size_request(27, 4);
    paper.append(&accent);
    for (txt, style) in [(title, "mini-title"), (body, "mini-description")] {
        let l = label(txt, style);
        l.set_max_width_chars(16);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        l.set_single_line_mode(true);
        paper.append(&l);
    }
    for margin in [4, 23, 43] {
        let line = Row::new(Horizontal, 0);
        line.add_css_class("mini-line");
        line.set_margin_end(margin);
        line.set_height_request(3);
        paper.append(&line);
    }
    field.append(&paper);
    field
}
fn gallery(u: &Rc<Ui>) {
    if !u.save() {
        return;
    }
    let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let dialog = gtk::Window::builder()
        .modal(true)
        .transient_for(&win)
        .title(tr("Galería de temas"))
        .default_width(790)
        .default_height(610)
        .build();
    let header = gtk::HeaderBar::new();
    dialog.set_titlebar(Some(&header));
    let filter = gtk::SearchEntry::builder()
        .placeholder_text(tr("Buscar tema"))
        .build();
    header.pack_start(&filter);
    let content = Row::new(Vertical, 12);
    content.add_css_class("gallery-content");
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .row_spacing(14)
        .column_spacing(14)
        .build();
    content.append(&grid);
    let empty = label(tr("No hay temas con ese nombre."), "subdued");
    empty.set_visible(false);
    content.append(&empty);
    let pane = scroll(&content);
    dialog.set_child(Some(&pane));
    let p = u.current();
    let snippet = p
        .text
        .chars()
        .filter(|c| *c != '\u{fffc}')
        .take(140)
        .collect::<String>();
    let snippet = snippet
        .trim()
        .lines()
        .next()
        .unwrap_or(tr("Una idea para hoy"));
    let mut choices: Vec<_> = NAMES.iter().map(|n| (tr(n).to_string(), None)).collect();
    for (name, values) in &u.lib.borrow().palettes {
        choices.push((name.clone(), Some(values.clone())));
    }
    let mut buttons = vec![];
    let css = provider();
    let mut styles = String::new();
    for (i, (name, custom)) in choices.into_iter().enumerate() {
        let id = format!("gallery-{i}");
        let theme = if custom.is_some() { p.theme } else { i };
        let sample = Page {
            theme,
            colors: custom.clone().map(|v| v.map(Some)).unwrap_or_default(),
            ..Default::default()
        };
        styles += &sample_css(&id, &colors(&sample), p.backdrop);
        let col = Row::new(Vertical, 5);
        col.append(&miniature(&id, p.name(), snippet));
        let caption = Row::new(Horizontal, 5);
        caption.set_margin_start(6);
        caption.set_margin_end(6);
        let title = label(&name, "heading");
        title.set_hexpand(true);
        title.set_max_width_chars(14);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        caption.append(&title);
        if custom.is_some() {
            caption.append(&gtk::Image::from_icon_name("starred-symbolic"));
        }
        col.append(&caption);
        let button = Button::builder()
            .child(&col)
            .css_classes(["gallery-tile"])
            .tooltip_text(&name)
            .build();
        if p.theme == theme && p.colors == sample.colors {
            button.add_css_class("active-theme");
            caption.append(&gtk::Image::from_icon_name("object-select-symbolic"));
        }
        let weak = dialog.downgrade();
        bind(&button, u, move |u| {
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
            u.change(|p| {
                p.theme = theme;
                p.colors = sample.colors.clone();
            });
            u.sync();
        });
        grid.attach(&button, (i % 3) as i32, (i / 3) as i32, 1, 1);
        buttons.push((name.to_lowercase(), button));
    }
    css.load_from_string(&styles);
    dialog.connect_hide(move |w| {
        gtk::style_context_remove_provider_for_display(&gtk::prelude::WidgetExt::display(w), &css)
    });
    filter.connect_search_changed(move |entry| {
        let q = entry.text().trim().to_lowercase();
        while let Some(w) = grid.first_child() {
            grid.remove(&w);
        }
        let mut count = 0;
        for (name, b) in &buttons {
            if name.contains(&q) {
                grid.attach(b, count % 3, count / 3, 1, 1);
                count += 1;
            }
        }
        empty.set_visible(count == 0);
        pane.vadjustment().set_value(0.);
    });
    let keys = gtk::EventControllerKey::new();
    let weak = dialog.downgrade();
    keys.connect_key_pressed(move |_, k, _, _| {
        if k == gdk::Key::Escape
            && let Some(w) = weak.upgrade()
        {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    dialog.add_controller(keys);
    dialog.present();
}
fn details(parent: &Row, title: &str) -> Row {
    let box_ = Row::new(Vertical, 6);
    let exp = gtk::Expander::builder().label(title).child(&box_).build();
    exp.add_css_class("style-fold");
    parent.append(&exp);
    box_
}
fn typography(u: &Rc<Ui>, parent: &Row) {
    let options = details(parent, tr("Tipografía y fondo"));
    for (index, (name, values)) in [
        (tr("Fuente"), ["Sans", "Serif", "Mono"]),
        (tr("Tamaño"), ["11 pt", "12 pt", "15 pt"]),
        (
            tr("Interlineado"),
            [tr("Corto"), tr("Normal"), tr("Amplio")],
        ),
        (
            tr("Fondo exterior"),
            [tr("Plano"), tr("Degradado"), tr("Puntos")],
        ),
    ]
    .iter()
    .enumerate()
    {
        options.append(&label(name, "section"));
        let row = Row::new(Horizontal, 3);
        row.set_homogeneous(true);
        options.append(&row);
        for (j, v) in values.iter().enumerate() {
            let button = Button::builder().label(*v).css_classes(["tool"]).build();
            button.set_widget_name(&format!("reading-{index}-{j}"));
            bind(&button, u, move |u| {
                u.change(|p| match index {
                    0 => p.font = j,
                    1 => p.font_size = [11, 12, 15][j],
                    2 => p.leading = [1, 0, 2][j],
                    _ => p.backdrop = j as u8,
                });
                u.sync();
            });
            row.append(&button);
        }
    }
}
