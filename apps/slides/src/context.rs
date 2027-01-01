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

fn slide_items(u: &Ui, i: usize) -> Vec<Item> {
    let d = u.deck.borrow();
    let mut v = vec![
        ("Nueva diapositiva", "list-add-symbolic"),
        ("Duplicar diapositiva", "edit-copy-symbolic"),
        ("Cambiar diseño", "view-grid-symbolic"),
        ("Fondo", "applications-graphics-symbolic"),
        ("Sección", "folder-new-symbolic"),
        SEP,
        ("Desde aquí", "media-playback-start-symbolic"),
        ("Comentario", "mail-message-new-symbolic"),
        (
            if d.slides[i].hidden {
                "Mostrar"
            } else {
                "Ocultar"
            },
            "view-reveal-symbolic",
        ),
    ];
    if d.slides.len() > 1 {
        v.extend([SEP, ("Eliminar diapositiva", "user-trash-symbolic")])
    }
    v
}
fn dispatch(u: &Rc<Ui>, key: &'static str) {
    match key {
        "Mostrar" => tools::command(u, "Ocultar"),
        "Desbloquear" => tools::command(u, "Bloquear"),
        "Eliminar diapositiva" => u.remove(),
        _ => tools::command(u, key),
    }
}
pub fn thumbnail(u: &Rc<Ui>, row: &Row, i: usize) {
    let weak = Rc::downgrade(u);
    let target = row.downgrade();
    let open = Rc::new(move |x, y| {
        if let (Some(u), Some(row)) = (weak.upgrade(), target.upgrade()) {
            let weak = Rc::downgrade(&u);
            popup(&row, (x, y), slide_items(&u, i), move |key| {
                if let Some(u) = weak.upgrade() {
                    u.go(i);
                    dispatch(&u, key)
                }
            });
        }
    });
    let right = gtk::GestureClick::new();
    right.set_button(3);
    let click = open.clone();
    right.connect_pressed(move |_, _, x, y| click(x, y));
    row.add_controller(right);
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, k, _, m| {
        if k == gdk::Key::Menu || k == gdk::Key::F10 && m.contains(gdk::ModifierType::SHIFT_MASK) {
            open(60., 30.);
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    row.add_controller(keys);
}
pub fn canvas(u: &Rc<Ui>, point: Option<(f64, f64)>) {
    let d = u.deck.borrow();
    let slide = &d.slides[u.index.get()];
    let sel = u.sel.borrow();
    let mut items = vec![];
    let mut point = point;
    if let Some(o) = sel.last().and_then(|&i| slide.objects.get(i)) {
        let (x, y, z) = canvas::transform(&d, u.canvas.width(), u.canvas.height(), 30.);
        point.get_or_insert((x + z * (o.x + o.w / 2.), y + z * (o.y + o.h / 2.)));
        let locked = sel.iter().any(|&j| slide.objects[j].locked);
        if !locked {
            items.push(("Cortar", "edit-cut-symbolic"))
        }
        items.extend([
            ("Copiar", "edit-copy-symbolic"),
            ("Pegar", "edit-paste-symbolic"),
            ("Duplicar", "edit-copy-symbolic"),
            SEP,
        ]);
        if !locked {
            if sel.len() == 1 {
                match o.kind.as_str() {
                    "image" => items.push(("Recortar", "edit-cut-symbolic")),
                    "table" => items.extend([
                        ("Editar", "document-edit-symbolic"),
                        ("+ Fila", "list-add-symbolic"),
                        ("+ Columna", "list-add-symbolic"),
                    ]),
                    "text" => items.extend([
                        ("Editar", "document-edit-symbolic"),
                        ("Fuente", "font-x-generic-symbolic"),
                        ("Enlace", "insert-link-symbolic"),
                    ]),
                    _ => items.push(("Editar", "document-edit-symbolic")),
                }
                if surface::supported(o) {
                    items.push(("Materiales y 3D", "applications-graphics-symbolic"))
                }
                items.push(("Propiedades", "preferences-system-symbolic"));
            } else {
                items.extend([
                    ("Alinear", "format-justify-left-symbolic"),
                    ("Agrupar", "list-add-symbolic"),
                ]);
            }
            if sel.iter().any(|&j| slide.objects[j].group != 0) {
                items.push(("Desagrupar", "list-remove-symbolic"))
            }
            items.extend([
                ("Al frente", "go-top-symbolic"),
                ("Al fondo", "go-bottom-symbolic"),
            ]);
        }
        items.extend([
            ("Capas", "view-list-symbolic"),
            (
                if sel.iter().all(|&j| slide.objects[j].locked) {
                    "Desbloquear"
                } else {
                    "Bloquear"
                },
                "changes-prevent-symbolic",
            ),
        ]);
        if !locked {
            items.extend([SEP, ("Eliminar", "user-trash-symbolic")])
        }
    } else {
        items.extend([("Pegar", "edit-paste-symbolic"), SEP]);
        items.extend(slide_items(u, u.index.get()));
    }
    drop(sel);
    drop(d);
    let weak = Rc::downgrade(u);
    let point = point.unwrap_or((u.canvas.width() as f64 / 2., u.canvas.height() as f64 / 2.));
    popup(&u.canvas, point, items, move |cmd| {
        if let Some(u) = weak.upgrade() {
            u.canvas.grab_focus();
            dispatch(&u, cmd)
        }
    })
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
        .application_id("io.github.exo273.SlidesVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let u = build(&app);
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

    assert!(u.title.text().ends_with("·   Helion Slides"));
    eprintln!("HEIGHT {}", u.ribbon.height());
    assert!(u.ribbon.height() <= 44);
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

    let control = |key: &str| {
        u.editor
            .buttons
            .borrow()
            .iter()
            .find(|(k, _)| *k == key)
            .unwrap()
            .1
            .label()
            .unwrap()
            .to_string()
    };
    assert_eq!(control("Fuente"), tr("Fuente"));
    assert_eq!(control("Tamaño"), tr("Tamaño"));
    u.insert(Obj::text("Texto", 120., 120., 280., 100., 24., false));
    let id = u.sel.borrow()[0];
    editor::start(&u, Some(id), None, None);
    let buffer = u.editor.view.buffer();
    buffer.select_range(&buffer.start_iter(), &buffer.iter_at_offset(3));

    editor::sync(&u);
    assert_eq!(control("Tamaño"), "24  ▾");
    assert!(control("Fuente").ends_with("  ▾"));
    let bar = u.ribbon.upcast_ref::<gtk::Widget>();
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

    let draft = editor::draft_slide(&u);
    assert_eq!(
        draft.objects[id].style_at(1).ink.as_deref(),
        Some("#d92931")
    );
    assert_eq!(draft.objects[id].style_at(1).highlight, "#aaeceb");
    assert!(draft.objects[id].style_at(4).highlight.is_empty());
    find(palette.upcast_ref(), "Quitar resaltado")
        .unwrap()
        .emit_clicked();
    assert!(
        editor::draft_slide(&u).objects[id]
            .style_at(1)
            .highlight
            .is_empty()
    );
    high.emit_clicked();
    assert_eq!(
        editor::draft_slide(&u).objects[id].style_at(1).highlight,
        "#aaeceb"
    );
    editor::finish(&u, false);
    find(bar, "Relleno").unwrap().emit_clicked();
    assert_eq!(u.deck.borrow().slides[0].objects[id].fill, "#4472c4");
    u.insert(Obj::new("rect", 180., 180., 140., 90.));
    assert_eq!(control("Fuente"), tr("Fuente"));
    assert_eq!(control("Tamaño"), tr("Tamaño"));
    let n = u.deck.borrow().slides[0].objects.len();
    canvas(&u, None);
    check(u.canvas.upcast_ref(), "Duplicar");
    assert_eq!(u.deck.borrow().slides[0].objects.len(), n + 1);
    u.sel.take();
    canvas(&u, None);
    check(u.canvas.upcast_ref(), "Duplicar diapositiva");
    assert_eq!(u.index.get(), 1);
    let row = u.rail.last_child().unwrap();
    let controllers = row.observe_controllers();
    let right = controllers
        .iter::<glib::Object>()
        .filter_map(|v| v.ok()?.downcast::<gtk::GestureClick>().ok())
        .find(|g| g.button() == 3)
        .unwrap();
    right.emit_by_name::<()>("pressed", &[&1i32, &45., &28.]);
    check(&row, "Ocultar");
    assert!(u.deck.borrow().slides[1].hidden);
}
