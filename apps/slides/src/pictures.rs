use super::*;

fn picture(bytes: &[u8], name: String) -> Option<Obj> {
    let data = Arc::new(glib::base64_encode(bytes).to_string());
    let p = render::pix(&data)?;
    Some(Obj {
        data,
        name,
        ..Obj::new("image", 0., 0., p.width() as f64, p.height() as f64)
    })
}
fn place(u: &Rc<Ui>, mut items: Vec<Obj>, point: Option<(f64, f64)>) {
    if items.is_empty() {
        u.error(tr("Imagen no válida"));
        return;
    }
    editor::finish(u, false);
    u.change(|d, i| {
        let n = items.len();
        let cols = (n as f64).sqrt().ceil() as usize;
        let rows = n.div_ceil(cols);
        let (w, h) = if n == 1 {
            (d.w * 0.60, d.h * 0.65)
        } else {
            (d.w * 0.9, d.h * 0.9)
        };
        let (cx, cy) = point.unwrap_or((d.w / 2., d.h / 2.));
        let x = (cx - w / 2.).clamp(0., d.w - w);
        let y = (cy - h / 2.).clamp(0., d.h - h);
        let (cw, ch) = (w / cols as f64, h / rows as f64);
        for (k, o) in items.iter_mut().enumerate() {
            let scale = (cw / o.w).min(ch / o.h) * if n > 1 { 0.94 } else { 1. };
            o.w *= scale;
            o.h *= scale;
            o.x = x + cw * (k % cols) as f64 + (cw - o.w) / 2.;
            o.y = y + ch * (k / cols) as f64 + (ch - o.h) / 2.;
        }
        let objs = &mut d.slides[i].objects;
        let start = objs.len();
        objs.append(&mut items);
        u.sel.replace((start..objs.len()).collect());
    });
    u.canvas.grab_focus();
}
fn files(u: &Rc<Ui>, list: gdk::FileList, point: Option<(f64, f64)>) {
    let files = list.files();
    let items: Vec<_> = files
        .iter()
        .filter_map(|f| {
            let path = f.path()?;
            let name = path.file_name()?.to_string_lossy().into_owned();
            picture(&fs::read(path).ok()?, name)
        })
        .collect();
    let skipped = files.len() - items.len();
    place(u, items, point);
    if skipped > 0 {
        u.status
            .set_text(&format!("{} ({skipped})", tr("Imagen no válida")))
    }
}
fn texture(u: &Rc<Ui>, t: &gdk::Texture, point: Option<(f64, f64)>) {
    place(
        u,
        picture(&t.save_to_png_bytes(), String::new())
            .into_iter()
            .collect(),
        point,
    )
}
pub fn paste(u: &Rc<Ui>, cb: &gdk::Clipboard) -> bool {
    let formats = cb.formats();
    let weak = Rc::downgrade(u);
    if formats.contains_type(gdk::FileList::static_type())
        || formats.contain_mime_type("text/uri-list")
    {
        cb.read_value_async(
            gdk::FileList::static_type(),
            glib::Priority::DEFAULT,
            gio::Cancellable::NONE,
            move |value| {
                if let Some(u) = weak.upgrade() {
                    match value.ok().and_then(|v| v.get::<gdk::FileList>().ok()) {
                        Some(list) => files(&u, list, None),
                        None => u.error(tr("Imagen no válida")),
                    }
                }
            },
        );
    } else if formats.contains_type(gdk::Texture::static_type())
        || formats.mime_types().iter().any(|s| s.starts_with("image/"))
    {
        cb.read_texture_async(gio::Cancellable::NONE, move |value| {
            if let Some(u) = weak.upgrade() {
                if let Ok(Some(t)) = value {
                    texture(&u, &t, None)
                } else {
                    u.error(tr("Imagen no válida"))
                }
            }
        });
    } else {
        return false;
    }
    true
}
pub fn wire(u: &Rc<Ui>) {
    let target = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    target.set_types(&[gdk::FileList::static_type(), gdk::Texture::static_type()]);
    let weak = Rc::downgrade(u);
    target.connect_drop(move |_, v, x, y| {
        let Some(u) = weak.upgrade() else {
            return false;
        };
        let (x, y, _) = canvas::coords(&u, x, y);
        if let Ok(list) = v.get::<gdk::FileList>() {
            files(&u, list, Some((x, y)))
        } else if let Ok(t) = v.get::<gdk::Texture>() {
            texture(&u, &t, Some((x, y)))
        } else {
            return false;
        }
        true
    });
    u.canvas.add_controller(target)
}

// Crop is stored as a cover scale and fractions of the overflow on each axis.
#[derive(Clone, Copy, Debug)]
struct Frame {
    l: f64,
    t: f64,
    r: f64,
    b: f64,
}
impl Frame {
    fn full(w: f64, h: f64) -> Self {
        Self {
            l: 0.,
            t: 0.,
            r: w,
            b: h,
        }
    }
    fn load(o: &Obj, w: f64, h: f64) -> Self {
        if o.crop <= 1. && !o.framed && !o.oval {
            return Self::full(w, h);
        }
        let scale = (o.w / w).max(o.h / h) * o.crop;
        let (cw, ch) = (o.w / scale, o.h / scale);
        let l = (w - cw) * o.crop_origin[0];
        let t = (h - ch) * o.crop_origin[1];
        Self {
            l,
            t,
            r: l + cw,
            b: t + ch,
        }
    }
    fn apply(self, o: &mut Obj, w: f64, h: f64) {
        let (cw, ch) = (self.r - self.l, self.b - self.t);
        let k = (o.w / cw).min(o.h / ch);
        let (x, y) = o.center();
        o.w = cw * k;
        o.h = ch * k;
        o.x = x - o.w / 2.;
        o.y = y - o.h / 2.;
        o.crop = (w / cw).min(h / ch).max(1.);
        o.crop_origin = [
            if w - cw > 1e-8 {
                self.l / (w - cw)
            } else {
                0.5
            },
            if h - ch > 1e-8 {
                self.t / (h - ch)
            } else {
                0.5
            },
        ];
        o.framed = cw < w - 1e-8 || ch < h - 1e-8;
    }
    fn handle(self, x: f64, y: f64) -> (i8, i8) {
        let axis = |p: f64, a: f64, b: f64| {
            if (p - a).abs() < 10. {
                -1
            } else if (p - b).abs() < 10. {
                1
            } else {
                0
            }
        };
        (axis(x, self.l, self.r), axis(y, self.t, self.b))
    }
    fn moved(self, (i, j): (i8, i8), dx: f64, dy: f64, w: f64, h: f64) -> Self {
        let mut f = self;
        if (i, j) == (0, 0) {
            let a = dx.clamp(-self.l, (w - self.r).max(-self.l));
            let b = dy.clamp(-self.t, (h - self.b).max(-self.t));
            f.l += a;
            f.r += a;
            f.t += b;
            f.b += b;
        } else {
            let m = 24_f64
                .min(w)
                .min(h)
                .min(self.r - self.l)
                .min(self.b - self.t);
            if i < 0 {
                f.l = (self.l + dx).max(0.).min(self.r - m)
            }
            if i > 0 {
                f.r = (self.r + dx).min(w).max(self.l + m)
            }
            if j < 0 {
                f.t = (self.t + dy).max(0.).min(self.b - m)
            }
            if j > 0 {
                f.b = (self.b + dy).min(h).max(self.t + m)
            }
        }
        f
    }
}
pub fn crop(u: &Rc<Ui>) {
    let Some((j, o)) = tools::selected(u).filter(|(_, o)| o.kind == "image" && !o.locked) else {
        u.status.set_text(tr("Selecciona una imagen desbloqueada"));
        return;
    };
    let Some(p) = render::pix(&o.data) else {
        return;
    };
    let z = (650. / p.width() as f64).min(410. / p.height() as f64);
    let (w, h) = (p.width() as f64 * z, p.height() as f64 * z);
    let frame = Rc::new(Cell::new(Frame::load(&o, w, h)));
    let (win, col) = tools::dialog(u, "Recortar");
    col.append(&label(tr("Arrastra el marco o sus bordes"), "dim-label"));
    let area = DrawingArea::builder()
        .content_width(w.ceil() as i32 + 24)
        .content_height(h.ceil() as i32 + 24)
        .halign(gtk::Align::Center)
        .build();
    let f = frame.clone();
    area.set_draw_func(move |_, c, _, _| {
        c.translate(12., 12.);
        c.save().unwrap();
        c.scale(z, z);
        c.set_source_pixbuf(&p, 0., 0.);
        c.paint().unwrap();
        c.restore().unwrap();
        let Frame { l, t, r, b } = f.get();
        c.set_fill_rule(cairo::FillRule::EvenOdd);
        c.rectangle(0., 0., w, h);
        c.rectangle(l, t, r - l, b - t);
        c.set_source_rgba(0., 0., 0., 0.6);
        c.fill().unwrap();
        c.set_source_rgba(1., 1., 1., 0.55);
        c.set_line_width(1.);
        for k in [1., 2.] {
            let (x, y) = (l + (r - l) * k / 3., t + (b - t) * k / 3.);
            c.move_to(x, t);
            c.line_to(x, b);
            c.move_to(l, y);
            c.line_to(r, y);
        }
        c.stroke().unwrap();
        c.set_source_rgb(0.14, 0.45, 0.95);
        c.set_line_width(2.);
        c.rectangle(l, t, r - l, b - t);
        c.stroke().unwrap();
        for (i, j) in geometry::HANDLES {
            let x = (l + r + (r - l) * i as f64) / 2.;
            let y = (t + b + (b - t) * j as f64) / 2.;
            c.rectangle(x - 5., y - 5., 10., 10.);
            c.set_source_rgb(1., 1., 1.);
            c.fill_preserve().unwrap();
            c.set_source_rgb(0.14, 0.45, 0.95);
            c.stroke().unwrap()
        }
    });
    let motion = gtk::EventControllerMotion::new();
    let f = frame.clone();
    motion.connect_motion(move |g, x, y| {
        let cursor = match f.get().handle(x - 12., y - 12.) {
            (0, 0) => "move",
            (0, _) => "ns-resize",
            (_, 0) => "ew-resize",
            (i, j) if i == j => "nwse-resize",
            _ => "nesw-resize",
        };
        if let Some(a) = g.widget() {
            a.set_cursor_from_name(Some(cursor))
        }
    });
    area.add_controller(motion);
    let drag = gtk::GestureDrag::new();
    let state = Rc::new(Cell::new((frame.get(), (0, 0))));
    let (f, start) = (frame.clone(), state.clone());
    drag.connect_drag_begin(move |_, x, y| start.set((f.get(), f.get().handle(x - 12., y - 12.))));
    let f = frame.clone();
    drag.connect_drag_update(move |g, dx, dy| {
        let (orig, handle) = state.get();
        f.set(orig.moved(handle, dx, dy, w, h));
        if let Some(a) = g.widget() {
            a.queue_draw()
        }
    });
    area.add_controller(drag);
    area.set_cursor_from_name(Some("move"));
    col.append(&area);
    let reset = Button::with_label(tr("Restablecer"));
    let f = frame.clone();
    reset.connect_clicked(move |_| {
        f.set(Frame::full(w, h));
        area.queue_draw()
    });
    col.append(&reset);
    tools::apply(u, &win, &col, move |u| {
        u.change(|d, i| frame.get().apply(&mut d.slides[i].objects[j], w, h))
    });
}
#[test]
fn pan_crop_roundtrip() {
    let mut o = Obj::new("image", 10., 50., 800., 400.);
    let f = Frame::full(600., 300.)
        .moved((1, 1), -260., -110., 600., 300.)
        .moved((0, 0), 68., 50., 600., 300.);
    f.apply(&mut o, 600., 300.);
    assert!((o.w / o.h - 340. / 190.).abs() < 1e-8);
    let loaded = Frame::load(&o, 600., 300.);
    assert!((loaded.l - 68.).abs() < 1e-8 && (loaded.b - 240.).abs() < 1e-8);
}
