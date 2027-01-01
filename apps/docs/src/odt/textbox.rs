use super::*;
mod blocks;
mod cell;
pub(super) use blocks::lines;
pub(crate) use cell::recalculate;
pub(super) use cell::refresh_formulas;

// Keep paragraph separators distinct from soft line breaks. Styles live on
// the frame, while text and character spans remain in the editor buffer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Inner {
    pub align: u8,
    pub before: f64,
    pub after: f64,
    pub indent: f64,
    pub first: f64,
    pub line: f64,
    pub direction: Option<&'static str>,
    level: Option<u8>,
    pub path: blocks::Path,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextBox {
    pub(super) inline: bool,
    parentless: bool,
    pub(crate) leading: bool,
    pub(crate) blocks: std::sync::Arc<[Inner]>,
    paragraph: Option<(u8, f64, f64)>,
    dimensions: Vec<(&'static str, String)>,
    properties: Vec<(&'static str, String)>,
    minimum: Option<f64>,
    paints: Vec<Paint>,
}
pub(super) fn read(n: Node, styles: &Styles) -> Option<TextBox> {
    let mut children = n
        .children()
        .filter(|c| c.is_element() || c.text().is_some_and(|t| !t.trim().is_empty()));
    let frame = children.next()?;
    let mut item = parse_box(frame, styles, true)?;
    if children.next().is_some() {
        if n.children().filter(|v| v.has_tag_name("frame")).count() != 1 {
            return None;
        }
        if !item.blocks.is_empty() {
            item.leading = true;
            return Some(item);
        }
        let line = frame.descendants().find(|v| v.has_tag_name("p"))?;
        if item.inline
            || !line
                .descendants()
                .any(|v| v.is_text() && !v.text().unwrap_or("").trim().is_empty())
            || line
                .descendants()
                .any(|v| v.has_tag_name("line-break") || v.has_tag_name("tab"))
        {
            return None;
        }
        let mut inner = Para::default();
        apply(styles, attr(line, "style-name"), &mut inner, 0);
        item.leading = true;
        item.paragraph = Some((inner.align, inner.before, inner.after));
    }
    Some(item)
}
pub(super) fn parse_frame(frame: Node, styles: &Styles) -> Option<TextBox> {
    parse_box(frame, styles, false)
}
fn parse_box(frame: Node, styles: &Styles, allow_blocks: bool) -> Option<TextBox> {
    if !frame.has_tag_name("frame")
        || !matches!(attr(frame, "anchor-type"), "paragraph" | "as-char")
        || !attr(frame, "transform").is_empty()
    {
        return None;
    }
    let container = frame.children().find(|x| x.has_tag_name("text-box"))?;
    let lines = lines(container, styles)?;
    if lines.is_empty() {
        return None;
    }
    let mut blocks = vec![];
    if lines.len() > 1 || lines[0].0.has_tag_name("h") || lines[0].0.parent() != Some(container) {
        if !allow_blocks {
            return None;
        }
        for (n, path) in lines {
            let mut p = Para {
                after: 0.,
                line: 1.,
                ..Para::default()
            };
            apply(styles, attr(n, "style-name"), &mut p, 0);
            blocks.push(Inner {
                path,
                align: p.align,
                before: p.before,
                after: p.after,
                indent: p.indent,
                first: p.first,
                line: p.line,
                direction: p.odt_direction,
                level: n.has_tag_name("h").then(|| {
                    attr(n, "outline-level")
                        .parse::<u8>()
                        .unwrap_or(1)
                        .clamp(1, 10)
                }),
            });
        }
    }
    let mut dimensions = Vec::new();
    for key in [
        "svg:x",
        "svg:y",
        "svg:width",
        "svg:height",
        "style:rel-width",
        "style:rel-height",
    ] {
        let value = attr(frame, key.split_once(':')?.1);
        if length(value).is_some()
            || value
                .strip_suffix('%')
                .and_then(|s| s.parse::<u16>().ok())
                .is_some()
        {
            dimensions.push((key, value.into()));
        }
    }
    length(attr(frame, "width"))?;
    let minimum = length(attr(container, "min-height"));
    let mut properties = Vec::new();
    let mut name = attr(frame, "style-name");
    for _ in 0..16 {
        let Some(&style) = styles.get(name) else {
            break;
        };
        if let Some(prop) = style
            .children()
            .find(|v| v.has_tag_name("graphic-properties"))
        {
            let mode = writing_mode(prop);
            for key in [
                "style:vertical-pos",
                "style:vertical-rel",
                "style:horizontal-pos",
                "style:horizontal-rel",
                "style:wrap",
                "style:run-through",
                "fo:background-color",
                "style:background-transparency",
                "draw:stroke",
                "fo:min-height",
                "draw:fill",
                "draw:fill-color",
                "draw:opacity",
                "draw:fill-hatch-solid",
                "draw:fill-image-width",
                "draw:fill-image-height",
                "style:repeat",
                "draw:fill-image-ref-point",
                "draw:fill-image-ref-point-x",
                "draw:fill-image-ref-point-y",
                "draw:tile-repeat-offset",
                "style:shadow",
                "draw:shadow-opacity",
                "fo:margin-left",
                "fo:margin-right",
                "fo:margin-top",
                "fo:margin-bottom",
                "fo:border",
                "fo:padding",
                "fo:padding-left",
                "fo:padding-right",
                "fo:padding-top",
                "fo:padding-bottom",
                "style:writing-mode",
                "loext:writing-mode",
                "loext:rel-height-rel",
                "loext:rel-width-rel",
            ] {
                let local = key.split_once(':')?.1;
                let v = if local == "writing-mode" {
                    let Some(value) = mode else { continue };
                    if key.starts_with("loext:") != matches!(value, "bt-lr" | "tb-rl90")
                        || properties
                            .iter()
                            .any(|(k, _)| matches!(*k, "style:writing-mode" | "loext:writing-mode"))
                    {
                        continue;
                    }
                    value
                } else if key.starts_with("loext:") {
                    prop.attribute((
                        "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0",
                        local,
                    ))
                    .unwrap_or("")
                } else {
                    attr(prop, local)
                };
                if !v.is_empty() && v.len() <= 100 && !properties.iter().any(|(k, _)| *k == key) {
                    properties.push((key, v.to_owned()));
                }
            }
        }
        name = attr(style, "parent-style-name");
        if name.is_empty() {
            break;
        }
    }
    Some(TextBox {
        parentless: attr(frame, "anchor-type") == "as-char"
            && styles
                .get(attr(frame, "style-name"))
                .is_some_and(|v| attr(*v, "parent-style-name").is_empty()),
        inline: attr(frame, "anchor-type") == "as-char",
        leading: false,
        blocks: blocks.into(),
        paragraph: None,
        dimensions,
        properties,
        minimum,
        paints: vec![],
    })
}
#[derive(Clone, Copy)]
pub(crate) struct BoxArea<'a> {
    pub mode: Option<&'a str>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: Option<f64>,
    pub pad: [f64; 4],
    pub fill: Option<u32>,
    pub stroke: Option<(f64, u32)>,
    pub wrap: bool,
}
impl TextBox {
    pub(super) fn with_edits(&self, text: &str) -> std::borrow::Cow<'_, Self> {
        let mut result = std::borrow::Cow::Borrowed(self);
        for (i, (block, value)) in self.blocks.iter().zip(text.split('\u{2029}')).enumerate() {
            if block.path.data.as_ref().is_some_and(|v| v.numeric()) && value.len() <= 128 {
                std::sync::Arc::make_mut(&mut result.to_mut().blocks)[i]
                    .path
                    .edit = Some(value.into());
            }
        }
        result
    }

    pub(crate) fn boundary(&self, text: &str) -> Option<usize> {
        if !self.leading {
            return None;
        }
        if self.blocks.is_empty() {
            text.find('\u{2028}')
        } else {
            text.match_indices('\u{2029}')
                .nth(self.blocks.len() - 1)
                .map(|v| v.0)
        }
    }
    pub(super) fn end_tag(&self, j: usize, last: bool) -> String {
        let Some(b) = self.blocks.get(j) else {
            return "</text:p>".into();
        };
        let mut end = String::from(if b.level.is_some() {
            "</text:h>"
        } else {
            "</text:p>"
        });
        end += &b
            .path
            .close(self.blocks.get(j + 1).filter(|_| !last).map(|n| &n.path));
        end
    }
    pub(super) fn start_tag(&self, i: &str, j: usize, styles: &mut String) -> String {
        let Some(b) = self.blocks.get(j) else {
            return "<text:p>".into();
        };
        let key = format!("Inner{i}_{j}");
        let align = ["start", "center", "end", "justify"][usize::from(b.align.min(3))];
        let mode = b
            .direction
            .map(|m| format!(r#" style:writing-mode="{m}""#))
            .unwrap_or_default();
        // Explicit zero margins override the list's inherited marker position.
        let indent = if b.path.marker.is_some() && b.indent == 0. && b.first == 0. {
            String::new()
        } else {
            format!(
                r#" fo:margin-left="{}pt" fo:text-indent="{}pt""#,
                b.indent, b.first
            )
        };
        *styles += &format!(
            r#"<style:style style:name="{key}" style:family="paragraph"><style:paragraph-properties fo:text-align="{align}" fo:margin-top="{}pt" fo:margin-bottom="{}pt"{indent} fo:line-height="{}%"{mode}/></style:style>"#,
            b.before,
            b.after,
            b.line * 100.
        );
        let prefix = b.path.open(
            j.checked_sub(1)
                .and_then(|k| self.blocks.get(k))
                .map(|n| &n.path),
            i,
            styles,
        );
        if let Some(level) = b.level {
            format!(r#"{prefix}<text:h text:style-name="{key}" text:outline-level="{level}">"#)
        } else {
            format!(r#"{prefix}<text:p text:style-name="{key}">"#)
        }
    }

    pub(crate) fn area(&self, paper: &Paper, available: f64) -> BoxArea<'_> {
        let get = |key| {
            self.dimensions
                .iter()
                .chain(&self.properties)
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        let dim = |k| length(get(k)).unwrap_or(0.);
        let pct = |key, base: f64| {
            get(key)
                .strip_suffix('%')?
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=100).contains(n))
                .map(|n| base * f64::from(n) / 100.)
        };
        let w = pct(
            "style:rel-width",
            if get("loext:rel-width-rel") == "page" {
                paper.w
            } else {
                available
            },
        )
        .unwrap_or_else(|| dim("svg:width"))
        .clamp(1., available.max(1.));
        let h = pct(
            "style:rel-height",
            if get("loext:rel-height-rel") == "page" {
                paper.h
            } else {
                paper.h - paper.margins[1] - paper.margins[3]
            },
        )
        .or_else(|| length(get("svg:height")))
        .or(self.minimum);
        let room = (available - w).max(0.);
        let x = if self.inline {
            0.
        } else {
            match get("style:horizontal-pos") {
                "center" => room / 2.,
                "right" => room,
                "left" => 0.,
                _ => (dim("svg:x")
                    - if get("style:horizontal-rel") == "page" {
                        paper.margins[0]
                    } else {
                        0.
                    })
                .clamp(0., room),
            }
        };
        let y = if self.inline {
            0.
        } else {
            dim("svg:y").max(0.)
        };
        let pad = [
            "fo:padding-left",
            "fo:padding-right",
            "fo:padding-top",
            "fo:padding-bottom",
        ]
        .map(|k| {
            length(get(k))
                .unwrap_or_else(|| dim("fo:padding"))
                .clamp(0., w / 3.)
        });
        let color = |v: &str| {
            v.strip_prefix('#')
                .filter(|v| v.len() == 6)
                .and_then(|v| u32::from_str_radix(v, 16).ok())
        };
        let fill = color(get("fo:background-color")).or_else(|| {
            (get("draw:fill") == "solid")
                .then(|| color(get("draw:fill-color")))
                .flatten()
        });
        let mut line = get("fo:border").split_whitespace();
        let stroke = line.next().and_then(length).filter(|n| *n > 0.).zip(
            line.next()
                .filter(|v| *v != "none")
                .and_then(|_| color(line.next()?)),
        );
        BoxArea {
            mode: self
                .properties
                .iter()
                .find(|(k, _)| k.ends_with(":writing-mode"))
                .map(|(_, v)| v.as_str()),
            x,
            y,
            w,
            h,
            pad,
            fill,
            stroke,
            wrap: matches!(get("style:wrap"), "parallel" | "dynamic" | "left" | "right"),
        }
    }
    pub(super) fn open(
        &self,
        page_width: f64,
        page_height: f64,
        i: &str,
        body: &mut String,
        styles: &mut String,
    ) {
        let attrs = |values: &[(&str, String)]| {
            values
                .iter()
                .map(|(k, v)| format!(r#" {k}="{}""#, esc(v)))
                .collect::<String>()
        };
        let mut properties = self.properties.clone();
        let mut dimensions = self.dimensions.clone();
        // A paragraph anchor already makes percentage width relative to its
        // paragraph. Resolve page percentages against this section on save.
        let page_relative = properties
            .iter()
            .any(|(k, v)| *k == "loext:rel-height-rel" && v == "page");
        if page_relative
            && page_height > 0.
            && let Some(percent) = dimensions
                .iter()
                .find(|(k, _)| *k == "style:rel-height")
                .and_then(|(_, v)| v.strip_suffix('%')?.parse::<u16>().ok())
                .filter(|n| (1..=100).contains(n))
        {
            dimensions.retain(|(k, _)| !matches!(*k, "style:rel-height" | "svg:height"));
            dimensions.push((
                "svg:height",
                format!("{}pt", page_height * f64::from(percent) / 100.),
            ));
            properties.retain(|(k, _)| *k != "loext:rel-height-rel");
        }
        properties.retain(|(k, v)| {
            !(matches!(*k, "loext:rel-width-rel" | "loext:rel-height-rel") && v == "paragraph")
        });
        if page_width > 0.
            && properties
                .iter()
                .any(|(k, v)| *k == "loext:rel-width-rel" && v == "page")
            && let Some(percent) = dimensions
                .iter()
                .find(|(k, _)| *k == "style:rel-width")
                .and_then(|(_, v)| v.strip_suffix('%')?.parse::<u16>().ok())
                .filter(|n| (1..=100).contains(n))
        {
            dimensions.retain(|(k, _)| !matches!(*k, "style:rel-width" | "svg:width"));
            dimensions.push((
                "svg:width",
                format!("{}pt", page_width * f64::from(percent) / 100.),
            ));
            properties.retain(|(k, _)| *k != "loext:rel-width-rel");
        }
        let ns = if properties.iter().any(|(k, _)| k.starts_with("loext:")) {
            r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#
        } else {
            ""
        };
        let mut props = attrs(&properties);
        for paint in &self.paints {
            props += &format!(r#" draw:{}="Box{i}{}""#, paint.reference, paint.tag);
        }
        let parent = if self.parentless {
            ""
        } else {
            r#" style:parent-style-name="Frame""#
        };
        *styles += &format!(
            r#"<style:style style:name="Box{i}" style:family="graphic"{parent}><style:graphic-properties{ns}{}/></style:style>"#,
            props
        );
        let min = self
            .minimum
            .map(|v| format!(r#" fo:min-height="{v}pt""#))
            .unwrap_or_default();
        let anchor = if self.inline { "as-char" } else { "paragraph" };
        let inner = if !self.blocks.is_empty() {
            self.start_tag(i, 0, styles)
        } else if let Some((align, top, bottom)) = self.paragraph {
            let a = ["start", "center", "end", "justify"][usize::from(align.min(3))];
            *styles += &format!(
                r#"<style:style style:name="Inner{i}" style:family="paragraph"><style:paragraph-properties fo:text-align="{a}" fo:margin-top="{top}pt" fo:margin-bottom="{bottom}pt"/></style:style>"#
            );
            format!(r#"<text:p text:style-name="Inner{i}">"#)
        } else {
            "<text:p>".into()
        };
        *body += &format!(
            r#"<draw:frame draw:style-name="Box{i}" text:anchor-type="{anchor}"{}><draw:text-box{min}>{inner}"#,
            attrs(&dimensions)
        );
    }
}
#[test]
fn editable_frame() {
    let mut d = Doc::default();
    d.append("Texto", &Default::default());
    d.paras[0].odt_box_frame = Some(TextBox {
        inline: false,
        parentless: false,
        leading: false,
        blocks: Default::default(),
        paragraph: None,
        dimensions: vec![("svg:width", "3cm".into())],
        minimum: Some(25.),
        paints: vec![],
        properties: vec![
            ("fo:border", "1pt solid #000000".into()),
            ("loext:writing-mode", "bt-lr".into()),
        ],
    });
    let copy = exchange(&d, "editable-frame");
    assert_eq!(copy.text, d.text);
    assert_eq!(copy.paras[0].odt_box_frame, d.paras[0].odt_box_frame);
    d.paras[0].odt_box_frame.as_mut().unwrap().properties[1] =
        ("style:writing-mode", "tb-lr".into());
    let standard = exchange(&d, "vertical-frame.odt");
    assert_eq!(standard.paras[0].odt_box_frame, d.paras[0].odt_box_frame);
    for (doc, up) in [(&copy, true), (&standard, false)] {
        let book = crate::layout::Book::new(doc);
        let line = &book.lines[0];
        let (x, y, w, h) = line.caret(1);
        assert!(w > h);
        assert_eq!(y < line.caret(0).1, up);
        assert_eq!(book.hit(0, x + w / 2., y), 1);
    }
}

// Rebuild named paints using only supported attributes and package-local
// images. Never import an external URL or copy a raw XML subtree.
#[derive(Clone, Debug, PartialEq)]
struct Paint {
    tag: &'static str,
    reference: &'static str,
    values: Vec<(&'static str, String)>,
    image: Option<std::sync::Arc<[u8]>>,
}
const PAINTS: [(&str, &str); 4] = [
    ("gradient", "fill-gradient-name"),
    ("hatch", "fill-hatch-name"),
    ("opacity", "opacity-name"),
    ("fill-image", "fill-image-name"),
];
pub(super) fn definitions<'a>(
    shared: &'a Document,
    source: &'a Document,
) -> HashMap<(&'a str, &'a str), Node<'a, 'a>> {
    shared
        .descendants()
        .chain(source.descendants())
        .filter(|x| PAINTS.iter().any(|(tag, _)| x.has_tag_name(*tag)))
        .map(|x| ((x.tag_name().name(), attr(x, "name")), x))
        .collect()
}
pub(super) fn collect(
    n: Node,
    p: &mut Para,
    styles: &Styles,
    defs: &HashMap<(&str, &str), Node>,
    z: &mut Archive,
    budget: &mut usize,
) -> Result<()> {
    p.odt_box_frame = read(n, styles);
    p.odt_decorations.clear();
    for frame in n.children().filter(|f| f.has_tag_name("frame")) {
        let item = if let Some(item) = p.odt_box_frame.as_mut() {
            item
        } else {
            if frame.descendants().any(|x| {
                x.is_text() && !x.text().unwrap_or("").trim().is_empty()
                    || x.has_tag_name("image")
                    || x.has_tag_name("object")
            }) {
                continue;
            }
            let Some(item) = parse_frame(frame, styles) else {
                continue;
            };
            p.odt_decorations.push(item);
            p.odt_decorations.last_mut().unwrap()
        };
        let mut style = attr(frame, "style-name");
        for _ in 0..16 {
            let Some(node) = styles.get(style) else { break };
            if let Some(prop) = node
                .children()
                .find(|x| x.has_tag_name("graphic-properties"))
            {
                for (tag, reference) in PAINTS {
                    let name = attr(prop, reference);
                    if name.is_empty() || item.paints.iter().any(|v| v.tag == tag) {
                        continue;
                    }
                    let Some(&def) = defs.get(&(tag, name)) else {
                        continue;
                    };
                    let mut paint = Paint {
                        tag,
                        reference,
                        values: vec![],
                        image: None,
                    };
                    if tag == "fill-image" {
                        let path = attr(def, "href");
                        let path = path.strip_prefix("./").unwrap_or(path);
                        if !path.starts_with("Pictures/")
                            || path.contains("..")
                            || z.index_for_name(path).is_none()
                        {
                            continue;
                        }
                        let size = z.by_name(path).map_err(err)?.size() as usize;
                        *budget = budget.checked_sub(size).ok_or("ODT · frame image budget")?;
                        let bytes = part(z, path)?;
                        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
                            && !bytes.starts_with(&[255, 216, 255])
                        {
                            continue;
                        }
                        paint.image = Some(bytes.into());
                    } else {
                        for key in [
                            "style",
                            "start-color",
                            "end-color",
                            "start-intensity",
                            "end-intensity",
                            "angle",
                            "border",
                            "cx",
                            "cy",
                            "color",
                            "distance",
                            "rotation",
                            "start",
                            "end",
                        ] {
                            let v = attr(def, key);
                            if !v.is_empty() && v.len() <= 80 {
                                let version = attr(def.document().root_element(), "version");
                                paint.values.push((key, paint_value(version, key, v)));
                            }
                        }
                    }
                    item.paints.push(paint);
                }
            }
            style = attr(*node, "parent-style-name");
            if style.is_empty() {
                break;
            }
        }
    }
    Ok(())
}
pub(super) fn write_paints<'a>(
    doc: &'a Doc,
    defs: &mut String,
    pics: &mut Vec<(String, &'a [u8])>,
) {
    // ODF groups each definition kind contiguously. Existing page bitmaps
    // come last in the shared styles, so append frame bitmaps first.
    let mut groups = std::collections::BTreeMap::<&str, String>::new();
    for (i, p) in doc.paras.iter().enumerate() {
        for (j, shape) in p.odt_shapes.iter().enumerate() {
            if let Some(t) = &shape.tile {
                t.define(
                    &format!("Shape{i}_{j}"),
                    groups.entry("fill-image").or_default(),
                    pics,
                );
            }
        }
        for (id, item) in p.odt_box_frame.iter().map(|b| (i.to_string(), b)).chain(
            p.odt_decorations
                .iter()
                .enumerate()
                .map(|(j, b)| (format!("{i}_{j}"), b)),
        ) {
            for paint in &item.paints {
                let tag = paint.tag;
                let defs = groups.entry(tag).or_default();
                *defs += &format!(r#"<draw:{tag} draw:name="Box{id}{tag}""#);
                if let Some(data) = &paint.image {
                    let ext = if data.starts_with(&[255, 216]) {
                        "jpg"
                    } else {
                        "png"
                    };
                    let file = format!("Pictures/box{id}.{ext}");
                    *defs += &format!(
                        r#" xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad""#
                    );
                    pics.push((file, data));
                }
                for (key, value) in &paint.values {
                    *defs += &format!(r#" draw:{key}="{}""#, esc(value));
                }
                *defs += "/>";
            }
        }
    }
    for group in groups.values() {
        defs.push_str(group);
    }
}
fn paint_value(version: &str, key: &str, v: &str) -> String {
    // Older Writer documents store unitless gradient angles in tenths of a degree.
    if matches!(version, "1.0" | "1.1" | "1.2")
        && matches!(key, "angle" | "rotation")
        && let Ok(tenths) = v.parse::<i32>()
    {
        return format!("{}deg", f64::from(tenths) / 10.);
    }
    v.into()
}
#[test]
fn frame_paints_survive_two_saves() {
    assert_eq!(paint_value("1.2", "angle", "600"), "60deg");
    assert_eq!(paint_value("1.3", "angle", "60"), "60");
    assert_eq!(paint_value("1.2", "angle", "60deg"), "60deg");
    let mut d = Doc::default();
    for (tag, reference, values) in [
        (
            "gradient",
            "fill-gradient-name",
            vec![
                ("style", "linear"),
                ("start-color", "#123456"),
                ("end-color", "#abcdef"),
                ("angle", "60deg"),
            ],
        ),
        (
            "hatch",
            "fill-hatch-name",
            vec![
                ("style", "single"),
                ("color", "#000000"),
                ("distance", "1mm"),
            ],
        ),
    ] {
        d.paras[0].odt_decorations.push(TextBox {
            inline: false,
            parentless: false,
            leading: false,
            blocks: Default::default(),
            paragraph: None,
            dimensions: vec![("svg:width", "2cm".into())],
            minimum: Some(24.),
            properties: vec![("draw:fill", tag.into())],
            paints: vec![Paint {
                tag,
                reference,
                values: values.into_iter().map(|(k, v)| (k, v.into())).collect(),
                image: None,
            }],
        });
    }
    let copy = exchange(&exchange(&d, "painted"), "painted-copy");
    assert_eq!(copy.paras[0].odt_decorations, d.paras[0].odt_decorations);
}

#[test]
fn page_relative_box_uses_section_height() {
    let b = TextBox {
        inline: false,
        parentless: false,
        leading: false,
        blocks: Default::default(),
        paragraph: None,
        dimensions: vec![
            ("style:rel-height", "20%".into()),
            ("svg:height", "10pt".into()),
            ("style:rel-width", "40%".into()),
        ],
        properties: vec![
            ("loext:rel-height-rel", "page".into()),
            ("loext:rel-width-rel", "paragraph".into()),
        ],
        minimum: None,
        paints: vec![],
    };
    let (mut body, mut styles) = (String::new(), String::new());
    b.open(612., 792., "test", &mut body, &mut styles);
    assert!(body.contains(r#"svg:height="158.4pt""#) && body.contains(r#"style:rel-width="40%""#));
    assert!(!body.contains("rel-height") && !styles.contains("loext:rel-"));
}

#[test]
fn leading_frame_excludes_following_text() {
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let body = r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="8cm"><draw:text-box><text:p>Árbol</text:p></draw:text-box></draw:frame>Después</text:p>"#;
    std::fs::write(
        &path,
        package(
            "text",
            content("text", "", body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let doc = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let copy = exchange(&doc, "mixed-frame.odt");
    assert_eq!(copy.text, "Árbol\u{2028}Después");
    assert!(copy.paras[0].odt_box_frame.as_ref().unwrap().leading);
    let book = crate::layout::Book::new(&copy);
    assert_eq!(book.lines[1].start, "Árbol\u{2028}".len());
    assert!(book.lines[1].y >= book.lines[0].y + book.lines[0].h);
}

#[test]
fn floating_frame_resolves_width_without_moving_the_following_text() {
    let mut d = Doc::default();
    d.initial.paper.w = 600.;
    d.append("Título\u{2028}Exterior", &Font::default());
    d.paras[0].odt_box_frame = Some(TextBox {
        inline: false,
        parentless: false,
        leading: true,
        blocks: Default::default(),
        paragraph: None,
        dimensions: vec![
            ("svg:x", "8pt".into()),
            ("svg:y", "12pt".into()),
            ("svg:width", "50pt".into()),
            ("style:rel-width", "25%".into()),
        ],
        properties: vec![
            ("loext:rel-width-rel", "page".into()),
            ("style:wrap", "parallel".into()),
            ("fo:padding", "3pt".into()),
        ],
        minimum: Some(55.),
        paints: vec![],
    });
    let copy = exchange(&d, "side-frame.odt");
    let f = copy.paras[0].odt_box_frame.as_ref().unwrap();
    assert!(!f.properties.iter().any(|(k, _)| k.starts_with("loext:")));
    assert!(f.dimensions.contains(&("svg:width", "150pt".into())));
    for doc in [&d, &copy] {
        let b = crate::layout::Book::new(doc);
        let [x, y, ..] = doc.initial.paper.margins;
        assert!((b.lines[0].x - x - 11.).abs() < 0.01);
        assert!((b.lines[0].y - y - 15.).abs() < 0.01);
        assert!(b.lines[1].x >= x + 158.);
        assert_eq!(b.lines[1].start, "Título\u{2028}".len());
        assert!(b.pdf(doc).is_ok());
    }
    d.append(&" Palabra".repeat(150), &Font::default());
    let book = crate::layout::Book::new(&d);
    let last = book.lines.last().unwrap();
    assert!(last.x < book.lines[1].x);
    assert_eq!(last.end, d.text.len());
}

#[test]
fn multiple_paragraphs_stay_inside_frame() {
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let styles = r#"<style:style style:name="Centered" style:family="paragraph"><style:paragraph-properties fo:text-align="center" fo:margin-bottom="6pt"/></style:style>"#;
    let body = r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="8cm"><draw:text-box><text:h text:outline-level="2" text:style-name="Centered">Árbol</text:h><text:p>Uno<text:line-break/>Dos</text:p><text:p/><text:p>Final</text:p></draw:text-box></draw:frame>Fuera</text:p>"#;
    std::fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let d = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let copy = exchange(&exchange(&d, "multi1.odt"), "multi2.odt");
    assert_eq!(
        copy.text,
        "Árbol\u{2029}Uno\u{2028}Dos\u{2029}\u{2029}Final\u{2029}Fuera"
    );
    let frame = copy.paras[0].odt_box_frame.as_ref().unwrap();
    assert_eq!(frame.blocks.len(), 4);
    assert_eq!(frame.blocks[0].level, Some(2));
    assert_eq!(frame.blocks[0].align, 1);
    assert!(frame.leading);
    assert_eq!(frame.blocks[1].after, 0.);
    let b = crate::layout::Book::new(&copy);
    assert!(b.lines[0].x > b.lines[1].x);
    assert_eq!(
        b.lines.last().unwrap().start,
        copy.text.find("Fuera").unwrap()
    );
    assert!(b.pdf(&copy).is_ok());
}

#[test]
fn nested_frame_lists_and_table_survive_editing() {
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let styles = r#"<text:list-style style:name="Numbers"><text:list-level-style-number text:level="1" style:num-format="1" style:num-suffix="."/></text:list-style>"#;
    let body = r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="12cm"><draw:text-box>
    <text:p>Plan</text:p>
    <text:p><draw:frame text:anchor-type="as-char" svg:width="8cm"><draw:text-box>
    <text:list text:style-name="Numbers"><text:list-item><text:p>Uno</text:p></text:list-item><text:list-item><text:p>Dos</text:p></text:list-item></text:list>
    <table:table table:name="Inputs"><table:table-column table:number-columns-repeated="2"/><table:table-row><table:table-cell><text:p>A</text:p><text:p>B</text:p></table:table-cell><table:table-cell><text:p>C</text:p></table:table-cell></table:table-row></table:table>
    </draw:text-box></draw:frame></text:p><text:p>Fin</text:p></draw:text-box></draw:frame>Fuera</text:p>"#;
    std::fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let mut d = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(
        d.text.split('\u{2029}').collect::<Vec<_>>(),
        ["Plan", "Uno", "Dos", "A", "B", "C", "Fin", "Fuera"]
    );
    let at = d.text.find('C').unwrap();
    d.text.replace_range(at..at + 1, "X");
    let copy = exchange(&exchange(&d, "frame-data.odt"), "frame-copy.odt");
    assert_eq!(copy.text, d.text);
    let blocks = &copy.paras[0].odt_box_frame.as_ref().unwrap().blocks;
    assert_eq!(blocks[2].path.marker.as_deref(), Some("2."));
    assert_eq!(blocks[5].path.cell.unwrap().1, 1);
    let mut generated = String::new();
    copy.paras[0]
        .odt_box_frame
        .as_ref()
        .unwrap()
        .start_tag("test", 2, &mut generated);
    assert!(!generated.contains("fo:text-indent"));
    let b = crate::layout::Book::new(&copy);
    assert_eq!(b.lines[3].y, b.lines[5].y);
    assert!(b.lines[3].x < b.lines[5].x);
    assert!(b.lines[6].y > b.lines[4].y);
    assert!(b.pdf(&copy).is_ok());
}

#[test]
fn paragraph_height_needs_no_extension() {
    let mut doc = Doc::default();
    doc.append("Marco", &Font::default());
    doc.paras[0].odt_box_frame = Some(TextBox {
        inline: false,
        parentless: false,
        leading: false,
        blocks: Default::default(),
        paragraph: None,
        dimensions: vec![
            ("svg:width", "120pt".into()),
            ("style:rel-height", "35%".into()),
        ],
        properties: vec![("loext:rel-height-rel", "paragraph".into())],
        minimum: None,
        paints: vec![],
    });
    let copy = exchange(&doc, "standard-height.odt");
    let frame = copy.paras[0].odt_box_frame.as_ref().unwrap();
    let (mut body, mut styles) = (String::new(), String::new());
    frame.open(600., 800., "1", &mut body, &mut styles);
    assert!(body.contains(r#"style:rel-height="35%""#));
    assert!(!styles.contains("loext"));
}
