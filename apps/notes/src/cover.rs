use super::*;
use gtk::subclass::prelude::ObjectSubclassIsExt;
use serde::{Deserialize, Serialize};

// Fractions of the available overflow, independent of the viewing aspect ratio.
// Zero offsets give existing documents the old centered crop.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Crop {
    x: i16,
    y: i16,
    zoom: u8,
}
impl Crop {
    fn focus(self) -> (f64, f64) {
        let unit = |v: i16| 0.5 + f64::from(v.clamp(-500, 500)) / 1000.;
        (unit(self.x), unit(self.y))
    }
    fn scale(self) -> f64 {
        1. + f64::from(self.zoom.min(150)) / 100.
    }
    fn size(self, w: f64, h: f64, iw: f64, ih: f64) -> (f64, f64) {
        let scale = (w / iw).max(h / ih) * self.scale();
        (iw * scale, ih * scale)
    }
    fn moved(self, dx: f64, dy: f64, extra_x: f64, extra_y: f64) -> Self {
        let shift = |v: i16, d: f64, extra: f64| {
            if extra < 1. {
                v
            } else {
                (v as f64 - d * 1000. / extra).round().clamp(-500., 500.) as i16
            }
        };
        Self {
            x: shift(self.x, dx, extra_x),
            y: shift(self.y, dy, extra_y),
            ..self
        }
    }
    #[cfg(debug_assertions)]
    pub fn example() -> Self {
        Self {
            x: -230,
            y: 120,
            zoom: 55,
        }
    }
    pub fn print_style(self) -> String {
        let (x, y) = self.focus();
        let point = format!("{:.1}% {:.1}%", x * 100., y * 100.);
        format!(
            "object-position:{point};transform-origin:{point};transform:scale({})",
            self.scale()
        )
    }
}
mod imp {
    use super::*;
    use gtk::subclass::prelude::*;
    #[derive(Default)]
    pub struct Cover {
        pub image: RefCell<Option<gdk::Texture>>,
        pub crop: Cell<Crop>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Cover {
        const NAME: &'static str = "HelionCover";
        type Type = super::Cover;
        type ParentType = gtk::Widget;
    }
    impl ObjectImpl for Cover {}
    impl WidgetImpl for Cover {
        fn snapshot(&self, s: &gtk::Snapshot) {
            let obj = self.obj();
            let image = self.image.borrow();
            let Some(tex) = image.as_ref() else { return };
            let (w, h) = (obj.width() as f64, obj.height() as f64);
            let crop = self.crop.get();
            let (x, y) = crop.focus();
            let (tw, th) = crop.size(w, h, tex.width() as f64, tex.height() as f64);
            s.append_texture(
                tex,
                &gtk::graphene::Rect::new(
                    ((w - tw) * x) as f32,
                    ((h - th) * y) as f32,
                    tw as f32,
                    th as f32,
                ),
            );
        }
    }
}
glib::wrapper! {
    pub struct Cover(ObjectSubclass<imp::Cover>) @extends gtk::Widget,@implements gtk::Accessible,gtk::Buildable,gtk::ConstraintTarget;
}
impl Cover {
    pub fn new(p: &Page) -> Self {
        let w: Self = glib::Object::new();
        w.set_overflow(gtk::Overflow::Hidden);
        w.load(p);
        w
    }
    pub fn load(&self, p: &Page) {
        self.imp().image.replace(Some(library::art(p)));
        self.update(p.crop);
    }
    pub fn update(&self, crop: Crop) {
        self.imp().crop.set(crop);
        self.queue_draw();
    }
}
pub fn wire(u: &Rc<Ui>) {
    u.cover.set_cursor_from_name(Some("grab"));
    u.cover.set_tooltip_text(Some(tr(
        "Arrastra para encuadrar · Ajusta el zoom en Estilo",
    )));
    let drag = gtk::GestureDrag::new();
    let origin = Rc::new(Cell::new(None));
    let start = origin.clone();
    let weak = Rc::downgrade(u);
    drag.connect_drag_begin(move |g, _, _| {
        let Some(u) = weak.upgrade() else { return };
        let lib = u.lib.borrow();
        let crop = lib.pages[lib.current].crop;
        let image = u.cover.imp().image.borrow();
        let Some(tex) = image.as_ref() else { return };
        let (w, h) = (u.cover.width() as f64, u.cover.height() as f64);
        let (tw, th) = crop.size(w, h, tex.width() as f64, tex.height() as f64);
        start.set(Some((lib.current, crop, tw - w, th - h)));
        u.cover.set_cursor_from_name(Some("grabbing"));
        g.set_state(gtk::EventSequenceState::Claimed);
    });
    let weak = Rc::downgrade(u);
    drag.connect_drag_update(move |_, dx, dy| {
        let Some(u) = weak.upgrade() else { return };
        let Some((id, initial, x, y)) = origin.get() else {
            return;
        };
        if u.lib.borrow().current != id {
            return;
        }
        // Make a small amount of room only when there is no crop to pan.
        let crop = if initial.zoom == 0 && x < 12. && y < 12. {
            if dx.abs().max(dy.abs()) < 5. {
                return;
            }
            let enlarged = Crop {
                zoom: 25,
                ..initial
            };
            let extra = |v: f64, size: i32| v * 1.25 + size as f64 * 0.25;
            enlarged.moved(
                dx,
                dy,
                extra(x, u.cover.width()),
                extra(y, u.cover.height()),
            )
        } else {
            initial.moved(dx, dy, x, y)
        };
        if crop != u.cover.imp().crop.get() {
            u.change(|p| p.crop = crop);
            u.cover.update(crop);
            if let Some((_, s)) = u.design.zoom.borrow().as_ref() {
                s.set_value(100. + crop.zoom as f64);
            }
        }
    });
    drag.connect_drag_end(|g, _, _| {
        if let Some(w) = g.widget() {
            w.set_cursor_from_name(Some("grab"));
        }
    });
    u.cover.add_controller(drag);
}
pub fn controls(u: &Rc<Ui>, parent: &Row) {
    let row = Row::new(Horizontal, 5);
    let zoom = gtk::Scale::with_range(Horizontal, 100., 250., 5.);
    zoom.set_hexpand(true);
    zoom.set_tooltip_text(Some(tr("Zoom de portada")));
    let amount = label("100%", "subdued");
    let reset = icon("edit-undo-symbolic", tr("Centrar y restablecer zoom"));
    row.append(&label(tr("Zoom"), "subdued"));
    row.append(&zoom);
    row.append(&amount);
    row.append(&reset);
    parent.append(&row);
    let weak = Rc::downgrade(u);
    zoom.connect_value_changed(move |s| {
        let Some(u) = weak.upgrade() else { return };
        let value = s.value().round() as u8;
        amount.set_text(&format!("{value}%"));
        if u.loading.get() || !u.cover.is_visible() {
            return;
        }
        let mut crop = u.cover.imp().crop.get();
        let next = value.saturating_sub(100);
        if next == crop.zoom {
            return;
        }
        crop.zoom = next;
        u.change(|p| p.crop = crop);
        u.cover.update(crop);
    });
    bind(&reset, u, |u| {
        u.change(|p| p.crop = Crop::default());
        u.sync();
    });
    u.design.zoom.replace(Some((row, zoom)));
}
pub fn sync(u: &Ui, p: &Page) {
    u.cover.update(p.crop);
    if let Some((row, scale)) = u.design.zoom.borrow().as_ref() {
        row.set_visible(p.cover);
        scale.set_value(100. + p.crop.zoom.min(150) as f64);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framing() {
        let c = Crop::default();
        assert_eq!(c.focus(), (0.5, 0.5));
        assert_eq!(c.size(600., 100., 300., 200.), (600., 400.));
        assert_eq!(c.moved(100., -150., 0., 300.).focus(), (0.5, 1.));
        assert_eq!(c.moved(900., -900., 200., 200.).focus(), (0., 1.));
        let enlarged = Crop { zoom: 100, ..c };
        assert_eq!(enlarged.size(600., 100., 300., 200.), (1200., 800.));
        assert!(enlarged.print_style().contains("scale(2)"));
    }
}
