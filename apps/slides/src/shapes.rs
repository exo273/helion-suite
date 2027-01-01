use super::*;
use cairo::Context;
use std::f64::consts::{PI, TAU};

// Internal identifier, translated label, editable DrawingML preset.
pub const ITEMS: [(&str, &str, &str); 28] = [
    ("rect", "Rectángulo", "rect"),
    ("roundRect", "Rectángulo redondeado", "roundRect"),
    ("ellipse", "Elipse", "ellipse"),
    ("triangle", "Triángulo", "triangle"),
    ("rtTriangle", "Triángulo rectángulo", "rtTriangle"),
    ("diamond", "Rombo", "diamond"),
    ("line", "Línea", "line"),
    ("pentagon", "Pentágono", "pentagon"),
    ("polygon", "Hexágono", "hexagon"),
    ("octagon", "Octágono", "octagon"),
    ("parallelogram", "Paralelogramo", "parallelogram"),
    ("trapezoid", "Trapecio", "trapezoid"),
    ("plus", "Cruz", "plus"),
    ("minus", "Menos", "mathMinus"),
    ("arrow", "Flecha", "rightArrow"),
    ("leftArrow", "Flecha izquierda", "leftArrow"),
    ("upArrow", "Flecha arriba", "upArrow"),
    ("downArrow", "Flecha abajo", "downArrow"),
    (
        "leftRightArrow",
        "Flecha horizontal doble",
        "leftRightArrow",
    ),
    ("upDownArrow", "Flecha vertical doble", "upDownArrow"),
    ("chevron", "Chevrón", "chevron"),
    ("bubble", "Bocadillo", "wedgeRectCallout"),
    ("star5", "Estrella", "star5"),
    ("star8", "Estrella de ocho puntas", "star8"),
    ("heart", "Corazón", "heart"),
    ("lightningBolt", "Rayo", "lightningBolt"),
    ("donut", "Anillo", "donut"),
    ("cloud", "Nube", "cloud"),
];
pub fn lookup(k: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    ITEMS.iter().find(|s| s.0 == k)
}

fn ratio(k: &str) -> f64 {
    match k {
        "line" => 10.,
        "upArrow" | "downArrow" | "upDownArrow" | "lightningBolt" => 0.68,
        "star5" | "star8" | "plus" | "diamond" | "octagon" | "pentagon" | "donut" => 1.,
        "triangle" | "rtTriangle" | "heart" | "polygon" | "chevron" => 1.16,
        _ => 1.55,
    }
}
// Round a closed contour with tangent curves. Adjacent corners never
// consume more than half the length of a shared edge.
pub fn polygon(c: &Context, pts: &[(f64, f64)], fraction: f64) {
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
pub fn path(c: &Context, k: &str, w: f64, h: f64) {
    rounded(c, k, w, h, None)
}
pub fn rounded(c: &Context, k: &str, w: f64, h: f64, round: Option<u8>) {
    let t = round
        .unwrap_or(if k == "roundRect" { 33 } else { 0 })
        .min(100) as f64
        / 200.;

    c.new_path();
    c.save().unwrap();
    c.scale(w, h);
    let poly = |pts: &[(f64, f64)]| polygon(c, pts, t);
    match k {
        "line" => {
            c.move_to(0., 0.5);
            c.line_to(1., 0.5)
        }
        "ellipse" | "donut" => {
            c.arc(0.5, 0.5, 0.5, 0., TAU);
            c.close_path();
            if k == "donut" {
                c.new_sub_path();
                c.arc_negative(0.5, 0.5, 0.25, TAU, 0.);
                c.close_path();
            }
        }
        "roundRect" | "rect" if t > 0. => {
            c.scale(1. / w, 1. / h);
            let r = w.min(h) * t;
            for (i, (x, y)) in [(w - r, r), (w - r, h - r), (r, h - r), (r, r)]
                .into_iter()
                .enumerate()
            {
                let a = (i as f64 - 1.) * PI / 2.;
                c.arc(x, y, r, a, a + PI / 2.);
            }
            c.close_path();
        }
        "triangle" => poly(&[(0., 1.), (0.5, 0.), (1., 1.)]),
        "rtTriangle" => poly(&[(0., 0.), (1., 1.), (0., 1.)]),
        "diamond" => poly(&[(0., 0.5), (0.5, 0.), (1., 0.5), (0.5, 1.)]),
        "polygon" => poly(&[
            (0.25, 0.),
            (0.75, 0.),
            (1., 0.5),
            (0.75, 1.),
            (0.25, 1.),
            (0., 0.5),
        ]),
        "octagon" => poly(&[
            (0.293, 0.),
            (0.707, 0.),
            (1., 0.293),
            (1., 0.707),
            (0.707, 1.),
            (0.293, 1.),
            (0., 0.707),
            (0., 0.293),
        ]),
        "parallelogram" => poly(&[(0.22, 0.), (1., 0.), (0.78, 1.), (0., 1.)]),
        "trapezoid" => poly(&[(0.22, 0.), (0.78, 0.), (1., 1.), (0., 1.)]),
        "plus" => poly(&[
            (0., 0.3),
            (0.3, 0.3),
            (0.3, 0.),
            (0.7, 0.),
            (0.7, 0.3),
            (1., 0.3),
            (1., 0.7),
            (0.7, 0.7),
            (0.7, 1.),
            (0.3, 1.),
            (0.3, 0.7),
            (0., 0.7),
        ]),
        "minus" => poly(&[(0., 0.38), (1., 0.38), (1., 0.62), (0., 0.62)]),
        "arrow" | "upArrow" | "leftArrow" | "downArrow" | "leftRightArrow" | "upDownArrow" => {
            c.translate(0.5, 0.5);
            c.rotate(match k {
                "leftArrow" => PI,
                "upArrow" => -PI / 2.,
                "downArrow" | "upDownArrow" => PI / 2.,
                _ => 0.,
            });
            c.translate(-0.5, -0.5);
            if matches!(k, "leftRightArrow" | "upDownArrow") {
                poly(&[
                    (0., 0.5),
                    (0.28, 0.),
                    (0.28, 0.32),
                    (0.72, 0.32),
                    (0.72, 0.),
                    (1., 0.5),
                    (0.72, 1.),
                    (0.72, 0.68),
                    (0.28, 0.68),
                    (0.28, 1.),
                ])
            } else {
                poly(&[
                    (0., 0.35),
                    (0.65, 0.35),
                    (0.65, 0.),
                    (1., 0.5),
                    (0.65, 1.),
                    (0.65, 0.65),
                    (0., 0.65),
                ])
            }
        }
        "chevron" => poly(&[
            (0., 0.),
            (0.58, 0.),
            (1., 0.5),
            (0.58, 1.),
            (0., 1.),
            (0.42, 0.5),
        ]),
        "bubble" => poly(&[
            (0., 0.),
            (1., 0.),
            (1., 0.8),
            (0.4, 0.8),
            (0.17, 1.),
            (0.2, 0.8),
            (0., 0.8),
        ]),
        "pentagon" | "star5" | "star8" => {
            let n = match k {
                "pentagon" => 5,
                "star5" => 10,
                _ => 16,
            };
            let points: Vec<_> = (0..n)
                .map(|i| {
                    let a = TAU * i as f64 / n as f64;
                    let r = if n == 5 || i % 2 == 0 {
                        1.
                    } else if n == 10 {
                        0.39
                    } else {
                        0.65
                    };
                    (r * a.sin(), -r * a.cos())
                })
                .collect();
            let x = points.iter().map(|p| p.0).fold(0., f64::max);
            let y = points.iter().map(|p| p.1).fold(0., f64::max);
            let points: Vec<_> = points
                .into_iter()
                .map(|(a, b)| (0.5 + 0.5 * a / x, (1. + b) / (1. + y)))
                .collect();
            poly(&points);
        }
        "heart" => {
            c.move_to(0.5, 1.);
            c.curve_to(0.39, 0.83, 0., 0.58, 0., 0.28);
            c.curve_to(0., -0.04, 0.34, -0.1, 0.5, 0.18);
            c.curve_to(0.66, -0.1, 1., -0.04, 1., 0.28);
            c.curve_to(1., 0.58, 0.61, 0.83, 0.5, 1.);
            c.close_path();
        }
        "lightningBolt" => poly(&[
            (0.46, 0.),
            (0.96, 0.),
            (0.61, 0.39),
            (1., 0.39),
            (0.17, 1.),
            (0.39, 0.55),
            (0., 0.55),
        ]),
        "cloud" => {
            c.move_to(0.22, 1.);
            c.curve_to(-0.06, 1., -0.07, 0.41, 0.18, 0.39);
            c.curve_to(0.21, -0.07, 0.61, -0.14, 0.7, 0.23);
            c.curve_to(0.83, 0.16, 0.92, 0.34, 0.89, 0.48);
            c.curve_to(1.07, 0.57, 1.01, 1., 0.81, 1.);
            c.close_path();
        }
        _ => c.rectangle(0., 0., 1., 1.),
    }
    c.restore().unwrap();
}

fn insert(u: &Rc<Ui>, kind: &str) {
    let d = u.deck.borrow();
    let side = d.w.min(d.h) * 0.25;
    let r = ratio(kind);
    let (w, h) = (side * r.clamp(1., 1.55), side * (1. / r).clamp(0.14, 1.4));
    let mut o = Obj::new(kind, (d.w - w) / 2., (d.h - h) / 2., w, h);
    drop(d);
    if kind == "line" {
        o.border = "accent".into();
        o.stroke = 5.
    } else {
        o.fill = "accent".into()
    }
    u.insert(o)
}
pub fn open(u: &Rc<Ui>) {
    let (win, col) = tools::dialog(u, "Forma");
    win.set_default_width(522);
    let body = Row::new(Vertical, 8);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(475)
        .child(&body)
        .build();
    col.append(&scroll);
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .column_spacing(6)
        .row_spacing(7)
        .build();
    body.append(&grid);
    for (i, &(kind, name, _)) in ITEMS.iter().enumerate() {
        let y = (i / 7 * 2) as i32;
        if i % 7 == 0 {
            let title = label(
                tr(["Básicas", "Geometría", "Flechas", "Símbolos"][i / 7]),
                "heading",
            );
            title.set_margin_top(if i == 0 { 2 } else { 8 });
            grid.attach(&title, 0, y, 7, 1);
        }
        let area = DrawingArea::builder()
            .content_width(44)
            .content_height(48)
            .build();
        area.set_draw_func(move |a, c, w, h| {
            let r = ratio(kind);
            let width = 36. * r.min(1.);
            let height = 32. * (1. / r).min(1.);
            c.translate((w as f64 - width) * 0.5, (h as f64 - height) * 0.5);
            path(c, kind, width, height);
            let color = a.color();
            let ink = |alpha| {
                c.set_source_rgba(
                    color.red() as f64,
                    color.green() as f64,
                    color.blue() as f64,
                    alpha,
                )
            };
            ink(0.19);
            c.fill_preserve().unwrap();
            ink(1.);
            c.set_line_join(cairo::LineJoin::Round);
            c.set_line_cap(cairo::LineCap::Round);
            c.set_line_width(if kind == "line" { 2.5 } else { 1.65 });
            c.stroke().unwrap();
        });
        let weak = win.downgrade();
        let b = btn(u, name, move |u| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            insert(u, kind)
        });
        b.set_child(Some(&area));
        b.set_tooltip_text(Some(tr(name)));
        b.update_property(&[gtk::accessible::Property::Label(tr(name))]);
        b.add_css_class("shape-tile");
        grid.attach(&b, (i % 7) as i32, y + 1, 1, 1);
    }
    win.present()
}

// Impress anchors a path at the top of its painted bounds.
pub fn path_offset(o: &Obj) -> f64 {
    match o.kind.as_str() {
        "line" => o.h * 0.5,
        "minus" => o.h * 0.38,
        _ => 0.,
    }
}

// Use the same vector contours in OpenDocument, including curved segments.
pub fn odf_path(o: &Obj) -> Res<String> {
    use cairo::PathSegment::*;
    let s = cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).map_err(|e| e.to_string())?;
    let c = Context::new(&s).map_err(|e| e.to_string())?;
    let w = 10000.;
    let h = (w * o.h / o.w).clamp(1., 100000.);
    rounded(&c, &o.kind, w, h, o.surface.rounding);
    let point = |(x, y): (f64, f64)| format!("{:.0} {:.0}", x, y * 10000. / h);
    let mut d = String::new();
    for seg in c.copy_path().map_err(|e| e.to_string())?.iter() {
        d += &match seg {
            MoveTo(a) => format!("M{} ", point(a)),
            LineTo(a) => format!("L{} ", point(a)),
            CurveTo(a, b, c) => format!("C{} {} {} ", point(a), point(b), point(c)),
            ClosePath => "Z ".into(),
        };
    }
    if let Some((closed, _)) = d.rsplit_once("Z M") {
        d = format!("{closed}Z")
    }
    Ok(d)
}

#[test]
fn editable_shapes_roundtrip() {
    let tmp = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    let dir = std::env::var_os("SLIDES_SHAPE_TEST")
        .map(PathBuf::from)
        .unwrap_or_else(|| tmp.clone());
    fs::create_dir_all(&dir).unwrap();
    let mut deck = Deck::default();
    let slide = &mut deck.slides[0];
    slide.objects.clear();
    for (i, &(kind, _, preset)) in ITEMS.iter().enumerate() {
        assert!(
            !ITEMS[..i]
                .iter()
                .any(|item| item.0 == kind || item.2 == preset)
        );
        let mut o = Obj::new(
            kind,
            42. + 180. * (i % 7) as f64,
            32. + 178. * (i / 7) as f64,
            117.,
            106.,
        );
        if kind == "line" {
            o.border = "accent".into();
            o.stroke = 5.
        } else {
            o.fill = "accent".into()
        }
        slide.objects.push(o);
    }
    for ext in ["mslide", "pptx", "odp"] {
        let p = dir.join(format!("Shapes.{ext}"));
        if ext == "mslide" {
            atomic(&p, &files::native(&deck).unwrap()).unwrap()
        } else {
            office::write(&deck, &p, ext == "odp").unwrap()
        }
        let read = office::read(&p).unwrap();
        let objects = &read.slides[0].objects;
        assert_eq!(objects.len(), ITEMS.len(), "{ext}");
        for (o, item) in objects.iter().zip(ITEMS) {
            assert_eq!(o.kind, item.0, "{ext}");
            let original = deck.slides[0]
                .objects
                .iter()
                .find(|a| a.kind == o.kind)
                .unwrap();
            assert!(
                (o.center().1 - original.center().1).abs() < 0.1,
                "{ext} {}",
                o.kind
            );
            if o.kind == "line" {
                assert!(!o.border.is_empty(), "{ext}")
            }
        }
    }
    if dir == tmp {
        fs::remove_dir_all(tmp).unwrap()
    }
}
