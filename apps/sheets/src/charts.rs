use super::*;
use crate::{
    grid::color,
    styles::{choice, group, rgb, tile},
    tools::{apply, dialog, dropdown, heading},
};
use gtk::cairo::{Context as C, LinearGradient};
use std::f64::consts::{FRAC_PI_2, TAU};
pub const COLORS: [[&str; 6]; 4] = [
    [
        "#008968", "#5084de", "#f6a544", "#9665cd", "#eb6759", "#39b7ac",
    ],
    [
        "#f47861", "#f7a448", "#ebbd72", "#50496e", "#549a9c", "#bb6689",
    ],
    [
        "#397ad9", "#43cfc2", "#7564cc", "#97bee9", "#118994", "#374872",
    ],
    [
        "#8758c9", "#dc6b9f", "#61569d", "#f9a56d", "#e87061", "#5d9ee2",
    ],
];
const TYPES: [&str; 5] = ["Columnas", "Barras", "Línea", "Circular", "Anillo"];
const FINISH: [&str; 7] = [
    "Plano",
    "Mate",
    "Cristal",
    "Esmerilado",
    "Metal",
    "Perla",
    "Brillo",
];
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Chart {
    #[serde(default)]
    pub pivot: Option<usize>,
    pub title: String,
    pub kind: usize,
    pub palette: usize,
    pub finish: usize,
    pub depth: bool,
    #[serde(default)]
    pub projection: volume::Projection,
    pub labels: bool,
    pub start: i32,
    pub end: i32,
    pub category: i32,
    pub values: i32,
    pub anchor: Pos,
}
pub const W: f64 = 540.;
pub const H: f64 = 278.;
pub type Point = (String, Option<f64>);
impl Chart {
    pub fn valid(&self) -> bool {
        self.pivot.is_none_or(|idx| idx < 3)
            && self.kind < TYPES.len()
            && self.palette < COLORS.len()
            && self.finish < FINISH.len()
            && (1..=ROWS).contains(&self.start)
            && (self.start..=ROWS).contains(&self.end)
            && self.end - self.start < 1000
            && [self.category, self.values, self.anchor.1]
                .iter()
                .all(|n| (1..=COLS).contains(n))
            && (1..=ROWS).contains(&self.anchor.0)
    }
    pub fn points(&self, m: &Book, s: u32, visible: bool) -> Vec<Point> {
        let linked = self.pivot.and_then(|_| m.settings(s)?.pivot.as_ref());
        (self.start..=self.end)
            .filter(|r| linked.is_none_or(|p| p.leaf((r - self.start) as usize)))
            .filter(|r| !visible || !m.hidden.contains(r))
            .map(|r| {
                let v = match m.get_model().get_cell_value_by_index(s, r, self.values) {
                    Ok(CellValue::Number(n)) if n.is_finite() => Some(n),
                    _ => None,
                };
                (value(m, s, r, self.category), v)
            })
            .collect()
    }
    pub fn check(&self, p: &[Point]) -> Res<()> {
        if !self.valid() {
            return Err("Selecciona entre 1 y 1000 filas".into());
        }
        if !p.iter().any(|v| v.1.is_some()) {
            return Err("Elige una columna con valores numéricos".into());
        }
        if self.kind >= 3
            && (!p.iter().any(|v| v.1.is_some_and(|n| n > 0.))
                || p.iter().any(|v| v.1.is_some_and(|n| n < 0.)))
        {
            return Err("Para sectores usa valores positivos o cero".into());
        }
        Ok(())
    }
    pub fn adjust(&mut self, rows: bool, insert: bool, at: i32, n: i32) -> bool {
        let shift = |v: &mut i32| {
            if *v >= at {
                if insert {
                    *v += n
                } else if *v >= at + n {
                    *v -= n
                } else {
                    return false;
                }
            }
            true
        };
        if rows {
            if !shift(&mut self.anchor.0) {
                self.anchor.0 = at
            }
            if !insert && at <= self.start && at + n > self.end {
                return false;
            }
            if !shift(&mut self.start) {
                self.start = at
            }
            if !shift(&mut self.end) {
                self.end = at - 1
            }
        } else {
            if !shift(&mut self.anchor.1) {
                self.anchor.1 = at
            }
            if !shift(&mut self.category) || !shift(&mut self.values) {
                return false;
            }
        }
        self.valid()
    }
}
fn rounded(c: &C, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.).min(h / 2.);
    c.new_sub_path();
    for (i, (a, b)) in [
        (x + w - r, y + r),
        (x + w - r, y + h - r),
        (x + r, y + h - r),
        (x + r, y + r),
    ]
    .iter()
    .enumerate()
    {
        let t = i as f64 * FRAC_PI_2;
        c.arc(*a, *b, r, t - FRAC_PI_2, t)
    }
    c.close_path()
}
// Diagonal light profiles from Helion Slides, rendered on the same Cairo path as the silhouette.
fn coat(c: &C, tone: &str, finish: usize) {
    let (r, g, b) = rgb(tone);
    let Ok((x, y, a, z)) = c.path_extents() else {
        return;
    };
    let grad = LinearGradient::new(x, y, a.max(x + 0.1), z.max(y + 0.1));
    let stops: &[(f64, f64)] = match finish {
        1 => &[(0., 0.35), (0.7, 0.), (1., -0.13)],
        2 => &[
            (0., 0.83),
            (0.26, 0.16),
            (0.45, 0.34),
            (0.47, 0.02),
            (0.77, -0.14),
            (1., 0.53),
        ],
        3 => &[(0., 0.44), (0.52, 0.04), (1., 0.26)],
        4 => &[
            (0., -0.42),
            (0.21, 0.32),
            (0.39, 0.85),
            (0.51, -0.22),
            (0.77, 0.24),
            (1., -0.36),
        ],
        5 => &[(0., 0.25), (0.38, 0.89), (0.72, 0.41), (1., -0.1)],
        6 => &[(0., 0.61), (0.45, 0.14), (0.46, -0.08), (1., 0.17)],
        _ => &[(0., 0.), (1., 0.)],
    };
    for &(t, v) in stops {
        let f = |n: f64| n * (1. - v.abs()) + v.max(0.);
        grad.add_color_stop_rgba(
            t,
            f(r),
            f(g),
            f(b),
            if matches!(finish, 2 | 3) { 0.78 } else { 1. },
        )
    }
    let _ = c.set_source(&grad);
    let _ = c.fill_preserve();
    c.set_source_rgba(r, g, b, 0.75);
    c.set_line_width(0.8);
    let _ = c.stroke();
}
fn number(n: f64) -> String {
    if n.abs() >= 1e6 {
        format!("{n:.1e}")
    } else {
        format!("{n:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .replace('.', ",")
    }
}
fn sector(c: &C, x: f64, y: f64, r: f64, a: f64, b: f64, ring: bool) {
    c.new_sub_path();
    c.arc(x, y, r, a, b);
    if ring {
        c.arc_negative(x, y, r * 0.58, b, a)
    } else {
        c.line_to(x, y)
    }
    c.close_path()
}
// GTK caches DrawingArea snapshots. Invalidate them when the effective
// scheme changes, including when the desktop switches while a dialog is open.
pub fn follow_theme(area: &DrawingArea) {
    adw::StyleManager::default().connect_closure(
        "notify::dark",
        false,
        glib::closure_local!(
            #[watch]
            area,
            move |_: adw::StyleManager, _: glib::ParamSpec| area.queue_draw()
        ),
    );
}

pub fn render(c: &C, ch: &Chart, points: &[Point], dark: bool) {
    let (paper, border, title, caption, grid) = if dark {
        ("#292c2f", "#484d53", "#f4f6f8", "#c7cfd6", "#41474d")
    } else {
        ("#ffffff", "#d6e0e5", "#172839", "#435668", "#dfe7ee")
    };
    let text = |c: &C, t: &str, x: f64, y: f64, size: f64, max: f64, center: bool| {
        let l = pangocairo::functions::create_layout(c);
        l.set_single_paragraph_mode(true);
        l.set_text(t);
        let mut f = gtk::pango::FontDescription::from_string(if size >= 16. {
            "Sans Bold"
        } else {
            "Sans"
        });
        f.set_absolute_size(size * 1024.);
        l.set_font_description(Some(&f));
        l.set_width((max * 1024.) as i32);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let w = l.pixel_size().0 as f64;
        color(c, if size >= 16. { title } else { caption });
        c.move_to(if center { x - w / 2. } else { x }, y);
        pangocairo::functions::show_layout(c, &l)
    };
    c.new_path();
    let _ = c.save();
    rounded(c, 0., 0., W, H, 13.);
    color(c, paper);
    let _ = c.fill_preserve();
    color(c, border);
    c.set_line_width(1.);
    let _ = c.stroke();
    text(c, &ch.title, 22., 14., 18., W - 40., false);
    if let Err(e) = ch.check(points) {
        text(c, &e, W / 2., 120., 14., W - 42., true);
        let _ = c.restore();
        return;
    }
    let colors = palette(ch.palette, dark);
    let styled = ch.depth || ch.projection.custom();
    let mut projection = ch.projection;
    if !ch.depth {
        projection.depth = 0;
    }
    let finish = volume::Finish::preset(ch.finish, ch.kind == 4, projection);
    let count = points.len();
    let n = count as f64;
    if ch.kind >= 3 {
        let total = points.iter().filter_map(|v| v.1).sum::<f64>();
        if styled {
            finish.pie(
                c,
                143.,
                151.,
                96.,
                points
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (colors[i % 6].into(), v.1.unwrap_or_default() / total)),
            );
        }
        let mut a = -FRAC_PI_2;
        for (i, (name, v)) in points.iter().enumerate() {
            let part = v.unwrap_or_default() / total;
            if !styled && part > 0. {
                let b = a + TAU * part;
                let gap = (part * 0.18).min(0.014);
                sector(c, 143., 151., 96., a + gap, b - gap, ch.kind == 4);
                coat(c, colors[i % 6], ch.finish);
                a = b
            }
            if i < 8 {
                let y = 52. + 25. * i as f64;
                rounded(c, 282., y + 3., 11., 11., 3.);
                color(c, colors[i % 6]);
                let _ = c.fill();
                text(
                    c,
                    name,
                    302.,
                    y,
                    12.,
                    if ch.labels { 145. } else { 205. },
                    false,
                );
                if ch.labels {
                    text(
                        c,
                        &format!("{:.1} %", 100. * part),
                        452.,
                        y,
                        12.,
                        68.,
                        false,
                    )
                }
            }
        }
        if count > 8 {
            text(
                c,
                &format!("+ {} {}", count - 8, tr("categorías")),
                301.,
                251.,
                11.,
                160.,
                false,
            )
        }
    } else {
        let lo = points.iter().filter_map(|v| v.1).fold(0., f64::min);
        let mut hi = points.iter().filter_map(|v| v.1).fold(0., f64::max);
        if hi == lo {
            hi = 1.
        }
        let frac = |v: f64| (v - lo) / (hi - lo);
        let horizontal = ch.kind == 1;
        let left = if horizontal { 112. } else { 68. };
        let span = W - left - 42.;
        let h = 174.;
        let base = 233.;
        let px = |v: f64| left + frac(v) * span;
        let py = |v: f64| base - h * frac(v);
        for i in 0..=4 {
            let v = lo + (hi - lo) * i as f64 / 4.;
            if horizontal {
                c.move_to(px(v), 49.);
                c.line_to(px(v), base)
            } else {
                c.move_to(left, py(v));
                c.line_to(left + span, py(v))
            }
            color(c, grid);
            c.set_line_width(1.);
            let _ = c.stroke();
            if horizontal {
                text(c, &number(v), px(v), 245., 11., 70., true)
            } else {
                text(c, &number(v), 34., py(v) - 7., 11., 60., true)
            }
        }
        let step = if horizontal { h / n } else { span / n };
        let stride = count.div_ceil(if horizontal { 10 } else { 8 });
        let mut last = None;
        for (i, (name, v)) in points.iter().enumerate() {
            let x = left + step * (i as f64 + 0.5);
            let y = base - h + step * (i as f64 + 0.5);
            if i % stride == 0 {
                if horizontal {
                    text(c, name, 14., y - 8., 11., 92., false)
                } else {
                    text(
                        c,
                        name,
                        x,
                        247.,
                        11.,
                        (step * stride as f64 - 4.).max(15.),
                        true,
                    )
                }
            }
            let Some(v) = *v else {
                last = None;
                continue;
            };
            let w = (step * 0.62).clamp(0.3, 62.);
            if horizontal {
                if styled {
                    finish.column(
                        c,
                        colors[i % 6],
                        px(0.),
                        y - w / 2.,
                        px(v) - px(0.),
                        w,
                        true,
                    );
                } else {
                    rounded(
                        c,
                        px(v).min(px(0.)),
                        y - w / 2.,
                        (px(v) - px(0.)).abs(),
                        w,
                        4.,
                    );
                    coat(c, colors[i % 6], ch.finish);
                }
                if ch.labels && i % stride == 0 {
                    text(c, &number(v), px(v) + 5., y - 8., 11., 48., false)
                }
            } else {
                if ch.kind == 2 {
                    c.new_path();
                    if let Some((a, b)) = last {
                        if styled {
                            finish.ribbon(c, colors[0], (a, b), (x, py(v)), 4.);
                        } else {
                            c.move_to(a, b);
                            c.line_to(x, py(v));
                            color(c, colors[0]);
                            c.set_line_width(3.);
                            let _ = c.stroke();
                        }
                    }
                    last = Some((x, py(v)));
                    let marker = || {
                        c.arc(x, py(v), 4., 0., TAU);
                        coat(c, colors[0], ch.finish)
                    };
                    if styled {
                        finish.layer(c, marker)
                    } else {
                        marker()
                    }
                } else if styled {
                    finish.column(
                        c,
                        colors[i % 6],
                        x - w / 2.,
                        py(0.),
                        w,
                        py(v) - py(0.),
                        false,
                    );
                } else {
                    rounded(
                        c,
                        x - w / 2.,
                        py(v).min(py(0.)),
                        w,
                        (py(v) - py(0.)).abs(),
                        5.,
                    );
                    coat(c, colors[i % 6], ch.finish)
                }
                if ch.labels && i % stride == 0 {
                    text(c, &number(v), x, py(v) - 18., 11., 60., true)
                }
            }
        }
    }
    let _ = c.restore();
}
fn palette(index: usize, dark: bool) -> [&'static str; 6] {
    // Adjust only the screen palette. Saved chart settings stay portable.
    let mut colors = COLORS[index];
    if dark {
        for ink in &mut colors {
            *ink = match *ink {
                "#008968" => "#39d7a7",
                "#50496e" => "#a39aca",
                "#397ad9" => "#66a2fa",
                "#118994" => "#38bdc7",
                "#374872" => "#899fdb",
                "#61569d" => "#ae9eef",
                "#8758c9" => "#b889ff",
                other => other,
            }
        }
    }
    colors
}
fn glyph(c: &C, k: usize) {
    let colors = palette(0, adw::StyleManager::default().is_dark());
    if k >= 3 {
        for (i, ink) in colors.iter().take(3).enumerate() {
            let a = i as f64 * TAU / 3.;
            sector(c, 38., 19., 17., a, a + TAU / 3. - 0.08, k == 4);
            color(c, ink);
            let _ = c.fill();
        }
        return;
    }
    for (i, h) in [12., 30., 20., 34.].iter().enumerate() {
        let x = 10. + i as f64 * 15.;
        if k == 2 {
            if i == 0 {
                c.move_to(x, 37. - h)
            } else {
                c.line_to(x, 37. - h)
            }
            continue;
        }
        if k == 1 {
            rounded(c, 8., 2. + i as f64 * 9., h * 1.6, 6., 2.)
        } else {
            rounded(c, x, 37. - h, 11., *h, 2.)
        }
        color(c, colors[i]);
        let _ = c.fill();
    }
    if k == 2 {
        color(c, colors[0]);
        c.set_line_width(3.);
        let _ = c.stroke();
    }
}
impl Ui {
    pub fn chart_dialog(self: &Rc<Self>, index: Option<usize>) {
        self.chart_editor(index, false)
    }
    pub fn pivot_chart(self: &Rc<Self>) {
        self.chart_editor(None, true)
    }
    fn chart_editor(self: &Rc<Self>, index: Option<usize>, linked: bool) {
        if !self.commit() {
            return;
        }
        let s = self.sheet.get();
        let m = self.book.borrow();
        let current = index.and_then(|i| m.settings(s)?.charts.get(i)).cloned();
        let linked = linked || current.as_ref().is_some_and(|c| c.pivot.is_some());
        let mut first = 0;
        let b = if linked {
            let Some(p) = m.settings(s).and_then(|d| d.pivot.as_ref()) else {
                self.error("Selecciona una hoja de tabla dinámica");
                return;
            };
            let (area, start) = match p.chart_area() {
                Ok(pair) => pair,
                Err(e) => {
                    self.alert(&e);
                    return;
                }
            };
            first = start;
            area
        } else if let Some(c) = &current {
            records::Block {
                top: (c.start - 1).max(1),
                bottom: c.end,
                left: c.category.min(c.values),
                right: c.category.max(c.values),
            }
        } else {
            let Some(b) = self.table() else { return };
            b
        };
        if b.right == b.left || b.bottom - b.top > 1000 || b.right - b.left > 256 {
            self.error("Selecciona categorías y valores en al menos dos columnas y hasta 1000 filas de datos");
            return;
        }
        let numeric = |r, c| {
            matches!(
                m.get_model().get_cell_value_by_index(s, r, c),
                Ok(CellValue::Number(_))
            )
        };
        let right = (b.left + 1..=b.right)
            .rev()
            .find(|&c| (b.top + 1..=b.bottom).any(|r| numeric(r, c)))
            .unwrap_or(b.right);
        let right = if linked { first } else { right };
        let with_header = linked
            || current
                .as_ref()
                .map_or(!numeric(b.top, right), |c| c.start > b.top);
        let names: Vec<_> = (b.left..=b.right)
            .map(|c| heading(&m, s, b.top, c))
            .collect();
        let items: Vec<_> = names.iter().map(String::as_str).collect();
        let mut anchor = ((b.bottom + 1).min(ROWS), b.left);
        if let Some(d) = m.settings(s) {
            while d.charts.iter().any(|c| c.anchor == anchor) && anchor.0 < ROWS {
                anchor.0 = (anchor.0 + 13).min(ROWS)
            }
        }
        let initial = current.unwrap_or(Chart {
            pivot: linked.then_some(0),
            title: if with_header {
                value(&m, s, b.top, right)
            } else {
                "Mi gráfico".into()
            },
            kind: 0,
            palette: 0,
            finish: 1,
            depth: false,
            projection: Default::default(),
            labels: true,
            start: b.top + i32::from(with_header),
            end: b.bottom,
            category: b.left,
            values: right,
            anchor,
        });
        drop(m);
        let (window, body) = dialog(
            self,
            if index.is_some() {
                "Editar gráfico"
            } else {
                "Insertar gráfico"
            },
        );
        let title = Entry::builder()
            .text(&initial.title)
            .placeholder_text(tr("Título del gráfico"))
            .max_length(120)
            .build();
        let title_row = Row::new(Horizontal, 6);
        title.set_hexpand(true);
        title_row.append(&title);
        body.append(&title_row);
        let source = Row::new(Horizontal, 6);
        let cat = dropdown(&items);
        cat.update_property(&[gtk::accessible::Property::Label(tr("Categorías"))]);
        let base = if linked { first } else { b.left };
        let val = dropdown(&items[(base - b.left) as usize..]);
        val.update_property(&[gtk::accessible::Property::Label(tr("Valores"))]);
        cat.set_selected((initial.category - b.left) as u32);
        val.set_selected(if linked {
            initial.pivot.unwrap_or(0) as u32
        } else {
            (initial.values - base) as u32
        });
        cat.set_sensitive(!linked);
        let head = gtk::CheckButton::with_label(tr("Encabezados"));
        head.set_active(with_header);
        head.set_sensitive(!linked);
        source.append(&label(tr("Categorías")));
        source.append(&cat);
        source.append(&label(tr("Valores")));
        source.append(&val);
        source.append(&head);
        body.append(&source);
        let row = Row::new(Horizontal, 6);
        row.set_homogeneous(true);
        let types: Vec<_> = TYPES
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let b = tile(t, 74, 38, move |c, w, _| {
                    c.translate(w / 2. - 38., 0.);
                    glyph(c, i)
                });
                row.append(&b);
                b
            })
            .collect();
        group(&types, initial.kind);
        body.append(&row);
        let preview = DrawingArea::builder()
            .content_width(W as i32)
            .content_height(220)
            .build();
        follow_theme(&preview);
        body.append(&preview);
        let materials = Row::new(Horizontal, 4);
        materials.set_homogeneous(true);
        let finishes: Vec<_> = FINISH
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let b = tile(n, 55, 26, move |c, w, _| {
                    rounded(c, 3., 1., w - 6., 24., 5.);
                    coat(c, palette(0, adw::StyleManager::default().is_dark())[0], i)
                });
                materials.append(&b);
                b
            })
            .collect();
        group(&finishes, initial.finish);
        body.append(&materials);
        let options = Row::new(Horizontal, 6);
        let palettes: Vec<_> = COLORS
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let t = gtk::ToggleButton::new();
                t.add_css_class("sample");
                let a = DrawingArea::builder()
                    .content_width(66)
                    .content_height(16)
                    .build();
                follow_theme(&a);
                a.set_draw_func(move |_, c, _, _| {
                    let colors = palette(i, adw::StyleManager::default().is_dark());
                    for (j, k) in colors.iter().take(5).enumerate() {
                        c.arc(6. + j as f64 * 13., 8., 5.7, 0., TAU);
                        color(c, k);
                        let _ = c.fill();
                    }
                });
                t.set_tooltip_text(Some(["Helion", "Coral", "Océano", "Iris"][i]));
                t.set_child(Some(&a));
                options.append(&t);
                t
            })
            .collect();
        group(&palettes, initial.palette);
        let controls = Rc::new(volume::Controls::new(
            &preview,
            initial.depth,
            initial.projection,
            initial.finish,
            true,
        ));
        for (index, button) in finishes.iter().enumerate() {
            let panel = controls.clone();
            button.connect_toggled(move |b| {
                if b.is_active() {
                    panel.update_material(index)
                }
            });
        }
        let labels = gtk::CheckButton::with_label(tr("Etiquetas"));
        body.append(&controls.grid);
        labels.set_active(initial.labels);
        options.append(&controls.modes);
        options.append(&labels);
        body.append(&options);
        let weak = preview.downgrade();
        for t in types.iter().chain(&finishes).chain(&palettes) {
            let p = weak.clone();
            t.connect_toggled(move |_| {
                if let Some(w) = p.upgrade() {
                    w.queue_draw()
                }
            });
        }
        for e in [&head, &labels] {
            let p = weak.clone();
            e.connect_toggled(move |_| {
                if let Some(w) = p.upgrade() {
                    w.queue_draw()
                }
            });
        }
        for e in [&cat, &val] {
            let p = weak.clone();
            e.connect_selected_notify(move |_| {
                if let Some(w) = p.upgrade() {
                    w.queue_draw()
                }
            });
        }
        title.connect_changed(move |_| {
            if let Some(w) = weak.upgrade() {
                w.queue_draw()
            }
        });
        if linked {
            let title = title.clone();
            let labels = names[(first - b.left) as usize..].to_vec();
            val.connect_selected_notify(move |dd| {
                if let Some(name) = labels.get(dd.selected() as usize) {
                    title.set_text(name)
                }
            });
        }
        let draft = Rc::new(move || Chart {
            pivot: linked.then_some(val.selected() as usize),
            title: title.text().into(),
            kind: choice(&types),
            palette: choice(&palettes),
            finish: choice(&finishes),
            labels: labels.is_active(),
            projection: controls.value(),
            depth: controls.value().depth > 0,
            start: b.top + i32::from(head.is_active()),
            end: b.bottom,
            category: b.left + cat.selected() as i32,
            values: base + val.selected() as i32,
            anchor: initial.anchor,
        });
        let get = draft.clone();
        let u = Rc::downgrade(self);
        preview.set_draw_func(move |_, c, w, h| {
            if let Some(u) = u.upgrade() {
                let chart = get();
                let k = (h as f64 / H).min(w as f64 / W);
                c.translate((w as f64 - W * k) / 2., 0.);
                c.scale(k, k);
                render(
                    c,
                    &chart,
                    &chart.points(&u.book.borrow(), s, true),
                    adw::StyleManager::default().is_dark(),
                )
            }
        });
        if let Some(i) = index {
            let del = Button::with_label(tr("Eliminar gráfico"));
            del.add_css_class("destructive-action");
            let win = window.downgrade();
            bind(&del, self, move |u| {
                u.book.borrow_mut().settings_mut(s).charts.remove(i);
                u.changed(0);
                if let Some(w) = win.upgrade() {
                    w.close()
                }
            });
            title_row.append(&del)
        }
        let u = self.clone();
        apply(
            &window,
            &body,
            if index.is_some() {
                "Guardar cambios"
            } else {
                "Insertar gráfico"
            },
            move || {
                let chart = draft();
                if chart.category == chart.values {
                    return Err("Elige dos columnas distintas".into());
                }
                chart.check(&chart.points(&u.book.borrow(), s, true))?;
                let pos = chart.anchor;
                {
                    let mut m = u.book.borrow_mut();
                    let charts = &mut m.settings_mut(s).charts;
                    if let Some(i) = index {
                        charts[i] = chart
                    } else {
                        charts.push(chart)
                    }
                }
                u.changed(0);
                if index.is_none() {
                    u.reveal_chart(pos);
                    u.error("Doble clic para editar el gráfico · Arrastra para moverlo")
                }
                Ok(())
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_changes_chart_surface_without_changing_document() {
        let points = vec![("A".into(), Some(3.)), ("B".into(), Some(6.))];
        for kind in 0..TYPES.len() {
            let chart = Chart {
                pivot: None,
                title: "Ventas".into(),
                kind,
                palette: kind % COLORS.len(),
                finish: 0,
                depth: false,
                projection: Default::default(),
                labels: true,
                start: 2,
                end: 3,
                category: 1,
                values: 2,
                anchor: (4, 1),
            };
            let draw = |chart: &Chart, dark| {
                let mut surface =
                    cairo::ImageSurface::create(cairo::Format::ARgb32, W as i32, H as i32).unwrap();
                render(&C::new(&surface).unwrap(), chart, &points, dark);
                let stride = surface.stride() as usize;
                let offset = 35 * stride + 500 * 4;
                let data = surface.data().unwrap();
                (
                    u32::from_ne_bytes(data[offset..offset + 4].try_into().unwrap()),
                    data.to_vec(),
                )
            };
            assert_eq!(draw(&chart, false).0, 0xffffffff);
            assert_eq!(draw(&chart, true).0, 0xff292c2f);
            let mut solid = chart.clone();
            solid.depth = true;
            for dark in [false, true] {
                let flat = draw(&chart, dark);
                for index in 0..FINISH.len() {
                    solid.finish = index;
                    let image = draw(&solid, dark);
                    assert_eq!(image.0, flat.0);
                    assert!(image.1 != flat.1);
                    let mut changed = solid.clone();
                    for field in [
                        "depth",
                        "angle",
                        "light",
                        "alpha",
                        "corners",
                        "shadow",
                        "roughness",
                    ] {
                        changed.projection = solid.projection;
                        match field {
                            "depth" => changed.projection.depth = 24,
                            "angle" => changed.projection.angle = -112,
                            "light" => changed.projection.light = 15,
                            "alpha" => changed.projection.transparency = Some(100),
                            "corners" => changed.projection.rounding = Some(91),
                            "shadow" => changed.projection.shade = Some(false),
                            _ if index == 3 => changed.projection.roughness = 88,
                            _ => continue,
                        }
                        assert!(
                            draw(&changed, dark).1 != image.1,
                            "{field}, chart {kind}, material {index}"
                        );
                    }
                }
            }
        }
    }
}
