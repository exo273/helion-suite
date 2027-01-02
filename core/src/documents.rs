//! A single desktop window per application. Each document owns its editor,
//! header controls, keyboard controllers and save/close policy.
use super::*;
mod strip;
use adw::{TabPage, TabView, TabViewShortcuts};
use glib::Propagation::{self, Proceed, Stop};
use gtk::{ApplicationWindow, Box as Row, Orientation::Vertical};
use std::{cell::RefCell, rc::Weak};

thread_local! {
    static HOST: RefCell<Weak<Host>> = RefCell::default();
}

struct Host {
    window: ApplicationWindow,
    headers: gtk::Stack,
    view: TabView,
    strip: strip::Strip,
    pages: RefCell<Vec<Weak<Page>>>,
}

type Close = Box<dyn Fn() -> Propagation>;
pub struct Page {
    host: Rc<Host>,
    number: usize,
    tab: TabPage,
    chip: Row,
    header: gtk::HeaderBar,
    root: Row,
    close: RefCell<Option<Close>>,
    title: RefCell<String>,
}

impl Host {
    fn page(&self, tab: &TabPage) -> Option<Rc<Page>> {
        self.pages
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .find(|p| p.tab == *tab)
    }
    fn step(&self, backward: bool) {
        if let Some(active) = self.view.selected_page() {
            let delta = if backward { -1 } else { 1 };
            let i = (self.view.page_position(&active) + delta).rem_euclid(self.view.n_pages());
            self.view.set_selected_page(&self.view.nth_page(i));
        }
    }
    fn sync(&self) {
        if let Some(p) = self.view.selected_page().and_then(|tab| self.page(&tab)) {
            self.strip.select(&p);
            self.headers.set_visible_child(&p.header);
            self.window.set_title(Some(&p.title.borrow()));
        }
    }
    fn new(window: ApplicationWindow, name: &str, create: impl Fn() + 'static) -> Rc<Self> {
        let headers = gtk::Stack::new();
        headers.set_hhomogeneous(false);
        window.set_titlebar(Some(&headers));
        let view = TabView::new();
        // Leave Ctrl+PageUp/Down and Ctrl+Home/End to the editors.
        view.set_shortcuts(TabViewShortcuts::NONE);
        let add = gtk::Button::from_icon_name("list-add-symbolic");
        add.set_tooltip_text(Some(&format!("{name} · Ctrl+N")));
        add.update_property(&[gtk::accessible::Property::Label(name)]);
        add.set_focus_on_click(false);
        add.add_css_class("flat");
        add.connect_clicked(move |_| create());
        let strip = strip::Strip::new(&add);
        let body = Row::new(Vertical, 0);
        body.append(&strip.bar);
        view.set_vexpand(true);
        body.append(&view);
        window.set_child(Some(&body));
        let host = Rc::new(Self {
            window,
            headers,
            view,
            strip,
            pages: RefCell::default(),
        });
        let weak = Rc::downgrade(&host);
        host.view.connect_selected_page_notify(move |_| {
            if let Some(h) = weak.upgrade() {
                h.sync()
            }
        });
        let weak = Rc::downgrade(&host);
        host.view.connect_page_reordered(move |_, tab, i| {
            if let Some(h) = weak.upgrade()
                && let Some(p) = h.page(tab)
            {
                h.strip.reorder(&p, i);
                h.sync();
            }
        });
        let weak = Rc::downgrade(&host);
        host.view.connect_close_page(move |view, tab| {
            let Some(h) = weak.upgrade() else {
                return Proceed;
            };
            let Some(p) = h.page(tab) else { return Proceed };
            let previous = view.selected_page().filter(|other| other != tab);
            view.set_selected_page(tab);
            // A save dialog vetoes this attempt. Its successful continuation
            // requests another close for this exact page, even after switching.
            let allow = p
                .close
                .borrow()
                .as_ref()
                .is_some_and(|check| check() == Proceed);
            view.close_page_finish(tab, allow);
            if allow {
                if let Some(other) = previous {
                    view.set_selected_page(&other);
                }
                h.strip.remove(&p);
                h.headers.remove(&p.header);
                h.pages
                    .borrow_mut()
                    .retain(|w| w.upgrade().is_some_and(|v| v.tab != *tab));
                if view.n_pages() == 0 {
                    h.window.destroy()
                }
            }
            Stop
        });
        let weak = Rc::downgrade(&host);
        host.window.connect_close_request(move |_| {
            let Some(h) = weak.upgrade() else {
                return Proceed;
            };
            while let Some(tab) = h.view.selected_page() {
                let count = h.view.n_pages();
                h.view.close_page(&tab);
                if h.view.n_pages() == count {
                    break;
                }
            }
            Stop
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&host);
        keys.connect_key_pressed(move |_, key, _, mods| {
            use gtk::gdk::{Key, ModifierType as M};
            let Some(h) = weak.upgrade() else {
                return Proceed;
            };
            let mods = mods & gtk::accelerator_get_default_mod_mask();
            if mods == M::CONTROL_MASK && key == Key::w {
                if let Some(page) = h.view.selected_page() {
                    h.view.close_page(&page);
                }
                return Stop;
            }
            let n = h.view.n_pages();
            if n > 1
                && mods - M::SHIFT_MASK == M::CONTROL_MASK
                && matches!(key, Key::Tab | Key::ISO_Left_Tab)
            {
                h.step(mods.contains(M::SHIFT_MASK));
                return Stop;
            }
            Proceed
        });
        host.window.add_controller(keys);
        host
    }
}

impl Page {
    pub fn new(
        app: &impl IsA<gtk::Application>,
        create: impl FnOnce() -> ApplicationWindow,
        root: &Row,
        header: &gtk::HeaderBar,
        icon: &str,
        action: &str,
        new_document: impl Fn() + 'static,
    ) -> Rc<Self> {
        let host = HOST
            .with_borrow(|w| w.upgrade())
            .filter(|h| {
                h.window.application().as_ref() == Some(app.as_ref()) && h.view.n_pages() > 0
            })
            .unwrap_or_else(|| {
                let h = Host::new(create(), action, new_document);
                HOST.set(Rc::downgrade(&h));
                h
            });
        host.headers.add_child(header);
        let tab = host.view.append(root);
        tab.set_icon(Some(&gio::ThemedIcon::new(icon)));
        let number = host
            .pages
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .map(|p| p.number)
            .max()
            .unwrap_or(0)
            + 1;
        let p = Rc::new(Self {
            number,
            host,
            tab,
            chip: Row::new(gtk::Orientation::Horizontal, 0),
            header: header.clone(),
            root: root.clone(),
            close: RefCell::default(),
            title: RefCell::default(),
        });
        p.host.pages.borrow_mut().push(Rc::downgrade(&p));
        p.host.strip.append(&p, icon);
        p
    }
    pub fn untitled(&self, label: &str) -> String {
        if self.number == 1 {
            label.to_owned()
        } else {
            format!("{label} {}", self.number)
        }
    }
    pub fn window(&self) -> ApplicationWindow {
        self.host.window.clone()
    }
    pub fn add_controller(&self, c: impl IsA<gtk::EventController>) {
        self.root.add_controller(c)
    }
    pub fn on_close(&self, f: impl Fn() -> Propagation + 'static) {
        self.close.replace(Some(Box::new(f)));
    }
    pub fn step(&self, backward: bool) {
        self.host.step(backward);
    }
    pub fn active(&self) -> bool {
        self.host.view.selected_page().as_ref() == Some(&self.tab)
    }
    pub fn present(&self) {
        self.host.view.set_selected_page(&self.tab);
        self.host.sync();
        self.host.window.present();
    }
    pub fn close(&self) {
        if self.host.page(&self.tab).is_some() {
            self.host.view.close_page(&self.tab)
        }
    }
    pub fn caption(&self, name: &str, dirty: bool, app: &str) {
        let title = format!("{name} — {app}");
        let label = if dirty {
            format!("•  {name}")
        } else {
            name.to_owned()
        };
        if self.tab.title() != label {
            self.tab.set_title(&label);
            self.tab.set_tooltip(&glib::markup_escape_text(name));
        }
        if *self.title.borrow() != title {
            if self.active() {
                self.host.window.set_title(Some(&title));
            }
            self.title.replace(title);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires an isolated GTK display"]
    fn independent_document_tabs() {
        adw::init().unwrap();
        let app = gtk::Application::builder()
            .application_id("app.gethelion.TabTest")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(gio::Cancellable::NONE).unwrap();
        let add = || {
            let p = Page::new(
                &app,
                || ApplicationWindow::new(&app),
                &Row::new(Vertical, 0),
                &gtk::HeaderBar::new(),
                "text-x-generic-symbolic",
                "New",
                || {},
            );
            p.caption(&p.untitled("Untitled"), false, "Test");
            p.present();
            p
        };
        crate::styles::init();
        let first = add();
        first.window().set_default_size(520, 360);
        assert!(first.host.strip.bar.is_visible());
        assert!(first.chip.has_css_class("selected-tab"));
        assert!(first.host.strip.bar.last_child().unwrap().is_visible());
        let next = add();
        assert!(first.host.strip.bar.is_visible());
        assert!(next.chip.has_css_class("selected-tab"));
        assert!(next.host.view.reorder_page(&next.tab, 0));
        assert_eq!(
            next.chip.next_sibling().as_ref(),
            Some(first.chip.upcast_ref())
        );
        assert!(next.host.view.reorder_page(&next.tab, 1));
        let more = (0..7).map(|_| add()).collect::<Vec<_>>();
        let last = more.last().unwrap();
        let pane = last
            .chip
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
            .unwrap();
        let ctx = glib::MainContext::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            while ctx.pending() {
                ctx.iteration(false);
            }
            let adj = pane.hadjustment();
            if adj.value() > 0. && adj.value() + adj.page_size() >= adj.upper() - 1. {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let adj = pane.hadjustment();
        assert!(adj.value() > 0.);
        assert!(adj.value() + adj.page_size() >= adj.upper() - 1.);
        next.present();
        for page in more {
            page.on_close(|| Proceed);
            page.close();
        }
        assert_eq!(first.window(), next.window());
        assert!(next.active());
        first.caption("Draft <1>", true, "Test");
        assert_eq!(first.tab.title(), "•  Draft <1>");
        assert_eq!(next.window().title().as_deref(), Some("Untitled 2 — Test"));
        next.step(false);
        assert!(first.active());
        assert_eq!(first.window().title().as_deref(), Some("Draft <1> — Test"));
        first.on_close(|| Stop);
        first.close();
        assert_eq!(first.host.view.n_pages(), 2);
        first.on_close(|| Proceed);
        next.present();
        first
            .chip
            .last_child()
            .and_downcast::<gtk::Button>()
            .unwrap()
            .emit_clicked();
        assert!(next.host.strip.bar.is_visible());
        assert!(next.chip.has_css_class("selected-tab"));
        assert!(next.active());
        assert_eq!(next.host.view.n_pages(), 1);
        next.on_close(|| Proceed);
        next.window().close();
        assert_eq!(next.host.view.n_pages(), 0);
    }
}
