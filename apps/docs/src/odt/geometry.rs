use super::*;

#[derive(Clone, Debug, PartialEq)]
enum Transform {
    Rotate(f64),
    Translate(f64, f64),
    Scale(f64, f64),
    SkewX(f64),
    SkewY(f64),
    Matrix([f64; 6]),
}
fn transforms(mut raw: &str) -> Option<Vec<Transform>> {
    let mut ops = vec![];
    while !raw.trim().is_empty() {
        if ops.len() >= 16 {
            return None;
        }
        let (name, tail) = raw.trim_start().split_once('(')?;
        let (args, rest) = tail.split_once(')')?;
        raw = rest;
        let args: Vec<_> = args
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|x| !x.is_empty())
            .take(7)
            .collect();
        let dist = |v: &str| {
            if v == "0" {
                Some(0.)
            } else {
                length(v).filter(|d| d.is_finite() && d.abs() <= 1e6)
            }
        };
        let scalar = |s: &str| {
            s.parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && x.abs() <= 1e6)
        };
        let angle = |s: &str| {
            if let Some(deg) = s.strip_suffix("deg") {
                Some(scalar(deg)?.to_radians())
            } else {
                scalar(s.strip_suffix("rad").unwrap_or(s))
            }
        };
        ops.push(match (name.trim(), args.as_slice()) {
            ("rotate", [a]) => Transform::Rotate(angle(a)?),
            ("scale", [a]) => Transform::Scale(scalar(a)?, scalar(a)?),
            ("scale", [a, b]) => Transform::Scale(scalar(a)?, scalar(b)?),
            ("skewX", [a]) => Transform::SkewX(angle(a)?),
            ("skewY", [a]) => Transform::SkewY(angle(a)?),
            ("matrix", [a, b, c, d, x, y]) => Transform::Matrix([
                scalar(a)?,
                scalar(b)?,
                scalar(c)?,
                scalar(d)?,
                dist(x)?,
                dist(y)?,
            ]),
            ("translate", [x, y]) => Transform::Translate(dist(x)?, dist(y)?),
            ("translate", [x]) => Transform::Translate(dist(x)?, 0.),
            _ => return None,
        });
    }
    // Reject singular or extreme transforms before they can poison the
    // shared Cairo context for the rest of the page.
    let mut combined = gtk::cairo::Matrix::identity();
    for op in &ops {
        combined = gtk::cairo::Matrix::multiply(&combined, &op.matrix());
        if [
            combined.xx(),
            combined.xy(),
            combined.yx(),
            combined.yy(),
            combined.x0(),
            combined.y0(),
        ]
        .iter()
        .any(|v| !v.is_finite() || v.abs() > 1e6)
            || (combined.xx() * combined.yy() - combined.xy() * combined.yx()).abs() < 1e-10
        {
            return None;
        }
    }
    Some(ops)
}
impl Transform {
    fn matrix(&self) -> gtk::cairo::Matrix {
        use gtk::cairo::Matrix;
        match *self {
            Self::Matrix([a, b, c, d, x, y]) => Matrix::new(a, b, c, d, x, y),
            Self::Scale(a, b) => Matrix::new(a, 0., 0., b, 0., 0.),
            Self::Translate(x, y) => Matrix::new(1., 0., 0., 1., x, y),
            Self::Rotate(a) => Matrix::new(a.cos(), -a.sin(), a.sin(), a.cos(), 0., 0.),
            Self::SkewX(a) => Matrix::new(1., 0., -a.tan(), 1., 0., 0.),
            Self::SkewY(a) => Matrix::new(1., -a.tan(), 0., 1., 0., 0.),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shape {
    transform: Vec<Transform>,
    outline: Option<freeform::Outline>,
    pub(super) tile: Option<tile::Tile>,
    avoid_overlap: bool,
    margins: [String; 4],
    no_stroke: bool,
    page_x: bool,
    content_left: bool,
    parallel: bool,
    kind: &'static str,
    rect: [f64; 4],
    fill: String,
    page_relative: bool,
    bottom: bool,
    pub(crate) behind: bool,
    pub(crate) z: u32,
}
impl Shape {
    pub(super) fn background(w: f64, h: f64, tile: tile::Tile) -> Self {
        Self {
            transform: vec![],
            outline: None,
            tile: Some(tile),
            avoid_overlap: false,
            margins: Default::default(),
            no_stroke: true,
            page_x: false,
            content_left: false,
            parallel: false,
            kind: "rect",
            rect: [0., 0., w, h],
            fill: "#ffffff".into(),
            page_relative: false,
            bottom: false,
            behind: true,
            z: 0,
        }
    }
    // Only freeze positions where the whole group shares page coordinates.
    pub(super) fn resolve_group(shapes: &mut [Shape], paper: &Paper) {
        if shapes.len() >= 2
            && shapes.iter().all(|s| {
                s.page_x
                    && !s.content_left
                    && s.rect[0] >= 0.
                    && s.rect[1] >= 0.
                    && s.rect[0] + s.rect[2] <= paper.w
                    && s.margins
                        .iter()
                        .all(|m| m.is_empty() || length(m) == Some(0.))
            })
        {
            Self::separate(shapes, paper);
        }
    }
    // Only resolve collisions for the simple page-anchored case. Other
    // anchors depend on text layout and still require Writer's extension.
    pub(super) fn separate(shapes: &mut [Shape], paper: &Paper) {
        if shapes.is_empty()
            || shapes.len() > 128
            || !shapes.iter().all(|s| {
                s.avoid_overlap
                    && s.transform.is_empty()
                    && s.parallel
                    && s.page_relative
                    && !s.bottom
                    && (s.page_x || s.content_left)
            })
        {
            return;
        }
        let mut placed = Vec::new();
        for s in shapes.iter() {
            let [mut x, mut y, w, h] = s.rect;
            if s.content_left {
                x = paper.margins[0];
            }
            // A downward move can intersect a shape earlier in document order.
            loop {
                let before = y;
                for &(left, top, right, bottom) in &placed {
                    if x < right && x + w > left && y < bottom && y + h > top {
                        y = bottom;
                    }
                }
                if before == y {
                    break;
                }
            }
            if y + h > paper.h {
                return;
            }
            placed.push((x, y, x + w, y + h));
        }
        for (s, (_, y, _, _)) in shapes.iter_mut().zip(placed) {
            s.rect[1] = y;
            s.avoid_overlap = false;
        }
    }

    // Keep the offset in document space, resolve only for the current page.
    pub(crate) fn placed(&self, paper: &Paper) -> Self {
        let mut out = self.clone();
        if self.bottom {
            out.rect[1] += paper.h - paper.margins[3];
            out.bottom = false;
        }
        out
    }

    pub(crate) fn draw(&self, c: &gtk::cairo::Context, left: f64, top: f64) {
        let [x, y, w, h] = self.rect;
        if w <= 0. || h <= 0. {
            return;
        }
        let _ = c.save();
        c.translate(
            if self.page_x { 0. } else { left },
            if self.page_relative { 0. } else { top },
        );
        // ODF applies operations in document order. Cairo post-multiplies.
        for op in self.transform.iter().rev() {
            c.transform(op.matrix());
        }
        c.translate(x, y);
        c.new_path();
        match self.kind {
            "freeform" => {
                if let Some(o) = &self.outline {
                    o.draw(c, w, h)
                }
            }
            "ellipse" | "oval" => {
                let _ = c.save();
                c.scale(w * 0.5, h * 0.5);
                c.arc(1., 1., 1., 0., std::f64::consts::TAU);
                let _ = c.restore();
            }
            "diamond" => {
                c.move_to(w * 0.5, 0.);
                c.line_to(w, h * 0.5);
                c.line_to(w * 0.5, h);
                c.line_to(0., h * 0.5);
                c.close_path();
            }
            "isosceles-triangle" => {
                c.move_to(w * 0.5, 0.);
                c.line_to(w, h);
                c.line_to(0., h);
                c.close_path();
            }
            _ => c.rectangle(0., 0., w, h),
        }
        let rgb = u32::from_str_radix(self.fill.trim_start_matches('#'), 16).unwrap_or_default();
        let channel = |shift: u32| ((rgb >> shift) & 255) as f64 / 255.;
        c.set_source_rgb(channel(16), channel(8), channel(0));
        if let Some(t) = &self.tile {
            t.source(c, w, h);
        }
        if !self.outline.as_ref().is_some_and(|o| o.hollow) {
            let _ = c.fill_preserve();
        }
        if self.no_stroke {
            c.new_path();
            let _ = c.restore();
            return;
        }
        c.set_source_rgb(52. / 255., 101. / 255., 164. / 255.);
        c.set_line_width(0.5);
        if let Some(o) = &self.outline {
            let v = u32::from_str_radix(&o.stroke[1..], 16).unwrap_or_default();
            c.set_source_rgb(
                ((v >> 16) & 255) as f64 / 255.,
                ((v >> 8) & 255) as f64 / 255.,
                (v & 255) as f64 / 255.,
            );
            c.set_line_width(o.width.max(0.1));
        }
        let _ = c.stroke();
        let _ = c.restore();
    }
}
fn path(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "rectangle" | "ooxml-rect" => ("rectangle", "M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"),
        "diamond" => ("diamond", "M 10800 0 L 21600 10800 10800 21600 0 10800 Z N"),
        "ellipse" => ("ellipse", "U 10800 10800 10800 10800 0 360 Z N"),
        "isosceles-triangle" => ("isosceles-triangle", "M 10800 0 L 21600 21600 0 21600 Z N"),
        _ => return None,
    })
}
pub(super) fn read(n: Node, styles: &Styles, paper: &Paper, default_fill: &str) -> Option<Shape> {
    if attr(n, "anchor-type") != "paragraph"
        || (!block_shape(n)
            && n.descendants()
                .any(|v| v.is_text() && !v.text().unwrap_or("").trim().is_empty()))
    {
        return None;
    }
    let primitive = matches!(n.tag_name().name(), "rect" | "ellipse");
    let kind = if matches!(n.tag_name().name(), "path" | "polygon" | "polyline") {
        "freeform"
    } else if primitive {
        if n.has_tag_name("rect") {
            "rect"
        } else {
            "oval"
        }
    } else if n.has_tag_name("frame") && block_shape(n) {
        "round-rectangle"
    } else {
        let geo = n.children().find(|v| v.has_tag_name("enhanced-geometry"))?;
        if (block_shape(n) || n.next_sibling_element().and_then(backing) == Some(n))
            && attr(geo, "type") == "round-rectangle"
        {
            "round-rectangle"
        } else {
            path(attr(geo, "type"))?.0
        }
    };
    let prop = styles
        .get(attr(n, "style-name"))?
        .children()
        .find(|v| v.has_tag_name("graphic-properties"))?;
    let outline = if kind == "freeform" {
        Some(freeform::Outline::read(n, prop)?)
    } else {
        None
    };
    let fill = attr(prop, "fill-color");
    let fill = if kind == "freeform" && fill.is_empty() {
        if default_fill.is_empty() {
            "#ffffff"
        } else {
            default_fill
        }
    } else {
        fill
    };
    let fill = if attr(prop, "fill") == "bitmap" && fill.is_empty() {
        "#ffffff"
    } else if (primitive || block_shape(n)) && fill.is_empty() {
        default_fill
    } else {
        fill
    };
    if primitive && attr(prop, "fill") == "none" {
        return None;
    }
    if fill.len() != 7
        || !fill.starts_with('#')
        || !fill[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let mut rect = ["x", "y", "width", "height"].map(|k| length(attr(n, k)).unwrap_or_default());
    if rect[2] <= 0. || rect[3] <= 0. {
        return None;
    }
    let transform = transforms(attr(n, "transform"))?;
    if !transform.is_empty() {
        rect[0] = 0.;
        rect[1] = 0.;
    }
    let reference = attr(prop, "vertical-rel");
    // Writer uses loext. Export standard page coordinates and remember
    // our reference in the generated style name for subsequent edits.
    let saved = reference == "page"
        && attr(n, "style-name").starts_with("Shape")
        && attr(n, "style-name").ends_with("_HelionBottom");
    if saved {
        rect[1] -= paper.h - paper.margins[3];
    }
    Some(Shape {
        transform,
        outline,
        tile: None,
        avoid_overlap: attr(prop, "allow-overlap") == "false",
        margins: ["margin-left", "margin-right", "margin-top", "margin-bottom"].map(|key| {
            let v = attr(prop, key);
            if length(v).is_some() {
                v.to_string()
            } else {
                String::new()
            }
        }),
        no_stroke: attr(prop, "stroke") == "none",
        page_x: attr(prop, "horizontal-rel") == "page",
        content_left: attr(prop, "horizontal-rel") == "page-content"
            && attr(prop, "horizontal-pos") == "left",
        parallel: attr(prop, "wrap") == "parallel",
        bottom: saved || reference == "page-content-bottom",
        page_relative: matches!(
            reference,
            "page" | "page-content-top" | "page-content-bottom"
        ),
        kind,
        rect,
        fill: fill.into(),
        behind: attr(prop, "run-through") == "background",
        z: attr(n, "z-index").parse().unwrap_or_default(),
    })
}
pub(super) fn write(
    shape: &Shape,
    paper: &Paper,
    key: &str,
    body: &mut String,
    styles: &mut String,
) {
    let key = if shape.bottom {
        format!("{key}_HelionBottom")
    } else {
        key.into()
    };
    let [x, y, w, h] = shape.placed(paper).rect;
    let layer = if shape.behind {
        "background"
    } else {
        "foreground"
    };
    let vertical = if shape.page_relative {
        "page"
    } else {
        "paragraph"
    };
    // Writer treats a text shape as a drawing without this parent and drops its table.
    let parent = if shape.kind == "round-rectangle" {
        r#" style:parent-style-name="Frame""#
    } else {
        ""
    };
    let mut extras = String::new();
    if shape.avoid_overlap {
        extras += r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:allow-overlap="false" style:flow-with-text="false""#;
    }
    for (side, v) in ["left", "right", "top", "bottom"]
        .into_iter()
        .zip(&shape.margins)
    {
        if !v.is_empty() {
            extras += &format!(r#" fo:margin-{side}="{}""#, esc(v));
        }
    }
    if shape.kind == "round-rectangle" {
        extras += r#" draw:textarea-horizontal-align="justify" draw:textarea-vertical-align="middle" draw:auto-grow-height="false""#;
    }
    let mut paint = shape
        .tile
        .as_ref()
        .map(|t| t.properties(&key))
        .unwrap_or_else(|| format!(r#"draw:fill="solid" draw:fill-color="{}""#, shape.fill));
    let mut line = String::new();
    if let Some(o) = &shape.outline {
        if o.hollow {
            paint = r#"draw:fill="none""#.into();
        }
        line = format!(
            r#"draw:stroke="solid" svg:stroke-color="{}" svg:stroke-width="{}pt""#,
            o.stroke, o.width
        );
    }
    let stroke = if shape.no_stroke {
        r#"draw:stroke="none""#
    } else if !line.is_empty() {
        &line
    } else {
        r##"svg:stroke-color="#3465a4""##
    };
    let wrap = if shape.parallel {
        "parallel"
    } else {
        "run-through"
    };
    let (rel, pos) = if shape.content_left {
        ("page-content", "left")
    } else if shape.page_x {
        ("page", "from-left")
    } else {
        ("paragraph", "from-left")
    };
    *styles += &format!(
        r##"<style:style style:name="{key}" style:family="graphic"{parent}><style:graphic-properties {paint} {stroke}{extras} style:wrap="{wrap}" style:run-through="{layer}" style:vertical-pos="from-top" style:vertical-rel="{vertical}" style:horizontal-pos="{pos}" style:horizontal-rel="{rel}"/></style:style>"##
    );
    let position = if shape.transform.is_empty() {
        format!(r#"svg:x="{x}pt" svg:y="{y}pt""#)
    } else {
        let ops = shape
            .transform
            .iter()
            .map(|op| match op {
                Transform::Scale(x, y) => format!("scale ({x} {y})"),
                Transform::SkewX(a) => format!("skewX ({a})"),
                Transform::SkewY(a) => format!("skewY ({a})"),
                Transform::Matrix([a, b, c, d, x, y]) => {
                    format!("matrix ({a} {b} {c} {d} {x}pt {y}pt)")
                }
                Transform::Rotate(a) => format!("rotate ({a})"),
                Transform::Translate(x, y) => format!("translate ({x}pt {y}pt)"),
            })
            .collect::<Vec<_>>()
            .join(" ");
        format!(r#"draw:transform="{ops}""#)
    };
    if let Some(o) = &shape.outline {
        *body += &o.element(&key, shape.z, &position, w, h);
        return;
    }
    if matches!(shape.kind, "rect" | "oval") {
        let tag = if shape.kind == "rect" {
            "rect"
        } else {
            "ellipse"
        };
        *body += &format!(
            r#"<draw:{tag} draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{}" {position} svg:width="{w}pt" svg:height="{h}pt"><text:p/></draw:{tag}>"#,
            shape.z
        );
        return;
    }
    if shape.kind == "round-rectangle" {
        *body += &format!(
            r#"<draw:custom-shape draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{}" {position} svg:width="{w}pt" svg:height="{h}pt">"#,
            shape.z
        );
        return;
    }
    let Some((kind, commands)) = path(shape.kind) else {
        return;
    };
    *body += &format!(
        r#"<draw:custom-shape draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{}" {position} svg:width="{w}pt" svg:height="{h}pt"><text:p/><draw:enhanced-geometry draw:type="{kind}" svg:viewBox="0 0 21600 21600" draw:enhanced-path="{commands}"/></draw:custom-shape>"#,
        shape.z
    );
}

#[test]
fn anchored_shapes_do_not_add_paragraphs() {
    let mut doc = Doc::default();
    for kind in [
        "diamond",
        "ellipse",
        "rectangle",
        "isosceles-triangle",
        "rect",
        "oval",
    ] {
        doc.paras[0].odt_shapes.push(Shape {
            kind,
            rect: [12., 5., 70., 40.],
            fill: "#129999".into(),
            bottom: false,
            page_relative: kind == "rect",
            transform: vec![],
            outline: None,
            tile: None,
            avoid_overlap: false,
            margins: Default::default(),
            no_stroke: false,
            page_x: false,
            content_left: false,
            parallel: false,
            behind: false,
            z: 2,
        });
    }
    let copy = exchange(&doc, "anchored-shapes");
    assert_eq!(copy.paras.len(), 1);
    assert_eq!(copy.paras[0].odt_shapes, doc.paras[0].odt_shapes);
}

#[test]
fn bottom_anchor_survives_paper_and_margin_changes() {
    let mut d = Doc::default();
    d.paras[0].odt_shapes.push(Shape {
        kind: "rect",
        rect: [0., -20., 20., 20.],
        fill: "#124812".into(),
        page_relative: true,
        bottom: true,
        transform: vec![],
        outline: None,
        tile: None,
        avoid_overlap: false,
        margins: Default::default(),
        no_stroke: false,
        page_x: false,
        content_left: false,
        parallel: false,
        behind: false,
        z: 0,
    });
    let mut d = exchange(&d, "bottom-anchor");
    d.initial.paper.h = 792.;
    d.initial.paper.margins[3] = 50.;
    let d = exchange(&d, "bottom-anchor-resized");
    let shape = &d.paras[0].odt_shapes[0];
    assert!(shape.bottom);
    assert!((shape.placed(&d.initial.paper).rect[1] - 722.).abs() < 0.01);
}

// Writer stores editable tables inside shapes in its extension namespace.
// Retain only geometry vocabulary, never arbitrary foreign child XML.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Container {
    pub(super) id: usize,
    shape: Shape,
    geometry: String,
    margin_table: bool,
}

// The shape carries the original geometry. The adjacent transparent frame
// is a layout surface, not a second copy of the table.
pub(super) fn backing<'a, 'b>(n: Node<'a, 'b>) -> Option<Node<'a, 'b>> {
    if !n.has_tag_name("frame") || n.first_child()?.pi()?.target != "helion-container" {
        return None;
    }
    let prev = n.prev_sibling_element()?;
    (prev.has_tag_name("custom-shape")
        && attr(prev, "name").strip_prefix("Helion.back.") == Some(attr(n, "style-name"))
        && !prev
            .descendants()
            .any(|v| v.has_tag_name("p") || v.has_tag_name("table")))
    .then_some(prev)
}
impl Container {
    pub(super) fn read(n: Node, styles: &Styles, paper: &Paper, fill: &str) -> Option<Self> {
        let shape = read(backing(n).unwrap_or(n), styles, paper, fill)?;
        let margin_table = backing(n).is_some()
            || n.children().any(|t| {
                t.has_tag_name("table")
                    && styles.get(attr(t, "style-name")).is_some_and(|s| {
                        s.children().any(|p| {
                            p.has_tag_name("table-properties") && attr(p, "align") == "margins"
                        })
                    })
            });
        if shape.kind != "round-rectangle" {
            return None;
        }
        // Rebuild only the geometry vocabulary below, never echo the hint.
        let (source, parsed);
        let geo = if n.has_tag_name("frame") {
            let hint = n.first_child()?.pi()?.value?;
            if hint.len() > 262144 {
                return None;
            }
            source = format!(
                r#"<root xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">{}</root>"#,
                String::from_utf8(gtk::glib::base64_decode(hint)).ok()?
            );
            parsed = Document::parse(&source).ok()?;
            parsed
                .root_element()
                .first_element_child()
                .filter(|c| c.has_tag_name("enhanced-geometry"))?
        } else {
            n.children().find(|x| x.has_tag_name("enhanced-geometry"))?
        };
        let mut geometry = String::from(
            r#"<draw:enhanced-geometry draw:type="round-rectangle" svg:viewBox="0 0 21600 21600""#,
        );
        let attrs = |dst: &mut String, node: Node, keys: &[&str]| {
            for key in keys {
                let val = attr(node, key);
                if !val.is_empty() {
                    *dst += &format!(r#" draw:{key}="{}""#, esc(val));
                }
            }
        };
        attrs(
            &mut geometry,
            geo,
            &[
                "modifiers",
                "enhanced-path",
                "path-stretchpoint-x",
                "path-stretchpoint-y",
                "text-areas",
            ],
        );
        geometry.push('>');
        for child in geo.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "equation" => {
                    geometry += "<draw:equation";
                    attrs(&mut geometry, child, &["name", "formula"]);
                }
                "handle" => {
                    geometry += "<draw:handle";
                    attrs(
                        &mut geometry,
                        child,
                        &[
                            "handle-position",
                            "handle-switched",
                            "handle-range-x-minimum",
                            "handle-range-x-maximum",
                        ],
                    );
                }
                _ => continue,
            }
            geometry += "/>";
        }
        geometry += "</draw:enhanced-geometry>";
        Some(Self {
            id: n.range().start,
            shape,
            geometry,
            margin_table,
        })
    }
    pub(super) fn wrap(
        &self,
        body: &mut String,
        start: usize,
        paper: &Paper,
        i: usize,
        styles: &mut String,
    ) {
        let blocks = body.split_off(start);

        *body += "<text:p>";
        let mut frame = String::new();
        write(
            &self.shape,
            paper,
            &format!("Container{i}"),
            &mut frame,
            styles,
        );
        let [x, y, w, h] = self.shape.placed(paper).rect;
        let available = paper.w - paper.margins[0] - paper.margins[2];

        if self.margin_table
            && self.shape.transform.is_empty()
            && !self.shape.page_relative
            && !self.shape.page_x
            && !self.shape.bottom
            && !self.shape.content_left
            && available > 0.
            && w > 0.
            && h > 0.
        {
            // Writer measures a margins-aligned table in the page text area,
            // even when the surrounding shape is narrower. Keep the outline
            // independent so that the nested table can extend past it.
            let corner = self
                .geometry
                .split_once("draw:modifiers=\"")
                .and_then(|(_, v)| v.split('"').next()?.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(3600.)
                .clamp(0., 10800.)
                / 21600.;
            let inset =
                (w.min(h) * corner * (1. - std::f64::consts::FRAC_1_SQRT_2) + 1.6).min(w / 2.);
            let width = w.max(available + inset);
            *body += &frame.replacen(
                "<draw:custom-shape",
                &format!(r#"<draw:custom-shape draw:name="Helion.back.Content{i}""#),
                1,
            );
            *body += &self.geometry;
            *body += "</draw:custom-shape>";
            *styles += &format!(
                r#"<style:style style:name="Content{i}" style:family="graphic" style:parent-style-name="Frame"><style:graphic-properties draw:fill="none" draw:opacity="0%" draw:stroke="none" fo:padding-left="{inset}pt" fo:padding-right="0pt" fo:padding-top="{inset}pt" fo:padding-bottom="{inset}pt" fo:border="none" draw:textarea-vertical-align="middle" draw:auto-grow-height="false" style:wrap="run-through" style:run-through="foreground" style:vertical-pos="from-top" style:vertical-rel="paragraph" style:horizontal-pos="from-left" style:horizontal-rel="paragraph"/></style:style>"#
            );
            *body += &format!(
                r#"<draw:frame draw:style-name="Content{i}" text:anchor-type="paragraph" draw:z-index="{}" svg:x="{x}pt" svg:y="{}pt" svg:width="{width}pt" svg:height="{h}pt">"#,
                self.shape.z.saturating_add(1),
                y - 0.05
            );
        } else {
            *body += &frame.replacen("<draw:custom-shape", "<draw:frame", 1);
        }
        *body += &format!(
            "<?helion-container {}?><draw:text-box>",
            gtk::glib::base64_encode(self.geometry.as_bytes())
        );
        *body += &blocks;
        *body += "</draw:text-box></draw:frame></text:p>";
    }
}

#[test]
fn editable_table_in_rounded_frame() {
    let mut d = Doc::default();
    let group=std::sync::Arc::new(Container{
        id:1,margin_table:false,
        shape:Shape{transform:vec![],outline:None,tile:None,
        kind:"round-rectangle",rect:[1.,2.,200.,150.],fill:"#126434".into(),
        avoid_overlap:false,margins:Default::default(),no_stroke:true,page_x:false,content_left:false,parallel:false,page_relative:false,bottom:false,behind:false,z:0},
        geometry:r#"<draw:enhanced-geometry draw:type="round-rectangle" svg:viewBox="0 0 21600 21600" draw:modifiers="3600"><draw:equation draw:name="f0" draw:formula="45"/></draw:enhanced-geometry>"#.into(),
    });
    d.replace(0..0, "Intro\nA\tB\nFin", &Font::default());
    d.paras = vec![
        Para {
            odt_container: Some(group.clone()),
            ..Default::default()
        };
        3
    ];
    d.paras[1].table = Some(Default::default());
    let (_, xml) = unpack(&super::hybrid(&d).unwrap(), "text").unwrap();
    assert!(
        xml.contains("<draw:text-box>")
            && xml.contains("<table:table ")
            && !xml.contains("<loext:")
    );
    let mut c = exchange(&d, "round-table");
    assert_eq!(d.text, c.text);
    c.replace(8..9, "Test", &Font::default());
    let copy = exchange(&c, "round-table-edit");
    assert_eq!(copy.text, c.text);
    assert!(copy.paras[1].table.is_some());
    for p in &copy.paras {
        assert_eq!(p.odt_container.as_ref().unwrap().geometry, group.geometry);
    }
    let mut margin = (*group).clone();
    margin.margin_table = true;
    let margin = std::sync::Arc::new(margin);
    for p in &mut d.paras {
        p.odt_container = Some(margin.clone());
    }
    for key in ["round-wide", "round-wide-again"] {
        let saved = exchange(&d, key);
        assert_eq!(saved.text, d.text);
        assert!(saved.paras[1].table.is_some());
        let container = saved.paras[0].odt_container.as_ref().unwrap();
        assert!(container.margin_table);
        assert_eq!(container.shape.rect, group.shape.rect);
        assert_eq!(container.geometry, group.geometry);
        d = saved;
    }
}

#[test]
fn rotated_graphics_keep_transform_order() {
    assert!(transforms("rotate (NaN)").is_none());
    assert!(transforms("rotate (0.6) skewX (NaN)").is_none());
    let ops = transforms("rotate (30deg) translate (2cm, 18pt)").unwrap();
    assert_eq!(
        ops,
        vec![
            Transform::Rotate(30f64.to_radians()),
            Transform::Translate(length("2cm").unwrap(), 18.)
        ]
    );
    let mut d = Doc::default();
    for kind in ["rect", "oval", "diamond"] {
        d.paras[0].odt_shapes.push(Shape {
            kind,
            transform: ops.clone(),
            rect: [0., 0., 48., 27.],
            fill: "#245189".into(),
            bottom: false,
            page_relative: false,
            outline: None,
            tile: None,
            avoid_overlap: false,
            margins: Default::default(),
            no_stroke: true,
            page_x: false,
            content_left: false,
            parallel: false,
            behind: false,
            z: 1,
        });
    }
    let copy = exchange(&exchange(&d, "rotate1.odt"), "rotate2.odt");
    assert_eq!(copy.paras[0].odt_shapes, d.paras[0].odt_shapes);
    assert!(crate::layout::Book::new(&copy).pdf(&copy).is_ok());
}

#[test]
fn affine_order_and_invalid_matrices() {
    let ops = transforms("skewX (45deg) scale (2 3) matrix (1,0,0,1,20pt,5pt)").unwrap();
    let (x, y) = ops
        .iter()
        .fold((8., 3.), |p, op| op.matrix().transform_point(p.0, p.1));
    assert!((x - 30.).abs() < 1e-8 && (y - 14.).abs() < 1e-8);
    for bad in [
        "matrix (1 1 1 1 0 0)",
        "scale (0)",
        "skewY (90deg)",
        "matrix (1 0 0 1 0 0 7)",
    ] {
        assert!(transforms(bad).is_none());
    }
}

#[test]
fn standard_group_offsets_are_atomic() {
    let shape = Shape {
        kind: "rect",
        transform: vec![],
        rect: [90., 50., 85., 44.],
        fill: "#385bad".into(),
        bottom: false,
        page_relative: true,
        outline: None,
        tile: None,
        avoid_overlap: true,
        margins: Default::default(),
        no_stroke: true,
        page_x: true,
        content_left: false,
        parallel: true,
        behind: false,
        z: 0,
    };
    let paper = Doc::default().initial.paper.clone();
    let mut group = vec![shape.clone(); 2];
    group[1].rect[1] = 60.;
    Shape::resolve_group(&mut group, &paper);
    assert_eq!(group[1].rect[1], 94.);
    assert!(group.iter().all(|s| !s.avoid_overlap));
    let mut crowded = vec![shape; 2];
    for s in &mut crowded {
        s.rect[1] = paper.h - 45.;
    }
    let before = crowded.clone();
    Shape::resolve_group(&mut crowded, &paper);
    assert_eq!(crowded, before);
}
