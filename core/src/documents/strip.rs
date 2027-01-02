//! Notes-style document controls, backed by the native TabView page order.
use super::*;
use gtk::{Button, Orientation::Horizontal, gdk};

pub(super) struct Strip {
    pub bar: Row,
    items: Row,
    pane: gtk::ScrolledWindow,
}

impl Strip {
    pub fn new(add: &Button) -> Self {
        let items = Row::new(Horizontal, 4);
        let pane = gtk::ScrolledWindow::builder()
            .child(&items)
            .hexpand(true)
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .build();
        items.set_accessible_role(gtk::AccessibleRole::TabList);
        let weak = items.downgrade();
        pane.hadjustment().connect_changed(move |adj| {
            let mut child = weak.upgrade().and_then(|items| items.first_child());
            while let Some(chip) = child {
                if chip.has_css_class("selected-tab") {
                    Self::reveal(&chip, adj);
                    break;
                }
                child = chip.next_sibling();
            }
        });
        let bar = Row::new(Horizontal, 4);
        bar.add_css_class("document-strip");
        bar.set_visible(false);
        bar.append(&crate::styles::arrows(&pane));
        bar.append(add);
        Self { bar, items, pane }
    }

    pub fn append(&self, page: &Rc<Page>, icon: &str) {
        let group = &page.chip;
        group.add_css_class("document-tab");
        group.set_accessible_role(gtk::AccessibleRole::Tab);
        let row = Row::new(Horizontal, 6);
        row.append(&gtk::Image::from_icon_name(icon));
        let label = gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(17)
            .build();
        row.append(&label);
        let title = Button::builder()
            .child(&row)
            .css_classes(["flat"])
            .focus_on_click(false)
            .build();
        page.tab
            .bind_property("title", &label, "label")
            .sync_create()
            .build();
        page.tab
            .bind_property("title", &title, "tooltip-text")
            .sync_create()
            .build();
        let weak = Rc::downgrade(page);
        title.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.present();
            }
        });
        let close = Button::from_icon_name("window-close-symbolic");
        close.add_css_class("flat");
        close.set_focus_on_click(false);
        close.set_tooltip_text(Some(tr("Cerrar")));
        let weak = Rc::downgrade(page);
        close.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.close();
            }
        });
        let middle = gtk::GestureClick::new();
        middle.set_button(2);
        let weak = Rc::downgrade(page);
        middle.connect_released(move |_, _, _, _| {
            if let Some(p) = weak.upgrade() {
                p.close();
            }
        });
        group.add_controller(middle);
        group.append(&title);
        group.append(&close);

        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let weak = Rc::downgrade(page);
        drag.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(
                &weak.upgrade()?.tab.to_value(),
            ))
        });
        drag.connect_drag_begin(|source, _| {
            if let Some(widget) = source.widget() {
                source.set_icon(Some(&gtk::WidgetPaintable::new(Some(&widget))), 8, 8);
            }
        });
        title.add_controller(drag);
        let target = gtk::DropTarget::new(TabPage::static_type(), gdk::DragAction::MOVE);
        let weak = Rc::downgrade(page);
        target.connect_drop(move |_, value, _, _| {
            let (Some(dest), Ok(tab)) = (weak.upgrade(), value.get::<TabPage>()) else {
                return false;
            };
            let view = &dest.host.view;
            dest.host.page(&tab).is_some() && view.reorder_page(&tab, view.page_position(&dest.tab))
        });
        group.add_controller(target);
        self.items.append(group);
        self.bar.set_visible(page.host.view.n_pages() > 1);
    }

    pub fn remove(&self, page: &Page) {
        self.items.remove(&page.chip);
        self.bar.set_visible(page.host.view.n_pages() > 1);
    }

    pub fn reorder(&self, page: &Page, index: i32) {
        let host = &page.host;
        let previous = (index > 0)
            .then(|| host.page(&host.view.nth_page(index - 1)))
            .flatten();
        self.items
            .reorder_child_after(&page.chip, previous.as_ref().map(|p| &p.chip));
    }

    pub fn select(&self, page: &Page) {
        for p in page.host.pages.borrow().iter().filter_map(Weak::upgrade) {
            let selected = p.tab == page.tab;
            if selected {
                p.chip.add_css_class("selected-tab")
            } else {
                p.chip.remove_css_class("selected-tab")
            }
            p.chip
                .update_state(&[gtk::accessible::State::Selected(Some(selected))]);
        }
        if self.bar.is_visible() {
            Self::reveal(&page.chip, &self.pane.hadjustment());
        }
    }

    fn reveal(chip: &impl IsA<gtk::Widget>, adj: &gtk::Adjustment) {
        let adj = adj.clone();
        chip.add_tick_callback(move |chip, _| {
            if chip.has_css_class("selected-tab")
                && let Some(parent) = chip.parent()
                && let Some(rect) = chip.compute_bounds(&parent)
            {
                adj.clamp_page(rect.x() as f64, (rect.x() + rect.width()) as f64);
            }
            glib::ControlFlow::Break
        });
    }
}
