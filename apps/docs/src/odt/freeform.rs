use super::*;
use kurbo::{Affine, BezPath, PathEl};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Outline {
    tag: &'static str,
    view: String,
    data: String,
    curve: BezPath,
    pub(super) stroke: String,
    pub(super) width: f64,
    pub(super) hollow: bool,
}

fn numbers(s: &str) -> Option<Vec<f64>> {
    if s.len() > 131072 {
        return None;
    }
    s.split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|v| !v.is_empty())
        .take(8193)
        .map(|v| v.parse::<f64>().ok().filter(|n| n.is_finite()))
        .collect()
}

impl Outline {
    pub(super) fn read(n: Node, prop: Node) -> Option<Self> {
        let tag = match n.tag_name().name() {
            "polygon" => "polygon",
            "polyline" => "polyline",
            "path" => "path",
            _ => return None,
        };
        let view = attr(n, "viewBox");
        let dims = numbers(view)?;
        let &[x, y, w, h] = dims.as_slice() else {
            return None;
        };
        if w <= 0. || h <= 0. {
            return None;
        }
        let data = attr(n, if tag == "path" { "d" } else { "points" });
        if data.len() > 131072 {
            return None;
        }
        let raw = if tag == "path" {
            BezPath::from_svg(data).ok()?
        } else {
            let pts = numbers(data)?;
            if pts.len() < 4 || pts.len() % 2 != 0 {
                return None;
            }
            let mut p = BezPath::new();
            p.move_to((pts[0], pts[1]));
            for pair in pts[2..].chunks_exact(2) {
                p.line_to((pair[0], pair[1]));
            }
            if tag == "polygon" {
                p.close_path();
            }
            p
        };
        let curve = Affine::new([1. / w, 0., 0., 1. / h, -x / w, -y / h]) * raw;
        if !(2..=4096).contains(&curve.elements().len())
            || !matches!(curve.elements().first(), Some(PathEl::MoveTo(_)))
            || !curve.is_finite()
        {
            return None;
        }
        let r = curve.control_box();
        if r.x0 < -100. || r.y0 < -100. || r.x1 > 100. || r.y1 > 100. {
            return None;
        }
        let stroke = attr(prop, "stroke-color");
        let stroke = if stroke.len() == 7
            && stroke.starts_with('#')
            && stroke[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            stroke
        } else {
            "#3465a4"
        };
        Some(Self {
            tag,
            view: view.into(),
            data: data.into(),
            curve,
            stroke: stroke.into(),
            width: length(attr(prop, "stroke-width"))
                .filter(|v| *v >= 0.)
                .unwrap_or(0.5),
            hollow: attr(prop, "fill") == "none"
                || (tag == "polyline"
                    && attr(prop, "fill").is_empty()
                    && attr(prop, "fill-color").is_empty()),
        })
    }
    pub(super) fn draw(&self, c: &gtk::cairo::Context, w: f64, h: f64) {
        let mut pos = kurbo::Point::ZERO;
        for el in self.curve.elements() {
            pos = match *el {
                PathEl::MoveTo(p) => {
                    c.move_to(p.x * w, p.y * h);
                    p
                }
                PathEl::LineTo(p) => {
                    c.line_to(p.x * w, p.y * h);
                    p
                }
                PathEl::CurveTo(a, b, p) => {
                    c.curve_to(a.x * w, a.y * h, b.x * w, b.y * h, p.x * w, p.y * h);
                    p
                }
                PathEl::QuadTo(q, p) => {
                    let a = pos.lerp(q, 2. / 3.);
                    let b = p.lerp(q, 2. / 3.);
                    c.curve_to(a.x * w, a.y * h, b.x * w, b.y * h, p.x * w, p.y * h);
                    p
                }
                PathEl::ClosePath => {
                    c.close_path();
                    let (x, y) = c.current_point().unwrap_or_default();
                    kurbo::Point::new(x / w, y / h)
                }
            }
        }
        c.set_fill_rule(gtk::cairo::FillRule::EvenOdd);
    }
    pub(super) fn element(&self, key: &str, z: u32, position: &str, w: f64, h: f64) -> String {
        let tag = self.tag;
        let field = if tag == "path" {
            "svg:d"
        } else {
            "draw:points"
        };
        format!(
            r#"<draw:{tag} draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{z}" {position} svg:width="{w}pt" svg:height="{h}pt" svg:viewBox="{}" {field}="{}"/>"#,
            esc(&self.view),
            esc(&self.data)
        )
    }
}

#[test]
fn freeforms_roundtrip() {
    let xml=Document::parse(r##"<r><style name="S"><graphic-properties stroke-color="#611224" stroke-width="1pt" fill-color="#11cdef"/></style>
 <path d="M10 10 C20 100 50 100 80 10 Z M20 25 Q40 50 60 25 Z"/>
 <polyline points="10,10 30,90 70,10 100,90"/>
 <polygon points="10,10 50,80 90,40 100,10"/>
 </r>"##).unwrap();
    let styles = Styles {
        named: HashMap::from([("S", xml.root_element().first_element_child().unwrap())]),
        faces: HashMap::new(),
    };
    let mut d = Doc::default();
    for (i, n) in xml
        .root_element()
        .children()
        .filter(Node::is_element)
        .skip(1)
        .enumerate()
    {
        let x = format!(
            r#"<{} style-name="S" anchor-type="paragraph" width="90pt" height="90pt" x="{}pt" viewBox="10 10 90 90" {}="{}"/>"#,
            n.tag_name().name(),
            i * 110,
            n.attributes().next().unwrap().name(),
            n.attributes().next().unwrap().value()
        );
        let el = Document::parse(&x).unwrap();
        let s = geometry::read(el.root_element(), &styles, &d.initial.paper, "").unwrap();
        d.paras[0].odt_shapes.push(s);
    }
    let copy = exchange(&exchange(&d, "curves.odt"), "curves-twice.odt");
    assert_eq!(d.paras[0].odt_shapes, copy.paras[0].odt_shapes);
    assert_eq!(copy.text, "");
}
#[test]
fn reject_bad_geometry() {
    for s in [
        r#"<path viewBox="0 0 0 10" d="M0 0 L1 1"/>"#,
        r#"<polygon viewBox="0 0 10 10" points="0,0 1,NaN"/>"#,
        r#"<polyline viewBox="0 0 10 10" points="1 2 3"/>"#,
        r#"<path viewBox="0 0 1 1" d="M0 0L1e10 1"/>"#,
    ] {
        let doc = Document::parse(s).unwrap();
        let n = doc.root_element();
        assert!(Outline::read(n, n).is_none());
    }
}
