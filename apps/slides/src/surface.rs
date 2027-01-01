use super::*;
use cairo::Context as C;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Default, Debug, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub enum Material {
    #[default]
    Flat,
    Matte,
    Glass,
    Frosted,
    Metal,
    Pearl,
    Gloss,
}
use Material::*;
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Finish {
    pub material: Material,
    pub transparency: Option<u8>,
    pub rounding: Option<u8>,
    pub depth: u8,
    pub angle: i16,
    pub light: u8,
    pub roughness: u8,
    pub ring: bool,
    pub palette: u8,
    pub shade: bool,
}
impl Default for Finish {
    fn default() -> Self {
        Self {
            material: Flat,
            transparency: None,
            rounding: None,
            depth: 0,
            angle: 55,
            light: 65,
            roughness: 45,
            ring: false,
            palette: 0,
            shade: false,
        }
    }
}
pub fn chart(k: &str) -> bool {
    matches!(k, "pie" | "column" | "bar" | "plot")
}
pub fn supported(o: &Obj) -> bool {
    !o.locked && (chart(&o.kind) || o.kind != "line" && shapes::lookup(&o.kind).is_some())
}

pub fn series(o: &Obj, i: usize) -> &str {
    if o.surface.palette == 0
        && let Some(color) = o.sheet.series_colors.get(i).filter(|s| !s.is_empty())
    {
        return color;
    }
    const SETS: [[&str; 6]; 3] = [
        [
            "#f47861", "#f7a448", "#ebcc9d", "#50496e", "#549a9c", "#bb6689",
        ],
        [
            "#397ad9", "#43cfc2", "#7564cc", "#97bee9", "#118994", "#374872",
        ],
        [
            "#794fc2", "#dc658b", "#f69767", "#454395", "#64adb4", "#ae92db",
        ],
    ];
    if let Some(p) = SETS.get(o.surface.palette.wrapping_sub(1) as usize) {
        p[i % p.len()]
    } else {
        render::series_color(i)
    }
}
impl Finish {
    pub fn transparency(self) -> u8 {
        self.transparency
            .unwrap_or(match self.material {
                Glass => 40,
                Frosted => 18,
                _ => 0,
            })
            .min(100)
    }
    pub fn alpha(self) -> f64 {
        1. - self.transparency() as f64 / 100.
    }
    pub fn round(self) -> f64 {
        self.rounding.unwrap_or(0).min(100) as f64 / 200.
    }
    // Composite the whole solid once, including the extruded back layers.
    // Limit the intermediate surface to the painted region.
    pub fn layer(self, c: &C, draw: impl FnOnce()) {
        let alpha = self.alpha();
        if alpha >= 1. {
            draw();
            return;
        }
        if alpha <= 0. {
            return;
        }
        c.push_group();
        draw();
        c.pop_group_to_source().unwrap();
        c.paint_with_alpha(alpha).unwrap();
    }

    pub fn active(self) -> bool {
        self.material != Flat || self.depth > 0 || self.shade
    }
    pub fn amount(self) -> f64 {
        self.depth.min(100) as f64 / 100.
    }
    fn dir(self) -> (f64, f64) {
        let (s, c) = (self.angle as f64).to_radians().sin_cos();
        (c, s)
    }
    fn gradient(self, c: &C, base: &str, shade: f64) {
        let (r, g, b) = render::rgb(base);
        let (x, y, a, z) = c.path_extents().unwrap();
        let grad = cairo::LinearGradient::new(x, y, a.max(x + 0.01), z.max(y + 0.01));
        let rough = self.roughness.min(100) as f64 / 100.;
        let stops: &[(f64, f64)] = match self.material {
            Flat => &[(0., 0.), (1., 0.)],
            Matte => &[(0., 0.35), (0.7, 0.), (1., -0.13)],
            Frosted => &[
                (0., 0.62 - rough * 0.4),
                (0.32 + rough * 0.44, 0.1 * rough),
                (1., 0.26),
            ],
            Glass => &[
                (0., 0.83),
                (0.26, 0.16),
                (0.45, 0.34),
                (0.47, 0.02),
                (0.77, -0.14),
                (1., 0.53),
            ],
            Metal => &[
                (0., -0.42),
                (0.21, 0.32),
                (0.39, 0.85),
                (0.51, -0.22),
                (0.77, 0.24),
                (1., -0.36),
            ],
            Pearl => &[(0., 0.25), (0.38, 0.89), (0.72, 0.41), (1., -0.1)],
            Gloss => &[(0., 0.61), (0.45, 0.14), (0.46, -0.08), (1., 0.17)],
        };
        for &(t, v) in stops {
            let k = (shade + v * self.light.min(100) as f64 / 80.).clamp(-1., 1.);
            let tone = |n: f64| n * (1. - k.abs()) + k.max(0.);
            grad.add_color_stop_rgba(t, tone(r), tone(g), tone(b), 1.);
        }
        c.set_source(&grad).unwrap()
    }
    // The current path is the front face. Keep it intact for the outline.
    pub fn face(self, c: &C, base: &str, dx: f64, dy: f64) {
        c.save().unwrap();
        let contour = c.copy_path().unwrap();
        let shift = |x: f64, y: f64| {
            c.new_path();
            c.save().unwrap();
            c.translate(x, y);
            c.append_path(&contour);
            c.restore().unwrap();
        };
        let (r, g, b) = render::rgb(base);
        if self.shade {
            let (x, y, a, z) = c.path_extents().unwrap();
            let blur = ((a - x).min(z - y) * 0.14).clamp(1., 12.);
            c.set_line_join(cairo::LineJoin::Round);
            shift(dx, dy + blur * 0.55);
            c.set_source_rgba(r * 0.4, g * 0.4, b * 0.4, 0.032);
            for i in 1..=8 {
                c.set_line_width(blur * i as f64 * 0.28);
                c.stroke_preserve().unwrap()
            }
        }
        let steps = dx.hypot(dy).ceil().min(32.) as usize;
        if steps > 0 {
            let (_, y, _, bottom) = c.path_extents().unwrap();
            let side = cairo::LinearGradient::new(0., y, 0., bottom.max(y + 0.1));
            for (t, k) in [(0., 0.72), (0.62, 0.55), (1., 0.84)] {
                side.add_color_stop_rgb(t, r * k, g * k, b * k)
            }
            c.set_source(&side).unwrap();
            for j in (1..=steps).rev() {
                let k = j as f64 / steps as f64;
                shift(dx * k, dy * k);
                c.fill().unwrap()
            }
        }
        shift(0., 0.);
        self.gradient(c, base, 0.);
        c.fill_preserve().unwrap();
        if self.material != Flat {
            c.set_source_rgba(1., 1., 1., self.light.min(100) as f64 / 200.);
            c.set_line_width(1.3);
            c.set_line_join(cairo::LineJoin::Round);
            c.stroke_preserve().unwrap()
        }
        c.restore().unwrap();
    }
    pub fn shape(self, c: &C, base: &str, w: f64, h: f64) {
        let (x, y) = self.dir();
        let t = w.min(h) * 0.2 * self.amount();
        self.face(c, base, x * t, y * t);
    }
    pub fn sector(
        self,
        c: &C,
        base: &str,
        cx: f64,
        cy: f64,
        r: f64,
        start: f64,
        end: f64,
        gpu: bool,
    ) {
        if end <= start {
            return;
        }
        let depth = self.amount() * r * 0.32;

        let gap = if end - start < TAU - 0.0001 {
            (end - start).min(if self.ring { 0.045 } else { 0.09 }) * 0.25
        } else {
            0.
        };
        let tilt = 1. - self.amount() * 0.32;
        let (dx, dy) = self.dir();
        c.save().unwrap();
        c.translate(cx - depth * dx / 2., cy - depth * dy / 2.);
        c.scale(1., tilt);
        c.new_path();
        let (a, b) = (start + gap, end - gap);
        let inner = if self.ring { r * 0.56 } else { 0. };
        let radius = if gap == 0. {
            0.
        } else {
            (r - inner).min(r * 0.6).min((b - a) * r * 0.54) * self.round()
        };
        let corner = |angle: f64, dist: f64, to: f64, len: f64| {
            let (x, y) = (angle.cos() * dist, angle.sin() * dist);
            c.curve_to(x, y, x, y, to.cos() * len, to.sin() * len)
        };
        c.arc(0., 0., r, a + radius / r, b - radius / r);
        corner(b, r, b, r - radius);
        if self.ring {
            c.line_to(b.cos() * (inner + radius), b.sin() * (inner + radius));
            corner(b, inner, b - radius / inner, inner);
            c.arc_negative(0., 0., inner, b - radius / inner, a + radius / inner);
            corner(a, inner, a, inner + radius);
        } else {
            c.line_to(b.cos() * radius, b.sin() * radius);
            corner(0., 0., a, radius);
        }
        c.line_to(a.cos() * (r - radius), a.sin() * (r - radius));
        corner(a, r, a + radius / r, r);
        c.close_path();
        let (vx, vy) = (depth * dx, depth * dy / tilt);
        self.layer(c, || {
            if gpu && self.material == Frosted && depth > 0.1 {
                let half = r + vx.abs().max(vy.abs()) / 2. + 2.;
                let path = c.copy_path().unwrap();
                c.new_path();
                if material_gpu::paint(
                    c,
                    self,
                    base,
                    [vx / 2. - half, vy / 2. - half, half * 2., half * 2.],
                    [1., r, inner, depth],
                    [a, b, vx, vy],
                ) {
                    return;
                }
                c.append_path(&path);
            }
            self.face(c, base, vx, vy)
        });
        c.new_path();
        c.restore().unwrap()
    }
    pub fn column(self, c: &C, base: &str, x: f64, y: f64, w: f64, h: f64, bar: bool) {
        if w == 0. || h == 0. {
            return;
        }
        c.save().unwrap();
        c.translate(x, y);
        if bar {
            c.transform(cairo::Matrix::new(0., 1., 1., 0., 0., 0.))
        }
        let (w, h) = if bar { (h, w) } else { (w, h) };
        let width = w * 0.9;
        c.translate(w * 0.05, 0.);
        let (dx, dy) = self.dir();
        let depth = (width * 0.47).min(h.abs() * 0.48) * self.amount();
        let split = width * (0.5 + dx * 0.32);
        let rise = depth * (0.65 + dy * 0.35) * h.signum();
        let surface = |pts: &[(f64, f64)], shade: f64| {
            c.new_path();
            for &(x, y) in pts {
                c.line_to(x, y)
            }
            c.close_path();
            self.gradient(c, base, shade);
            c.fill_preserve().unwrap();
            c.set_source_rgba(1., 1., 1., self.light.min(100) as f64 / 285.);
            c.set_line_width(0.9);
            c.set_line_join(cairo::LineJoin::Round);
            c.stroke().unwrap();
        };
        let pad = width.max(16.);
        c.rectangle(-pad, h.min(0.) - pad, width + 2. * pad, h.abs() + 2. * pad);
        c.clip();
        self.layer(c, || {
            if self.shade {
                c.save().unwrap();
                c.translate(width / 2., rise / 2.);
                c.scale(width.max(0.1) * 0.84, (depth * 0.9).max(3.));
                let g = cairo::RadialGradient::new(0., 0., 0., 0., 0., 1.);
                let (r, gc, b) = render::rgb(base);
                g.add_color_stop_rgba(0., r * 0.6, gc * 0.6, b * 0.6, 0.37);
                g.add_color_stop_rgba(1., r, gc, b, 0.);
                c.arc(0., 0., 1., 0., TAU);
                c.set_source(&g).unwrap();
                c.fill().unwrap();
                c.restore().unwrap();
            }
            if self.material == Frosted && depth > 0.1 {
                c.save().unwrap();
                c.translate(0., h);
                c.scale(1., -h.signum());
                let done = material_gpu::paint(
                    c,
                    self,
                    base,
                    [0., 0., width, h.abs()],
                    [0., rise.abs(), std::f64::consts::FRAC_PI_4 + dx * 0.44, 0.],
                    [0.; 4],
                );
                c.restore().unwrap();
                if done {
                    return;
                }
            }
            if self.round() > 0. {
                c.new_path();
                if depth < 0.1 {
                    c.save().unwrap();
                    c.translate(0., h.min(0.));
                    shapes::rounded(c, "rect", width, h.abs(), self.rounding);
                    c.restore().unwrap()
                } else {
                    shapes::polygon(
                        c,
                        &[
                            (0., rise),
                            (split, 0.),
                            (width, rise),
                            (width, h - rise),
                            (width - split, h),
                            (0., h - rise),
                        ],
                        self.round(),
                    )
                }
                c.clip()
            }
            if depth < 0.1 {
                surface(&[(0., 0.), (width, 0.), (width, h), (0., h)], 0.);
            } else {
                let t = h - rise;
                surface(
                    &[(0., rise), (split, 0.), (split, h - 2. * rise), (0., t)],
                    -0.04,
                );
                surface(
                    &[
                        (split, 0.),
                        (width, rise),
                        (width, t),
                        (split, h - 2. * rise),
                    ],
                    -0.24,
                );
                surface(
                    &[
                        (0., t),
                        (width - split, h),
                        (width, t),
                        (split, h - 2. * rise),
                    ],
                    0.21,
                );
            }
        });
        c.restore().unwrap()
    }
}

pub fn preview(
    d: Rc<Deck>,
    draft: Rc<RefCell<Obj>>,
    state: Rc<Cell<Finish>>,
    w: i32,
    h: i32,
    checker: bool,
) -> DrawingArea {
    let a = DrawingArea::builder()
        .content_width(w)
        .content_height(h)
        .build();
    a.set_draw_func(move |_, c, w, h| {
        let (w, h) = (w as f64, h as f64);
        shapes::path(c, "roundRect", w, h);
        render::color(c, d.color("paper"));
        c.fill_preserve().unwrap();
        c.clip();
        // A checkerboard in the inspector only makes the transmitted light visible.
        if checker && state.get().transparency() > 0 {
            let (r, g, b) = render::rgb(d.color("ink"));
            c.set_source_rgba(r, g, b, 0.14);
            for row in 0..(h / 18.).ceil() as i32 {
                for col in ((row % 2)..(w / 18.).ceil() as i32).step_by(2) {
                    c.rectangle(col as f64 * 18., row as f64 * 18., 18., 18.);
                }
            }
            c.fill().unwrap();
        }
        let mut o = draft.borrow().clone();
        o.x = 0.;
        o.y = 0.;
        o.angle = 0.;
        if !chart(&o.kind) && o.fill.is_empty() {
            o.fill = "accent".into()
        }
        let z = (w / o.w).min(h / o.h) * if chart(&o.kind) { 0.92 } else { 0.72 };
        c.translate((w - o.w * z) / 2., (h - o.h * z) / 2.);
        c.scale(z, z);
        let mut sample = o;
        sample.surface = state.get();
        render::draw(c, &d, &sample, 0);
    });
    a
}
fn tile(name: &str, child: &DrawingArea) -> gtk::ToggleButton {
    let b = gtk::ToggleButton::builder()
        .css_classes(["flat", "sample-tile"])
        .build();
    let col = Row::new(Vertical, 4);
    col.append(child);
    let caption = Label::new(Some(tr(name)));
    caption.add_css_class("caption");
    caption.set_ellipsize(gtk::pango::EllipsizeMode::End);
    b.set_tooltip_text(Some(tr(name)));
    col.append(&caption);
    b.set_child(Some(&col));
    b.update_property(&[gtk::accessible::Property::Label(tr(name))]);
    b
}
pub fn open(u: &Rc<Ui>) {
    let d = u.deck.borrow();
    let Some(o) = u
        .sel
        .borrow()
        .iter()
        .rev()
        .filter_map(|&j| d.slides[u.index.get()].objects.get(j))
        .find(|o| supported(o))
        .cloned()
    else {
        drop(d);
        u.error(tr("Selecciona una forma o un gráfico"));
        return;
    };
    drop(d);
    let (win, col) = tools::dialog(u, "Materiales y 3D");
    win.set_default_size(860, 460);
    let (widget, state) = panel(u, Rc::new(RefCell::new(o)));
    col.append(&widget);
    tools::apply(u, &win, &col, move |u| {
        u.objects(|o| {
            if supported(o) {
                let mut f = state.get();
                if !chart(&o.kind) {
                    f.palette = 0;
                    if f.active() {
                        o.gradient.clear()
                    }
                    if o.fill.is_empty() && f.active() {
                        o.fill = "accent".into()
                    }
                }
                if o.kind != "pie" {
                    f.ring = false
                }
                o.surface = f;
            }
        })
    })
}

pub fn panel(u: &Ui, draft: Rc<RefCell<Obj>>) -> (Row, Rc<Cell<Finish>>) {
    let d = u.deck.borrow();
    let style = Rc::new(
        d.local_style(u.index.get())
            .unwrap_or_else(|| d.style_only()),
    );
    let o = draft.borrow().clone();
    let body = Row::new(Vertical, 9);
    let state = Rc::new(Cell::new(o.surface));
    let view = preview(style.clone(), draft, state.clone(), 255, 144, true);
    view.set_hexpand(true);
    view.set_vexpand(true);
    view.connect_map(|v| v.queue_draw());
    let refresh = Rc::new({
        let state = state.clone();
        let a = view.downgrade();
        move |f: Finish| {
            state.set(f);
            if let Some(a) = a.upgrade() {
                a.queue_draw()
            }
        }
    });
    let row = Row::new(Horizontal, 6);
    row.set_homogeneous(true);
    body.append(&row);
    let opacity = gtk::Adjustment::new(o.surface.transparency() as f64, 0., 100., 1., 10., 0.);
    let relief = gtk::Adjustment::new(o.surface.depth as f64, 0., 100., 1., 10., 0.);
    let mut frost_button = None;
    let mut group = None;
    for (name, mat) in [
        ("Plano", Flat),
        ("Mate", Matte),
        ("Cristal", Glass),
        ("Cristal mate", Frosted),
        ("Metal", Metal),
        ("Perla", Pearl),
        ("Brillo", Gloss),
    ] {
        if mat == Frosted && !matches!(o.kind.as_str(), "column" | "bar" | "pie") {
            continue;
        }
        let mut item = Obj::new("roundRect", 0., 0., 100., 82.);
        item.fill = if !chart(&o.kind) && !o.fill.is_empty() {
            o.fill.clone()
        } else {
            "accent".into()
        };
        let sample = Finish {
            material: mat,
            depth: if mat == Flat { 0 } else { 60 },
            ..Default::default()
        };
        let b = tile(
            name,
            &preview(
                style.clone(),
                Rc::new(RefCell::new(item)),
                Rc::new(Cell::new(sample)),
                58,
                48,
                false,
            ),
        );
        b.set_group(group.as_ref());
        group.get_or_insert_with(|| b.clone());
        b.set_active(mat == o.surface.material);
        if mat == Frosted {
            frost_button = Some(b.clone());
        }
        let set = refresh.clone();
        let s = state.clone();
        let adj = opacity.clone();
        let depth = relief.clone();
        b.connect_toggled(move |b| {
            if b.is_active() {
                let f = Finish {
                    material: mat,
                    ..s.get()
                };
                set(f);
                adj.set_value(f.transparency() as f64);
                if mat == Frosted && f.depth == 0 {
                    depth.set_value(68.)
                }
            }
        });
        row.append(&b);
    }
    let grid = gtk::Grid::builder()
        .column_spacing(12)
        .row_spacing(2)
        .build();
    let mut sliders = vec![];
    for (i, (name, lo, hi, value)) in [
        ("Profundidad", 0., 100., o.surface.depth as f64),
        ("Ángulo 3D", -180., 180., o.surface.angle as f64),
        ("Iluminación", 0., 100., o.surface.light as f64),
        ("Transparencia", 0., 100., o.surface.transparency() as f64),
        (
            "Redondeo",
            0.,
            100.,
            o.surface
                .rounding
                .unwrap_or(if o.kind == "roundRect" { 33 } else { 0 }) as f64,
        ),
        ("Rugosidad", 0., 100., o.surface.roughness as f64),
    ]
    .into_iter()
    .enumerate()
    {
        if i == 5 && !matches!(o.kind.as_str(), "bar" | "column" | "pie") {
            continue;
        }
        if i == 4
            && matches!(
                o.kind.as_str(),
                "ellipse" | "cloud" | "heart" | "donut" | "plot"
            )
        {
            continue;
        }
        let a = gtk::Scale::with_range(Horizontal, lo, hi, 1.);
        if i == 0 {
            a.set_adjustment(&relief)
        }
        if i == 3 {
            a.set_adjustment(&opacity)
        }
        a.set_width_request(130);
        a.set_draw_value(false);
        let spin = gtk::SpinButton::new(Some(&a.adjustment()), 1., 0);
        spin.set_numeric(true);
        spin.set_width_chars(4);
        spin.update_property(&[gtk::accessible::Property::Label(tr(name))]);
        if i == 5 {
            if let Some(b) = &frost_button {
                for slider in [
                    spin.upcast_ref::<gtk::Widget>(),
                    a.upcast_ref::<gtk::Widget>(),
                ] {
                    b.bind_property("active", slider, "sensitive")
                        .sync_create()
                        .build();
                }
            }
        }
        grid.attach(&spin, 2, i as i32, 1, 1);
        grid.attach(
            &Label::new(Some(if i == 1 { "°" } else { "%" })),
            3,
            i as i32,
            1,
            1,
        );
        a.set_digits(0);
        a.set_value(value);
        a.update_property(&[gtk::accessible::Property::Label(tr(name))]);
        let set = refresh.clone();
        let s = state.clone();
        a.connect_value_changed(move |a| {
            let mut f = s.get();
            let v = a.value().round();
            match i {
                0 => f.depth = v as u8,
                1 => f.angle = v as i16,
                2 => f.light = v as u8,
                3 => {
                    if f.transparency() != v as u8 {
                        f.transparency = Some(v as u8)
                    }
                }
                4 => f.rounding = Some(v as u8),
                _ => f.roughness = v as u8,
            }
            set(f)
        });
        grid.attach(&label(tr(name), "section"), 0, i as i32, 1, 1);
        grid.attach(&a, 1, i as i32, 1, 1);
        sliders.push(a);
    }
    let drag = gtk::GestureDrag::new();
    let angle = sliders[1].clone();
    let start = Rc::new(Cell::new(0.));
    let original = start.clone();
    let slider = angle.clone();
    drag.connect_drag_begin(move |_, _, _| original.set(slider.value()));
    drag.connect_drag_update(move |_, dx, _| {
        angle.set_value((start.get() + dx + 180.).rem_euclid(360.) - 180.)
    });
    view.add_controller(drag);
    view.set_cursor_from_name(Some("ew-resize"));
    view.set_tooltip_text(Some(tr("Ángulo 3D")));
    let opts = Row::new(Horizontal, 10);
    for (i, name) in ["Sombra", "Anillo"].iter().enumerate() {
        if i == 1 && o.kind != "pie" {
            continue;
        }
        let b = gtk::CheckButton::with_label(tr(name));
        b.set_active(if i == 0 {
            o.surface.shade
        } else {
            o.surface.ring
        });
        let set = refresh.clone();
        let s = state.clone();
        b.connect_toggled(move |b| {
            let mut f = s.get();
            if i == 0 {
                f.shade = b.is_active()
            } else {
                f.ring = b.is_active()
            }
            set(f)
        });
        opts.append(&b);
    }
    for (name, value) in [("2D", 0.), ("3D", 65.)] {
        let b = Button::with_label(name);
        let a = sliders[0].clone();
        b.connect_clicked(move |_| a.set_value(value));
        opts.append(&b);
    }
    if chart(&o.kind) {
        let pal = label(tr("Paleta"), "dim-label");
        pal.set_hexpand(true);
        pal.set_xalign(1.);
        opts.append(&pal);
        let mut group = None;
        for i in 0..4 {
            let a = DrawingArea::builder()
                .content_width(57)
                .content_height(20)
                .build();
            let d = style.clone();
            let mut sample = Obj::default();
            sample.surface.palette = i;
            a.set_draw_func(move |_, c, _, _| {
                for j in 0..4 {
                    render::color(c, d.color(series(&sample, j)));
                    c.arc(7. + j as f64 * 14., 10., 6., 0., TAU);
                    c.fill().unwrap()
                }
            });
            let b = gtk::ToggleButton::builder()
                .child(&a)
                .css_classes(["flat", "swatches"])
                .build();
            b.set_group(group.as_ref());
            group.get_or_insert_with(|| b.clone());
            b.set_active(o.surface.palette == i);
            let name = format!("{} {}", tr("Paleta"), i + 1);
            b.set_tooltip_text(Some(&name));
            b.update_property(&[gtk::accessible::Property::Label(&name)]);
            let set = refresh.clone();
            let s = state.clone();
            b.connect_toggled(move |b| {
                if b.is_active() {
                    set(Finish {
                        palette: i,
                        ..s.get()
                    })
                }
            });
            opts.append(&b);
        }
    }
    let middle = Row::new(Horizontal, 20);
    grid.set_valign(gtk::Align::Center);
    middle.append(&grid);
    middle.append(&view);
    body.append(&middle);
    body.append(&opts);
    (body, state)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pixel(shape: &Obj, x: usize, y: usize) -> u8 {
        let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, 160, 160).unwrap();
        {
            let c = C::new(&s).unwrap();
            render::draw(&c, &Deck::default(), shape, 0);
        }
        let i = y * s.stride() as usize + 4 * x;
        let data = s.data().unwrap();
        u32::from_ne_bytes(data[i..i + 4].try_into().unwrap()).to_be_bytes()[0]
    }
    #[test]
    fn translucent_ring_has_one_opacity_across_seams() {
        let mut o = Obj::new("pie", 0., 0., 320., 320.);
        o.text = "Q1\t15\nQ2\t22\nQ3\t28\nQ4\t35".into();
        o.sheet.hide_labels = true;
        o.sheet.legend = false;
        o.surface = Finish {
            material: Frosted,
            ring: true,
            depth: 72,
            angle: 77,
            transparency: Some(50),
            ..Default::default()
        };
        for angle in [0, 77, 135, -90] {
            o.surface.angle = angle;
            let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, 320, 320).unwrap();
            render::draw(&C::new(&s).unwrap(), &Deck::default(), &o, 0);
            let data = s.data().unwrap();
            let alpha = |p: &[u8]| u32::from_ne_bytes(p.try_into().unwrap()).to_be_bytes()[0];
            assert_eq!(alpha(&data[4 * (320 * 160 + 160)..][..4]), 0);
            assert!(data.chunks_exact(4).map(alpha).max().unwrap().abs_diff(128) <= 1);
        }
    }
    #[test]
    fn volume_alpha_applies_once() {
        let mut shape = Obj::new("rect", 10., 10., 100., 100.);
        shape.fill = "accent".into();
        shape.surface = Finish {
            material: Glass,
            depth: 100,
            shade: true,
            ..Default::default()
        };
        assert_eq!(pixel(&shape, 60, 60), 153);
        for (percent, expected) in [(0, 255), (25, 191), (50, 128), (100, 0)] {
            shape.surface.transparency = Some(percent);
            assert!(pixel(&shape, 60, 60).abs_diff(expected) <= 1);
            assert!(pixel(&shape, 109, 72).abs_diff(expected) <= 1);
        }
    }
    #[test]
    fn corners_are_scalable_and_persistent() {
        let mut o = Obj::new("rect", 10., 10., 100., 100.);
        o.fill = "accent".into();
        assert_eq!(pixel(&o, 12, 12), 255);
        o.surface.rounding = Some(100);
        o.surface.transparency = Some(32);
        assert_eq!(pixel(&o, 12, 12), 0);
        assert!(pixel(&o, 60, 60).abs_diff(173) <= 1);
        let mut d = Deck::default();
        d.slides[0].objects = vec![o];
        let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        fs::create_dir(&dir).unwrap();
        let file = dir.join("corners.mslide");
        atomic(&file, &files::native(&d).unwrap()).unwrap();
        assert_eq!(office::read(&file).unwrap(), d);
        for od in [true, false] {
            let p = dir.join(if od { "demo.odp" } else { "demo.pptx" });
            office::write(&d, &p, od).unwrap();
            let read = office::read(&p).unwrap();
            let o = &read.slides[0].objects[0];
            assert!(pixel(o, 60, 60).abs_diff(173) <= 1);
            assert_eq!(pixel(o, 12, 12), 0);
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn chart_faces_respect_transparency() {
        for p in [0, 40, 100] {
            let f = Finish {
                material: Glass,
                depth: 75,
                shade: true,
                transparency: Some(p),
                rounding: Some(70),
                ring: true,
                ..Default::default()
            };
            for i in 0..3 {
                let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, 220, 220).unwrap();
                {
                    let c = C::new(&s).unwrap();
                    match i {
                        0 => f.column(&c, "#dd4488", 30., 178., 72., -134., false),
                        1 => f.column(&c, "#dd4488", 182., 30., -140., 70., true),
                        _ => f.sector(&c, "#dd4488", 110., 110., 83., 0., 2.9, true),
                    }
                }
                let peak = s
                    .data()
                    .unwrap()
                    .chunks_exact(4)
                    .map(|a| u32::from_ne_bytes(a.try_into().unwrap()).to_be_bytes()[0])
                    .max()
                    .unwrap();
                assert!(peak.abs_diff((255. * f.alpha()).round() as u8) <= 1);
            }
        }
    }
}

#[test]
fn glass_on_contrasting_background() {
    let mut d = Deck::default();
    let s = &mut d.slides[0];
    s.objects.clear();
    let mut add =
        |text: &str, x, y, w, size, bold| s.objects.push(Obj::text(text, x, y, w, 74., size, bold));
    add("Cristal y esquinas", 72., 50., 1100., 48., true);
    add("Transparencia", 72., 158., 1000., 26., true);
    add("Redondeo", 72., 417., 1000., 26., true);
    for (i, p) in [0, 25, 50, 75, 100].into_iter().enumerate() {
        let x = 78. + i as f64 * 234.;
        for y in [348., 610.] {
            add(&format!("{p} %"), x + 48., y, 136., 22., false);
        }
    }
    for (row, y) in [219., 480.].into_iter().enumerate() {
        for (offset, color, h) in [(29., "#244e84", 35.), (70., "#20ab9c", 15.)] {
            let mut o = Obj::new("roundRect", 45., y + offset, 1186., h);
            o.fill = color.into();
            o.surface.rounding = Some(100);
            s.objects.push(o);
        }
        for (i, p) in [0, 25, 50, 75, 100].into_iter().enumerate() {
            let mut o = Obj::new("rect", 78. + i as f64 * 234., y, 170., 112.);
            o.fill = "accent".into();
            o.surface = Finish {
                material: Glass,
                depth: 54,
                shade: true,
                transparency: Some(if row == 0 { p } else { 40 }),
                rounding: Some(if row == 0 { 45 } else { p }),
                ..Default::default()
            };
            s.objects.push(o);
        }
    }
    let pic = render::bitmap(&d, 0);
    let bytes = pic.read_pixel_bytes();
    let row = 260 * pic.rowstride() as usize;
    let pixel = |x: usize| &bytes.as_ref()[row + x * 4..row + x * 4 + 3];
    assert_eq!(pixel(1080), pixel(60));
    assert_ne!(pixel(135), pixel(60));
    if let Some(folder) = std::env::var_os("SLIDES_FINISH_TEST") {
        let dir = PathBuf::from(folder);
        atomic(&dir.join("Cristal.mslide"), &files::native(&d).unwrap()).unwrap();
        files::image(&d, 0, &dir.join("Cristal.png"), "png").unwrap();
    }
}
