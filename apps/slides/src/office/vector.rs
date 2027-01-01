use super::*;
// Rebuild standalone primitive drawings. Unsupported artwork keeps the PNG fallback.
pub(super) fn basic_svg(bytes: &[u8]) -> Option<Arc<[u8]>> {
    if bytes.len() > 1024 * 1024 {
        return None;
    }
    let doc = Document::parse(std::str::from_utf8(bytes).ok()?).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("svg") {
        return None;
    }
    let mut out = String::new();
    for node in root.descendants().filter(Node::is_element) {
        let tag = node.tag_name().name();
        if node != root
            && (node.parent() != Some(root)
                || !matches!(
                    tag,
                    "rect" | "circle" | "ellipse" | "path" | "line" | "polygon" | "polyline"
                ))
        {
            return None;
        }
        out += &format!("<{tag}");
        for a in node.attributes() {
            let key = a.name();
            let value = a.value();
            if a.namespace().is_some()
                || !matches!(
                    key,
                    "width"
                        | "version"
                        | "height"
                        | "viewBox"
                        | "x"
                        | "y"
                        | "cx"
                        | "cy"
                        | "rx"
                        | "ry"
                        | "r"
                        | "x1"
                        | "y1"
                        | "x2"
                        | "y2"
                        | "points"
                        | "d"
                        | "stroke"
                        | "stroke-width"
                        | "opacity"
                        | "fill"
                        | "style"
                        | "transform"
                )
                || value.to_ascii_lowercase().contains("url")
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b" .,+-#%():;".contains(&b))
            {
                return None;
            }
            out += &format!(r#" {key}="{value}""#);
        }
        out += if node == root {
            r#" xmlns="http://www.w3.org/2000/svg">"#
        } else {
            "/>"
        };
    }
    out += "</svg>";
    Some(out.into_bytes().into())
}

#[test]
fn basic_vector_fallback() {
    assert!(basic_svg(br#"<svg><rect style="fill:none;stroke:rgb(0,0,0)"/></svg>"#).is_some());
    assert!(basic_svg(br#"<svg><image href="photo.png"/></svg>"#).is_none());
    assert!(basic_svg(br#"<svg><path fill="url(#pattern)"/></svg>"#).is_none());
}

// ODF rotates around the local origin, while the editor rotates about the centre.
pub(super) fn polygon(n: N, o: &mut Obj, prop: Option<N>, dash: Option<N>) -> Option<()> {
    let nums = |v: &str| {
        v.split(|c: char| c.is_ascii_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .take(8193)
            .map(|s| s.parse::<f64>().ok().filter(|n| n.is_finite()))
            .collect::<Option<Vec<_>>>()
    };
    let v = nums(attr(n, "viewBox"))?;
    let [x, y, w, h] = v.as_slice() else {
        return None;
    };
    if *w <= 0. || *h <= 0. {
        return None;
    }
    let (points, curve) = if n.has_tag_name("path") {
        let data = attr(n, "d");
        if data.len() > 131072 {
            return None;
        }
        let matrix = kurbo::Affine::new([1. / w, 0., 0., 1. / h, -x / w, -y / h]);
        let path = matrix * kurbo::BezPath::from_svg(data).ok()?;
        if !PolyPath::valid_curve(&path) {
            return None;
        }
        (Vec::new(), Some(path))
    } else {
        let pts = nums(attr(n, "points"))?;
        if pts.len() < 4 || pts.len() % 2 != 0 {
            return None;
        }
        let points: Vec<_> = pts
            .chunks_exact(2)
            .map(|p| [(p[0] - x) / w, (p[1] - y) / h])
            .collect();
        if !points.iter().flatten().all(|v| v.abs() <= 100.) {
            return None;
        }
        (points, None)
    };
    read_transform(n, o)?;
    let get = |key| prop.map_or("", |p| attr(p, key));
    let pct = |key| {
        dash.and_then(|n| attr(n, key).strip_suffix('%')?.parse::<u16>().ok())
            .filter(|n| *n > 0)
            .unwrap_or(100)
    };
    let join = match get("stroke-linejoin") {
        "round" => 1,
        "bevel" => 2,
        _ => 0,
    };
    let cap = match get("stroke-linecap") {
        "round" => 1,
        "square" => 2,
        _ => 0,
    };
    if get("fill") == "none" {
        o.fill.clear();
    }
    o.outline = Some(PolyPath {
        curve,
        points,
        closed: n.has_tag_name("polygon"),
        join,
        cap,
        dash: [pct("dots1-length"), pct("distance")],
    });
    Some(())
}

pub(super) fn element(o: &Obj, p: &PolyPath, id: &str, target: &str) -> String {
    let tag = if p.closed { "polygon" } else { "polyline" };
    let (tag, attr_name, pts) = if let Some(path) = &p.curve {
        (
            "path",
            "svg:d",
            (kurbo::Affine::scale(1000000.) * path).to_svg(),
        )
    } else {
        let pts = p
            .points
            .iter()
            .map(|[x, y]| {
                format!(
                    "{},{}",
                    (x * 1000000.).round() as i64,
                    (y * 1000000.).round() as i64
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        (tag, "draw:points", pts)
    };
    format!(
        r#"<draw:{tag} xml:id="{target}" draw:style-name="{id}" svg:width="{}pt" svg:height="{}pt" {} svg:viewBox="0 0 1000000 1000000" {attr_name}="{pts}"/>"#,
        o.w * 0.75,
        o.h * 0.75,
        transform(o)
    )
}
#[test]
fn rotated_polyline_roundtrip() {
    let mut o = Obj::new("rect", 45., 100., 160., 210.);
    o.angle = 73.;
    let p = PolyPath {
        curve: None,
        closed: false,
        points: vec![[0., 0.], [0.5, 1.], [1., 0.]],
        join: 0,
        cap: 0,
        dash: [100, 100],
    };
    let xml = format!("<root {NS}>{}</root>", element(&o, &p, "A", "id1"));
    let doc = parse(&xml).unwrap();
    let mut copy = Obj::new("rect", 0., 0., o.w, o.h);
    polygon(find(doc.root(), "polyline").unwrap(), &mut copy, None, None).unwrap();
    assert!((o.x - copy.x).abs() + (o.y - copy.y).abs() + (o.angle - copy.angle).abs() < 1e-6);
    assert_eq!(copy.outline.unwrap().points, p.points);
}

#[test]
fn compound_curve_roundtrip() {
    let xml = format!(
        r#"<root {NS}><draw:path svg:viewBox="10 20 100 200" svg:d="M10 20c0 100 50 200 100 200Z M20 40Q60 120 90 180"/></root>"#
    );
    let doc = parse(&xml).unwrap();
    let mut o = Obj::new("rect", 10., 20., 200., 100.);
    polygon(find(doc.root(), "path").unwrap(), &mut o, None, None).unwrap();
    let p = o.outline.as_ref().unwrap();
    let xml = format!("<root {NS}>{}</root>", element(&o, p, "A", "id1"));
    let doc = parse(&xml).unwrap();
    let mut copy = Obj::new("rect", 0., 0., o.w, o.h);
    polygon(find(doc.root(), "path").unwrap(), &mut copy, None, None).unwrap();
    let curve = copy.outline.unwrap().curve.unwrap();
    assert_eq!(curve.elements().len(), 5);
    assert!(matches!(curve.elements()[1],kurbo::PathEl::CurveTo(_,_,p) if p.x==1. && p.y==1.));
    assert!(matches!(curve.elements()[4], kurbo::PathEl::QuadTo(..)));
}

// ODF rotates around the local origin before translation. Slides rotates
// around the object's center, so both axes need the half-size correction.
pub(super) fn placement(n: N) -> Option<(f64, f64, f64)> {
    let raw = attr(n, "transform").trim();
    let (r, rest) = if let Some(angle) = raw.strip_prefix("rotate") {
        let (angle, rest) = angle.trim_start().strip_prefix('(')?.split_once(')')?;
        (-angle.trim().parse::<f64>().ok()?, rest.trim())
    } else {
        (0., raw)
    };
    if !r.to_degrees().is_finite() {
        return None;
    }
    if rest.is_empty() {
        return Some((r, 0., 0.));
    }
    let pos = rest
        .strip_prefix("translate")?
        .trim_start()
        .strip_prefix('(')?
        .strip_suffix(')')?
        .replace(',', " ");
    let mut coords = pos.split_whitespace();
    let coordinate = |v: &str| {
        let x = unit(v);
        if x.is_finite()
            && (x != 0.
                || v.trim_end_matches(|c: char| c.is_ascii_alphabetic())
                    .parse::<f64>()
                    == Ok(0.))
        {
            Some(x)
        } else {
            None
        }
    };
    let tx = coordinate(coords.next()?)?;
    let ty = coordinate(coords.next().unwrap_or("0"))?;
    coords.next().is_none().then_some((r, tx, ty))
}
pub(super) fn read_transform(n: N, o: &mut Obj) -> Option<()> {
    if attr(n, "transform").is_empty() {
        return Some(());
    }
    let (r, tx, ty) = placement(n)?;
    let (s, c) = r.sin_cos();
    o.x = tx + ((c - 1.) * o.w - s * o.h) / 2.;
    o.y = ty + (s * o.w + (c - 1.) * o.h) / 2.;
    o.angle = r.to_degrees();
    Some(())
}
pub(super) fn apply_groups(n: N, o: &mut Obj) {
    for group in n.ancestors().skip(1).take_while(|v| v.has_tag_name("g")) {
        if attr(group, "transform").is_empty() {
            continue;
        }
        if let Some((r, tx, ty)) = placement(group) {
            let (s, c) = r.sin_cos();
            let (x, y) = o.center();
            o.x = tx + c * x - s * y - o.w / 2.;
            o.y = ty + s * x + c * y - o.h / 2.;
            o.angle += r.to_degrees();
        }
    }
}
pub(super) fn transform(o: &Obj) -> String {
    let (s, c) = o.angle.to_radians().sin_cos();
    let tx = o.x - ((c - 1.) * o.w - s * o.h) / 2.;
    let ty = o.y - (s * o.w + (c - 1.) * o.h) / 2.;
    format!(
        r#"draw:transform="rotate ({}) translate ({}pt {}pt)""#,
        -o.angle.to_radians(),
        tx * 0.75,
        ty * 0.75
    )
}
#[test]
fn rotated_primitives() {
    let mut deck = Deck::default();
    deck.slides[0].objects.clear();
    for (kind, angle) in [("rect", -20.), ("ellipse", 87.)] {
        let mut o = Obj::new(kind, 52., 120., 155., 62.);
        o.angle = angle;
        o.group = 1;
        if kind == "rect" {
            o.odp_radius = Some(3600);
            o.surface.rounding = Some(33);
        }
        o.fill = "#729fcf".into();
        deck.slides[0].objects.push(o);
    }
    let file = super::exchange::dir().join("Rotation.odp");
    super::write(&deck, &file, true).unwrap();
    let copy = super::read(&file).unwrap();
    assert_eq!(copy.slides[0].objects.len(), 2);
    for (before, after) in deck.slides[0].objects.iter().zip(&copy.slides[0].objects) {
        assert_eq!(after.kind, before.kind);
        assert_ne!(after.group, 0);
        assert_eq!(after.group, copy.slides[0].objects[0].group);
        assert_eq!(after.odp_radius, before.odp_radius);
        for diff in [
            after.x - before.x,
            after.y - before.y,
            after.angle - before.angle,
        ] {
            assert!(diff.abs() < 0.0001, "{diff}");
        }
    }
}

#[test]
fn nested_group_rotation() {
    let xml = format!(
        r#"<root {NS}><draw:g draw:transform="translate(10pt 12pt)"><draw:g draw:transform="rotate(1.5707963267948966)"><draw:rect/></draw:g></draw:g></root>"#
    );
    let d = parse(&xml).unwrap();
    let mut o = Obj::new("rect", 0., 0., 20., 10.);
    apply_groups(find(d.root(), "rect").unwrap(), &mut o);
    let (x, y) = o.center();
    assert!((x - 10. / 0.75 - 5.).abs() < 1e-6 && (y - 6.).abs() < 1e-6);
    assert_eq!(o.angle, -90.);
}
