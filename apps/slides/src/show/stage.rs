// GTK retains the two immutable textures across frames. Only slide transitions
// use this path. Live content and the presenter preview keep the Cairo path.
use super::*;
use gtk::{graphene::Rect, subclass::prelude::*};
#[derive(Default)]
pub struct Stage {
    run: std::cell::OnceCell<std::rc::Weak<Run>>,
    cache: RefCell<Option<Pair>>,
}
#[glib::object_subclass]
impl ObjectSubclass for Stage {
    const NAME: &'static str = "HelionStage";
    type Type = DisplayArea;
    type ParentType = DrawingArea;
}
impl ObjectImpl for Stage {}
impl DrawingAreaImpl for Stage {}
impl WidgetImpl for Stage {
    fn snapshot(&self, snap: &gtk::Snapshot) {
        let widget = self.obj();
        let Some(r) = self.run.get().and_then(std::rc::Weak::upgrade) else {
            return;
        };
        let (w, h) = (widget.width(), widget.height());
        let native = widget.native();
        let renderer = native.as_ref().and_then(|n| n.renderer());
        let accelerated = renderer.is_some_and(|v| {
            matches!(
                v.type_().name(),
                "GskVulkanRenderer" | "GskGLRenderer" | "GskNglRenderer"
            )
        });
        let duration = r.transition();
        if accelerated
            && r.tick.get() < duration
            && r.mask.get() == 0
            && r.ink.borrow().is_empty()
            && r.laser.get().is_none()
            && !r.deck.slides[r.index.get()]
                .objects
                .iter()
                .any(|o| o.kind == "media")
            && std::env::var_os("HELION_CAIRO").is_none()
        {
            let scale = native.and_then(|n| n.surface()).map_or(1., |s| s.scale());
            let (x, y, z) = canvas::transform(&r.deck, w, h, 0.);
            let bounds = Rect::new(
                x as f32,
                y as f32,
                (z * r.deck.w) as f32,
                (z * r.deck.h) as f32,
            );
            let size = (
                (scale * z * r.deck.w).round() as i32,
                (scale * z * r.deck.h).round() as i32,
            );
            let mut cache = self.cache.borrow_mut();
            if cache
                .as_ref()
                .is_none_or(|c| c.start != r.since.get() || c.size != size)
            {
                *cache = Pair::new(
                    &r.deck,
                    r.since.get(),
                    size,
                    r.last.get(),
                    &r.previous.borrow(),
                    r.index.get(),
                    &r.frame(),
                );
            }
            if let Some(pair) = cache.as_ref() {
                snap.append_color(&gdk::RGBA::BLACK, &Rect::new(0., 0., w as f32, h as f32));
                let t = (r.tick.get() / duration).clamp(0., 1.);
                pair.paint(
                    snap,
                    bounds,
                    r.deck.slides[r.index.get()].transition,
                    (t * t * (3. - 2. * t)) as f32,
                );
                return;
            }
        }
        self.cache.take();
        self.parent_snapshot(snap);
    }
}
glib::wrapper! {
 pub struct DisplayArea(ObjectSubclass<Stage>) @extends gtk::DrawingArea,gtk::Widget,@implements gtk::Accessible,gtk::Buildable,gtk::ConstraintTarget;
}
pub(super) fn area() -> DrawingArea {
    glib::Object::new::<DisplayArea>().upcast()
}
pub(super) fn bind(area: &DrawingArea, r: &Rc<Run>) {
    if let Some(a) = area.downcast_ref::<DisplayArea>() {
        let _ = a.imp().run.set(Rc::downgrade(r));
    }
}
struct Pair {
    start: Instant,
    size: (i32, i32),
    outgoing: gdk::MemoryTexture,
    incoming: gdk::MemoryTexture,
}
impl Pair {
    fn new(
        d: &Deck,
        start: Instant,
        size: (i32, i32),
        last: usize,
        previous: &[animation::Pose],
        i: usize,
        frame: &[animation::Pose],
    ) -> Option<Self> {
        let (w, h) = size;
        if w < 1 || h < 1 || i64::from(w) * i64::from(h) > 8_400_000 || w > 8192 || h > 8192 {
            return None;
        }
        let raster = |idx, poses: &[animation::Pose]| {
            let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h).ok()?;
            let c = cairo::Context::new(&s).ok()?;
            c.scale(w as f64 / d.w, h as f64 / d.h);
            render::scene(&c, d, idx, Some(poses));
            c.status().ok()?;
            drop(c);
            let stride = s.stride() as usize;
            let bytes = glib::Bytes::from_owned(s.data().ok()?.to_vec());
            Some(gdk::MemoryTexture::new(
                w,
                h,
                gdk::MemoryFormat::B8g8r8a8Premultiplied,
                &bytes,
                stride,
            ))
        };
        Some(Self {
            start,
            size,
            outgoing: raster(last, previous)?,
            incoming: raster(i, frame)?,
        })
    }
    fn paint(&self, snap: &gtk::Snapshot, b: Rect, effect: usize, t: f32) {
        let shifted = |x: f32| Rect::new(b.x() + x * b.width(), b.y(), b.width(), b.height());
        snap.push_clip(&b);
        snap.append_texture(&self.outgoing, &shifted(if effect == 3 { -t } else { 0. }));
        if effect == 1 {
            snap.push_opacity(t as f64);
            snap.append_texture(&self.incoming, &b);
            snap.pop();
        } else {
            snap.append_texture(&self.incoming, &shifted(1. - t));
        }
        snap.pop();
    }
}

#[test]
#[ignore = "Needs a GTK display. Draws to off-screen textures only."]
fn transition_benchmark() {
    adw::init().unwrap();
    let win = gtk::Window::new();
    gtk::prelude::WidgetExt::realize(&win);
    let renderer = win.renderer().unwrap();
    let d = office::read(Path::new("assets/Datos.mslide")).unwrap();
    let pose = |i: usize| animation::Timeline::new(&d.slides[i]).frame(0, f64::INFINITY);
    let (a, b) = (pose(1), pose(2));
    let (w, h) = (1920, 1080);
    let bounds = Rect::new(0., 0., w as f32, h as f32);
    let make = || Pair::new(&d, Instant::now(), (w, h), 1, &a, 2, &b).unwrap();
    let mut data = vec![0; w as usize * h as usize * 4];
    let mut frame = |effect: usize, t: f32, pair: Option<&Pair>| {
        let snap = gtk::Snapshot::new();
        if let Some(p) = pair {
            p.paint(&snap, bounds, effect, t)
        } else {
            let c = snap.append_cairo(&bounds);
            canvas::fit(&c, &d, w, h, 0.);
            c.save().unwrap();
            if effect == 3 {
                c.translate(-d.w * t as f64, 0.)
            }
            render::scene(&c, &d, 1, Some(&a));
            c.restore().unwrap();
            if effect == 1 {
                c.push_group()
            } else {
                c.translate(d.w * (1. - t as f64), 0.)
            }
            render::scene(&c, &d, 2, Some(&b));
            if effect == 1 {
                c.pop_group_to_source().unwrap();
                c.paint_with_alpha(t as f64).unwrap()
            }
        }
        let tex = renderer.render_texture(snap.to_node().unwrap(), Some(&bounds));
        tex.download(&mut data, w as usize * 4);
        data.clone()
    };
    let cached = make();
    for effect in 1..=3 {
        let original = frame(effect, 0.5, None);
        let gpu = frame(effect, 0.5, Some(&cached));
        let diff = original
            .iter()
            .zip(&gpu)
            .map(|(x, y)| x.abs_diff(*y) as f64)
            .sum::<f64>()
            / gpu.len() as f64;
        eprintln!("effect={effect} mean absolute byte difference={diff:.3}");
        assert!(diff < 2.);
    }
    for accelerated in [false, true] {
        let start = Instant::now();
        for effect in 1..=3 {
            let pair = accelerated.then(make);
            for n in 0..20 {
                frame(effect, n as f32 / 20., pair.as_ref());
            }
        }
        eprintln!(
            "{} cached={accelerated} elapsed={:?} for 60 frames",
            renderer.type_().name(),
            start.elapsed()
        )
    }
    win.destroy()
}
