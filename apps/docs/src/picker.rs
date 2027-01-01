use super::*;
use gtk::cairo::Context;

pub fn grid() -> gtk::Grid {
    gtk::Grid::builder()
        .row_spacing(8)
        .column_spacing(8)
        .column_homogeneous(true)
        .build()
}
pub fn mark(b: &Button, active: bool) {
    if active {
        b.add_css_class("picked")
    } else {
        b.remove_css_class("picked")
    }
}
pub fn card(b: &Button, name: &str, active: bool, draw: impl Fn(&Context, f64, f64) + 'static) {
    card_caption(b, name, active, true, draw)
}
pub fn card_caption(
    b: &Button,
    name: &str,
    active: bool,
    wrap: bool,
    draw: impl Fn(&Context, f64, f64) + 'static,
) {
    let v = Row::new(Vertical, 5);
    let a = DrawingArea::builder()
        .content_width(78)
        .content_height(54)
        .build();
    a.set_draw_func(move |_, c, w, h| draw(c, w as f64, h as f64));
    v.append(&a);
    let t = Label::new(Some(tr(name)));
    t.set_wrap(wrap);
    t.set_max_width_chars(16);
    t.set_justify(gtk::Justification::Center);
    t.add_css_class("heading");
    v.append(&t);
    b.set_child(Some(&v));
    b.set_tooltip_text(Some(tr(name)));
    b.remove_css_class("flat");
    b.add_css_class("visual-card");
    mark(b, active);
}

// The selection model stays independent of the preview widgets.
pub fn menu(
    model: &gtk::DropDown,
    names: &[&str],
    cols: i32,
    paint: impl Fn(&Button, usize),
) -> gtk::MenuButton {
    let header = gtk::MenuButton::new();
    let pop = gtk::Popover::new();
    let grid = grid();
    pop.set_child(Some(&grid));
    header.set_popover(Some(&pop));
    model
        .bind_property("sensitive", &header, "sensitive")
        .sync_create()
        .build();
    for (i, name) in names.iter().enumerate() {
        let b = Button::new();
        paint(&b, i);
        b.add_css_class("visual-card");
        let i = i as i32;
        let caption = tr(name).to_owned();
        let top = header.downgrade();
        let weak = b.downgrade();
        let refresh = move |m: &gtk::DropDown| {
            let active = m.selected() == i as u32;
            if let Some(b) = weak.upgrade() {
                mark(&b, active)
            }
            if active && let Some(top) = top.upgrade() {
                top.set_label(&caption)
            }
        };
        refresh(model);
        model.connect_selected_notify(refresh);
        let pop = pop.downgrade();
        let model = model.clone();
        b.connect_clicked(move |_| {
            if let Some(p) = pop.upgrade() {
                p.popdown()
            }
            model.set_selected(i as u32);
        });
        grid.attach(&b, i % cols, i / cols, 1, 1)
    }
    header
}

pub fn languages(model: &gtk::DropDown) -> gtk::MenuButton {
    let names = i18n::LANGUAGES.map(|(_, name)| name);
    let header = menu(model, &names, 3, |b, i| {
        let v = Row::new(Vertical, 2);
        let code = Label::new(Some(&i18n::LANGUAGES[i].0.to_uppercase()));
        code.add_css_class("dim-label");
        code.add_css_class("caption");
        v.append(&code);
        v.append(&Label::new(Some(names[i])));
        b.set_child(Some(&v));
    });
    header.set_tooltip_text(Some(tr("Idioma de la interfaz")));
    header
}
pub fn sizes(body: &Row, spin: &gtk::SpinButton) {
    let g = grid();
    for (i, n) in [
        8, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32, 36, 44, 48, 60, 72,
    ]
    .into_iter()
    .enumerate()
    {
        let b = Button::new();
        card(&b, &format!("{n} pt"), false, move |c, w, h| {
            c.set_source_rgb(0.33, 0.58, 0.94);
            c.set_font_size(9. + n as f64 * 0.54);
            if let Ok(e) = c.text_extents("Aa") {
                c.move_to(
                    (w - e.width()) / 2. - e.x_bearing(),
                    (h - e.height()) / 2. - e.y_bearing(),
                );
                let _ = c.show_text("Aa");
            }
        });
        track(&b, spin, n);
        let s = spin.clone();
        b.connect_clicked(move |_| s.set_value(n as f64));
        g.attach(&b, i as i32 % 4, i as i32 / 4, 1, 1)
    }
    body.prepend(&g);
}
pub fn track(b: &Button, s: &gtk::SpinButton, n: i32) {
    mark(b, s.value() == n as f64);
    let weak = b.downgrade();
    s.connect_value_changed(move |s| {
        if let Some(b) = weak.upgrade() {
            mark(&b, s.value() == n as f64)
        }
    });
}
fn blank(cols: i32, rows: i32) -> String {
    vec!["\t".repeat(cols as usize - 1); rows as usize].join("\n")
}
fn cell(x: f64, y: f64, w: i32, h: i32) -> (i32, i32) {
    (
        ((x * 10. / w.max(1) as f64) as i32 + 1).clamp(1, 10),
        ((y * 8. / h.max(1) as f64) as i32 + 1).clamp(1, 8),
    )
}
pub fn table(win: &gtk::Window, body: &Row, insert: impl Fn(String) + 'static) {
    win.set_default_size(490, -1);
    let row = Row::new(Horizontal, 20);
    let area = DrawingArea::builder()
        .content_width(250)
        .content_height(200)
        .hexpand(true)
        .focusable(true)
        .build();
    area.set_cursor_from_name(Some("pointer"));
    let side = Row::new(Vertical, 5);
    let title = Label::new(None);
    title.add_css_class("title-3");
    side.append(&title);
    let preview = DrawingArea::builder()
        .content_height(60)
        .vexpand(true)
        .build();
    side.append(&preview);
    let field = |name: &str, max| {
        let l = Label::new(Some(tr(name)));
        l.set_xalign(0.);
        side.append(&l);
        let s = gtk::SpinButton::with_range(1., max, 1.);
        s.set_value(3.);
        s.set_numeric(true);
        l.set_mnemonic_widget(Some(&s));
        side.append(&s);
        s
    };
    let cols = field("Columnas", 32.);
    let rows = field("Filas", 80.);
    row.append(&area);
    row.append(&side);
    body.append(&row);
    let go = Button::with_label(tr("Insertar"));
    go.add_css_class("suggested-action");
    body.append(&go);
    win.set_default_widget(Some(&go));
    let selected = Rc::new(Cell::new((3, 3)));
    for (a, full) in [(&area, false), (&preview, true)] {
        let selected = selected.clone();
        a.set_draw_func(move |_, c, w, h| {
            let (nx, ny) = selected.get();
            let (mx, my) = if full { (nx, ny) } else { (10, 8) };
            let dx = w as f64 / mx as f64;
            let dy = h as f64 / my as f64;
            let pad = if full { 0.9f64.min(dy * 0.13) } else { 2. };
            for y in 0..my {
                for x in 0..mx {
                    if x < nx && y < ny {
                        c.set_source_rgba(0.23, 0.53, 0.98, if y == 0 { 1. } else { 0.48 });
                    } else {
                        c.set_source_rgba(0.5, 0.54, 0.61, 0.22)
                    }
                    c.rectangle(
                        x as f64 * dx + pad,
                        y as f64 * dy + pad,
                        dx - 2. * pad,
                        dy - 2. * pad,
                    );
                    let _ = c.fill();
                }
            }
        });
    }
    let update = Rc::new({
        let a = area.downgrade();
        move |dims: (i32, i32)| {
            selected.set(dims);
            title.set_text(&format!("{} × {}", dims.0, dims.1));
            preview.queue_draw();
            if let Some(a) = a.upgrade() {
                a.queue_draw()
            }
        }
    });
    update((3, 3));
    let manual = Rc::new({
        let (x, y) = (cols.downgrade(), rows.downgrade());
        let update = update.clone();
        move || {
            if let (Some(x), Some(y)) = (x.upgrade(), y.upgrade()) {
                update((x.value_as_int(), y.value_as_int()))
            }
        }
    });
    for spin in [&cols, &rows] {
        let manual = manual.clone();
        spin.connect_value_changed(move |_| manual());
    }
    let pointer = gtk::EventControllerMotion::new();
    let (hover_cols, hover_rows) = (cols.clone(), rows.clone());
    pointer.connect_motion(move |m, x, y| {
        if let Some(a) = m.widget() {
            let (nx, ny) = cell(x, y, a.width(), a.height());
            hover_cols.set_value(nx as f64);
            hover_rows.set_value(ny as f64);
        }
    });
    area.add_controller(pointer);
    let click = gtk::GestureClick::new();
    click.set_button(1);
    let activate = go.downgrade();
    let (xspin, yspin) = (cols.clone(), rows.clone());
    click.connect_released(move |m, _, x, y| {
        if let Some(a) = m.widget()
            && a.contains(x, y)
            && let Some(b) = activate.upgrade()
        {
            let (nx, ny) = cell(x, y, a.width(), a.height());
            xspin.set_value(nx as f64);
            yspin.set_value(ny as f64);
            b.emit_clicked()
        }
    });
    area.add_controller(click);
    let keys = gtk::EventControllerKey::new();
    let (x, y) = (cols.clone(), rows.clone());
    let activate = go.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        match key {
            gdk::Key::Left => x.set_value(x.value() - 1.),
            gdk::Key::Right => x.set_value(x.value() + 1.),
            gdk::Key::Up => y.set_value(y.value() - 1.),
            gdk::Key::Down => y.set_value(y.value() + 1.),
            gdk::Key::Return | gdk::Key::space | gdk::Key::KP_Enter => {
                if let Some(b) = activate.upgrade() {
                    b.emit_clicked()
                }
            }
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    area.add_controller(keys);
    let weak = win.downgrade();
    go.connect_clicked(move |_| {
        cols.update();
        rows.update();
        if let Some(w) = weak.upgrade() {
            w.close();
            insert(blank(cols.value_as_int(), rows.value_as_int()))
        }
    });
    win.present();
    area.grab_focus();
}
#[test]
fn table_dimensions() {
    assert_eq!(cell(0., 0., 250, 200), (1, 1));
    assert_eq!(cell(249., 199., 250, 200), (10, 8));
    assert_eq!(cell(79., 38., 250, 200), (4, 2));
    for (x, y) in [(1, 1), (4, 2), (32, 80)] {
        let t = blank(x, y);
        assert_eq!(t.split('\n').count(), y as usize);
        assert!(t.split('\n').all(|r| r.split('\t').count() == x as usize));
    }
}

pub fn rect(c: &Context, x: f64, y: f64, w: f64, h: f64, accent: bool) {
    if accent {
        c.set_source_rgb(0.24, 0.52, 0.98)
    } else {
        c.set_source_rgba(0.52, 0.59, 0.71, 0.62)
    }
    c.rectangle(x, y, w, h);
    let _ = c.fill();
}
pub fn diagram(
    m: &gtk::DropDown,
    names: &[&str],
    draw: impl Fn(usize, &Context) + 'static,
) -> gtk::MenuButton {
    let draw = Rc::new(draw);
    menu(m, names, 2, |b, i| {
        let draw = draw.clone();
        card(b, names[i], false, move |c, w, _| {
            c.translate(w / 2. - 36., 0.);
            draw(i, c)
        })
    })
}

#[test]
#[ignore = "isolated GTK display"]
fn picker_smoke() {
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
    let snap = |win: &gtk::Window, name: &str| {
        let widget = gtk::WidgetPaintable::new(Some(win));
        let snapshot = gtk::Snapshot::new();
        widget.snapshot(&snapshot, win.width() as f64, win.height() as f64);
        let node = snapshot.to_node().unwrap();
        let tex = win.renderer().unwrap().render_texture(&node, None);
        tex.save_to_png(folder.join(format!("{name}.png"))).unwrap();
    };
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    settle();
    let open = |key: &'static str| {
        eprintln!("Opening {key}");
        u.command(key);
        settle();
        let w = gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|v| v.downcast::<gtk::Window>().ok())
            .find(|w| w.is_visible() && w.is_modal())
            .unwrap();
        assert!(w.height() < 720 && w.width() < 1200);
        snap(&w, &format!("{}-{key}", env!("CARGO_PKG_NAME")));
        w
    };
    let w = open("Tabla");
    let area = w
        .child()
        .unwrap()
        .first_child()
        .unwrap()
        .first_child()
        .unwrap()
        .downcast::<DrawingArea>()
        .unwrap();
    let pointer = area
        .observe_controllers()
        .iter::<glib::Object>()
        .filter_map(|r| r.ok())
        .find_map(|v| v.downcast::<gtk::EventControllerMotion>().ok())
        .unwrap();
    pointer.emit_by_name::<()>(
        "motion",
        &[
            &(area.width() as f64 * 0.35),
            &(area.height() as f64 * 0.18),
        ],
    );
    let go = w.default_widget().unwrap().downcast::<Button>().unwrap();
    go.emit_clicked();
    settle();
    let e = u.e.borrow();
    assert_eq!(e.now.doc.text, blank(4, 2) + "\n");
    drop(e);
    for key in [
        "Filas",
        "Columnas de tabla",
        "Tamaño",
        "Interlineado",
        "Sección",
        "Multinivel",
        "Cuadro de texto",
        "Comparar vistas",
        "Estilos",
    ] {
        open(key).close();
        settle();
    }
}

#[test]
fn empty_table_structure() {
    for (cols, rows) in [(1, 1), (4, 2), (32, 80)] {
        let mut state = State::default();
        state.insert_table(&blank(cols, rows));
        let grid = table::Grid::at(&state.doc, 0).unwrap();
        assert_eq!(grid.rows.len(), rows as usize);
        assert!(grid.rows.iter().all(|r| r.cells.len() == cols as usize));
        word::checked_docx(&state.doc).unwrap();
    }
}
