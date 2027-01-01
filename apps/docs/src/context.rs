use super::*;
type Item = (&'static str, &'static str);

fn popup(
    parent: &impl IsA<gtk::Widget>,
    point: (f64, f64),
    items: Vec<Item>,
    run: impl Fn(&'static str) + 'static,
) {
    let pop = gtk::Popover::new();
    pop.set_has_arrow(false);
    pop.set_parent(parent);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(
        point.0 as i32,
        point.1 as i32,
        1,
        1,
    )));
    let col = Row::new(Vertical, 2);
    let run = Rc::new(run);
    for (key, icon) in items {
        if key.is_empty() {
            col.append(&gtk::Separator::new(Horizontal));
            continue;
        }
        let row = Row::new(Horizontal, 12);
        let image = gtk::Image::from_icon_name(icon);
        if !gtk::IconTheme::for_display(&image.display()).has_icon(icon) {
            image.set_icon_name(Some("go-next-symbolic"))
        }
        row.append(&image);
        let name = Label::new(Some(tr(key)));
        name.set_xalign(0.);
        name.set_hexpand(true);
        row.append(&name);
        if let Some(h) = shortcuts::hint(key) {
            let accel = Label::new(Some(&h));
            accel.add_css_class("dim-label");
            accel.add_css_class("caption");
            row.append(&accel)
        }
        let b = Button::builder().child(&row).focus_on_click(false).build();
        b.set_widget_name(key);
        b.add_css_class("flat");
        b.add_css_class("context-action");
        b.update_property(&[gtk::accessible::Property::Label(tr(key))]);
        let weak = pop.downgrade();
        let run = run.clone();
        b.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.popdown()
            }
            run(key)
        });
        col.append(&b)
    }
    let sc = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(490)
        .min_content_width(245)
        .child(&col)
        .build();
    pop.set_child(Some(&sc));
    pop.connect_closed(|p| {
        if p.parent().is_some() {
            p.unparent()
        }
    });
    pop.popup();
}
const SEP: Item = ("", "");

impl Ui {
    pub fn context(self: &Rc<Self>, point: Option<(f64, f64)>) {
        self.area.grab_focus();
        self.extend.set(false);
        if let Some((x, y)) = point {
            if let Some((obj, _)) = self.object_hit(x, y) {
                self.go(obj.at, false);
                self.go(obj.at + 3, true)
            } else {
                let i = self.hit(x, y);
                let r = self.e.borrow().now.selection();
                if r.is_empty() || i < r.start || i > r.end {
                    self.go(i, false)
                }
            }
        }
        let e = self.e.borrow();
        let s = &e.now;
        let r = s.selection();
        let point = point.unwrap_or_else(|| {
            let l = &e.book.lines[e.book.index(s.pos)];
            let k = self.scale();
            let n = e.page();
            let (x, y, _, h) = l.caret(s.pos);
            (
                self.left(e.book.paper(n).w) + k * x,
                e.book.origin(n, k) + k * (y + h),
            )
        });
        let mut items = vec![];
        if !r.is_empty() {
            items.extend([
                ("Cortar", "edit-cut-symbolic"),
                ("Copiar", "edit-copy-symbolic"),
            ])
        }
        items.extend([
            ("Pegar", "edit-paste-symbolic"),
            ("Pegar sin formato", "edit-paste-symbolic"),
            SEP,
        ]);
        if r.len() == 3 && s.doc.images.contains_key(&r.start) {
            items.extend([
                ("Editar objeto", "document-edit-symbolic"),
                ("Reemplazar", "image-x-generic-symbolic"),
                ("Pie de imagen", "insert-text-symbolic"),
                ("Eliminar", "user-trash-symbolic"),
            ]);
        } else if s.doc.paras[s.doc.index(r.start)].table.is_some() {
            items.extend([
                ("Estilos de tabla", "applications-graphics-symbolic"),
                ("Filas", "view-list-symbolic"),
                ("Columnas de tabla", "view-dual-symbolic"),
                ("Opciones de fila", "preferences-system-symbolic"),
                ("Combinar", "list-add-symbolic"),
                ("Dividir", "view-grid-symbolic"),
                ("Distribuir", "view-more-symbolic"),
                SEP,
                ("Fuente", "font-x-generic-symbolic"),
                ("Párrafo", "format-justify-left-symbolic"),
            ]);
        } else {
            if !r.is_empty() {
                items.extend([
                    ("Negrita", "format-text-bold-symbolic"),
                    ("Cursiva", "format-text-italic-symbolic"),
                    ("Subrayado", "format-text-underline-symbolic"),
                ])
            }
            items.extend([
                ("Fuente", "font-x-generic-symbolic"),
                ("Párrafo", "format-justify-left-symbolic"),
                ("Estilos", "applications-graphics-symbolic"),
                ("Enlace", "insert-link-symbolic"),
                ("Ortografía", "tools-check-spelling-symbolic"),
            ])
        }
        items.extend([
            SEP,
            ("Comentar", "mail-message-new-symbolic"),
            ("Seleccionar todo", "edit-select-all-symbolic"),
        ]);
        drop(e);
        let weak = Rc::downgrade(self);
        popup(&self.area, point, items, move |key| {
            if let Some(u) = weak.upgrade() {
                u.area.grab_focus();
                if key == "Eliminar" {
                    u.change(false, |s| s.replace(""))
                } else {
                    u.command(key)
                }
            }
        })
    }
}

#[test]
#[ignore = "isolated GTK display"]
fn context_smoke() {
    adw::init().unwrap();
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let app = adw::Application::builder()
        .application_id("io.github.exo273.DocsVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let u = build(&app, Doc::default(), None);
    let folder = std::path::PathBuf::from(
        std::env::var_os("DOCS_SHOTS").unwrap_or_else(|| std::env::temp_dir().into_os_string()),
    );
    let ctx = glib::MainContext::default();
    let settle = || {
        for _ in 0..35 {
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    settle();

    assert!(u.title.text().ends_with("·   Helion Docs"));
    eprintln!("HEIGHT {}", u.tools.height());
    assert!(u.tools.height() <= 34);
    let shot = gtk::WidgetPaintable::new(Some(&u.win));
    let snap = gtk::Snapshot::new();
    shot.snapshot(&snap, u.win.width() as f64, u.win.height() as f64);
    u.win
        .renderer()
        .unwrap()
        .render_texture(snap.to_node().unwrap(), None)
        .save_to_png(folder.join(format!("{}-bar.png", env!("CARGO_PKG_NAME"))))
        .unwrap();
    fn core_button(w: &gtk::Widget) -> Option<gtk::ToggleButton> {
        if w.tooltip_text()
            .is_some_and(|t| t.starts_with("Helion Core"))
        {
            return w.clone().downcast().ok();
        }
        let mut node = w.first_child();
        while let Some(child) = node {
            if let Some(b) = core_button(&child) {
                return Some(b);
            }
            node = child.next_sibling();
        }
        None
    }
    let core = core_button(&u.win.titlebar().unwrap()).unwrap();
    core.set_active(true);
    settle();
    let snapshot = gtk::Snapshot::new();
    shot.snapshot(&snapshot, u.win.width() as f64, u.win.height() as f64);
    u.win
        .renderer()
        .unwrap()
        .render_texture(snapshot.to_node().unwrap(), None)
        .save_to_png(folder.join(format!("{}-core.png", env!("CARGO_PKG_NAME"))))
        .unwrap();
    core.set_active(false);
    settle();
    fn find(w: &gtk::Widget, name: &str) -> Option<Button> {
        if w.widget_name() == name
            && let Some(b) = w.downcast_ref::<Button>()
        {
            return Some(b.clone());
        }
        let mut child = w.first_child();
        while let Some(v) = child {
            if let Some(b) = find(&v, name) {
                return Some(b);
            }
            child = v.next_sibling()
        }
        None
    }
    let check = |area: &gtk::Widget, key: &str| {
        settle();
        let pop = area
            .last_child()
            .unwrap()
            .downcast::<gtk::Popover>()
            .unwrap();
        assert!(pop.is_visible() && pop.width() > 100 && pop.height() > 100);
        let widget = gtk::WidgetPaintable::new(Some(&pop));
        let snapshot = gtk::Snapshot::new();
        widget.snapshot(&snapshot, pop.width() as f64, pop.height() as f64);
        let tex = pop
            .renderer()
            .unwrap()
            .render_texture(snapshot.to_node().unwrap(), None);
        tex.save_to_png(folder.join(format!("{}-{key}.png", env!("CARGO_PKG_NAME"))))
            .unwrap();
        find(pop.upcast_ref(), key).unwrap().emit_clicked();
        settle();
    };
    use gdk::{Key as K, ModifierType as M};
    let ctrl = M::CONTROL_MASK;
    let shift = M::SHIFT_MASK;
    let alt = M::ALT_MASK;
    assert!(u.key(K::F1, M::empty()));
    settle();
    let help = gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Window>().ok())
        .find(|w| w.is_modal() && w.is_visible())
        .unwrap();
    assert!(help.width() > 400);
    help.close();
    settle();
    u.change(false, |s| s.replace("árbol azul\nPrueba"));
    u.go(0, false);
    u.go(6, true);

    let bar = u.tools.upcast_ref::<gtk::Widget>();
    let ink = find(bar, "Color").unwrap();
    let high = find(bar, "Resaltado").unwrap();
    let menu = high
        .next_sibling()
        .unwrap()
        .downcast::<gtk::MenuButton>()
        .unwrap();
    menu.popup();
    settle();
    let palette = menu.popover().unwrap();
    assert!(palette.is_visible());
    let shot = gtk::WidgetPaintable::new(Some(&palette));
    let snap = gtk::Snapshot::new();
    shot.snapshot(&snap, palette.width() as f64, palette.height() as f64);
    palette
        .renderer()
        .unwrap()
        .render_texture(snap.to_node().unwrap(), None)
        .save_to_png(folder.join(format!("{}-palette.png", env!("CARGO_PKG_NAME"))))
        .unwrap();
    find(palette.upcast_ref(), "#AAECEB")
        .unwrap()
        .emit_clicked();
    settle();
    ink.emit_clicked();

    assert_eq!(u.e.borrow().now.doc.font(1).ink, 0xd92931);
    assert_eq!(u.e.borrow().now.doc.font(1).mark, Some(0xaaeceb));
    assert_eq!(u.e.borrow().now.doc.font(8).mark, None);
    find(palette.upcast_ref(), "Quitar resaltado")
        .unwrap()
        .emit_clicked();
    assert_eq!(u.e.borrow().now.doc.font(1).mark, None);
    high.emit_clicked();
    assert_eq!(u.e.borrow().now.doc.font(1).mark, Some(0xaaeceb));
    let size = u.e.borrow().now.doc.font(1).size;
    find(bar, "Aumentar fuente").unwrap().emit_clicked();
    assert!(u.e.borrow().now.doc.font(1).size > size);
    find(bar, "Reducir fuente").unwrap().emit_clicked();
    assert_eq!(u.e.borrow().now.doc.font(1).size, size);
    assert!(u.key(K::F10, shift));
    check(u.area.upcast_ref(), "Negrita");
    assert!(u.e.borrow().now.doc.font(1).bold);
    assert!(u.key(K::F3, shift));
    assert!(u.e.borrow().now.doc.text.starts_with("Árbol"));
    u.key(K::a, ctrl | shift);
    assert_eq!(u.e.borrow().now.doc.text, "ÁRBOL azul\nPrueba");
    assert!(u.key(K::F2, shift));
    u.key(K::End, M::empty());
    u.key(K::Return, M::empty());
    assert_eq!(u.e.borrow().now.doc.text, "ÁRBOL azulÁRBOL\nPrueba");
    u.key(K::z, ctrl);
    u.go(2, false);
    u.key(K::Down, ctrl);
    assert_eq!(u.e.borrow().now.pos, 12);
    u.key(K::Delete, ctrl);
    assert_eq!(u.e.borrow().now.doc.text, "ÁRBOL azul\n");
    u.key(K::z, ctrl);
    u.key(K::_1, ctrl | alt);
    assert_eq!(u.e.borrow().now.doc.paras[1].level, 1);
    u.key(K::n, ctrl | shift);
    u.key(K::l, ctrl | shift);
    assert_eq!(u.e.borrow().now.doc.paras[1].list, 1);
    u.key(K::F1, ctrl);
    u.key(K::F1, ctrl);
    u.key(K::n, alt);
    assert!(
        u.tabs
            .first_child()
            .unwrap()
            .next_sibling()
            .unwrap()
            .downcast::<gtk::ToggleButton>()
            .unwrap()
            .is_active()
    );
    u.area.grab_focus();
    u.key(K::End, ctrl);
    u.change(false, |s| s.insert_table("A\tB\nC\tD"));
    u.key(K::End, alt);
    u.key(K::Page_Down, alt);
    assert!(u.e.borrow().now.doc.text[u.e.borrow().now.pos..].starts_with('D'));
    u.context(None);
    check(u.area.upcast_ref(), "Filas");
}
