use super::*;
use std::{collections::BTreeMap, sync::Arc};

// Shared by runs. Keep compound widths in their original units to avoid
// rounding away the hairline of a double border.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Edges(Option<Arc<BTreeMap<String, String>>>);
impl Edges {
    pub(super) fn merge(&mut self, n: Node) {
        // Import only recognised edge attributes. A missing hint leaves
        // readers with the standard underline fallback.
        if n.has_tag_name("text-properties")
            && let Some(pi) = n.prev_sibling().and_then(|v| v.pi())
            && pi.target == "helion-edges"
            && let Some(raw) = pi.value.filter(|v| v.len() <= 16384)
            && let Ok(attrs) = String::from_utf8(gtk::glib::base64_decode(raw))
            && !attrs.contains(['<', '>'])
        {
            let local = format!(
                r#"<text-properties xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0"{attrs}/>"#
            );
            if let Ok(doc) = Document::parse(&local) {
                self.merge(doc.root_element());
            }
        }
        // A local shorthand replaces inherited sides, regardless of XML attribute order.
        if let Some(edges) = self.0.as_mut() {
            for base in ["padding", "border", "border-line-width"] {
                if n.attributes()
                    .any(|a| a.name() == base && a.value().len() <= 192)
                {
                    Arc::make_mut(edges).retain(|k, _| {
                        !["left", "right", "top", "bottom"]
                            .iter()
                            .any(|side| k.ends_with(&format!(":{base}-{side}")))
                    });
                }
            }
        }
        for a in n.attributes() {
            let key = a.name();
            let base = key
                .rsplit_once('-')
                .filter(|(_, side)| matches!(*side, "left" | "right" | "top" | "bottom"))
                .map_or(key, |(k, _)| k);
            let ns = match base {
                "padding" | "border" => "fo",
                "border-line-width" => "style",
                "shadow" if key == base => "style",
                _ => continue,
            };
            if a.value().len() > 192 {
                continue;
            }
            // Writer character edges are extensions in ODF 1.3. Paragraph edges are standard.
            let ns = if n.has_tag_name("text-properties") {
                "loext"
            } else {
                ns
            };
            let map = Arc::make_mut(self.0.get_or_insert_with(Default::default));
            map.insert(format!("{ns}:{key}"), a.value().to_string());
        }
    }
    pub(super) fn xml(&self) -> String {
        self.0
            .iter()
            .flat_map(|v| v.iter())
            .map(|(k, v)| format!(r#" {k}="{}""#, esc(v)))
            .collect()
    }
}
#[test]
fn borders_are_independent() {
    let xml=Document::parse(r##"<root><paragraph-properties border="2pt double #000000" border-line-width="0.5pt 1pt 0.5pt"/><text-properties border-left="1pt dashed #ff0000" padding-left="2pt" shadow="#aaaaaa 1pt 1pt"/></root>"##).unwrap();
    let mut doc = Doc::default();
    let p = &mut doc.paras[0];
    properties(
        &Styles {
            named: HashMap::new(),
            faces: HashMap::new(),
        },
        xml.root_element(),
        p,
        false,
    );
    let copy = exchange(&doc, "edges.odt");
    assert_eq!(copy.paras[0].odt_edges, doc.paras[0].odt_edges);
    assert_eq!(copy.paras[0].font.odt_edges, doc.paras[0].font.odt_edges);
    assert!(
        copy.paras[0]
            .font
            .odt_edges
            .xml()
            .contains("loext:border-left")
    );
}

impl Edges {
    // Explicit resets must survive when they override an inherited decoration.
    pub(super) fn neutral(&self) -> bool {
        self.0.as_ref().is_none_or(|map| {
            map.iter().all(|(k, v)| {
                if k.starts_with("loext:padding") {
                    length(v) == Some(0.)
                } else if k.starts_with("loext:border") || k == "loext:shadow" {
                    v == "none"
                } else {
                    false
                }
            })
        })
    }
    pub(crate) fn visible(&self) -> bool {
        self.0.is_some()
    }
    // The stroke straddles the padding box. Shadows extend from that same box.
    pub(crate) fn insets(&self, h: f64) -> [f64; 4] {
        let Some(map) = &self.0 else { return [0.; 4] };
        let mut shadow = map
            .get("loext:shadow")
            .into_iter()
            .flat_map(|s| s.split_whitespace())
            .skip(1);
        let mut offset = || shadow.next().and_then(length).unwrap_or(0.);
        let (x, y) = (offset(), offset());
        let shadows = [-x, x, -y, y];
        std::array::from_fn(|i| {
            let side = ["left", "right", "top", "bottom"][i];
            let get = |key: &str| {
                map.get(&format!("loext:{key}-{side}"))
                    .or_else(|| map.get(&format!("loext:{key}")))
                    .map(String::as_str)
                    .unwrap_or("")
            };
            let padding = length(get("padding")).unwrap_or(0.).clamp(0., h);
            let mut stroke = get("border").split_whitespace();
            let width = stroke.next().and_then(length).unwrap_or(0.).clamp(0., h);
            let half = if matches!(stroke.next(), Some("none" | "hidden")) {
                0.
            } else {
                width / 2.
            };
            padding + half.max(shadows[i].min(h))
        })
    }
    pub(crate) fn draw(&self, c: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64) {
        let Some(map) = &self.0 else { return };
        let get = |key: &str| map.get(key).map(String::as_str);
        let sides = ["left", "right", "top", "bottom"];
        let side = |prop: &str, i: usize| {
            get(&format!("loext:{prop}-{}", sides[i])).or_else(|| get(&format!("loext:{prop}")))
        };
        let [l, r, t, b] = [0, 1, 2, 3].map(|i| {
            side("padding", i)
                .and_then(length)
                .unwrap_or(0.)
                .clamp(0., h)
        });
        let (x, y, w, h) = (x - l, y - t, w + l + r, h + t + b);
        let color = |s: &str| {
            let s = s.strip_prefix('#')?;
            let v = u32::from_str_radix(s, 16).ok()?;
            (s.len() == 6).then(|| {
                (
                    ((v >> 16) & 255) as f64 / 255.,
                    ((v >> 8) & 255) as f64 / 255.,
                    (v & 255) as f64 / 255.,
                )
            })
        };
        let _ = c.save();
        if let Some(shadow) = get("loext:shadow") {
            let mut parts = shadow.split_whitespace();
            if let (Some((r, g, b)), Some(dx), Some(dy)) = (
                parts.next().and_then(color),
                parts.next().and_then(length),
                parts.next().and_then(length),
            ) {
                c.set_source_rgb(r, g, b);
                let (dx, dy) = (dx.clamp(-w, w), dy.clamp(-h, h));
                c.rectangle(if dx < 0. { x + dx } else { x + w }, y + dy, dx.abs(), h);
                c.rectangle(x + dx, if dy < 0. { y + dy } else { y + h }, w, dy.abs());
                let _ = c.fill();
            }
        }
        for (i, (a, b, u, v)) in [
            (x, y, x, y + h),
            (x + w, y, x + w, y + h),
            (x, y, x + w, y),
            (x, y + h, x + w, y + h),
        ]
        .into_iter()
        .enumerate()
        {
            let Some(raw) = side("border", i) else {
                continue;
            };
            let mut it = raw.split_whitespace();
            let Some(width) = it.next().and_then(length).filter(|&n| n > 0.) else {
                continue;
            };
            let kind = it.next().unwrap_or("");
            if matches!(kind, "none" | "hidden") {
                continue;
            }
            let (r, g, bk) = it.next().and_then(color).unwrap_or_default();
            let width = width.min(h);
            let strokes = match kind {
                "double" | "double-thin" => 3,
                "groove" | "ridge" | "inset" | "outset" => 2,
                _ => 1,
            };
            let dash: &[f64] = match kind {
                "dashed" => &[4., 2.],
                "fine-dashed" => &[2., 1.],
                "dotted" => &[1., 1.],
                "dash-dot" => &[4., 2., 1., 2.],
                "dash-dot-dot" => &[4., 2., 1., 2., 1., 2.],
                _ => &[],
            };
            c.set_dash(
                &dash.iter().map(|k| k * width.max(0.2)).collect::<Vec<_>>(),
                0.,
            );
            c.set_line_width(width / strokes as f64);
            for j in 0..strokes {
                if strokes == 3 && j == 1 {
                    continue;
                }
                let off = width * ((j as f64 + 0.5) / strokes as f64 - 0.5);
                let (dx, dy) = if i < 2 { (off, 0.) } else { (0., off) };
                if strokes == 2 && ((j == 0) ^ matches!(kind, "ridge" | "outset")) {
                    c.set_source_rgb(r * 0.58, g * 0.58, bk * 0.58);
                } else {
                    c.set_source_rgb(r, g, bk);
                }
                c.move_to(a + dx, b + dy);
                c.line_to(u + dx, v + dy);
                let _ = c.stroke();
            }
        }
        let _ = c.restore();
    }
}
#[test]
fn paint_respects_side_override() {
    use gtk::cairo::{Context, Format, ImageSurface};
    let xml = Document::parse(
        r#"<text-properties border="2pt solid #ff0000" border-right="none" padding-left="2pt"/>"#,
    )
    .unwrap();
    let mut edges = Edges::default();
    edges.merge(xml.root_element());
    let mut img = ImageSurface::create(Format::A8, 40, 40).unwrap();
    edges.draw(&Context::new(&img).unwrap(), 10., 10., 20., 20.);
    let bytes = img.data().unwrap();
    assert_eq!(bytes[20 * 40 + 8], 255);
    assert_eq!(bytes[20 * 40 + 30], 0);
}

#[test]
fn character_padding_affects_wrap_and_pagination() {
    use crate::layout::Book;
    let mut d = Doc::default();
    d.initial.paper.margins = [20.; 4];
    d.initial.paper.w = 145.;
    d.initial.paper.h = 154.;
    d.append(&"abc ".repeat(25), &Font::default());
    let plain = Book::new(&d);
    let node=Document::parse(r##"<text-properties padding="8pt" border="2pt solid #103456" shadow="#000000 -3pt 4pt"/>"##).unwrap();
    let mut edges = Edges::default();
    edges.merge(node.root_element());
    assert_eq!(edges.insets(16.), [11., 9., 9., 12.]);
    d.format(0..d.text.len(), |f| f.odt_edges = edges.clone());
    let bordered = Book::new(&d);
    assert!(bordered.lines.len() > plain.lines.len());
    assert!(bordered.len() > plain.len());
    assert!(bordered.lines.iter().all(|l| l.y + l.h <= 134.01));
    assert!(bordered.pdf(&d).is_ok());

    let mut phrase = Doc::default();
    phrase.append("ABC words XYZ", &Font::default());
    let gap = |d: &Doc| {
        let book = Book::new(d);
        let l = &book.lines[0];
        (l.cx(4) - l.cx(3), l.cx(10) - l.cx(9))
    };
    let old = gap(&phrase);
    phrase.format(4..9, |f| f.odt_edges = edges.clone());
    let new = gap(&phrase);
    assert!(new.0 > old.0 && new.1 > old.1);
}

#[test]
fn neutral_character_edges_only_override_inherited_edges() {
    let xml =
        Document::parse(r#"<text-properties border="none" padding="0cm" shadow="none"/>"#).unwrap();
    let mut f = Font::default();
    f.odt_edges.merge(xml.root_element());
    assert!(!font_style(&f, false).contains("loext:"));
    assert!(font_style(&f, true).contains("loext:border="));
}

impl Edges {
    // Writer reserves the full stroke and the horizontal shadow in a text frame.
    pub(super) fn frame_width(&self) -> Option<f64> {
        let m = self.0.as_ref()?;
        let mut width = 0.;
        for side in ["left", "right"] {
            for key in ["padding", "border"] {
                if let Some(value) = m
                    .get(&format!("loext:{key}-{side}"))
                    .or_else(|| m.get(&format!("loext:{key}")))
                    && value != "none"
                {
                    let mut fields = value.split_whitespace();
                    let thickness = length(fields.next()?)?.max(0.);
                    // Approximate the inset/outset relief edge as one CSS pixel.
                    // Exclude the bevel from the inline advance, not the stroke.
                    width += if key == "border" && matches!(fields.next(), Some("inset" | "outset"))
                    {
                        (thickness - 0.75).max(0.)
                    } else {
                        thickness
                    };
                }
            }
        }
        if let Some(shadow) = m.get("loext:shadow")
            && shadow != "none"
        {
            width += length(shadow.split_whitespace().nth(1)?)?.abs();
        }
        Some(width)
    }
}
