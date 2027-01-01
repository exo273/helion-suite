// Helion Slides Cairo geometry and materials for portable chart previews and printing.
use gtk::cairo::{self, Context as C};
use gtk::prelude::{AdjustmentExt, CheckButtonExt};
use std::f64::consts::TAU;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq)]

pub struct Finish {
    pub material: Material,
    pub transparency: Option<u8>,
    pub rounding: Option<u8>,
    pub depth: u8,
    pub angle: i16,
    pub light: u8,
    pub roughness: u8,
    pub ring: bool,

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

            shade: false,
        }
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

    pub fn amount(self) -> f64 {
        self.depth.min(100) as f64 / 100.
    }
    fn dir(self) -> (f64, f64) {
        let (s, c) = (self.angle as f64).to_radians().sin_cos();
        (c, s)
    }
    fn gradient(self, c: &C, base: &str, shade: f64) {
        let (r, g, b) = rgb(base);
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
        let (r, g, b) = rgb(base);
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
                // Keep side lighting visible even on a flat, non-reflective material.
                let k = k * (1. + (self.light as f64 - 65.) / 200.);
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
    pub fn sector(self, c: &C, base: &str, cx: f64, cy: f64, r: f64, start: f64, end: f64) {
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
        self.layer(c, || self.face(c, base, vx, vy));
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
                let (r, gc, b) = rgb(base);
                g.add_color_stop_rgba(0., r * 0.6, gc * 0.6, b * 0.6, 0.37);
                g.add_color_stop_rgba(1., r, gc, b, 0.);
                c.arc(0., 0., 1., 0., TAU);
                c.set_source(&g).unwrap();
                c.fill().unwrap();
                c.restore().unwrap();
            }
            if self.round() > 0. {
                c.new_path();
                if depth < 0.1 {
                    c.save().unwrap();
                    c.translate(0., h.min(0.));
                    polygon(
                        c,
                        &[(0., 0.), (width, 0.), (width, h.abs()), (0., h.abs())],
                        self.round(),
                    );
                    c.restore().unwrap()
                } else {
                    polygon(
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

fn rgb(s: &str) -> (f64, f64, f64) {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    (
        ((v >> 16) & 255) as f64 / 255.,
        ((v >> 8) & 255) as f64 / 255.,
        (v & 255) as f64 / 255.,
    )
}
fn polygon(c: &C, pts: &[(f64, f64)], fraction: f64) {
    if fraction <= 0. {
        for &(x, y) in pts {
            c.line_to(x, y)
        }
    } else {
        let n = pts.len();
        for (i, &(x, y)) in pts.iter().enumerate() {
            let lerp = |(a, b): (f64, f64), f: f64| (x + (a - x) * f, y + (b - y) * f);
            let prev = pts[(i + n - 1) % n];
            let next = pts[(i + 1) % n];
            let len = |(a, b): (f64, f64)| (a - x).hypot(b - y).max(1e-9);
            let radius = fraction.min(0.5) * len(prev).min(len(next));
            let a = lerp(prev, radius / len(prev));
            let b = lerp(next, radius / len(next));
            c.line_to(a.0, a.1);
            c.curve_to(
                x + (a.0 - x) / 3.,
                y + (a.1 - y) / 3.,
                x + (b.0 - x) / 3.,
                y + (b.1 - y) / 3.,
                b.0,
                b.1,
            );
        }
    }
    c.close_path()
}

impl Finish {
    pub fn preset(index: usize, ring: bool, projection: Projection) -> Self {
        Self {
            material: [Flat, Matte, Glass, Frosted, Metal, Pearl, Gloss]
                .get(index)
                .copied()
                .unwrap_or(Frosted),
            ring,
            depth: projection.depth.min(100),
            angle: projection.angle.clamp(-180, 180),
            light: projection.light.min(100),
            transparency: projection.transparency,
            rounding: Some(projection.rounding.unwrap_or(16)),
            roughness: projection.roughness.min(100),
            shade: projection.shade.unwrap_or(projection.depth > 0),
        }
    }
    pub fn pie(self, c: &C, cx: f64, cy: f64, r: f64, parts: impl Iterator<Item = (String, f64)>) {
        let mut start = -TAU / 4.;
        let mut slices = Vec::new();
        let angle = (self.angle as f64).to_radians();
        for (ink, portion) in parts {
            if portion > 0. {
                let end = start + TAU * portion;
                slices.push((ink, start, end, ((start + end) * 0.5 - angle).cos()));
                start = end;
            }
        }
        // Composite the complete chart once so rear walls stay behind adjacent faces.
        slices.sort_by(|a, b| a.3.total_cmp(&b.3));
        c.save().unwrap();
        self.layer(c, || {
            let solid = Self {
                transparency: Some(0),
                ..self
            };
            for (ink, a, b, _) in slices {
                solid.sector(c, &ink, cx, cy, r, a, b);
            }
        });
        c.restore().unwrap();
    }
    pub fn ribbon(self, c: &C, ink: &str, a: (f64, f64), b: (f64, f64), width: f64) {
        c.save().unwrap();
        self.layer(c, || {
            c.new_path();
            let offset = |(x, y)| (x + width, y + width * 0.6);
            polygon(c, &[a, b, offset(b), offset(a)], self.round());
            let (x, y) = self.dir();
            let thickness = width * 2.2 * self.amount();
            self.face(c, ink, x * thickness, y * thickness);
        });
        c.new_path();
        c.restore().unwrap();
    }
}

/// Old files only recorded whether the preset was enabled.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Projection {
    pub depth: u8,
    pub angle: i16,
    pub light: u8,
    pub transparency: Option<u8>,
    pub rounding: Option<u8>,
    pub roughness: u8,
    pub shade: Option<bool>,
}
impl Projection {
    // Keep the legacy 2D renderer until the user customizes a surface.
    pub fn custom(self) -> bool {
        self.transparency.is_some()
            || self.rounding.is_some()
            || self.roughness != 45
            || self.shade.is_some()
    }
}
impl Default for Projection {
    fn default() -> Self {
        Self {
            depth: 72,
            angle: 77,
            light: 65,
            transparency: None,
            rounding: None,
            roughness: 45,
            shade: None,
        }
    }
}

pub struct Controls {
    pub grid: gtk::Grid,
    pub modes: gtk::Box,
    depth: gtk::Adjustment,
    angle: gtk::Adjustment,
    light: gtk::Adjustment,
    transparency: gtk::Adjustment,
    rounding: gtk::Adjustment,
    roughness: gtk::Adjustment,
    shadow: gtk::CheckButton,
    material: std::rc::Rc<std::cell::Cell<usize>>,
    automatic_alpha: std::rc::Rc<std::cell::Cell<bool>>,
    automatic_shadow: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Controls {
    pub fn value(&self) -> Projection {
        Projection {
            depth: self.depth.value().round() as u8,
            angle: self.angle.value().round() as i16,
            light: self.light.value().round() as u8,
            transparency: (!self.automatic_alpha.get())
                .then(|| self.transparency.value().round() as u8),
            rounding: Some(self.rounding.value().round() as u8).filter(|v| *v != 16),
            roughness: self.roughness.value().round() as u8,
            shade: (!self.automatic_shadow.get()).then(|| self.shadow.is_active()),
        }
    }
    pub fn new(
        view: &gtk::DrawingArea,
        enabled: bool,
        initial: Projection,
        index: usize,
        paired: bool,
    ) -> Self {
        use crate::tr;
        use gtk::prelude::*;
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(2)
            .build();
        let slider = |row, name: &str, lo, hi, value| {
            let a = gtk::Scale::with_range(gtk::Orientation::Horizontal, lo, hi, 1.);
            a.set_width_request(130);
            a.set_hexpand(true);
            a.set_draw_value(false);
            a.set_digits(0);
            a.set_value(value);
            let spin = gtk::SpinButton::new(Some(&a.adjustment()), 1., 0);
            spin.set_numeric(true);
            spin.set_width_chars(4);
            let label = gtk::Label::new(Some(tr(name)));
            label.set_xalign(0.);
            label.add_css_class("heading");
            spin.update_property(&[gtk::accessible::Property::Label(tr(name))]);
            a.update_property(&[gtk::accessible::Property::Label(tr(name))]);
            let col = if paired && row >= 3 { 4 } else { 0 };
            let line = if paired { row % 3 } else { row };
            grid.attach(&label, col, line, 1, 1);
            grid.attach(&a, col + 1, line, 1, 1);
            grid.attach(&spin, col + 2, line, 1, 1);
            grid.attach(
                &gtk::Label::new(Some(if row == 1 { "°" } else { "%" })),
                col + 3,
                line,
                1,
                1,
            );
            let weak = view.downgrade();
            a.connect_value_changed(move |_| {
                if let Some(v) = weak.upgrade() {
                    v.queue_draw()
                }
            });
            a.adjustment()
        };
        let depth = slider(
            0,
            "Profundidad",
            0.,
            100.,
            if enabled { initial.depth as f64 } else { 0. },
        );
        let angle = slider(1, "Ángulo 3D", -180., 180., initial.angle as f64);
        let light = slider(2, "Iluminación", 0., 100., initial.light as f64);
        let finish = Finish::preset(index, false, initial);
        let transparency = slider(3, "Transparencia", 0., 100., finish.transparency() as f64);
        let rounding = slider(
            4,
            "Redondeo",
            0.,
            100.,
            initial.rounding.unwrap_or(16) as f64,
        );
        let roughness = slider(5, "Rugosidad", 0., 100., initial.roughness as f64);
        let modes = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let shadow = gtk::CheckButton::with_label(tr("Sombra"));
        shadow.set_active(initial.shade.unwrap_or(depth.value() > 0.));
        modes.append(&shadow);
        use std::{cell::Cell, rc::Rc};
        let automatic_shadow = Rc::new(Cell::new(initial.shade.is_none()));
        let auto = automatic_shadow.clone();
        let weak = view.downgrade();
        let relief = depth.downgrade();
        shadow.connect_toggled(move |b| {
            if let Some(d) = relief.upgrade() {
                if b.is_active() != (d.value() > 0.) {
                    auto.set(false);
                }
            }
            if let Some(v) = weak.upgrade() {
                v.queue_draw();
            }
        });
        let auto = automatic_shadow.clone();
        let check = shadow.downgrade();
        depth.connect_value_changed(move |d| {
            if auto.get()
                && let Some(b) = check.upgrade()
            {
                b.set_active(d.value() > 0.);
            }
        });
        let material = Rc::new(Cell::new(index));
        let automatic_alpha = Rc::new(Cell::new(initial.transparency.is_none()));
        let auto = automatic_alpha.clone();
        let mat = material.clone();
        transparency.connect_value_changed(move |adj| {
            let preset = Finish::preset(mat.get(), false, Projection::default());
            if adj.value().round() as u8 != preset.transparency() {
                auto.set(false);
            }
        });
        for (name, v) in [("2D", 0.), ("3D", 65.)] {
            let b = gtk::Button::with_label(name);
            let d = depth.clone();
            b.connect_clicked(move |_| d.set_value(v));
            modes.append(&b);
        }
        let drag = gtk::GestureDrag::new();
        let start = std::rc::Rc::new(std::cell::Cell::new(0.));
        let original = start.clone();
        let slider = angle.clone();
        drag.connect_drag_begin(move |_, _, _| original.set(slider.value()));
        let slider = angle.clone();
        drag.connect_drag_update(move |_, dx, _| {
            slider.set_value((start.get() + dx + 180.).rem_euclid(360.) - 180.)
        });
        view.add_controller(drag);
        view.set_tooltip_text(Some(tr("Ángulo 3D")));
        view.set_cursor_from_name(Some("ew-resize"));
        let controls = Self {
            grid,
            modes,
            depth,
            angle,
            light,
            transparency,
            rounding,
            roughness,
            shadow,
            material,
            automatic_alpha,
            automatic_shadow,
        };
        controls.update_material(index);
        controls
    }
    pub fn update_material(&self, index: usize) {
        use gtk::prelude::*;
        self.material.set(index);
        let preset = Finish::preset(index, false, Projection::default());
        if self.automatic_alpha.get() {
            self.transparency.set_value(preset.transparency() as f64);
        }
        let paired = self.grid.child_at(4, 0).is_some();
        for col in 0..4 {
            if let Some(widget) = self.grid.child_at(
                if paired { 4 + col } else { col },
                if paired { 2 } else { 5 },
            ) {
                widget.set_sensitive(preset.material == Frosted);
            }
        }
    }
}
