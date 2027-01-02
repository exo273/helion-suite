mod context;
mod export;
mod format_bar;
mod legacy;
mod library;
mod picker;
mod search;
mod shortcuts;
use std::sync::Arc;
mod animation;
mod design;
mod editor;
mod gallery;
mod geometry;
mod layers;
mod material_gpu;
mod media;
mod pictures;
mod rich;
mod sheet;
mod sorter;
mod surface;
mod table_style;
use rich::{Para, Run, Style};
mod canvas;
mod files;
mod save_format;
mod i18n;
mod model;
mod office;
mod render;
mod shapes;
mod show;
mod spell;
mod studio;
mod tools;
use gtk::{
    ApplicationWindow, Box as Row, Button, DrawingArea, Label, Orientation::*, TextView, gdk, gio,
    glib, prelude::*,
};
use i18n::tr;
use model::*;
use std::{
    cell::{Cell, RefCell},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};
type Res<T> = Result<T, String>;
fn label(s: &str, style: &str) -> Label {
    Label::builder()
        .label(s)
        .xalign(0.)
        .css_classes([style])
        .build()
}
fn bind<T: 'static>(btn: &Button, u: &Rc<T>, f: impl Fn(&Rc<T>) + 'static) {
    let weak = Rc::downgrade(u);
    btn.connect_clicked(move |_| {
        if let Some(u) = weak.upgrade() {
            f(&u)
        }
    });
}
fn scroll(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(child)
        .build()
}
fn btn(u: &Rc<Ui>, title: &str, f: impl Fn(&Rc<Ui>) + 'static) -> Button {
    let b = Button::with_label(tr(title));
    b.add_css_class("flat");
    bind(&b, u, f);
    b
}
fn icon(u: &Rc<Ui>, img: &str, tip: &str, f: impl Fn(&Rc<Ui>) + 'static) -> Button {
    let b = Button::builder()
        .icon_name(img)
        .tooltip_text(shortcuts::tip(tip))
        .css_classes(["flat"])
        .build();
    b.update_property(&[gtk::accessible::Property::Label(tr(tip))]);
    bind(&b, u, f);
    b
}
fn data() -> PathBuf {
    glib::user_data_dir().join("helion-slides")
}
type Snapshot = (Deck, usize, Vec<usize>);
#[derive(Default)]
struct Thumbnails {
    rows: Vec<Option<DrawingArea>>,
    active: usize,
    collapsed: Vec<usize>,
}
fn describe(row: &Row, n: usize, slide: &Slide) {
    let desc = format!(
        "{} {} · {}",
        tr("Diapositiva"),
        n + 1,
        slide
            .objects
            .iter()
            .find(|o| o.kind == "text")
            .and_then(|o| o.text.lines().next())
            .unwrap_or("")
    );
    row.update_property(&[gtk::accessible::Property::Label(&desc)]);
}
struct Ui {
    palette: format_bar::Palette,
    thumbnails: RefCell<Thumbnails>,
    players: media::Players,
    editor: editor::Editor,
    win: ApplicationWindow,
    page: Rc<helion_core::documents::Page>,
    untitled: String,
    deck: RefCell<Deck>,
    index: Cell<usize>,
    sel: RefCell<Vec<usize>>,
    undo: RefCell<Vec<Snapshot>>,
    redo: RefCell<Vec<Snapshot>>,
    clip: RefCell<Option<(gdk::ContentProvider, Vec<Obj>)>>,
    reset_core: RefCell<Option<Box<dyn Fn()>>>,
    session: String,
    restored: RefCell<Option<PathBuf>>,
    source: RefCell<Option<PathBuf>>,
    recovery_epoch: Cell<u64>,
    writing: Cell<bool>,
    layers: Row,
    layer_rows: Row,
    ribbon: Row,
    rail: Row,
    canvas: DrawingArea,
    note_styles: RefCell<Vec<Button>>,
    view: TextView,
    status: Label,
    title: Label,
    position: Label,
    zoom: Cell<f64>,
    grid: Cell<bool>,
    rulers: Cell<bool>,
    snap: Cell<bool>,
    guides: Cell<(Option<f64>, Option<f64>)>,
    lasso: Cell<Option<[f64; 4]>>,
    protected_odp: RefCell<Option<PathBuf>>,
    path: RefCell<Option<PathBuf>>,
    revision: Cell<u64>,
    confirmed_format: Cell<bool>,
    dirty: Cell<bool>,
    updating: Cell<bool>,
    typing: Cell<i64>,
    autosave: Cell<bool>,
    collapsed: RefCell<Vec<usize>>,
    viewbox: gtk::ScrolledWindow,
}
impl Ui {
    fn error(&self, s: &str) {
        gtk::AlertDialog::builder()
            .message(tr("Helion Slides"))
            .detail(tr(s))
            .build()
            .show(Some(&self.win))
    }
    fn snapshot(&self) -> Snapshot {
        (
            self.deck.borrow().clone(),
            self.index.get(),
            self.sel.borrow().clone(),
        )
    }
    fn remember(&self, s: Snapshot) {
        let mut h = self.undo.borrow_mut();
        if h.len() >= 80 {
            h.remove(0);
        }
        h.push(s);
        self.redo.borrow_mut().clear();
        self.typing.set(0);
        self.changed()
    }
    fn changed(&self) {
        self.dirty.set(true);
        self.autosave.set(true);
        self.caption()
    }
    fn caption(&self) {
        let name = self
            .source
            .borrow()
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| self.untitled.clone());
        self.title
            .set_tooltip_text(Some(concat!("Helion Slides ", env!("CARGO_PKG_VERSION"))));
        self.title.set_text(&format!(
            "{}{}   ·   Helion Slides",
            if self.dirty.get() { "•  " } else { "" },
            name
        ));
        self.page.caption(&name, self.dirty.get(), "Helion Slides")
    }
    fn change(self: &Rc<Self>, f: impl FnOnce(&mut Deck, usize)) {
        editor::finish(self, false);
        let old = self.snapshot();
        f(&mut self.deck.borrow_mut(), self.index.get());
        self.commit_edit(old)
    }
    fn changed_thumbnails(&self, prev: &Deck) -> Option<Vec<usize>> {
        let d = self.deck.borrow();

        (prev.w == d.w
            && prev.h == d.h
            && prev.brand() == d.brand()
            && prev.table_styles == d.table_styles
            && prev.slides.len() == d.slides.len()
            && prev
                .slides
                .iter()
                .zip(&d.slides)
                .all(|(a, b)| a.section == b.section && a.hidden == b.hidden))
        .then(|| {
            prev.slides
                .iter()
                .zip(&d.slides)
                .enumerate()
                .filter_map(|(i, (a, b))| (a != b).then_some(i))
                .collect::<Vec<_>>()
        })
    }
    fn commit_edit(self: &Rc<Self>, old: Snapshot) {
        let dirty = self.changed_thumbnails(&old.0);
        if dirty.as_ref().is_none_or(|ids| !ids.is_empty()) {
            self.remember(old)
        }
        self.update(dirty.as_deref())
    }
    fn objects(self: &Rc<Self>, mut f: impl FnMut(&mut Obj)) {
        if self.sel.borrow().is_empty() {
            self.status.set_text(tr("Selecciona un objeto"));
            return;
        }
        self.change(|d, i| {
            for &j in self.sel.borrow().iter() {
                f(&mut d.slides[i].objects[j])
            }
        })
    }
    fn insert(self: &Rc<Self>, mut o: Obj) {
        self.change(|d, i| {
            let objs = &mut d.slides[i].objects;
            let n = objs.len();
            o.x = o.x.min((d.w - o.w).max(0.));
            o.y = o.y.min((d.h - o.h).max(0.));
            objs.push(o);
            self.sel.replace(vec![n]);
        })
    }
    fn history(self: &Rc<Self>, redo: bool) {
        if editor::active(self) {
            editor::undo(self, redo);
            self.editor.view.grab_focus();
            return;
        }
        let (a, b) = if redo {
            (&self.redo, &self.undo)
        } else {
            (&self.undo, &self.redo)
        };
        let Some((deck, i, ids)) = a.borrow_mut().pop() else {
            return;
        };
        let previous = self.deck.replace(deck);
        let dirty = self.changed_thumbnails(&previous);
        b.borrow_mut()
            .push((previous, self.index.get(), self.sel.borrow().clone()));
        self.index.set(i);
        self.sel.replace(ids);
        self.collapsed.borrow_mut().clear();
        self.changed();
        self.update(dirty.as_deref())
    }
    fn go(self: &Rc<Self>, i: usize) {
        editor::finish(self, false);
        if i >= self.deck.borrow().slides.len() {
            return;
        }
        self.sel.take();
        self.index.set(i);
        self.update(Some(&[]));
        self.canvas.grab_focus();
    }
    fn add(self: &Rc<Self>, layout: Option<usize>) {
        self.change(|d, i| {
            let mut s = if let Some(n) = layout {
                d.layout(n)
            } else {
                d.slides[i].clone()
            };
            s.section.clear();
            d.slides.insert(i + 1, s);
            self.index.set(i + 1);
            self.sel.take();
            self.collapsed.take();
        })
    }
    fn move_slide(self: &Rc<Self>, from: usize, to: usize) {
        self.change(|d, _| {
            let s = d.slides.remove(from);
            d.slides.insert(to, s);
            self.index.set(to);
            self.sel.take();
            self.collapsed.take();
        })
    }
    fn remove(self: &Rc<Self>) {
        self.change(|d, i| {
            if d.slides.len() > 1 {
                d.slides.remove(i);
                self.index.set(i.min(d.slides.len() - 1));
                self.sel.take();
                self.collapsed.take();
            }
        })
    }
    fn refresh(self: &Rc<Self>) {
        self.update(None)
    }
    // None rebuilds the rail after structural changes. Navigation changes only focus.
    fn update(self: &Rc<Self>, dirty: Option<&[usize]>) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.players.stop();
        self.typing.set(0);
        self.updating.set(true);
        let d = self.deck.borrow();
        let i = self.index.get();
        let s = &d.slides[i];
        self.sel.borrow_mut().retain(|&j| j < s.objects.len());
        let b = self.view.buffer();
        if b.text(&b.start_iter(), &b.end_iter(), true).as_str() != s.notes {
            b.set_text(&s.notes)
        }
        for (k, b) in self.note_styles.borrow().iter().enumerate() {
            if k == s.note_style {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
        }
        self.view.set_css_classes(&[
            "notes",
            ["plain", "strong", "em", "mono"][s.note_style.min(3)],
        ]);
        self.position.set_text(&format!(
            "{} {} / {}   ·   {} × {}   {}",
            tr("Diapositiva"),
            i + 1,
            d.slides.len(),
            d.w as i32,
            d.h as i32,
            if s.local.is_some() {
                tr("Independiente")
            } else {
                s.layout_id.map_or("", |n| tr(LAYOUTS[n]))
            }
        ));
        self.status.set_text(if !s.comment.is_empty() {
            &s.comment
        } else if s.hidden {
            tr("Oculta")
        } else {
            tr("Doble clic para editar")
        });
        self.caption();
        self.canvas.queue_draw();
        self.update_thumbnails(&d, i, dirty);
        self.updating.set(false);
        editor::sync(self);
        layers::refresh(self)
    }
    fn update_thumbnails(self: &Rc<Self>, d: &Deck, i: usize, dirty: Option<&[usize]>) {
        let mut cache = self.thumbnails.borrow_mut();
        if let Some(ids) = dirty
            && cache.rows.len() == d.slides.len()
            && cache.collapsed == *self.collapsed.borrow()
        {
            for &n in ids {
                if let Some(pic) = &cache.rows[n] {
                    describe(
                        &pic.parent().unwrap().downcast::<Row>().unwrap(),
                        n,
                        &d.slides[n],
                    );
                    pic.queue_draw();
                }
            }
            if i != cache.active {
                if let Some(pic) = &cache.rows[cache.active] {
                    pic.parent().unwrap().remove_css_class("active");
                }
                if let Some(pic) = &cache.rows[i] {
                    pic.parent().unwrap().add_css_class("active");
                }
                self.editor
                    .thumb
                    .replace(cache.rows[i].as_ref().map(|pic| pic.downgrade()));
                cache.active = i;
            }
            return;
        }
        cache.rows = vec![None; d.slides.len()];
        cache.collapsed = self.collapsed.borrow().clone();
        cache.active = i;
        self.editor.thumb.take();
        while let Some(w) = self.rail.first_child() {
            self.rail.remove(&w)
        }
        let mut hide = false;
        for (n, slide) in d.slides.iter().enumerate() {
            if !slide.section.is_empty() {
                hide = self.collapsed.borrow().contains(&n);
                let sec = btn(
                    self,
                    &format!("{}  {}", if hide { "▸" } else { "▾" }, slide.section),
                    move |u| {
                        let mut list = u.collapsed.borrow_mut();
                        if list.contains(&n) {
                            list.retain(|&v| v != n)
                        } else {
                            list.push(n)
                        }
                        drop(list);
                        u.refresh()
                    },
                );
                self.rail.append(&sec)
            }
            if hide {
                continue;
            }
            let row = Row::new(Horizontal, 6);
            row.set_focusable(true);
            row.set_accessible_role(gtk::AccessibleRole::Button);
            describe(&row, n, slide);
            let nav = gtk::EventControllerKey::new();
            let weak = Rc::downgrade(self);
            nav.connect_key_pressed(move |_, key, _, _| {
                if matches!(key, gdk::Key::Return | gdk::Key::space)
                    && let Some(u) = weak.upgrade()
                {
                    u.go(n);
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            row.add_controller(nav);
            row.add_css_class("thumb");
            if n == i {
                row.add_css_class("active")
            }
            let no = label(
                &format!("{}{}", n + 1, if slide.hidden { " ×" } else { "" }),
                "dim-label",
            );
            no.set_width_chars(3);
            row.append(&no);
            let pic = DrawingArea::builder()
                .content_width(152)
                .content_height((152. * d.h / d.w).clamp(45., 210.) as i32)
                .build();
            if n == i {
                self.editor.thumb.replace(Some(pic.downgrade()));
            }
            let weak = Rc::downgrade(self);
            pic.set_draw_func(move |_, c, w, h| {
                if let Some(u) = weak.upgrade() {
                    let d = u.deck.borrow();
                    if n < d.slides.len() {
                        canvas::fit(c, &d, w, h, 0.);
                        if n == u.index.get() && editor::active(&u) {
                            render::thumbnail(c, &d, n, &editor::draft_slide(&u))
                        } else {
                            render::scene(c, &d, n, None)
                        }
                    }
                }
            });
            row.append(&pic);
            cache.rows[n] = Some(pic);
            context::thumbnail(self, &row, n);
            let click = gtk::GestureClick::new();
            let weak = Rc::downgrade(self);
            click.connect_released(move |_, _, _, _| {
                if let Some(u) = weak.upgrade() {
                    u.go(n)
                }
            });
            row.add_controller(click);
            let src = gtk::DragSource::builder()
                .actions(gdk::DragAction::MOVE)
                .build();
            let origin = self.session.clone();
            src.connect_prepare(move |_, _, _| {
                Some(gdk::ContentProvider::for_value(
                    &format!("{origin}:{n}").to_value(),
                ))
            });
            row.add_controller(src);
            let dst = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
            let weak = Rc::downgrade(self);
            dst.connect_drop(move |_, value, _, _| {
                if let (Ok(token), Some(u)) = (value.get::<String>(), weak.upgrade())
                    && let Some((id, pos)) = token.split_once(':')
                    && id == u.session
                    && let Ok(from) = pos.parse::<usize>()
                    && from < u.deck.borrow().slides.len()
                {
                    u.move_slide(from, n);
                    true
                } else {
                    false
                }
            });
            row.add_controller(dst);
            self.rail.append(&row)
        }
    }
}
thread_local! {static WINDOWS:RefCell<Vec<Rc<Ui>>>=const{RefCell::new(vec![])};}
fn build(app: &adw::Application) -> Rc<Ui> {
    let root = Row::new(Vertical, 0);
    let bar = gtk::HeaderBar::new();
    let page = helion_core::documents::Page::new(
        app,
        || {
            ApplicationWindow::builder()
                .application(app)
                .default_width(1320)
                .default_height(850)
                .build()
        },
        &root,
        &bar,
        "x-office-presentation-symbolic",
        tr("Nueva presentación"),
        {
            let app = app.clone();
            move || {
                build(&app);
            }
        },
    );
    let win = page.window();
    let canvas = DrawingArea::builder()
        .hexpand(true)
        .vexpand(true)
        .focusable(true)
        .build();
    let editor = editor::Editor::default();
    editor.layer.set_child(Some(&canvas));
    let viewbox = gtk::ScrolledWindow::builder()
        .child(&editor.layer)
        .hexpand(true)
        .vexpand(true)
        .build();
    let u = Rc::new(Ui {
        palette: Default::default(),
        players: Default::default(),
        win: win.clone(),
        untitled: page.untitled(tr("Sin título")),
        page,
        deck: RefCell::new(Deck::default()),
        index: Cell::new(0),
        sel: Default::default(),
        undo: Default::default(),
        redo: Default::default(),
        clip: Default::default(),
        reset_core: Default::default(),
        session: glib::uuid_string_random().into(),
        restored: Default::default(),
        source: Default::default(),
        recovery_epoch: Cell::new(0),
        writing: Cell::new(false),
        layers: Row::new(Vertical, 8),
        layer_rows: Row::new(Vertical, 3),
        ribbon: Row::new(Horizontal, 0),
        rail: Row::new(Vertical, 6),
        thumbnails: Default::default(),
        canvas,
        editor,
        note_styles: Default::default(),
        view: TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .left_margin(16)
            .top_margin(6)
            .build(),
        title: label("", "heading"),
        status: label("", "dim-label"),
        position: label("", "dim-label"),
        zoom: Cell::new(1.),
        grid: Cell::new(false),
        rulers: Cell::new(false),
        snap: Cell::new(true),
        guides: Cell::new((None, None)),
        lasso: Cell::new(None),
        protected_odp: Default::default(),
        path: Default::default(),
        revision: Cell::new(0),
        confirmed_format: Cell::new(false),
        dirty: Cell::new(false),
        updating: Cell::new(false),
        typing: Cell::new(0),
        autosave: Cell::new(false),
        collapsed: Default::default(),
        viewbox,
    });
    let logo = gdk::Texture::from_bytes(&glib::Bytes::from_static(include_bytes!(
        "../helion-slides-sticker.svg"
    )))
    .map(|image| gtk::Image::from_paintable(Some(&image)))
    .unwrap_or_else(|_| gtk::Image::from_icon_name("x-office-presentation-symbolic"));
    logo.set_pixel_size(30);
    let launch_app = app.clone();
    let logo = helion_core::home::logo(&logo, move || welcome(&launch_app));
    bar.pack_start(&logo);
    bar.set_title_widget(Some(&u.title));
    u.title.set_max_width_chars(40);
    u.title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    bar.pack_start(&icon(
        &u,
        "document-new-symbolic",
        "Nueva presentación",
        files::new,
    ));
    bar.pack_start(&icon(&u, "document-open-symbolic", "Abrir", files::open));
    bar.pack_start(&icon(&u, "document-save-symbolic", "Guardar", |u| {
        files::save(u, false)
    }));
    bar.pack_start(&icon(&u, "edit-undo-symbolic", "Deshacer", |u| {
        u.history(false)
    }));
    bar.pack_start(&icon(&u, "edit-redo-symbolic", "Rehacer", |u| {
        u.history(true)
    }));
    let present = btn(&u, "▶  Presentar", |u| {
        show::start(u, u.index.get(), false)
    });
    present.set_css_classes(&["suggested-action"]);
    bar.pack_end(&present);
    bar.pack_end(&icon(
        &u,
        "view-grid-symbolic",
        "Clasificador",
        sorter::open,
    ));
    bar.pack_end(&icon(
        &u,
        "document-send-symbolic",
        "Exportar",
        files::export,
    ));
    spell::attach(&u.view, &bar, &u.status, Some(&u.editor.view));
    tools::ribbon(&u, &root);
    let body = Row::new(Horizontal, 0);
    root.append(&body);
    let left = Row::new(Vertical, 4);
    left.set_hexpand(false);
    left.add_css_class("rail");
    let actions = Row::new(Horizontal, 1);
    for b in [
        icon(&u, "list-add-symbolic", "Nueva diapositiva", |u| {
            u.add(Some(1))
        }),
        icon(&u, "edit-copy-symbolic", "Duplicar diapositiva", |u| {
            u.add(None)
        }),
        icon(&u, "view-conceal-symbolic", "Ocultar", |u| {
            u.change(|d, i| d.slides[i].hidden ^= true)
        }),
        icon(&u, "user-trash-symbolic", "Eliminar", Ui::remove),
    ] {
        b.set_hexpand(true);
        actions.append(&b)
    }
    left.append(&actions);
    left.append(&scroll(&u.rail));
    body.append(&left);
    let center = Row::new(Vertical, 0);
    body.append(&center);
    layers::wire(&u, &body, &bar);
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
                let Some(u) = read.upgrade() else {
                    return String::new();
                };
                let deck = editor::autosave(&u);
                let mut text = String::new();
                for (i, slide) in deck.slides.iter().enumerate() {
                    if slide.hidden {
                        continue;
                    }
                    text.push_str(&format!("{} {}\n", tr("Diapositiva"), i + 1));
                    for obj in &slide.objects {
                        if !obj.hidden && matches!(obj.kind.as_str(), "text" | "table") {
                            text.push_str(&obj.text);
                            text.push('\n');
                        }
                    }
                }
                text
            }),
            insert: Box::new(move |s| {
                if let Some(u) = edit.upgrade() {
                    let (w, h) = {
                        let deck = u.deck.borrow();
                        (deck.w, deck.h)
                    };
                    u.insert(Obj::text(s, w * 0.1, h * 0.2, w * 0.8, h * 0.6, 24., false));
                    u.canvas.grab_focus();
                }
            }),
            insert_label: "Insertar cuadro en la diapositiva",
        },
    );
    u.reset_core.replace(Some(reset_core));

    center.append(&u.viewbox);
    let note = Row::new(Horizontal, 4);
    note.add_css_class("notesbar");
    let head = label(tr("Notas del orador"), "heading");
    head.set_hexpand(true);
    note.append(&head);
    for (i, s) in ["Aa", "𝐁", "𝘐", "</>"].iter().enumerate() {
        let b = btn(&u, s, move |u| u.change(|d, n| d.slides[n].note_style = i));
        let tip = tr(["Texto", "Negrita", "Cursiva", "Código"][i]);
        b.set_tooltip_text(Some(tip));
        b.update_property(&[gtk::accessible::Property::Label(tip)]);
        note.append(&b);
        u.note_styles.borrow_mut().push(b);
    }
    center.append(&note);
    let pane = scroll(&u.view);
    pane.set_vexpand(false);
    pane.set_height_request(78);
    center.append(&pane);
    let foot = Row::new(Horizontal, 12);
    foot.add_css_class("foot");
    foot.append(&u.position);
    u.status.set_hexpand(true);
    u.status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    foot.append(&u.status);
    let z = gtk::Scale::with_range(Horizontal, 50., 300., 5.);
    z.set_value(100.);
    z.set_width_request(178);
    let reset = btn(&u, "100 %", {
        let z = z.clone();
        move |_| z.set_value(100.)
    });
    reset.set_tooltip_text(Some("100 %"));
    foot.append(&reset);
    let weak = Rc::downgrade(&u);
    let reset = reset.downgrade();
    z.connect_value_changed(move |z| {
        if let Some(btn) = reset.upgrade() {
            btn.set_label(&format!("{:.0} %", z.value()))
        }
        if let Some(u) = weak.upgrade() {
            canvas::zoom(&u, z.value() / 100.)
        }
    });
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    let scale = z.clone();
    wheel.connect_scroll(move |g, _, dy| {
        if g.current_event_state()
            .contains(gdk::ModifierType::CONTROL_MASK)
        {
            scale.set_value(scale.value() - dy * 8.);
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    u.viewbox.add_controller(wheel);
    shortcuts::wire(&u, &z);
    foot.append(&z);
    root.append(&foot);
    let weak = Rc::downgrade(&u);
    u.view.buffer().connect_changed(move |b| {
        if let Some(u) = weak.upgrade()
            && !u.updating.get()
        {
            let now = glib::monotonic_time();
            if now - u.typing.get() > 900000 {
                u.remember(u.snapshot())
            }
            u.typing.set(now);
            u.deck.borrow_mut().slides[u.index.get()].notes =
                b.text(&b.start_iter(), &b.end_iter(), true).to_string();
            u.changed()
        }
    });
    editor::wire(&u);
    canvas::wire(&u);
    pictures::wire(&u);
    files::watch(&u);
    u.refresh();
    u.page.present();
    u.canvas.set_accessible_role(gtk::AccessibleRole::Group);
    u.canvas
        .update_property(&[gtk::accessible::Property::Label(tr("Diapositiva"))]);
    u.view
        .update_property(&[gtk::accessible::Property::Label(tr("Notas del orador"))]);
    u.canvas.grab_focus();
    WINDOWS.with_borrow_mut(|v| v.push(u.clone()));
    u
}
mod welcome;
mod collections;
use welcome::welcome;
mod headless;
fn main() {
    headless::author();
    helion_core::cli::dispatch("slides", "MSLIDE, PPTX, ODP, PDF, TXT", headless::run);
    if std::env::args_os().nth(1).is_some_and(|a| a == "--mcp") {
        i18n::init();
        helion_core::localize(tr);
        helion_core::mcp::desktop(
            "slides",
            "io.github.exo273.HelionSlides",
            env!("CARGO_PKG_VERSION"),
        );
        return;
    }
    if std::env::args_os().nth(1).is_some_and(|a| a == "--version") {
        println!("Helion Slides {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if Path::new("/.flatpak-info").is_file() {
        for name in ["Bienvenida", "Patron", "Ensayo", "Datos", "Materiales"] {
            let path = data().join("templates").join(format!("{name}.mslide"));
            if !path.exists()
                && let Ok(bytes) = fs::read(format!("/app/share/helion-slides/{name}.mslide"))
            {
                let _ = model::atomic(&path, &bytes);
            }
        }
    }
    legacy::connect();
    i18n::configure();
    helion_core::updates::register("Slides", env!("CARGO_PKG_VERSION"));
    helion_core::appearance::register(
        "io.github.exo273.HelionSlides",
        include_bytes!("../helion-slides.svg"),
        include_bytes!("../helion-slides-sticker.svg"),
    );
    i18n::init();
    unsafe { std::env::set_var("LANGUAGE", i18n::language()) }
    let app = adw::Application::builder()
        .application_id("io.github.exo273.HelionSlides")
        .build();
    app.connect_startup(|_| {
        if let Ok(s) = fs::read_to_string(data().join("theme")) {
            tools::scheme(&s)
        }
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    });
    app.set_flags(gio::ApplicationFlags::HANDLES_OPEN);
    app.connect_open(|app, files, _| {
        for path in files.iter().filter_map(|f| f.path()) {
            library::open(app, &path)
        }
        library::startup();
    });
    app.connect_activate(|app| {
        if helion_core::home::enabled() && library::pending().is_empty() {
            welcome(app);
            return;
        }
        let u = build(app);
        library::startup();
        u.page.present()
    });
    app.run();
}

#[test]
#[ignore = "isolated GTK display"]
fn perf_large() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SlidesBench")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let u = build(&app);
    u.deck.borrow_mut().slides = (0..300).map(|i| Slide::layout(i % 3)).collect();
    u.refresh();
    let first = u.rail.first_child().unwrap();
    for pass in 0..2 {
        let mut times = vec![];
        for n in 1..=25 {
            let start = std::time::Instant::now();
            if pass == 0 {
                u.go(n)
            } else {
                u.change(|d, i| d.slides[i].objects[0].x += 1.);
            }
            times.push(start.elapsed());
        }
        times.sort();
        eprintln!(
            "{} median {:?} p95 {:?}",
            ["navigate", "edit"][pass],
            times[12],
            times[23]
        );
    }

    let times = Rc::new(RefCell::new(Vec::new()));
    let frames = times.clone();
    let ui = u.clone();
    u.canvas.add_tick_callback(move |_, _| {
        let mut frames = frames.borrow_mut();
        frames.push(std::time::Instant::now());
        let n = frames.len();
        if n > 90 {
            return glib::ControlFlow::Break;
        }
        ui.go(n);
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
    u.go(25);
    assert_eq!(u.rail.first_child().unwrap(), first);
    let active = u.index.get();
    let pic = u.thumbnails.borrow().rows[active].clone().unwrap();
    assert!(pic.parent().unwrap().has_css_class("active"));
    let x = u.deck.borrow().slides[active].objects[0].x;
    u.history(false);
    assert_eq!(u.deck.borrow().slides[active].objects[0].x, x - 1.);
    u.history(true);
    assert_eq!(u.deck.borrow().slides[active].objects[0].x, x);
    assert_eq!(u.rail.first_child().unwrap(), first);
    u.change(|d, _| d.slides[0].section = "Inicio".into());
    assert_ne!(u.rail.first_child().unwrap(), first);
    u.collapsed.borrow_mut().push(0);
    u.refresh();
    assert!(u.editor.thumb.borrow().is_none());
    u.add(Some(1));
    assert_eq!(u.thumbnails.borrow().rows.len(), 301);
}

#[cfg(test)]
mod odf_editor_snapshot;
