mod access;
mod context;
mod format_bar;
mod i18n;
mod legacy;
mod picker;
mod shortcuts;
mod volume;
use i18n::tr;
mod editor;
mod files;
mod save_format;
mod odf;
mod input;
mod install;
mod layout;
mod model;
mod objects;
mod paste;
mod refs;
mod review;
mod revisions;
mod ribbon;
mod sample;
mod shapes;
mod spell;
mod styles;
mod table;
mod table_style;
mod templates;
mod studio;
mod word;
mod odt;
use editor::{Editor, State};
use gtk::{
    self, ApplicationWindow, Box as Row, Button, DrawingArea, Label, Orientation::*,
    ScrolledWindow, gdk, gio, glib, prelude::*,
};
use model::*;
use std::{
    cell::{Cell, RefCell},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};
const ID: &str = "io.github.exo273.HelionDocs";
const GAP: f64 = 24.;
thread_local! {static OPEN:RefCell<Vec<Rc<Ui>>>=const{RefCell::new(vec![])}}
fn data() -> PathBuf {
    glib::user_data_dir().join("helion-docs")
}
struct Ui {
    palette: format_bar::Palette,
    win: ApplicationWindow,
    page: Rc<helion_core::documents::Page>,
    untitled: String,
    e: RefCell<Editor>,
    area: access::Canvas,
    scroll: ScrolledWindow,
    rail: Row,
    outline: Row,
    show_outline: Cell<bool>,
    folded: RefCell<std::collections::HashSet<usize>>,
    side: ScrolledWindow,
    title: Label,
    status: Label,
    hint: Label,
    zoom: gtk::Scale,
    zoom_btn: Button,
    tools: Row,
    tabs: Row,
    path: RefCell<Option<PathBuf>>,
    original: Option<PathBuf>,
    backup: PathBuf,
    recovered: Cell<bool>,
    stamp: RefCell<Option<String>>,
    column: Cell<Option<f64>>,
    table_guide: Cell<Option<(bool, f64)>>,
    object_guide: Cell<Option<(f64, f64, f64, f64)>>,
    ruler: Cell<bool>,
    transfer: RefCell<Option<(State, bool)>>,
    jump_index: Cell<usize>,
    compose: Cell<Option<&'static str>>,
    last_format: Cell<Option<&'static str>>,
    extend: Cell<bool>,
    marks: Cell<bool>,
    rev: Cell<u64>,
    blink: Cell<bool>,
    im: gtk::IMMulticontext,
}
fn label(text: &str, style: &str) -> Label {
    Label::builder()
        .label(tr(text))
        .xalign(0.)
        .css_classes([style])
        .build()
}
fn button(u: &Rc<Ui>, text: &str, icon: &str, f: impl Fn(&Rc<Ui>) + 'static) -> Button {
    let b = if icon.is_empty() {
        Button::with_label(tr(text))
    } else {
        Button::from_icon_name(icon)
    };
    b.set_tooltip_text(Some(tr(text)));
    b.update_property(&[gtk::accessible::Property::Label(tr(text))]);
    b.add_css_class("flat");
    b.set_focus_on_click(false);
    let w = Rc::downgrade(u);
    b.connect_clicked(move |_| {
        if let Some(u) = w.upgrade() {
            f(&u)
        }
    });
    b
}
fn bar_scroll(b: &Row) -> ScrolledWindow {
    ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .hexpand(true)
        .child(b)
        .build()
}
impl Ui {
    fn error(&self, msg: &str) {
        gtk::AlertDialog::builder()
            .message("Helion Docs")
            .detail(tr(msg))
            .build()
            .show(Some(&self.win))
    }
    fn scale(&self) -> f64 {
        self.zoom.value() / 75.
    }
    fn left(&self, w: f64) -> f64 {
        ((self.area.width() as f64 - w * self.scale()) / 2.).max(GAP)
    }
    fn change(self: &Rc<Self>, typing: bool, f: impl FnOnce(&mut State)) {
        self.column.set(None);
        if self.transfer.take().is_some() {
            self.hint.set_text("")
        }
        self.jump_index.set(0);
        self.extend.set(false);
        self.e.borrow_mut().change(typing, f);
        self.rev.set(self.rev.get() + 1);
        self.sync(true)
    }
    fn go(self: &Rc<Self>, i: usize, extend: bool) {
        self.column.set(None);
        self.e.borrow_mut().go(i, extend);
        self.sync(false)
    }
    fn paint(
        &self,
        snapshot: &gtk::Snapshot,
        w: i32,
        pages: &mut std::collections::HashMap<usize, gtk::gsk::RenderNode>,
    ) {
        use gtk::graphene::Rect;
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        // GTK snapshots the entire drawing area. Keep only the viewport plus a margin.
        let adj = self.scroll.vadjustment();
        let margin = adj.page_size() * 0.5 + 32.;
        let top = (adj.value() - margin).max(0.);
        let bottom = adj.value() + adj.page_size() + margin;
        let range = b.at_y(top, k)..=b.at_y(bottom, k);
        pages.retain(|n, _| range.contains(n));
        let sel = e.now.selection();
        let cursor =
            (self.blink.get() && self.area.has_focus() && sel.is_empty()).then_some(e.now.pos);
        for n in range {
            let width = b.paper(n).w * k;
            let h = b.paper(n).h * k;
            let x = ((w as f64 - width) / 2.).max(GAP);
            let y = b.origin(n, k);
            let pad = 12. * k + 8.;
            let bounds = Rect::new(
                (x - pad) as f32,
                (y - pad) as f32,
                (width + 2. * pad) as f32,
                (h + 2. * pad) as f32,
            );
            let node = pages.entry(n).or_insert_with(|| {
                let page = gtk::Snapshot::new();
                {
                    let c = &page.append_cairo(&bounds);
                    for a in 1..=5 {
                        let a = a as f64;
                        c.set_source_rgba(0., 0., 0., 0.035);
                        c.rectangle(x - a, y - a + 2., width + 2. * a, h + 2. * a);
                        let _ = c.fill();
                    }
                    let _ = c.save();
                    c.translate(x, y);
                    c.scale(k, k);
                    b.paint(c, &e.now.doc, n, 0..0, None);
                    b.revision_marks(c, &e.now.doc.review, n);
                    b.guides(c, &e.now.doc, n, self.ruler.get(), self.marks.get());
                    let _ = c.restore();
                }
                page.to_node().unwrap()
            });
            snapshot.append_node(&*node);
            if sel.is_empty() && cursor.is_none_or(|pos| b.lines[b.index(pos)].page != n) {
                continue;
            }
            let c = &snapshot.append_cairo(&bounds);
            c.translate(x, y);
            c.scale(k, k);
            b.overlay(c, n, sel.clone(), cursor);
            for f in b
                .frames(n)
                .filter(|f| sel.start == f.at && sel.end == f.at + 3)
            {
                c.set_source_rgb(0.14, 0.45, 0.91);
                c.set_line_width(1.4 / k);
                c.rectangle(f.x, f.y, f.w, f.h);
                let _ = c.stroke();
                for (a, b) in f.corners() {
                    c.rectangle(a - 4. / k, b - 4. / k, 8. / k, 8. / k);
                    c.set_source_rgb(1., 1., 1.);
                    let _ = c.fill_preserve();
                    c.set_source_rgb(0.14, 0.45, 0.91);
                    let _ = c.stroke();
                }
            }
        }
        if self.object_guide.get().is_none() && self.table_guide.get().is_none() {
            return;
        }
        let c = &snapshot.append_cairo(&Rect::new(0., top as f32, w as f32, (bottom - top) as f32));
        if let Some((x, y, w, h)) = self.object_guide.get() {
            c.set_source_rgba(0.12, 0.44, 0.98, 0.75);
            c.rectangle(x, y, w, h);
            c.set_line_width(1.5);
            let _ = c.stroke();
        }
        if let Some((vertical, pos)) = self.table_guide.get() {
            c.set_source_rgba(0.17, 0.48, 0.96, 0.85);
            if vertical {
                c.rectangle(pos, top, 1.5, bottom - top)
            } else {
                c.rectangle(0., pos, w as f64, 1.5)
            }
            let _ = c.fill();
        }
    }
    fn sync(self: &Rc<Self>, changed: bool) {
        let e = self.e.borrow();
        let b = &e.book;
        let page = e.page();
        if changed {
            self.area.invalidate_pages();
        }
        self.area.sync_text(&e);
        let k = self.scale();
        let d = &e.now.doc;
        self.area
            .set_content_width((b.width() * k + 2. * GAP).ceil() as i32);
        self.area
            .set_content_height(b.origin(b.len(), k).ceil() as i32);
        let path = self.path.borrow();
        let name = path
            .as_ref()
            .or(self.original.as_ref())
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or(&self.untitled);
        let dirty = if e.dirty() || self.recovered.get() {
            "•  "
        } else {
            ""
        };
        let caption = format!("{dirty}{name}   ·   Helion Docs");
        if self.title.text().as_str() != caption {
            self.title.set_text(&caption);
            self.page.caption(name, !dirty.is_empty(), "Helion Docs");
        }
        drop(path);
        self.status.set_text(&format!(
            "{} {} {} {}    ·    {} {}    ·    {} {}    ·    {}",
            tr("Página"),
            page + 1,
            tr("de"),
            b.len(),
            tr("Sección"),
            1 + d.paras[..=d.index(e.now.pos)]
                .iter()
                .filter(|p| p.section.is_some())
                .count(),
            d.words(),
            tr("palabras"),
            tr(b.paper(page).name())
        ));
        if d.review.track || !d.review.empty() {
            let n = d.review.comments.iter().filter(|t| !t.resolved).count();
            self.status.set_text(&format!(
                "{}    ·    {}{} {} · {} {}",
                self.status.text(),
                if d.review.track {
                    format!("● {} · ", tr("Seguimiento activo"))
                } else {
                    String::new()
                },
                d.review.changes.len(),
                tr("cambios"),
                n,
                tr("abiertos")
            ))
        }
        self.zoom_btn
            .set_label(&format!("{:.0} %", self.zoom.value()));
        self.blink.set(true);
        self.area.queue_draw();
        let mut next = self.rail.first_child();
        for n in 0..b.len() {
            let row = if let Some(r) = next.take() {
                next = r.next_sibling();
                r
            } else {
                let a = DrawingArea::builder().content_width(132).build();
                let w = Rc::downgrade(self);
                a.set_draw_func(move |_, c, width, _| {
                    if let Some(u) = w.upgrade() {
                        let e = u.e.borrow();
                        if n < e.book.len() {
                            let k = width as f64 / e.book.paper(n).w;
                            c.scale(k, k);
                            e.book.paint(c, &e.now.doc, n, 0..0, None)
                        }
                    }
                });
                let b = button(self, &format!("{} {}", tr("Página"), n + 1), "", move |u| {
                    let pos = u.e.borrow().book.start(n);
                    if n > 0 && pos == 0 {
                        let step = u.e.borrow().book.origin(n, u.scale()) - GAP;
                        u.scroll.vadjustment().set_value(step);
                        return;
                    }
                    u.area.grab_focus();
                    u.go(pos, false);
                    let step = u.e.borrow().book.origin(n, u.scale()) - GAP;
                    u.scroll.vadjustment().set_value(step)
                });
                let r = Row::new(Vertical, 4);
                r.append(&a);
                let no = Label::new(Some(&(n + 1).to_string()));
                no.add_css_class("caption");
                r.append(&no);
                b.set_child(Some(&r));
                b.add_css_class("thumb");
                b.update_property(&[gtk::accessible::Property::Label(&format!(
                    "{} {}",
                    tr("Página"),
                    n + 1
                ))]);
                self.rail.append(&b);
                b.upcast()
            };
            if n == page {
                row.add_css_class("active")
            } else {
                row.remove_css_class("active")
            }
            let a = row.first_child().unwrap().first_child().unwrap();
            a.set_size_request(132, (132. * b.paper(n).h / b.paper(n).w).round() as i32);
            if changed && n >= b.dirty_from {
                a.queue_draw()
            }
        }
        while let Some(r) = next {
            next = r.next_sibling();
            self.rail.remove(&r)
        }
        if changed && self.show_outline.get() {
            self.populate_outline(&e.now.doc)
        }
        self.update_format(&e);
        let line = &b.lines[b.index(e.now.pos)];
        let (cx, cy, cw, ch) = line.caret(e.now.pos);
        let x = self.left(b.paper(page).w) + cx * k;
        let y = b.origin(page, k) + cy * k;
        self.im.set_cursor_location(&gdk::Rectangle::new(
            x as i32,
            y as i32,
            (cw * k).max(2.) as i32,
            (ch * k).max(2.) as i32,
        ));
        let w = Rc::downgrade(self);
        let lh = ch * k;
        glib::idle_add_local_once(move || {
            if let Some(u) = w.upgrade() {
                for (adj, a, z) in [
                    (u.scroll.vadjustment(), y - 20., y + lh + 24.),
                    (u.scroll.hadjustment(), x - 24., x + 24.),
                ] {
                    if adj.page_size() > 0. {
                        adj.clamp_page(a, z)
                    }
                }
            }
        });
    }
}
fn build(app: &adw::Application, doc: Doc, source: Option<PathBuf>) -> Rc<Ui> {
    build_with_backup(app, doc, source, None)
}
fn build_with_backup(
    app: &adw::Application,
    doc: Doc,
    source: Option<PathBuf>,
    draft: Option<PathBuf>,
) -> Rc<Ui> {
    let root = Row::new(Vertical, 0);
    let bar = gtk::HeaderBar::new();
    bar.add_css_class("flat");
    let page = helion_core::documents::Page::new(
        app,
        || {
            ApplicationWindow::builder()
                .application(app)
                .title("Helion Docs")
                .default_width(1290)
                .default_height(880)
                .icon_name(ID)
                .build()
        },
        &root,
        &bar,
        "x-office-document-symbolic",
        tr("Nuevo"),
        {
            let app = app.clone();
            move || {
                build(&app, Doc::default(), None);
            }
        },
    );
    let win = page.window();
    let area: access::Canvas = glib::Object::builder()
        .property("focusable", true)
        .property("hexpand", true)
        .property("vexpand", true)
        .build();
    area.set_cursor_from_name(Some("text"));
    let scroll = ScrolledWindow::builder()
        .child(&area)
        .hexpand(true)
        .vexpand(true)
        .build();
    scroll.add_css_class("desk");
    let rail = Row::new(Vertical, 8);
    rail.add_css_class("rail");
    let side = ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&rail)
        .build();
    let zoom = gtk::Scale::with_range(Horizontal, 30., 250., 5.);
    zoom.set_value(100.);
    zoom.set_width_request(164);
    let u = Rc::new(Ui {
        palette: Default::default(),
        win: win.clone(),
        untitled: page.untitled(tr("Sin título")),
        page,
        e: RefCell::new(Editor::new(doc)),
        area,
        scroll,
        rail,
        outline: Row::new(Vertical, 3),
        show_outline: Cell::new(false),
        folded: Default::default(),
        side,
        title: label("", "heading"),
        hint: label("", "dim-label"),
        status: label("", "dim-label"),
        zoom,
        zoom_btn: Button::with_label("100 %"),
        tabs: Row::new(Horizontal, 2),
        tools: Row::new(Horizontal, 3),
        path: Default::default(),
        recovered: Cell::new(draft.is_some()),
        stamp: Default::default(),
        column: Cell::new(None),
        table_guide: Cell::new(None),
        object_guide: Cell::new(None),
        ruler: Cell::new(false),
        transfer: RefCell::new(None),
        jump_index: Cell::new(0),
        compose: Cell::new(None),
        last_format: Cell::new(None),
        extend: Cell::new(false),
        marks: Cell::new(false),
        original: source,
        backup: draft.unwrap_or_else(|| {
            data()
                .join("recovery")
                .join(format!("{}.docx", glib::uuid_string_random()))
        }),
        rev: Cell::new(0),
        blink: Cell::new(true),
        im: gtk::IMMulticontext::new(),
    });
    let logo = if gtk::IconTheme::for_display(&gtk::prelude::WidgetExt::display(&win)).has_icon(ID)
    {
        gtk::Image::from_icon_name(ID)
    } else {
        gtk::Image::from_gicon(&gio::BytesIcon::new(&glib::Bytes::from_static(
            include_bytes!("../helion-docs-sticker.svg"),
        )))
    };
    logo.set_pixel_size(30);
    let launch_app = app.clone();
    let logo = helion_core::home::logo(&logo, move || welcome(&launch_app));
    bar.pack_start(&logo);
    u.title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    u.title.set_max_width_chars(40);
    u.title
        .set_tooltip_text(Some(concat!("Helion Docs ", env!("CARGO_PKG_VERSION"))));
    bar.set_title_widget(Some(&u.title));
    for (key, ic) in [
        ("Nuevo", "document-new-symbolic"),
        ("Abrir", "document-open-symbolic"),
        ("Guardar", "document-save-symbolic"),
        ("Deshacer", "edit-undo-symbolic"),
        ("Rehacer", "edit-redo-symbolic"),
    ] {
        bar.pack_start(&u.action(key, ic))
    }
    let save_as = u.action("Guardar como", "");
    save_as.remove_css_class("flat");
    save_as.add_css_class("suggested-action");
    bar.pack_end(&save_as);
    let compact = Cell::new(false);
    let weak = u.win.downgrade();
    u.area.connect_resize(move |_, _, _| {
        let Some(window) = weak.upgrade() else { return };
        let small = window.width() < 860;
        if compact.replace(small) != small {
            let save_as = save_as.clone();
            glib::idle_add_local_once(move || {
                if small {
                    save_as.set_icon_name("document-save-as-symbolic");
                } else {
                    save_as.set_label(tr("Guardar como"));
                }
            });
        }
    });
    bar.pack_end(&u.action("Buscar", "system-search-symbolic"));
    bar.pack_end(&u.action("Páginas", "sidebar-show-symbolic"));
    u.ribbon(&root);
    let body = Row::new(Horizontal, 0);
    body.append(&u.side);
    body.append(&u.scroll);
    let path = Rc::downgrade(&u);
    let read = Rc::downgrade(&u);
    let edit = Rc::downgrade(&u);
    let reset_core = helion_core::panel::attach(
        &win,
        &bar,
        &body,
        helion_core::panel::Document {
            path: Box::new(move || path.upgrade().and_then(|u| u.path.borrow().clone())),

            text: Box::new(move || {
                read.upgrade()
                    .map(|u| u.e.borrow().now.doc.text.clone())
                    .unwrap_or_default()
            }),
            insert: Box::new(move |s| {
                if let Some(u) = edit.upgrade() {
                    u.change(false, |e| {
                        e.go(e.pos, false);
                        e.paste_text(s)
                    });
                    u.area.grab_focus();
                }
            }),
            insert_label: "Insertar en el cursor",
        },
    );
    drop(reset_core);

    root.append(&body);
    let foot = Row::new(Horizontal, 14);
    foot.add_css_class("foot");
    u.status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    u.status.set_max_width_chars(86);
    u.zoom
        .update_property(&[gtk::accessible::Property::Label(tr("Zoom"))]);
    foot.append(&u.status);
    u.hint.set_hexpand(true);
    u.hint.set_ellipsize(gtk::pango::EllipsizeMode::End);
    foot.append(&u.hint);
    u.zoom_btn.add_css_class("flat");
    let z = u.zoom.clone();
    u.zoom_btn.connect_clicked(move |_| z.set_value(100.));
    foot.append(&u.zoom_btn);
    foot.append(&u.zoom);
    root.append(&foot);
    let weak = Rc::downgrade(&u);
    u.zoom.connect_value_changed(move |_| {
        if let Some(u) = weak.upgrade() {
            u.sync(false)
        }
    });
    u.area.bind_view(&u);
    u.input();
    u.protect();
    u.sync(true);
    if u.original.is_some() {
        u.hint
            .set_text(tr("Original protegido · Guarda una copia para conservar los cambios"))
    }
    OPEN.with_borrow_mut(|v| v.push(u.clone()));
    u.page.present();
    u.area.grab_focus();
    u.notice();
    thread_local! {static FIRST:Cell<bool>=const{Cell::new(true)}}
    if FIRST.with(|v| v.replace(false)) {
        u.drafts();
    }
    u
}
mod welcome;
use welcome::welcome;
mod headless;
fn main() {
    headless::author();
    helion_core::cli::dispatch("docs", "DOCX, ODT, PDF, TXT", headless::run);
    if std::env::args_os().nth(1).is_some_and(|a| a == "--mcp") {
        helion_core::localize(tr);
        helion_core::mcp::desktop(
            "docs",
            "io.github.exo273.HelionDocs",
            env!("CARGO_PKG_VERSION"),
        );
        return;
    }
    legacy::connect();
    i18n::configure();
    helion_core::updates::register("Docs", env!("CARGO_PKG_VERSION"));
    helion_core::appearance::register(
        "io.github.exo273.HelionDocs",
        include_bytes!("../helion-docs.svg"),
        include_bytes!("../helion-docs-sticker.svg"),
    );
    if std::env::args_os().nth(1).is_some_and(|a| a == "--install") {
        if let Err(e) = install::run() {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    if std::env::args_os().nth(1).is_some_and(|a| a == "--version") {
        println!("Helion Docs {}", env!("CARGO_PKG_VERSION"));
        return;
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
        if let Ok(t) = fs::read_to_string(data().join("theme")) {
            ribbon::theme(&t)
        }
    });
    app.connect_activate(|app| {
        if helion_core::home::enabled() && !files::pending_drafts() {
            welcome(app);
            return;
        }
        build(app, Doc::default(), None);
    });
    app.connect_open(|app, files, _| {
        for f in files {
            if let Some(p) = f.path() {
                files::load(app, p)
            }
        }
    });
    app.run();
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod odf_editor_snapshot;
