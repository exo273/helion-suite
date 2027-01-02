mod diagnostics;
mod external;
mod formulas;
mod i18n;
mod links;
mod macros;
mod volume;
use i18n::tr;
mod book;
mod charts;
mod dashboards;
mod commands;
mod drawing;
mod files;
mod ods;
mod save_format;
mod odf;
mod grid;
mod install;
mod pivot;
mod printing;
mod records;
mod recovery;
mod ribbon;
mod styles;
mod tools;
mod validation;
use adw::prelude::*;
use book::*;
use gtk::{
    Adjustment, ApplicationWindow, Box as Row, Button, DrawingArea, Entry, Label, Orientation::*,
    gdk, gio, glib,
};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    rc::Rc,
};
const ID: &str = "io.github.exo273.HelionSheets";
fn data() -> PathBuf {
    glib::user_data_dir().join("helion-sheets")
}
type Pos = (i32, i32);
struct Ui {
    win: ApplicationWindow,
    page: Rc<helion_core::documents::Page>,
    untitled: String,
    book: RefCell<Book>,
    path: RefCell<Option<PathBuf>>,
    original: Option<PathBuf>,
    stamp: RefCell<Option<String>>,
    /// True after the user accepted the format warnings for `path`.
    confirmed: Cell<bool>,
    dirty: Cell<bool>,
    recovery: recovery::Recovery,
    title: Label,
    layer: gtk::Overlay,
    grid: DrawingArea,
    h: Adjustment,
    v: Adjustment,
    zoom_scale: gtk::Scale,
    show_formulas: Cell<bool>,
    zoom: Cell<f64>,
    anchor: Cell<Pos>,
    end: Cell<Pos>,
    fx: Entry,
    inline: Entry,
    gesture: RefCell<grid::Gesture>,
    reference: Cell<Option<(Pos, Pos)>>,
    name: Entry,
    status: Label,
    stats: Label,
    spoken: RefCell<String>,
    sheets: Row,
    editing: Cell<bool>,
    sheet: Cell<u32>,
    active: RefCell<Vec<(&'static str, Button)>>,
    gridlines: Cell<bool>,
    clip: RefCell<Option<(String, serde_json::Value)>>,
    saving: Cell<bool>,
    allow_close: Cell<bool>,
}
thread_local! {static OPEN:RefCell<Vec<Rc<Ui>>>=const{RefCell::new(Vec::new())};}
fn button(name: &str, icon: &str) -> Button {
    let b = if icon.is_empty() {
        Button::with_label(name)
    } else {
        Button::from_icon_name(icon)
    };
    b.set_tooltip_text(Some(name));
    b.update_property(&[gtk::accessible::Property::Label(name)]);
    b.set_focus_on_click(false);
    b.add_css_class("flat");
    b
}
fn bind(b: &Button, u: &Rc<Ui>, f: impl Fn(&Rc<Ui>) + 'static) {
    let weak = Rc::downgrade(u);
    b.connect_clicked(move |_| {
        if let Some(u) = weak.upgrade() {
            f(&u)
        }
    });
}
fn label(s: &str) -> Label {
    let l = Label::new(Some(s));
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l
}
impl Ui {
    fn area(&self) -> Area {
        let (r, c) = self.anchor.get();
        let (x, y) = self.end.get();
        area(
            self.sheet.get(),
            r.min(x),
            c.min(y),
            (r - x).abs() + 1,
            (c - y).abs() + 1,
        )
    }
    fn error(&self, e: &str) {
        let e = tr(e);
        self.status.set_text(e);
        self.status.set_tooltip_text(Some(e))
    }
    fn caption(&self) {
        let p = self.path.borrow();
        let n = p
            .as_ref()
            .or(self.original.as_ref())
            .and_then(|p| p.file_name()?.to_str())
            .unwrap_or(&self.untitled);
        let name = format!(
            "{}{n}   ·   Helion Sheets",
            if self.dirty.get() || self.editing.get() {
                "•  "
            } else {
                ""
            }
        );
        self.title.set_text(&name);
        self.page.caption(n, self.dirty.get() || self.editing.get(), "Helion Sheets");
    }
    fn commit(&self) -> bool {
        if !self.editing.replace(false) {
            return true;
        }
        let (r, c) = self.anchor.get();
        let s = self.sheet.get();
        let mut m = self.book.borrow_mut();
        let v = self.fx.text();
        if m.get_cell_content(s, r, c).unwrap_or_default() != v.as_str() {
            if let Err(e) = m
                .validate(s, r, c, &v)
                .and_then(|_| m.set_user_input(s, r, c, v.as_str()))
            {
                self.editing.set(true);
                self.grid
                    .announce(tr(&e), gtk::AccessibleAnnouncementPriority::High);
                self.error(&e);
                return false;
            }
            self.modified();
            m.record(1);
        }
        drop(m);
        self.refresh();
        true
    }
    fn edit(&self, start: Option<&str>) {
        self.reveal(self.anchor.get());
        self.editing.set(true);
        self.inline.set_visible(true);
        self.place_editor();
        self.inline.grab_focus_without_selecting();
        if let Some(v) = start {
            self.fx.set_text(v);
            self.editing.set(true)
        }
        self.inline.set_position(-1);
        self.caption()
    }
    fn refresh(&self) {
        let a = self.area();
        let m = self.book.borrow();
        let (r, c) = self.anchor.get();
        self.name.set_text(&addr(r, c));
        if !self.editing.get() {
            self.reference.set(None);
            self.inline.set_visible(false);
            self.fx
                .set_text(&m.get_cell_content(a.sheet, r, c).unwrap_or_default());
            self.editing.set(false)
        }
        self.caption();
        let mut sum = 0.;
        let mut nums = 0;
        let mut count = 0;
        if i64::from(a.width) * i64::from(a.height) <= 50_000 {
            for i in a.row..a.row + a.height {
                for j in a.column..a.column + a.width {
                    match m.get_model().get_cell_value_by_index(a.sheet, i, j) {
                        Ok(CellValue::Number(v)) => {
                            sum += v;
                            nums += 1;
                            count += 1
                        }
                        Ok(CellValue::None) | Err(_) => {}
                        _ => count += 1,
                    }
                }
            }
        }
        self.stats.set_text(&if nums > 0 {
            format!(
                "{}   {:.2}      {}   {count}      {}   {:.2}",
                tr("Promedio"),
                sum / nums as f64,
                tr("Recuento"),
                tr("Suma"),
                sum
            )
            .replace('.', ",")
        } else if count > 1 {
            format!("{}   {count}", tr("Recuento"))
        } else {
            String::new()
        });
        self.error(&if a.width == 1 && a.height == 1 {
            "Listo".into()
        } else {
            format!(
                "{}:{}     ·     {} × {}",
                addr(a.row, a.column),
                addr(a.row + a.height - 1, a.column + a.width - 1),
                a.height,
                a.width
            )
        });
        if !m.hidden.is_empty() {
            self.error(&format!(
                "{}  ·  {} {}",
                tr("Filtro activo"), m.hidden.len(), tr("filas ocultas")
            ))
        }
        let text = commands::describe(&m, &a, self.end.get());
        if *self.spoken.borrow() != text {
            self.grid
                .update_property(&[gtk::accessible::Property::Description(&text)]);
            if self.grid.has_focus() {
                self.grid
                    .announce(&text, gtk::AccessibleAnnouncementPriority::Medium)
            }
            self.spoken.replace(text);
        }
        if let Ok(st) = m.get_cell_style(a.sheet, r, c) {
            for (key, b) in self.active.borrow().iter() {
                let on = match *key {
                    "Negrita" => st.font.b,
                    "Cursiva" => st.font.i,
                    "Subrayado" => st.font.u,
                    "Cuadrícula" => self.gridlines.get(),
                    "Tamaño" => {
                        b.set_label(&format!("{}  ▾", st.font.sz));
                        false
                    }
                    _ => false,
                };
                if on {
                    b.add_css_class("chosen")
                } else {
                    b.remove_css_class("chosen")
                }
            }
        }
        self.grid.queue_draw();
    }
    fn change(&self, f: impl FnOnce(&mut Book, &Area) -> Res<()>) {
        self.modify(1, f)
    }
    fn modify(&self, ops: usize, f: impl FnOnce(&mut Book, &Area) -> Res<()>) {
        if !self.commit() {
            return;
        }
        let a = self.area();
        if let Err(e) = check(&a) {
            self.error(&e);
            return;
        }
        let mut m = self.book.borrow_mut();
        let result = f(&mut m, &a);
        if result.is_ok() {
            m.record(ops)
        }
        drop(m);
        if result.is_ok() {
            self.modified()
        }
        self.refresh();
        if let Err(e) = result {
            self.error(&e)
        }
    }
    fn select(&self, pos: Pos, extend: bool) {
        if !self.commit() {
            return;
        }
        let mut p = (pos.0.clamp(1, ROWS), pos.1.clamp(1, COLS));
        {
            let m = self.book.borrow();
            let step = if p.0 < self.end.get().0 { -1 } else { 1 };
            while m.hidden.contains(&p.0) {
                p.0 += step;
                if !(1..=ROWS).contains(&p.0) {
                    return;
                }
            }
        }
        if !extend {
            self.anchor.set(p)
        }
        self.end.set(p);
        self.grid.grab_focus();
        self.reveal(p);
        self.refresh()
    }
    fn switch(self: &Rc<Self>, s: u32) {
        if !self.commit() {
            return;
        }
        if self.book.borrow_mut().set_selected_sheet(s).is_err() {
            return;
        }
        self.sheet.set(s);
        self.book.borrow_mut().refilter();
        self.v.set_value(1.);
        self.h.set_value(1.);
        self.tabs();
        self.select((1, 1), false);
    }
    fn tabs(self: &Rc<Self>) {
        self.rebuild_slicers();
        while let Some(w) = self.sheets.first_child() {
            self.sheets.remove(&w)
        }
        for (i, s) in self
            .book
            .borrow()
            .get_worksheets_properties()
            .iter()
            .enumerate()
        {
            if !s.state.eq_ignore_ascii_case("visible") {
                continue;
            }
            let b = button(&s.name, "");
            self.sheet_menu(&b, i as u32);
            if self.sheet.get() == i as u32 {
                b.add_css_class("chosen")
            }
            bind(&b, self, move |u| u.switch(i as u32));
            self.sheets.append(&b);
        }
    }
    fn paste(&self, t: &str) {
        let (r, c) = self.anchor.get();
        self.change(|m, a| {
            let end = paste(m, a.sheet, r, c, t, b'\t')?;
            self.end.set(end);
            Ok(())
        });
    }
    fn transcript(&self) -> String {
        let m = self.book.borrow();
        let s = self.sheet.get();
        let (r, c) = dim(&m, s);
        let mut text = format!("{}\n", m.get_worksheets_properties()[s as usize].name);
        for row in 1..=r.min(1000) {
            for column in 1..=c.min(100) {
                let v = shown(&m, s, row, column);
                if !v.is_empty() {
                    text.push_str(&format!("{}\t{v}\n", addr(row, column)))
                }
                if text.len() > 128000 {
                    return text;
                }
            }
        }
        text
    }
}
fn build(app: &adw::Application, book: Book, source: Option<PathBuf>) -> Rc<Ui> {
    let root = Row::new(Vertical, 0);
    let bar = gtk::HeaderBar::new();
    bar.add_css_class("flat");
    let page = helion_core::documents::Page::new(
        app,
        || {
            ApplicationWindow::builder()
                .application(app)
                .icon_name(ID)
                .default_width(1320)
                .default_height(850)
                .title("Helion Sheets")
                .build()
        },
        &root,
        &bar,
        "x-office-spreadsheet-symbolic",
        tr("Nuevo"),
        {
            let app = app.clone();
            move || {
                build(&app, blank(), None);
            }
        },
    );
    let win = page.window();
    let logo = gtk::Image::from_gicon(&gio::BytesIcon::new(&glib::Bytes::from_static(
        include_bytes!("../helion-sheets-sticker.svg"),
    )));
    logo.set_pixel_size(30);
    let launch_app = app.clone();
    let logo = helion_core::home::logo(&logo, move || welcome(&launch_app));
    bar.pack_start(&logo);
    let first = book.get_selected_sheet();
    let u = Rc::new(Ui {
        win: win.clone(),
        untitled: page.untitled(tr("Sin título")),
        page,
        book: RefCell::new(book),
        path: Default::default(),
        original: source,
        stamp: Default::default(),
        confirmed: Default::default(),
        dirty: Default::default(),
        recovery: Default::default(),
        title: label(""),
        layer: gtk::Overlay::new(),
        grid: DrawingArea::builder()
            .accessible_role(gtk::AccessibleRole::Grid)
            .focusable(true)
            .hexpand(true)
            .vexpand(true)
            .build(),
        h: Adjustment::new(1., 1., COLS as f64 + 1., 1., 8., 1.),
        v: Adjustment::new(1., 1., ROWS as f64 + 1., 1., 20., 1.),
        zoom_scale: gtk::Scale::with_range(Horizontal, 60., 200., 5.),
        show_formulas: Cell::new(false),
        zoom: Cell::new(1.),
        anchor: Cell::new((1, 1)),
        end: Cell::new((1, 1)),
        fx: Entry::new(),
        inline: Entry::builder()
            .visible(false)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Start)
            .width_chars(1)
            .max_width_chars(1)
            .build(),
        gesture: Default::default(),
        reference: Default::default(),
        name: Entry::new(),
        status: label(""),
        stats: label(""),
        spoken: Default::default(),
        sheets: Row::new(Horizontal, 2),
        editing: Default::default(),
        sheet: Cell::new(first),
        active: Default::default(),
        gridlines: Cell::new(true),
        clip: Default::default(),
        saving: Default::default(),
        allow_close: Default::default(),
    });
    for (widget, key) in [
        (&u.fx, "Barra de fórmulas"),
        (&u.name, "Ir a"),
        (&u.inline, "Editar celda"),
    ] {
        widget.update_property(&[gtk::accessible::Property::Label(tr(key))]);
    }
    u.grid
        .update_property(&[gtk::accessible::Property::Label(tr("Cuadrícula"))]);
    let nav = gtk::EventControllerKey::new();
    nav.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(&u);
    nav.connect_key_pressed(move |_, k, _, mods| {
        if k == gdk::Key::F6
            && !mods.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK)
            && let Some(u) = weak.upgrade()
        {
            if u.grid.has_focus() {
                if mods.contains(gdk::ModifierType::SHIFT_MASK) {
                    u.win.child_focus(gtk::DirectionType::TabBackward);
                } else {
                    u.fx.grab_focus_without_selecting();
                }
            } else if u.commit() {
                u.grid.grab_focus();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    u.page.add_controller(nav);
    u.title.set_max_width_chars(42);
    u.title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    u.title.add_css_class("heading");
    bar.set_title_widget(Some(&u.title));
    u.ribbon(&bar, &root);
    let line = Row::new(Horizontal, 6);
    line.add_css_class("formula");
    u.name.set_width_chars(8);
    u.name.set_max_width_chars(10);
    u.name
        .set_tooltip_text(Some(&format!("{} · Ctrl+G", tr("Ir a"))));
    line.append(&u.name);
    for (t, i) in [
        ("Cancelar", "window-close-symbolic"),
        ("Aceptar", "object-select-symbolic"),
        ("Funciones", ""),
    ] {
        let b = button(tr(t), i);
        if i.is_empty() {
            b.set_label("ƒx");
            b.add_css_class("heading")
        }
        bind(&b, &u, move |u| u.action(t));
        line.append(&b)
    }
    u.fx.set_hexpand(true);
    u.fx.set_placeholder_text(Some(tr("Escribe un valor o una fórmula")));
    line.append(&u.fx);
    root.append(&line);
    let body = Row::new(Horizontal, 0);
    root.append(&body);
    let center = Row::new(Vertical, 0);
    body.append(&center);
    let cells = Row::new(Horizontal, 0);
    let layer = u.layer.clone();
    layer.set_child(Some(&u.grid));
    let weak = Rc::downgrade(&u);
    u.grid.connect_resize(move |_, _, _| {
        if let Some(u) = weak.upgrade() {
            u.position_slicers();
        }
    });
    u.inline.set_buffer(&u.fx.buffer());
    u.inline.add_css_class("cell-editor");
    layer.add_overlay(&u.inline);
    layer.set_clip_overlay(&u.inline, true);
    cells.append(&layer);
    cells.append(&gtk::Scrollbar::new(Vertical, Some(&u.v)));
    center.append(&cells);
    let sheets = Row::new(Horizontal, 5);
    sheets.add_css_class("sheets");
    center.append(&sheets);
    let add = button(tr("Nueva hoja"), "list-add-symbolic");
    bind(&add, &u, |u| u.action("Nueva hoja"));
    sheets.append(&add);
    let find = button("Buscar hoja", "system-search-symbolic");
    let anchor = find.downgrade();
    bind(&find, &u, move |u| {
        if let Some(btn) = anchor.upgrade() {
            u.sheet_picker(&btn)
        }
    });
    sheets.append(&find);
    let strip = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hexpand(true)
        .child(&u.sheets)
        .build();
    sheets.append(&strip);
    let scroll = gtk::Scrollbar::new(Horizontal, Some(&u.h));
    scroll.set_width_request(300);
    sheets.append(&scroll);
    let footer = Row::new(Horizontal, 14);
    footer.add_css_class("foot");
    u.status.set_hexpand(true);
    u.status.set_xalign(0.);
    footer.append(&u.status);
    footer.append(&u.stats);
    let percent = label("100 %");
    footer.append(&percent);
    let scale = u.zoom_scale.clone();
    scale.set_width_request(140);
    scale.set_value(100.);
    footer.append(&scale);
    root.append(&footer);
    scale.update_property(&[gtk::accessible::Property::Label("Zoom")]);
    let weak = Rc::downgrade(&u);
    scale.connect_value_changed(move |s| {
        if let Some(u) = weak.upgrade() {
            percent.set_text(&format!("{:.0} %", s.value()));
            u.zoom.set(s.value() / 100.);
            u.place_editor();
            u.grid.queue_draw()
        }
    });
    let p = Rc::downgrade(&u);
    let r = p.clone();
    let e = p.clone();
    let _reset = helion_core::panel::attach(
        &win,
        &bar,
        &body,
        helion_core::panel::Document {
            path: Box::new(move || p.upgrade().and_then(|u| u.path.borrow().clone())),
            text: Box::new(move || r.upgrade().map(|u| u.transcript()).unwrap_or_default()),
            insert: Box::new(move |s| {
                if let Some(u) = e.upgrade() {
                    u.paste(s)
                }
            }),
            insert_label: "Pegar desde la celda activa",
        },
    );
    u.wire();
    recovery::watch(&u);
    u.tabs();
    u.refresh();
    if u.original.is_some() {
        u.error("Importado   ·   Guarda una copia para conservar el original")
    }
    OPEN.with_borrow_mut(|o| o.push(u.clone()));
    u.page.present();
    u.grid.grab_focus();
    u
}
mod welcome;
use welcome::welcome;
mod headless;
fn main() {
    headless::commands::dispatch();
    helion_core::cli::dispatch("sheets", "XLSX, ODS, CSV, TSV. text and CSV/TSV use --index N (one-based, default 1).", headless::run);
    i18n::configure();
    helion_core::updates::register("Sheets", env!("CARGO_PKG_VERSION"));
    helion_core::appearance::register(
        "io.github.exo273.HelionSheets",
        include_bytes!("../helion-sheets.svg"),
        include_bytes!("../helion-sheets-sticker.svg"),
    );
    match std::env::args().nth(1).as_deref() {
        Some("--version") => return println!("Helion Sheets {}", env!("CARGO_PKG_VERSION")),
        Some("--mcp") => return helion_core::mcp::desktop("sheets", ID, env!("CARGO_PKG_VERSION")),
        Some("--install") => return install::run().unwrap(),
        _ => {}
    }
    let app = adw::Application::builder()
        .application_id(ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_startup(|_| {
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    });
    app.connect_activate(|a| {
        if helion_core::home::enabled() && !recovery::has_pending() {
            welcome(a);
            return;
        }
        let u = build(a, blank(), None);
        recovery::offer(&u);
    });
    app.connect_open(|a, files, _| {
        for f in files {
            if let Some(p) = f.path() {
                files::open(a, p)
            }
        }
    });
    app.run();
}

#[test]
#[ignore = "Necesita una pantalla GTK aislada"]
fn editor_smoke() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let u = build(
        &app,
        decode(include_bytes!("../Presupuesto.xlsx")).unwrap(),
        None,
    );
    fn settle() {
        for _ in 0..24 {
            let ctx = glib::MainContext::default();
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    settle();
    if std::env::var_os("SHEETS_TEST_EN").is_some() {
        assert_eq!(tr("Inicio"), "Home");
        assert!(
            find_widget::<gtk::ToggleButton>(u.win.upcast_ref(), |b| b.label().as_deref()
                == Some("Home"))
            .is_some()
        );
        assert_eq!(value(&u.book.borrow(), 0, 3, 1), "Alquiler");
        u.page.close();
        return;
    }
    settle();
    u.select((7, 5), false);
    settle();
    let cell = |r, c| u.book.borrow().get_cell_content(0, r, c).unwrap();
    let point = |r: i32, c: i32, corner: bool| {
        let m = u.book.borrow();
        let x = 52.
            + (1..=c)
                .map(|i| m.get_column_width(0, i).unwrap().round())
                .sum::<f64>();
        let y = 29.
            + (1..=r)
                .map(|i| m.get_row_height(0, i).unwrap().round())
                .sum::<f64>();
        if corner { (x, y) } else { (x - 20., y - 10.) }
    };
    let drag = |(x, y): (f64, f64), (a, b): (f64, f64)| {
        u.press(x, y, 1, false);
        u.motion(a, b, a - x, b - y);
        u.finish();
        settle();
    };
    u.select((9, 2), false);
    u.edit(Some("=SUMA()"));
    u.inline.set_position(6);
    settle();
    assert!(gtk::prelude::WidgetExt::is_visible(&u.inline));
    drag(point(3, 2, false), point(6, 2, false));
    assert_eq!(u.fx.text(), "=SUMA(B3:B6)");
    assert_eq!(u.anchor.get(), (9, 2));
    assert_eq!(u.reference.get(), Some(((3, 2), (6, 2))));
    u.inline.emit_activate();
    assert!(u.reference.get().is_none());
    assert_eq!(cell(9, 2), "=SUMA(B3:B6)");
    u.select((9, 2), false);
    drag(point(9, 2, true), point(9, 4, false));
    assert_eq!(cell(9, 4), "=SUMA(D3:D6)");
    u.action("Deshacer");
    assert_eq!(cell(9, 4), "");
    u.select((9, 2), false);
    drag(point(9, 2, true), point(11, 2, false));
    assert_eq!(cell(11, 2), "=SUMA(B5:B8)");
    u.select((11, 2), false);
    u.edit(Some("cancelar"));
    u.action("Cancelar");
    assert_eq!(cell(11, 2), "=SUMA(B5:B8)");
    let w = || u.book.borrow().get_column_width(0, 2).unwrap();
    let initial = w();
    let right = point(2, 2, true).0;
    drag((right, 12.), (right + 41., 12.));
    assert!(
        (w() - initial - 41.).abs() < 1.,
        "initial {initial} final {}",
        w()
    );
    let reopened = decode(&encode(&u.book.borrow()).unwrap()).unwrap();
    assert!((reopened.get_column_width(0, 2).unwrap() - w()).abs() < 2.);
    u.action("Deshacer");
    assert_eq!(w(), initial);
    u.select((3, 2), false);
    u.edit(Some("900"));
    u.action("Aceptar");
    assert_eq!(cell(3, 2), "900");
    u.action("Deshacer");
    assert_eq!(cell(3, 2), "850");
    u.action("Rehacer");
    assert_eq!(cell(3, 2), "900");
    u.select((3, 5), false);
    u.action("Copiar");
    u.select((9, 5), false);
    u.action("Pegar");
    settle();
    assert_eq!(cell(9, 5), "=SUMA(B9:D9)");
    u.action("Nueva hoja");
    assert_eq!(u.sheet.get(), 1);
    u.action("Deshacer");
    settle();
    assert_eq!(u.sheet.get(), 0);
    u.select((3, 2), false);
    u.action("Inmovilizar");
    u.h.set_value(4.);
    u.v.set_value(8.);
    settle();
    assert_eq!(u.book.borrow().get_frozen_rows_count(0).unwrap(), 2);
    assert_eq!(u.book.borrow().get_frozen_columns_count(0).unwrap(), 1);
    u.action("Deshacer");
    assert_eq!(u.book.borrow().get_frozen_rows_count(0).unwrap(), 0);
    assert_eq!(u.book.borrow().get_frozen_columns_count(0).unwrap(), 0);
    u.h.set_value(1.);
    u.v.set_value(1.);
    fn find_widget<T: glib::object::IsA<gtk::Widget> + Clone>(
        w: &gtk::Widget,
        check: fn(&T) -> bool,
    ) -> Option<T> {
        if let Some(t) = w.downcast_ref::<T>()
            && check(t)
        {
            return Some(t.clone());
        }
        let mut next = w.first_child();
        while let Some(child) = next {
            if let Some(t) = find_widget(&child, check) {
                return Some(t);
            }
            next = child.next_sibling()
        }
        None
    }
    let modal = |u: &Ui| {
        gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Window>().ok())
            .find(|w| {
                gtk::prelude::WidgetExt::is_visible(w)
                    && w.transient_for().as_ref() == Some(u.win.upcast_ref())
            })
            .unwrap()
    };
    u.action("Funciones");
    settle();
    let finder = find_widget::<Entry>(modal(&u).upcast_ref(), |e| {
        e.placeholder_text()
            .is_some_and(|s| s.contains("SUM(A1:A5)"))
    })
    .unwrap();
    finder.set_text("=SUM(A2:A5)");
    finder.emit_activate();
    settle();
    assert_eq!(u.fx.text(), "=SUMA(A2:A5)");
    u.action("Cancelar");
    u.select((2, 1), false);
    u.select((6, 5), true);
    u.action("Ordenar");
    settle();
    find_widget::<Button>(modal(&u).upcast_ref(), |b| {
        b.label().as_deref() == Some("Ordenar")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(cell(4, 1), "Materiales");
    assert_eq!(cell(4, 5), "=SUMA(B4:D4)");
    u.action("Deshacer");
    u.action("Filtro");
    settle();
    let root = u.grid.upcast_ref();
    find_widget::<gtk::CheckButton>(root, |b| b.label().as_deref() == Some("Transporte"))
        .unwrap()
        .set_active(false);
    find_widget::<Button>(root, |b| b.label().as_deref() == Some("Aplicar filtro"))
        .unwrap()
        .emit_clicked();
    settle();
    assert!(u.book.borrow().hidden.contains(&4));
    u.select((3, 1), false);
    u.select((4, 1), false);
    assert_eq!(u.anchor.get().0, 5);
    u.action("Quitar filtros");
    assert!(u.book.borrow().hidden.is_empty());
    u.select((3, 6), false);
    u.select((6, 6), true);
    u.action("Lista");
    settle();
    let d = modal(&u);
    find_widget::<Entry>(d.upcast_ref(), |e| {
        e.placeholder_text()
            .is_some_and(|s| s.contains("Pendiente"))
    })
    .unwrap()
    .set_text("Pendiente; Listo");
    find_widget::<Button>(d.upcast_ref(), |b| {
        b.label().as_deref() == Some("Aplicar al rango")
    })
    .unwrap()
    .emit_clicked();
    settle();
    u.choices(3, 6, 780., 110.);
    settle();
    find_widget::<Entry>(root, |e| e.placeholder_text().as_deref() == Some(tr("Buscar…")))
        .unwrap()
        .set_text("lis");
    settle();
    find_widget::<Button>(root, |b| b.label().as_deref() == Some("Listo"))
        .unwrap()
        .emit_clicked();
    settle();
    assert_eq!(cell(3, 6), "Listo");
    u.edit(Some("Inválido"));
    assert!(!u.commit());
    u.action("Cancelar");
    assert_eq!(cell(3, 6), "Listo");
    u.allow_close.set(true);
    u.page.close();
    let u = build(&app, orders().unwrap(), None);
    find_widget::<gtk::ToggleButton>(u.win.upcast_ref(), |b| {
        b.label().as_deref() == Some("Datos")
    })
    .unwrap()
    .set_active(true);
    settle();
    assert_eq!(u.hit(210., 75.), (2, 2));
    u.select((3, 7), false);
    settle();
    assert!(u.book.borrow().validate(0, 3, 4, "0").is_err());
    assert_eq!(u.book.borrow().get_frozen_columns_count(0).unwrap(), 1);
    assert!(u.book.borrow().settings(0).unwrap().filter.is_some());
    u.select((1, 1), false);
    u.select((9, 7), true);
    u.action("Estilos de tabla");
    settle();
    find_widget::<Button>(modal(&u).upcast_ref(), |b| {
        b.label().as_deref() == Some("Aplicar estilo")
    })
    .unwrap()
    .emit_clicked();
    settle();
    u.select((2, 6), false);
    u.select((9, 6), true);
    u.action("Condicional");
    settle();
    find_widget::<Button>(modal(&u).upcast_ref(), |b| {
        b.label().as_deref() == Some("Aplicar formato")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(
        u.book
            .borrow()
            .get_conditional_formatting_list(0)
            .unwrap()
            .len(),
        1
    );
    u.select((1, 1), false);
    u.select((9, 7), true);
    u.action("Gráfico");
    settle();
    let w = modal(&u);
    if std::env::var_os("SHEETS_SHOT").is_some() {
        let shot = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, w.width() as f64, w.height() as f64);
        w.renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png("grafico.png")
            .unwrap();
    }
    find_widget::<Button>(w.upcast_ref(), |b| {
        b.label().as_deref() == Some("Insertar gráfico")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(u.book.borrow().settings(0).unwrap().charts.len(), 1);
    let anchor = || u.book.borrow().settings(0).unwrap().charts[0].anchor;
    let origin = anchor();
    assert_eq!(origin, (10, 1));
    let cell_point = |(row, col): Pos| {
        let (cols, rows) = u.axes();
        let center = |axis: grid::Axis, index| {
            let (_, start, size) = axis.into_iter().find(|v| v.0 == index).unwrap();
            start + size / 2.
        };
        (center(cols, col), center(rows, row))
    };
    // A is frozen. With a horizontal offset the next visible column is C.
    for (scroll, column) in [(2., 3), (1., 2)] {
        u.h.set_value(scroll);
        u.reveal_chart(origin);
        settle();
        let (x, y) = cell_point(origin);
        let target = (origin.0 + 1, column);
        let (tx, ty) = cell_point(target);
        u.press(x, y, 1, false);
        // The last motion event is still in A. The release reaches the target.
        u.motion(x + 10., y, 10., 0.);
        u.finish_drag(tx - x, ty - y);
        settle();
        assert_eq!(anchor(), target);
        if column == 3 {
            u.action("Deshacer");
            settle();
            assert_eq!(anchor(), origin);
            // A small drag within the original cell must preserve redo.
            let (x, y) = cell_point(origin);
            u.press(x, y, 1, false);
            u.motion(x + 10., y, 10., 0.);
            u.finish_drag(10., 0.);
            assert_eq!(anchor(), origin);
            u.action("Rehacer");
            settle();
            assert_eq!(anchor(), target);
            u.action("Deshacer");
            settle();
            assert_eq!(anchor(), origin);
        }
    }
    let (x, y) = cell_point(anchor());
    u.press(x, y, 2, false);
    settle();
    find_widget::<Button>(modal(&u).upcast_ref(), |b| {
        b.label().as_deref() == Some("Eliminar gráfico")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert!(u.book.borrow().settings(0).unwrap().charts.is_empty());
    u.action("Deshacer");
    assert_eq!(u.book.borrow().settings(0).unwrap().charts.len(), 1);
    u.allow_close.set(true);
    u.page.close();
    let u = build(&app, overview().unwrap(), None);
    find_widget::<gtk::Scale>(u.win.upcast_ref(), |_| true)
        .unwrap()
        .set_value(90.);
    find_widget::<gtk::ToggleButton>(u.win.upcast_ref(), |b| {
        b.label().as_deref() == Some("Insertar")
    })
    .unwrap()
    .set_active(true);
    settle();
    u.select((3, 7), false);
    settle();
    assert_eq!(u.book.borrow().settings(0).unwrap().charts.len(), 2);
    if std::env::var_os("SHEETS_SHOT").is_some() {
        std::fs::write("Ventas.xlsx", encode(&u.book.borrow()).unwrap()).unwrap();
        let shot = gtk::WidgetPaintable::new(Some(&u.win));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, u.win.width() as f64, u.win.height() as f64);
        u.win
            .renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png("editor.png")
            .unwrap();
    }
    u.h.set_value(4.);
    u.v.set_value(6.);
    settle();
    assert_eq!(u.hit(65., 40.), (1, 1));
    assert_eq!(u.hit(210., 75.), (7, 5));
    printing::smoke(&u);
    u.action("Exportar PDF");
    settle();
    let w = modal(&u);
    let orient = find_widget::<gtk::DropDown>(w.upcast_ref(), |d| {
        d.selected_item()
            .and_then(|i| i.downcast::<gtk::StringObject>().ok())
            .is_some_and(|i| i.string() == "Vertical")
    })
    .unwrap();
    orient.set_selected(1);
    settle();
    if std::env::var_os("SHEETS_PRINT_TEST").is_some() {
        let shot = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, w.width() as f64, w.height() as f64);
        w.renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png("impresion.png")
            .unwrap();
    }
    assert!(
        find_widget::<Button>(w.upcast_ref(), |b| b.label().as_deref()
            == Some("Exportar PDF"))
        .unwrap()
        .is_sensitive()
    );
    w.close();
    u.select((1, 1), false);
    u.select((9, 7), true);
    u.action("Área de impresión");
    u.action("Quitar área");
    u.action("Deshacer");
    u.action("Deshacer");
    u.select((1, 1), false);
    u.action("Tabla dinámica");
    settle();
    let w = modal(&u);
    let columns = find_widget::<gtk::DropDown>(w.upcast_ref(), |d| {
        d.selected_item()
            .and_then(|i| i.downcast::<gtk::StringObject>().ok())
            .is_some_and(|i| i.string() == "Sin columnas")
    })
    .unwrap();
    columns.set_selected(3);
    let percentage = find_widget::<gtk::DropDown>(w.upcast_ref(), |d| {
        d.selected_item()
            .and_then(|i| i.downcast::<gtk::StringObject>().ok())
            .is_some_and(|i| i.string() == "Valores")
    })
    .unwrap();
    percentage.set_selected(1);
    settle();
    assert!(find_widget::<Label>(w.upcast_ref(), |l| l.text() == "100,00%").is_some());
    percentage.set_selected(0);
    let stack = find_widget::<gtk::StackSwitcher>(w.upcast_ref(), |_| true)
        .unwrap()
        .stack()
        .unwrap();
    stack.set_visible_child_name("levels");
    settle();
    let levels = stack.visible_child().unwrap();
    let sub = find_widget::<gtk::DropDown>(&levels, |d| {
        d.selected_item()
            .and_then(|i| i.downcast::<gtk::StringObject>().ok())
            .is_some_and(|i| i.string() == "Ninguno")
    })
    .unwrap();
    sub.set_selected(7);
    settle();
    assert!(find_widget::<Label>(w.upcast_ref(), |l| l.text().contains("Zona / Estado")).is_some());
    sub.set_selected(0);
    stack.set_visible_child_name("calc");
    settle();
    let calc = stack.visible_child().unwrap();
    let field = find_widget::<gtk::DropDown>(&calc, |d| d.selected() == 0).unwrap();
    field.set_selected(6);
    let op = find_widget::<gtk::DropDown>(&calc, |d| d.model().is_some_and(|m| m.n_items() == 13))
        .unwrap();
    op.set_selected(12);
    settle();
    assert!(find_widget::<Entry>(&calc, gtk::prelude::WidgetExt::is_visible).is_some());
    field.set_selected(0);
    stack.set_visible_child_name("main");
    let filter = find_widget::<gtk::DropDown>(w.upcast_ref(), |d| {
        d.selected_item()
            .and_then(|i| i.downcast::<gtk::StringObject>().ok())
            .is_some_and(|i| i.string() == "Sin filtro")
    })
    .unwrap();
    filter.set_selected(7);
    settle();
    filter.set_selected(0);
    settle();
    if std::env::var_os("SHEETS_PIVOT_TEST").is_some() {
        let shot = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, w.width() as f64, w.height() as f64);
        w.renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png("dinamica.png")
            .unwrap();
    }
    find_widget::<Button>(w.upcast_ref(), |b| {
        b.label().as_deref() == Some("Crear tabla dinámica")
    })
    .unwrap()
    .emit_clicked();
    settle();
    let sheet = u.sheet.get();
    assert_eq!(sheet, 1);
    assert_eq!(value(&u.book.borrow(), sheet, 2, 1), "Centro");
    if std::env::var_os("SHEETS_PIVOT_TEST").is_some() {
        fs::write("Resumen.xlsx", encode(&u.book.borrow()).unwrap()).unwrap();
    }
    u.action("Gráfico dinámico");
    settle();
    let chart = modal(&u);
    find_widget::<Button>(chart.upcast_ref(), |b| {
        b.label().as_deref() == Some("Insertar gráfico")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(
        u.book.borrow().settings(sheet).unwrap().charts[0].pivot,
        Some(0)
    );
    u.action("Segmentación");
    settle();
    let slicer = modal(&u);
    find_widget::<gtk::ToggleButton>(slicer.upcast_ref(), |b| {
        b.label().as_deref() == Some("Centro")
    })
    .unwrap()
    .set_active(true);
    settle();
    find_widget::<Button>(slicer.upcast_ref(), |b| {
        b.label().as_deref() == Some("Fijar en la hoja")
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(u.book.borrow().settings(sheet).unwrap().charts[0].end, 2);
    let toggle = find_widget::<gtk::ToggleButton>(u.layer.upcast_ref(), |b| {
        b.tooltip_text().as_deref() == Some("Norte")
    })
    .unwrap();
    toggle.set_active(true);
    settle();
    assert_eq!(u.book.borrow().settings(sheet).unwrap().charts[0].end, 3);
    u.action("Deshacer");
    settle();
    assert_eq!(u.book.borrow().settings(sheet).unwrap().charts[0].end, 2);
    u.action("Deshacer");
    u.action("Deshacer");
    u.action("Actualizar resumen");
    u.action("Deshacer");
    u.action("Deshacer");
    settle();
    assert_eq!(u.sheet.get(), 0);
    {
        use gdk::{Key as K, ModifierType as M};
        let ctrl = M::CONTROL_MASK;
        u.select((2, 2), false);
        let initial = u.book.borrow().get_cell_style(0, 2, 2).unwrap().font;
        for key in [K::_2, K::_3, K::_4, K::_5] {
            u.key(key, ctrl);
        }
        let font = u.book.borrow().get_cell_style(0, 2, 2).unwrap().font;
        assert_eq!(
            (font.b, font.i, font.u, font.strike),
            (!initial.b, !initial.i, !initial.u, !initial.strike)
        );
        for _ in 0..4 {
            u.action("Deshacer");
        }
        u.key(K::percent, ctrl | M::SHIFT_MASK);
        assert_eq!(
            u.book.borrow().get_cell_style(0, 2, 2).unwrap().num_fmt,
            "0%"
        );
        u.action("Deshacer");
        u.key(K::grave, ctrl);
        assert!(u.show_formulas.get());
        u.key(K::grave, ctrl);
        let prior_zoom = u.zoom_scale.value();
        u.key(K::equal, ctrl | M::ALT_MASK);
        assert_eq!(u.zoom.get(), (prior_zoom + 5.) / 100.);
        u.key(K::minus, ctrl | M::ALT_MASK);
        assert_eq!(u.zoom_scale.value(), prior_zoom);
        u.edit(Some("=A2"));
        u.inline.set_position(-1);
        assert!(commands::toggle_reference(&u.inline));
        assert_eq!(u.fx.text(), "=$A$2");
        u.action("Cancelar");
        u.select((3, 3), true);
        u.edit(Some("=A2"));
        u.fill_entry();
        assert_eq!(u.book.borrow().get_cell_content(0, 3, 3).unwrap(), "=B3");
        u.action("Deshacer");
        u.select((2, 2), false);
        u.key(K::Down, ctrl | M::SHIFT_MASK);
        assert_eq!(u.end.get(), (9, 2));
        assert!(u.spoken.borrow().contains("B2:B9"));
        u.key(K::F10, M::SHIFT_MASK);
        settle();
        let pop = find_widget::<gtk::Popover>(u.grid.upcast_ref(), |_| true).unwrap();
        assert!(gtk::prelude::WidgetExt::is_visible(&pop));
        pop.popdown();
        settle();
        u.key(K::_1, ctrl);
        settle();
        find_widget::<gtk::Popover>(u.grid.upcast_ref(), |_| true)
            .unwrap()
            .popdown();
        settle();
        u.key(K::F1, M::empty());
        settle();
        modal(&u).close();
        u.action("Idioma");
        settle();
        modal(&u).close();
        u.key(K::F11, M::SHIFT_MASK);
        assert_eq!(u.sheet.get(), 1);
        u.key(K::Page_Up, ctrl);
        assert_eq!(u.sheet.get(), 0);
        u.key(K::Page_Down, ctrl);
        assert_eq!(u.sheet.get(), 1);
        u.action("Deshacer");
        assert_eq!(u.sheet.get(), 0);
        u.select((10, 4), false);
        u.key(K::d, ctrl);
        assert_eq!(value(&u.book.borrow(), 0, 10, 4), "3");
        u.action("Deshacer");
        u.select((3, 7), false);
        u.key(K::Down, M::ALT_MASK);
        settle();
        find_widget::<gtk::Popover>(u.grid.upcast_ref(), |_| true)
            .unwrap()
            .popdown();
        settle();
    }
    u.book.borrow_mut().macros = Some(macros::sample());
    u.key(gtk::gdk::Key::F8, gtk::gdk::ModifierType::ALT_MASK);
    settle();
    let w = modal(&u);
    assert!(
        find_widget::<gtk::TextView>(w.upcast_ref(), |v| v.buffer().char_count() > 0
            && !v.is_editable())
        .is_some()
    );
    if std::env::var_os("SHEETS_MACRO_TEST").is_some() {
        let shot = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, w.width() as f64, w.height() as f64);
        w.renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png("macros.png")
            .unwrap();
    }
    let picker = find_widget::<gtk::DropDown>(w.upcast_ref(), |_| true).unwrap();
    picker.set_selected(1);
    settle();
    assert!(
        find_widget::<Label>(w.upcast_ref(), |l| l
            .text()
            .starts_with("Instrucciones   0"))
        .is_some()
    );
    w.close();
    u.book.borrow_mut().macros = None;
    settle();
    recovery::smoke(&app, &u, settle);
    u.book
        .borrow_mut()
        .set_user_input(u.sheet.get(), 80, 10, "=1/0")
        .unwrap();
    u.action("Revisar cálculos");
    settle();
    let d = modal(&u);
    let target = find_widget::<Button>(d.upcast_ref(), |b| {
        b.child()
            .and_downcast::<Label>()
            .is_some_and(|l| l.text().contains("!J80"))
    })
    .unwrap();
    target.emit_clicked();
    settle();
    assert_eq!(u.anchor.get(), (80, 10));
    u.allow_close.set(true);
    let t = build(&app, pivot::timeline::sample(), None);
    t.switch(1);
    settle();
    t.action("Escala de tiempo");
    settle();
    let w = modal(&t);
    let from = find_widget::<gtk::Scale>(w.upcast_ref(), |_| true).unwrap();
    assert_eq!(from.value(), 1.);
    from.set_value(3.);
    settle();
    assert!(find_widget::<Label>(w.upcast_ref(), |l| l.text().starts_with("3 ")).is_some());
    if let Some(path) = std::env::var_os("SHEETS_TIMELINE_SHOT") {
        let shot = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, w.width() as f64, w.height() as f64);
        w.renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png(path)
            .unwrap();
    }
    find_widget::<Button>(w.upcast_ref(), |b| {
        b.label().as_deref() == Some(tr("Fijar en la hoja"))
    })
    .unwrap()
    .emit_clicked();
    settle();
    assert_eq!(t.book.borrow().get_cell_content(1, 5, 2).unwrap(), "1344");
    let panel =
        find_widget::<Row>(t.win.upcast_ref(), |w| w.has_css_class("sheet-timeline")).unwrap();
    let graph = find_widget::<DrawingArea>(panel.upcast_ref(), |_| true).unwrap();
    // GTK may defer layout until the next frame on a busy display.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while graph.width() == 0 && std::time::Instant::now() < deadline {
        settle();
    }
    assert!(graph.width() > 0);
    if let Some(path) = std::env::var_os("SHEETS_FLOAT_SHOT") {
        let shot = gtk::WidgetPaintable::new(Some(&t.win));
        let snap = gtk::Snapshot::new();
        shot.snapshot(&snap, t.win.width() as f64, t.win.height() as f64);
        t.win
            .renderer()
            .unwrap()
            .render_texture(snap.to_node().unwrap(), None)
            .save_to_png(path)
            .unwrap();
    }
    let drag = graph
        .observe_controllers()
        .iter::<glib::Object>()
        .flatten()
        .find_map(|v| v.downcast::<gtk::GestureDrag>().ok())
        .unwrap();
    let x = graph.width() as f64;
    drag.emit_by_name::<()>("drag-begin", &[&(x * 0.2), &0.]);
    drag.emit_by_name::<()>("drag-end", &[&(x * 0.3), &0.]);
    settle();
    assert_eq!(t.book.borrow().get_cell_content(1, 5, 2).unwrap(), "2154");
    t.allow_close.set(true);
    t.page.close();
    u.page.close();
    assert!(OPEN.with_borrow(|v| v.is_empty()));
}

#[cfg(test)]
mod audit;

#[cfg(test)]
mod odf_editor_snapshot;
