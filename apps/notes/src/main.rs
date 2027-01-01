mod i18n;
mod legacy;
mod spaces;
mod spell;
use crate::i18n::tr;
mod agents;
mod blocks;
mod cards;
mod cloud;
mod code;
mod collection;
mod cover;
mod decor;
mod design;
mod diagram;
mod editor;
mod export;
mod gutter;
mod inspector;
mod library;
mod lists;
mod mcp;
mod model;
mod navigation;
mod providers;
mod quick;
mod studio;
mod study;
mod table;
mod tree;
mod versions;
use gtk::{
    ApplicationWindow, Box as Row, Button, Entry, Label, Orientation::*, ScrolledWindow, TextView,
    gdk, gio, glib, prelude::*,
};
use model::{Library, Page};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};
const ID: &str = "io.github.exo273.HelionNotes";
fn label(s: &str, css: &str) -> Label {
    let l = Label::new(Some(s));
    l.set_xalign(0.);
    l.add_css_class(css);
    l
}
fn icon(name: &str, hint: &str) -> Button {
    Button::builder()
        .icon_name(name)
        .tooltip_text(hint)
        .css_classes(["flat"])
        .focus_on_click(false)
        .build()
}
fn item(sym: &str, title: &str) -> Button {
    let row = Row::new(Horizontal, 10);
    row.append(&gtk::Image::from_icon_name(sym));
    let l = Label::new(Some(title));
    l.set_xalign(0.);
    l.set_hexpand(true);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(17);
    row.append(&l);
    Button::builder()
        .child(&row)
        .css_classes(["flat"])
        .focus_on_click(false)
        .build()
}
fn scroll(w: &impl IsA<gtk::Widget>) -> ScrolledWindow {
    ScrolledWindow::builder()
        .child(w)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build()
}
fn svg(data: &'static [u8]) -> gdk::Texture {
    // A missing SVG helper must not prevent access to the notebook library.
    gdk::Texture::from_bytes(&glib::Bytes::from_static(data)).unwrap_or_else(|_| {
        gdk::MemoryTexture::new(
            1,
            1,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_static(&[120, 89, 193, 255]),
            4,
        )
        .upcast()
    })
}
struct Ui {
    versions: versions::State,
    tabs: navigation::Tabs,
    cloud: cloud::State,
    panels: gtk::Stack,
    active_table: RefCell<std::rc::Weak<table::Table>>,
    cell_label: Label,
    live: RefCell<Vec<blocks::Live>>,
    history: RefCell<blocks::History>,
    children: Row,
    outline: Row,
    library_pane: ScrolledWindow,
    up: Button,
    design: design::Design,
    home: Row,
    grid: gtk::FlowBox,
    heading: Label,
    blank: Label,
    space: gtk::MenuButton,
    inspector: ScrolledWindow,
    actions: Vec<Button>,
    stats: Label,
    clamp: adw::Clamp,
    move_to: gtk::MenuButton,
    hidden: Cell<bool>,
    lib: RefCell<Library>,
    file: PathBuf,
    title: Entry,
    view: TextView,
    folder: Entry,
    list: Row,
    query: gtk::SearchEntry,
    cover: cover::Cover,
    crumb: Label,
    status: Label,
    star: Button,
    trash: Button,
    nav: Vec<Button>,
    mode: Cell<usize>,
    dirty: Cell<bool>,
    loading: Cell<bool>,
    paper: ScrolledWindow,
    folder_list: Row,
    filter: RefCell<String>,
}
impl Ui {
    fn current(&self) -> Page {
        let l = self.lib.borrow();
        l.pages[l.current].clone()
    }
    fn change(&self, f: impl FnOnce(&mut Page)) {
        let mut l = self.lib.borrow_mut();
        let i = l.current;
        f(&mut l.pages[i]);
        self.dirty.set(true);
    }
    fn sync(&self) {
        let p = self.current();
        self.star.set_icon_name(if p.favorite {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        });
        self.trash.set_icon_name(if p.trash {
            "edit-undo-symbolic"
        } else {
            "user-trash-symbolic"
        });
        self.trash.set_tooltip_text(Some(if p.trash {
            tr("Restaurar página")
        } else {
            tr("Mover a la papelera")
        }));
        self.crumb.set_text(&format!(
            "{}   /   {}",
            if p.trash {
                tr("Papelera")
            } else if p.folder.is_empty() {
                tr("Documentos")
            } else {
                &p.folder
            },
            p.name()
        ));
        if let Some(j) = self.lib.borrow().visible_parent(self.lib.borrow().current) {
            let parent = self.lib.borrow().pages[j].name().to_owned();
            self.crumb
                .set_text(&format!("{}   /   {}", parent, p.name()));
        }
        self.cover.set_visible(p.cover);
        cover::sync(self, &p);
        self.decorate(&p);
    }
    fn save(&self) -> bool {
        if !self.dirty.get() {
            return true;
        }
        self.change(|p| {
            p.title = self.title.text().into();
            if p.folder != self.folder.text().trim() {
                p.pinned_cover = false;
            }
            p.folder = self.folder.text().trim().to_owned();
            self.capture_body(p);
        });
        if !self.loading.get() {
            self.lib.borrow_mut().touch();
            self.lib.borrow_mut().align_children();
        }
        self.sync();
        self.persist()
    }
    fn persist(&self) -> bool {
        let outcome = {
            let mut lib = self.lib.borrow_mut();
            versions::identify(&mut lib);
            self.versions.persist(&lib, &self.file)
        };
        match outcome {
            Ok(()) => {
                self.cloud.saved(self.lib.borrow().active);
                self.dirty.set(false);
                let count = self.current().text.split_whitespace().count();
                self.status.set_text(&format!(
                    "{}  ·  {} {}",
                    tr("Guardado"),
                    count,
                    if count == 1 {
                        tr("palabra")
                    } else {
                        tr("palabras")
                    }
                ));
                true
            }
            Err(e) => {
                self.status.set_text(tr("Error al guardar"));
                self.status.set_tooltip_text(Some(&e.to_string()));
                false
            }
        }
    }
    fn load(self: &Rc<Self>) {
        self.leave_table();
        let position = self.tabs.enter(self);
        self.loading.set(true);
        let p = self.current();
        self.editing(true);
        self.cover.load(&p);
        self.title.set_text(&p.title);
        self.folder.set_text(&p.folder);
        let b = self.view.buffer();
        b.set_enable_undo(false);
        self.restore_body(&p);
        if let Some((offset, history)) = position {
            self.history.replace(history);
            b.place_cursor(&b.iter_at_offset(offset.min(b.char_count())));
        }
        self.paper.vadjustment().set_value(0.);
        self.loading.set(false);
        self.dirty.set(false);
        self.sync();
        self.persist();
        self.refresh();
    }
    fn create(self: &Rc<Self>) {
        if !self.save() {
            return;
        }
        let mut p = Page {
            space: self.lib.borrow().active,
            cover: true,
            landscape: self.lib.borrow().pages.len() % 4,
            modified: glib::real_time(),
            ..Default::default()
        };
        if self.mode.get() == 5 {
            p.folder = self.filter.borrow().clone()
        } else {
            self.mode.set(0)
        }
        self.query.set_text("");
        {
            let mut lib = self.lib.borrow_mut();
            lib.current = lib.pages.len();
            lib.pages.push(p);
        }
        self.load();
        self.title.grab_focus();
    }
    fn format(&self, k: &str) {
        if self.home.property::<bool>("visible") {
            return;
        }
        self.checkpoint(true);
        editor::format(&self.view.buffer(), k);
        self.dirty.set(true);
        self.view.grab_focus();
    }
}
fn bind(btn: &Button, ui: &Rc<Ui>, f: impl Fn(&Rc<Ui>) + 'static) {
    let weak = Rc::downgrade(ui);
    btn.connect_clicked(move |_| {
        if let Some(u) = weak.upgrade() {
            f(&u)
        }
    });
}
fn examples() -> bool {
    std::env::var("HELION_EJEMPLOS").as_deref() == Ok("1")
}
fn library_path(root: PathBuf, demo: bool) -> PathBuf {
    let data = root.join("helion-notes");
    if demo {
        data.join("ejemplos/documentos.json")
    } else {
        data.join("documentos.json")
    }
}
#[test]
fn independent_libraries() {
    let root = PathBuf::from("/data");
    assert_eq!(
        library_path(root.clone(), false),
        root.join("helion-notes/documentos.json")
    );
    assert_eq!(
        library_path(root.clone(), true),
        root.join("helion-notes/ejemplos/documentos.json")
    );
}
fn build(app: &adw::Application) {
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    let root = if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
        std::env::temp_dir().join(format!("helion-preview-{}", std::process::id()))
    } else {
        glib::user_data_dir()
    };
    let file = library_path(root, examples());
    let loaded = Library::load(&file);
    if versions::offer_recovery(app, &file, loaded.is_err()) {
        return;
    }
    let mut lib = match loaded {
        Ok(_) if examples() && !file.exists() => {
            serde_json::from_str(include_str!("../engines/samples.json"))
                .unwrap_or_else(|_| panic!("{}", tr("Ejemplos")))
        }
        Ok(l) => l,
        Err(e) => {
            let win = ApplicationWindow::builder()
                .application(app)
                .title("Helion Notes")
                .build();
            win.set_child(Some(&Label::new(Some(&format!(
                "{} {}\n{e}",
                tr("No se pudo abrir"),
                file.display()
            )))));
            win.present();
            return;
        }
    };
    if !examples() {
        lib.localize_starter();
    }
    versions::identify(&mut lib);
    design::appearance(lib.appearance);
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let win = ApplicationWindow::builder()
        .application(app)
        .title("Helion Notes")
        .icon_name(ID)
        .default_width(1320)
        .default_height(810)
        .css_classes(["helion-notes"])
        .build();
    let bar = gtk::HeaderBar::new();
    win.set_titlebar(Some(&bar));
    let back = icon("go-home-symbolic", tr("Inicio · Ctrl+H"));
    bar.pack_start(&back);
    let up = icon("go-up-symbolic", tr("Volver a la página superior · Alt+↑"));
    bar.pack_start(&up);
    let appearance = gtk::DropDown::from_strings(&[tr("Sistema"), tr("Claro"), tr("Oscuro")]);
    appearance.set_selected(lib.appearance.min(2));
    appearance.set_tooltip_text(Some(tr("Apariencia de Helion")));
    appearance.add_css_class("flat");

    let left = icon("sidebar-show-symbolic", tr("Biblioteca · Ctrl+L"));
    let right = icon("sidebar-show-right-symbolic", tr("Formato · Ctrl+R"));
    let star = icon("non-starred-symbolic", tr("Favorito"));
    let trash = icon("user-trash-symbolic", tr("Mover a la papelera"));
    let undo = icon("edit-undo-symbolic", tr("Deshacer texto"));
    let redo = icon("edit-redo-symbolic", tr("Rehacer texto"));
    let export = gtk::MenuButton::builder()
        .icon_name("document-save-as-symbolic")
        .tooltip_text(tr("Exportar página"))
        .css_classes(["flat"])
        .build();
    let pop = gtk::Popover::new();
    let menu = Row::new(Vertical, 3);
    let pdf = item("x-office-document-symbolic", tr("Exportar a PDF"));
    let html = item("text-html-symbolic", tr("Exportar a HTML"));
    menu.append(&pdf);
    menu.append(&html);
    pop.set_child(Some(&menu));
    export.set_popover(Some(&pop));
    bar.pack_end(&export);
    let status = label("", "subdued");
    let crumb = label("", "crumb");
    crumb.set_ellipsize(gtk::pango::EllipsizeMode::End);
    crumb.set_max_width_chars(30);
    bar.set_title_widget(Some(&crumb));
    for b in [&left, &undo, &redo] {
        bar.pack_start(b)
    }
    for b in [&right, &trash, &star] {
        bar.pack_end(b)
    }
    bar.pack_end(&status);
    let row = Row::new(Horizontal, 0);
    let shell = Row::new(Vertical, 0);
    let tabs = navigation::Tabs::new();
    shell.append(&tabs.bar);
    row.set_vexpand(true);
    shell.append(&row);
    win.set_child(Some(&shell));
    let rail = Row::new(Vertical, 9);
    rail.set_hexpand(false);
    rail.set_width_request(214);
    rail.add_css_class("rail");
    row.append(&rail);
    let brand = Row::new(Horizontal, 9);
    let logo =
        gtk::Image::from_paintable(Some(&svg(include_bytes!("../helion-notes-sticker.svg"))));
    helion_core::appearance::bind(&logo);
    logo.set_pixel_size(35);
    brand.append(&logo);
    brand.append(&label("Helion", "brand"));
    rail.append(&brand);
    let space = gtk::MenuButton::builder()
        .label(tr("Mi espacio"))
        .css_classes(["space"])
        .build();
    rail.append(&space);
    let addspace = item("list-add-symbolic", tr("Nuevo espacio"));
    let create = item("list-add-symbolic", tr("Nueva página"));
    create.add_css_class("create");
    create.remove_css_class("flat");
    rail.append(&create);
    let query = gtk::SearchEntry::builder()
        .placeholder_text(tr("Buscar en tus notas"))
        .build();
    rail.append(&query);
    let nav = vec![
        item("view-app-grid-symbolic", tr("Documentos")),
        item("starred-symbolic", tr("Favoritos")),
        item("user-trash-symbolic", tr("Papelera")),
        item("folder-symbolic", tr("Cuadernos")),
        item("checkbox-checked-symbolic", tr("Tareas")),
    ];
    for n in &nav {
        rail.append(n)
    }
    rail.append(&addspace);
    let cloud = item("folder-remote-symbolic", "Nextcloud");

    let study_button = item("accessories-dictionary-symbolic", tr("Estudiar"));
    rail.append(&study_button);
    let chat = item("user-available-symbolic", tr("Chat y agentes"));
    rail.append(&chat);
    let library = Row::new(Vertical, 4);
    let folder_list = Row::new(Vertical, 3);
    library.append(&folder_list);
    library.append(&label(tr("Documentos"), "section"));
    let list = Row::new(Vertical, 2);
    library.append(&list);
    let library_pane = scroll(&library);
    rail.append(&library_pane);
    let outline = Row::new(Vertical, 3);
    let outline_scroll = scroll(&outline);
    rail.append(&outline_scroll);
    library_pane
        .bind_property("visible", &outline_scroll, "visible")
        .invert_boolean()
        .sync_create()
        .build();
    let page = Row::new(Vertical, 14);
    page.add_css_class("paper");
    let cover = cover::Cover::new(&Page::default());
    cover.set_height_request(132);
    cover.set_overflow(gtk::Overflow::Hidden);
    cover.add_css_class("cover");
    page.append(&cover);
    let title = Entry::builder()
        .placeholder_text(tr("Sin título"))
        .has_frame(false)
        .css_classes(["entrytitle"])
        .build();
    page.append(&title);
    let children = Row::new(Vertical, 8);
    page.append(&children);
    let view: TextView = glib::Object::new::<decor::PaperText>().upcast();
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.set_pixels_below_lines(5);
    view.set_pixels_inside_wrap(4);
    view.set_vexpand(true);
    view.set_bottom_margin(40);
    view.add_css_class("editor");
    editor::init(&view.buffer());
    let wrap = gtk::Overlay::new();
    wrap.set_child(Some(&view));
    wrap.set_vexpand(true);
    let area = gtk::Overlay::new();
    area.add_css_class("block-area");
    wrap.set_margin_start(26);
    area.set_child(Some(&wrap));
    page.append(&area);
    let clamp = adw::Clamp::builder()
        .maximum_size(848)
        .tightening_threshold(650)
        .child(&page)
        .build();
    let paper = scroll(&clamp);
    paper.add_css_class("canvas");
    paper.set_hexpand(true);
    row.append(&paper);
    let home = Row::new(Vertical, 18);
    home.set_hexpand(true);
    home.add_css_class("home");
    row.append(&home);
    let head = Row::new(Horizontal, 8);
    let heading = label(tr("Documentos"), "brand");
    heading.set_hexpand(true);
    heading.set_ellipsize(gtk::pango::EllipsizeMode::End);
    head.append(&heading);
    let newbook = item("folder-new-symbolic", tr("Nuevo cuaderno"));
    newbook.set_hexpand(false);
    head.append(&newbook);
    let tile = icon("view-grid-symbolic", tr("Portadas"));
    let lines = icon("view-list-symbolic", tr("Lista"));
    head.append(&tile);
    head.append(&lines);
    home.append(&head);
    let blank = label("", "subdued");
    home.append(&blank);
    let grid = gtk::FlowBox::builder()
        .homogeneous(true)
        .selection_mode(gtk::SelectionMode::None)
        .min_children_per_line(1)
        .max_children_per_line(6)
        .row_spacing(16)
        .column_spacing(16)
        .valign(gtk::Align::Start)
        .build();
    home.append(&scroll(&grid));

    let tools = Row::new(Vertical, 6);
    tools.set_width_request(304);
    tools.add_css_class("inspector");
    let inspector = scroll(&tools);
    inspector.set_hexpand(false);
    inspector.set_min_content_width(304);
    row.append(&inspector);
    let stats = label("", "subdued");
    let move_to = gtk::MenuButton::builder()
        .label(tr("Mover a otro espacio"))
        .build();
    let folder = Entry::builder()
        .placeholder_text(tr("Sin cuaderno"))
        .build();
    let u = Rc::new(Ui {
        versions: Default::default(),
        tabs,
        cloud: Default::default(),
        panels: gtk::Stack::builder().vhomogeneous(false).build(),
        active_table: Default::default(),
        cell_label: label(tr("Celda"), "section"),
        live: RefCell::new(vec![]),
        history: RefCell::default(),
        children,
        outline,
        library_pane,
        up,
        design: design::Design::new(),
        home,
        heading,
        blank,
        grid,
        space,
        inspector: inspector.clone(),
        stats,
        move_to,
        hidden: Cell::new(false),
        clamp,
        actions: vec![
            undo.clone(),
            redo.clone(),
            right.clone(),
            star.clone(),
            trash.clone(),
        ],
        lib: RefCell::new(lib),
        file,
        title,
        view,
        folder,
        list,
        query,
        cover,
        crumb,
        status,
        star,
        trash,
        nav,
        mode: Cell::new(0),
        dirty: Cell::new(false),
        loading: Cell::new(false),
        paper,
        folder_list,
        filter: RefCell::new(String::new()),
    });
    spell::wire(&u, &bar, &appearance, &cloud);
    bind(&u.up, &u, |u| u.ascend());
    let weak = Rc::downgrade(&u);
    appearance.connect_selected_notify(move |d| {
        if let Some(u) = weak.upgrade() {
            if !u.save() {
                return;
            }
            u.lib.borrow_mut().appearance = d.selected();
            design::appearance(d.selected());
            if u.paper.is_visible() {
                u.sync();
                u.refresh();
            }
            if !u.persist() {
                u.status.set_visible(true)
            }
        }
    });
    bind(&study_button, &u, cards::dialog);
    bind(&chat, &u, agents::dialog);

    cloud::watch(&u, &cloud);
    library::wire(&u, &back, &newbook, &addspace, &tile, &lines);
    let style = inspector::build(&u, &tools);
    cover::wire(&u);
    let banner = item("image-x-generic-symbolic", tr("Mostrar u ocultar portada"));
    banner.add_css_class("insert");
    style.append(&banner);
    bind(&banner, &u, |u| {
        u.change(|p| p.cover = !p.cover);
        u.sync()
    });
    let choose = item("folder-open-symbolic", tr("Elegir imagen"));
    choose.add_css_class("insert");
    style.append(&choose);
    let parent = win.downgrade();
    bind(&choose, &u, move |u| {
        let Some(w) = parent.upgrade() else { return };
        let filter = gtk::FileFilter::new();
        for t in ["image/png", "image/jpeg", "image/webp"] {
            filter.add_mime_type(t)
        }
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let dialog = gtk::FileDialog::builder()
            .title(tr("Elegir portada"))
            .filters(&filters)
            .modal(true)
            .build();
        let u = u.clone();
        dialog.open(Some(&w), gio::Cancellable::NONE, move |result| {
            let Some(path) = result.ok().and_then(|f| f.path()) else {
                return;
            };
            if gdk::Texture::from_filename(&path).is_ok() {
                u.change(|p| {
                    p.cover = true;
                    p.image = Some(path);
                    p.crop = Default::default();
                });
                u.cover.load(&u.current());
                u.sync();
            } else {
                u.status.set_text(tr("Imagen no válida"))
            }
        });
    });
    u.paper
        .bind_property("visible", &export, "visible")
        .sync_create()
        .build();
    for (button, is_pdf) in [(pdf, true), (html, false)] {
        let popup = pop.downgrade();
        bind(&button, &u, move |u| {
            if let Some(pop) = popup.upgrade() {
                pop.popdown()
            }
            export::choose(u, is_pdf)
        })
    }
    bind(&create, &u, |u| u.create());
    bind(&u.star, &u, |u| {
        u.change(|p| p.favorite = !p.favorite);
        u.save();
        u.refresh()
    });
    bind(&u.trash, &u, |u| {
        if !u.save() {
            return;
        }
        u.change(|p| p.trash = !p.trash);
        u.mode.set(0);
        u.query.set_text("");
        u.browse();
    });
    navigation::wire(&u, &bar);
    quick::wire(&u, &wrap);
    gutter::wire(&u, &area);
    blocks::wire(&u);
    lists::wire(&u);
    bind(&undo, &u, |u| u.travel(false));
    bind(&redo, &u, |u| u.travel(true));
    for (i, b) in u.nav.iter().enumerate() {
        bind(b, &u, move |u| {
            u.mode.set(i);
            u.query.set_text("");
            u.browse()
        })
    }
    {
        let (b, w) = (&left, rail.clone().upcast::<gtk::Widget>());
        b.connect_clicked(move |_| w.set_visible(!w.is_visible()));
    }
    bind(&right, &u, |u| u.toggle_tools());
    let weak = Rc::downgrade(&u);
    u.query.connect_search_changed(move |_| {
        if let Some(u) = weak.upgrade() {
            if u.query.text().is_empty() {
                u.refresh()
            } else {
                u.browse()
            }
        }
    });
    let weak = Rc::downgrade(&u);
    u.title.connect_activate(move |_| {
        if let Some(u) = weak.upgrade() {
            u.view.grab_focus();
        }
    });
    for field in [&u.title, &u.folder] {
        let weak = Rc::downgrade(&u);
        field.connect_changed(move |_| {
            if let Some(u) = weak.upgrade()
                && !u.loading.get()
            {
                u.dirty.set(true)
            }
        });
    }
    let weak = Rc::downgrade(&u);
    u.view.buffer().connect_changed(move |_| {
        if let Some(u) = weak.upgrade()
            && !u.loading.get()
        {
            u.dirty.set(true)
        }
    });
    let weak = Rc::downgrade(&u);
    u.view.buffer().connect_cursor_position_notify(move |_| {
        let Some(u) = weak.upgrade() else { return };
        if u.loading.get() || !u.view.is_focus() {
            return;
        }
        u.view.clone().add_tick_callback(move |_, _| {
            let b = u.view.buffer();
            let rect = u.view.iter_location(&b.iter_at_offset(b.cursor_position()));
            let point = gtk::graphene::Point::new(0., rect.y() as f32);
            if let Some(pt) = u.view.compute_point(&u.paper, &point) {
                let adj = u.paper.vadjustment();
                let y = pt.y() as f64;
                let excess = y + rect.height() as f64 + 16. - adj.page_size();
                if excess > 0. {
                    adj.set_value(adj.value() + excess)
                } else if y < 0. {
                    adj.set_value(adj.value() + y - 16.)
                }
            }
            glib::ControlFlow::Break
        });
    });
    let click = gtk::GestureClick::new();
    click.set_button(1);
    let weak = Rc::downgrade(&u);
    click.connect_pressed(move |_, _, x, y| {
        if let Some(u) = weak.upgrade() {
            let (x, y) =
                u.view
                    .window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
            if let Some(i) = u.view.iter_at_location(x, y) {
                editor::toggle(&u.view.buffer(), i);
            }
        }
    });
    u.view.add_controller(click);
    for (name, accel) in [
        ("new", "<Control>n"),
        ("up", "<Alt>Up"),
        ("home", "<Control>h"),
        ("left", "<Control>l"),
        ("right", "<Control>r"),
        ("search", "<Control>f"),
        ("palette", "<Control>k"),
        ("close-tab", "<Control>w"),
        ("next-tab", "<Control>Tab"),
        ("prev-tab", "<Control><Shift>Tab"),
        ("bold", "<Control>b"),
        ("italic", "<Control>i"),
        ("underline", "<Control>u"),
        ("save", "<Control>s"),
        ("pdf", "<Control>p"),
    ] {
        let a = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(&u);
        let l = rail.clone();

        a.connect_activate(move |_, _| {
            if let Some(u) = weak.upgrade() {
                match name {
                    "new" => u.create(),
                    "left" => l.set_visible(!l.is_visible()),
                    "right" => u.toggle_tools(),
                    "up" => u.ascend(),
                    "home" => u.browse(),
                    "palette" => navigation::palette(&u, None),
                    "close-tab" => u.close_current(),
                    "next-tab" => u.cycle_tab(1),
                    "prev-tab" => u.cycle_tab(-1),
                    "search" => {
                        l.set_visible(true);
                        u.query.grab_focus();
                    }
                    "pdf" => export::choose(&u, true),
                    "save" => {
                        u.save();
                    }
                    _ => u.format(name),
                }
            }
        });
        win.add_action(&a);
        app.set_accels_for_action(&format!("win.{name}"), &[accel]);
    }
    if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
        let b = u.view.buffer();
        let p = Page::welcome();
        editor::populate(&b, &p);
        let mut saved = Page::default();
        editor::capture(&b, &mut saved);
        assert_eq!(saved.text, p.text);
        assert_eq!(saved.styles.len(), p.styles.len());
        b.set_text("Día feliz 🪻");
        b.select_range(&b.start_iter(), &b.iter_at_offset(3));
        editor::format(&b, "bold");
        editor::format(&b, "task");
        assert_eq!(b.start_iter().char(), '☐');
        editor::toggle(&b, b.start_iter());
        editor::capture(&b, &mut saved);
        assert!(saved.text.starts_with('☑'));
        assert!(saved.html().contains("font-weight:bold"));
        editor::populate(&b, &saved);
        let mut copy = Page::default();
        editor::capture(&b, &mut copy);
        assert_eq!(saved.styles, copy.styles);
        assert_eq!(saved.text, copy.text);
    }
    if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
        lists::check(&u.view.buffer());
    }
    u.dirty.set(false);
    u.setup();
    #[cfg(debug_assertions)]
    if std::env::var_os("HELION_PREVIEW").is_some()
        && let Ok(mode) = std::env::var("HELION_DEMO")
    {
        quick::demo(&u, &mode);
    }
    if cfg!(debug_assertions)
        && std::env::var_os("HELION_PREVIEW").is_some()
        && std::env::var_os("HELION_PAINT").is_some()
    {
        u.load();
        let b = u.view.buffer();
        let select = |s: &str| {
            let t = b.text(&b.start_iter(), &b.end_iter(), true);
            let start = t[..t.find(s).unwrap()].chars().count() as i32;
            b.select_range(
                &b.iter_at_offset(start),
                &b.iter_at_offset(start + s.chars().count() as i32),
            );
        };
        if std::env::var_os("HELION_LIGHT").is_some() {
            appearance.set_selected(1);
        }
        select("ordenar ideas");
        for k in ["bold", "fg#51227c", "highlight", "bg#e9d5ff"] {
            u.format(k)
        }
        assert!(u.save());
        let page = u.current();
        assert!(page.html().contains("background:#e9d5ff;color:#51227c;"));
        assert!(!page.styles.iter().any(|x| x.0 == "highlight"));
        u.format("reset-mark");
        assert!(u.save());
        assert!(
            u.current()
                .html()
                .contains("font-weight:bold;color:#51227c;")
        );
        u.travel(false);
        assert!(u.save());
        assert_eq!(u.current().styles, page.styles);
        let file = Library::load(&u.file).unwrap();
        let fresh = gtk::TextBuffer::new(None);
        editor::init(&fresh);
        editor::populate(&fresh, &file.pages[file.current]);
        let mut saved = Page::default();
        editor::capture(&fresh, &mut saved);
        assert_eq!(saved.styles, page.styles);
        select("Ctrl + N");
        u.format("bg#ffe097");
        select("estas palabras");
        u.format("reset-ink");
        u.format("bg#99f6e4");
        select("sin distracciones");
        u.format("bg#204d86");
        b.place_cursor(&b.end_iter());
        assert!(u.save());
    }
    if cfg!(debug_assertions)
        && std::env::var_os("HELION_PREVIEW").is_some()
        && std::env::var_os("HELION_BLOCKS").is_some()
    {
        blocks::demo(&u);
    }
    if cfg!(debug_assertions)
        && std::env::var_os("HELION_PREVIEW").is_some()
        && std::env::var_os("HELION_TREE").is_some()
    {
        let root = u.lib.borrow().current;
        let card = u
            .children
            .last_child()
            .unwrap()
            .first_child()
            .unwrap()
            .downcast::<Button>()
            .unwrap();
        card.emit_clicked();
        assert!(u.current().card);
        u.ascend();
        assert_eq!(u.lib.borrow().current, root);
        u.children
            .first_child()
            .unwrap()
            .downcast::<Button>()
            .unwrap()
            .emit_clicked();
        assert_eq!(u.current().name(), "Itinerario");
        u.create_child(true);
        u.title.set_text("Día 2 · En el lago");
        u.change(|p| p.colors[1] = Some("#ff4222".into()));
        assert!(u.save());
        let saved = Library::load(&u.file).unwrap();
        assert!(saved.pages[saved.current].card);
        assert_eq!(
            saved.pages[saved.current].colors[1].as_deref(),
            Some("#ff4222")
        );
        u.ascend();
        u.ascend();
        assert_eq!(u.lib.borrow().current, root);
        let scheme = if std::env::var_os("HELION_LIGHT").is_some() {
            1
        } else {
            2
        };
        appearance.set_selected(scheme);
        assert_eq!(adw::StyleManager::default().is_dark(), scheme == 2);
        if scheme == 2 {
            u.change(|p| p.theme = 0);
            u.save();
        }
        u.refresh();
    }
    let weak = Rc::downgrade(&u);
    adw::StyleManager::default().connect_dark_notify(move |_| {
        if let Some(u) = weak.upgrade()
            && u.paper.is_visible()
        {
            u.sync();
            u.refresh()
        }
    });
    let weak = Rc::downgrade(&u);
    glib::timeout_add_local(Duration::from_millis(600), move || {
        let Some(u) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        blocks::resize(&u);
        if u.dirty.get() && u.save() {
            u.refresh()
        }
        glib::ControlFlow::Continue
    });
    #[cfg(debug_assertions)]
    if std::env::var_os("HELION_PREVIEW").is_some() && std::env::var_os("HELION_DECOR").is_some() {
        u.load();
        u.title.set_text("Diario de estudio");
        fn find(w: &gtk::Widget, name: &str) -> Option<Button> {
            if w.widget_name() == name {
                return w.clone().downcast().ok();
            }
            let mut child = w.first_child();
            while let Some(x) = child {
                if let Some(b) = find(&x, name) {
                    return Some(b);
                }
                child = x.next_sibling()
            }
            None
        }
        let button = |name: &str| find(u.inspector.upcast_ref(), name).unwrap();
        let focus = button("deco-focus");
        let b = u.view.buffer();
        b.set_text("Luz de tarde\nLa luz entra por el oeste. Probar la paleta cálida antes de mover la mesa.\n\nNotas de impresión\nReservar dos copias en papel mate para comparar los tonos de sombra.\n\nSiguiente prueba\nFotografiar la portada con luz natural y revisar el contraste de los títulos.\n\nEntrega · Viernes a las 16 h");
        for n in [0, 3, 6] {
            b.place_cursor(&b.iter_at_line(n).unwrap());
            u.format("h2")
        }
        for (n, k) in [
            (1, "focus:#a783f7"),
            (4, "fill:#4f9cf8"),
            (7, "frame:#22b48f"),
            (9, "line:#ea9949"),
        ] {
            b.place_cursor(&b.iter_at_line(n).unwrap());
            if n == 1 {
                focus.emit_clicked()
            } else {
                u.format(&format!("deco:{k}"))
            }
        }
        assert!(u.save());
        let saved = u.current();
        assert!(saved.html().contains("border-left:4px solid #a783f7"));
        u.format("deco:none");
        assert!(u.save());
        assert!(u.current().styles.len() < saved.styles.len());
        u.travel(false);
        assert!(u.save());
        assert_eq!(u.current().styles, saved.styles);
        u.load();
        b.select_range(&b.start_iter(), &b.end_iter());
        u.format("deco:color:#123456");
        assert!(u.save());
        let test = u.current();
        assert_eq!(
            test.styles
                .iter()
                .filter(|s| s.0.ends_with("#123456"))
                .count(),
            4
        );
        u.format("deco:color:default");
        assert!(u.save());
        assert_eq!(saved.styles, u.current().styles);
        b.place_cursor(&b.iter_at_line(4).unwrap());
        button("deco-fill").emit_clicked();
        let swatch = button("decoration-color-15");
        assert_eq!(
            swatch
                .ancestor(gtk::Stack::static_type())
                .and_downcast::<gtk::Stack>()
                .unwrap()
                .visible_child_name()
                .as_deref(),
            Some("Decoración")
        );
        swatch.emit_clicked();
        assert!(u.save());
        assert_eq!(decor::selected(&b).as_deref(), Some("deco:fill:#21b8ce"));
        if std::env::var_os("HELION_LIGHT").is_some() {
            appearance.set_selected(1);
            u.sync();
        }
    }
    let keep = u.clone();
    win.connect_close_request(move |_| {
        if keep.save() {
            glib::Propagation::Proceed
        } else {
            glib::Propagation::Stop
        }
    });
    win.present();
    #[cfg(test)]
    if std::env::var_os("HELION_PERF").is_some() {
        assert!(u.file.starts_with(std::env::temp_dir()));
        measure_large(&u);
        return;
    }
    #[cfg(debug_assertions)]
    if std::env::var_os("HELION_PREVIEW").is_some()
        && let Ok(path) = std::env::var("HELION_PDF")
    {
        export::demo(win, u.current(), path);
        return;
    }
    #[cfg(debug_assertions)]
    if std::env::var_os("HELION_PREVIEW").is_some()
        && std::env::var_os("HELION_TEST_SYNC").is_some()
    {
        cloud::test_watch(u, win);
        return;
    }
    if cfg!(debug_assertions)
        && std::env::var_os("HELION_PREVIEW").is_some()
        && let Ok(kind) = std::env::var("HELION_ENGINE")
    {
        let src = if kind == "Pizarrón" {
            r##"{"elements":[{"type":"rectangle","id":"demo","x":0,"y":0,"width":200,"height":80,"strokeColor":"#7655cc","backgroundColor":"#ddd0ff","fillStyle":"solid"}]}"##
        } else {
            ""
        };
        studio::launch(&u, &kind, src, true, move |u, m| {
            println!("OK {} {} {}", m.kind, m.source.len(), m.png.len());
            std::fs::write(
                std::env::var("HELION_PREVIEW").unwrap(),
                glib::base64_decode(&m.png),
            )
            .unwrap();
            u.insert_block(blocks::Block::Media(m));
            assert!(u.save());
            u.load();
            u.view
                .root()
                .and_downcast::<ApplicationWindow>()
                .unwrap()
                .close();
        });
        return;
    }
    if cfg!(debug_assertions)
        && let Ok(path) = std::env::var("HELION_PREVIEW")
    {
        match std::env::var("HELION_DIALOG").as_deref() {
            Ok("export") => {
                let button = export.clone();
                glib::timeout_add_local_once(Duration::from_millis(380), move || button.popup());
            }
            Ok("spaces") => {
                let s = u.space.clone();
                glib::timeout_add_local_once(Duration::from_millis(380), move || s.popup());
            }
            Ok("cloud") => cloud::dialog(&u),
            Ok("chat") => agents::dialog(&u),
            _ => (),
        }
        glib::timeout_add_local_once(Duration::from_millis(900), move || {
            let target = match std::env::var("HELION_DIALOG").as_deref() {
                Ok("export") => export.popover().unwrap().child().unwrap(),
                Ok("spaces") => u.space.popover().unwrap().child().unwrap(),
                Ok("chat" | "cloud") => gtk::Window::list_toplevels()
                    .into_iter()
                    .find(|w| {
                        w.downcast_ref::<gtk::Window>().is_some_and(|other| {
                            other.transient_for().as_ref() == Some(win.upcast_ref())
                        })
                    })
                    .unwrap(),
                _ => win.clone().upcast(),
            };
            let paint = gtk::WidgetPaintable::new(Some(&target));
            let snap = gtk::Snapshot::new();
            paint.snapshot(&snap, target.width() as f64, target.height() as f64);
            let Some(node) = snap.to_node() else {
                eprintln!("Vista previa no disponible");
                win.close();
                return;
            };
            win.renderer()
                .unwrap()
                .render_texture(&node, None)
                .save_to_png(path)
                .unwrap();
            if let Some(other) = target.downcast_ref::<gtk::Window>()
                && other != win.upcast_ref::<gtk::Window>()
            {
                other.close()
            }
            win.close();
        });
    }
}
mod headless;
fn main() {
    helion_core::cli::dispatch("notes", "Library JSON, HTML, TXT. text and HTML/TXT use --index N (one-based, default current page).", headless::run);
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--version")
    {
        println!("Helion Notes {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    legacy::connect();
    helion_core::localize(i18n::tr);
    helion_core::updates::register("Notes", env!("CARGO_PKG_VERSION"));
    helion_core::appearance::register(
        "io.github.exo273.HelionNotes",
        include_bytes!("../helion-notes.svg"),
        include_bytes!("../helion-notes-sticker.svg"),
    );
    i18n::init();
    // Before GTK or application worker threads start, localize native dialogs too.
    unsafe { std::env::set_var("LANGUAGE", i18n::language()) };
    if std::env::args().nth(1).as_deref() == Some("--mcp") {
        mcp::serve();
        return;
    }

    glib::set_application_name("Helion Notes");
    let app = adw::Application::builder()
        .application_id(
            if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
                "io.github.exo273.HelionNotes.Preview"
            } else if examples() {
                "io.github.exo273.HelionNotes.Examples"
            } else {
                ID
            },
        )
        .build();
    app.connect_startup(|_| spaces::register_icons());
    app.connect_activate(build);
    app.run();
}

#[test]
#[ignore = "requires isolated XDG_DATA_HOME and HELION_PERF"]
fn perf_large() {
    assert!(glib::user_data_dir().starts_with(std::env::temp_dir()));
    assert!(std::env::var_os("HELION_PERF").is_some());
    assert!(!glib::user_data_dir().join("helion-notes").exists());
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.NotesBench")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    build(&app);
}
#[cfg(test)]
fn measure_large(u: &Rc<Ui>) {
    {
        let mut l = u.lib.borrow_mut();
        l.pages = (0..300)
            .map(|i| Page {
                title: format!("Nota {i}"),
                text: "Contenido de prueba.\n".repeat(if i == 0 { 2000 } else { 100 }),
                ..Page::default()
            })
            .collect();
        l.current = 0;
    }
    u.load();
    let mut save = vec![];
    let mut refresh = vec![];
    for _ in 0..15 {
        u.view.buffer().insert_at_cursor("x");
        let start = std::time::Instant::now();
        assert!(u.save());
        save.push(start.elapsed());
        let start = std::time::Instant::now();
        u.refresh();
        refresh.push(start.elapsed());
    }
    save.sort();
    refresh.sort();
    eprintln!("save {:?} refresh {:?}", save[7], refresh[7]);

    assert!(u.list.first_child().is_none());
    assert!(u.grid.first_child().is_none());
    let saved = Library::load(&u.file).unwrap();
    assert_eq!(saved.pages[0].text, u.lib.borrow().pages[0].text);
    let times = Rc::new(RefCell::new(Vec::new()));
    let frames = times.clone();
    let ui = u.clone();
    u.paper.add_tick_callback(move |_, _| {
        let mut frames = frames.borrow_mut();
        frames.push(std::time::Instant::now());
        let n = frames.len();
        if n > 90 {
            return glib::ControlFlow::Break;
        }
        let adj = ui.paper.vadjustment();
        adj.set_value((adj.upper() - adj.page_size()) * n as f64 / 90.);
        glib::ControlFlow::Continue
    });
    let context = glib::MainContext::default();
    let start = std::time::Instant::now();
    while times.borrow().len() < 91 {
        context.iteration(false);
        assert!(start.elapsed().as_secs() < 20);
    }
    let mut intervals = times.borrow()[10..]
        .windows(2)
        .map(|w| w[1] - w[0])
        .collect::<Vec<_>>();
    intervals.sort();
    eprintln!(
        "GTK frame median {:?} p95 {:?} max {:?}",
        intervals[40], intervals[75], intervals[79]
    );
    assert!(u.paper.vadjustment().value() > 0.);
    u.browse();
    assert!(u.list.first_child().is_some());
    assert!(u.grid.child_at_index(299).is_some());
    u.open(1);
    assert_eq!(u.lib.borrow().current, 1);
    assert!(u.list.first_child().is_none());
}
