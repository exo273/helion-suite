use super::*;
use std::sync::Arc;

// Preserve paragraph-anchored picture boxes without importing XML or resolving links.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Picture {
    data: Arc<[u8]>,
    kind: &'static str,
    width: f64,
    height: f64,
    x: f64,
    y: f64,
    centered: bool,
    inner: [f64; 4],
    opacity: u8,
}

fn graphic<'a>(styles: &Styles<'a>, frame: Node, key: &str) -> &'a str {
    styles
        .get(attr(frame, "style-name"))
        .and_then(|s| s.children().find(|n| n.has_tag_name("graphic-properties")))
        .map_or("", |p| attr(p, key))
}

pub(super) fn read(
    n: Node,
    z: &mut Archive,
    styles: &Styles,
    budget: &mut usize,
) -> Result<Vec<Picture>> {
    let mut result = vec![];
    for frame in n
        .children()
        .filter(|x| x.has_tag_name("frame") && attr(*x, "anchor-type") == "paragraph")
    {
        let Some(container) = frame.children().find(|x| x.has_tag_name("text-box")) else {
            continue;
        };
        let Some(pic) = container.descendants().find(|x| x.has_tag_name("frame")) else {
            continue;
        };
        let Some(img) = pic.children().find(|x| x.has_tag_name("image")) else {
            continue;
        };
        let path = attr(img, "href")
            .strip_prefix("./")
            .unwrap_or(attr(img, "href"));
        if !path.starts_with("Pictures/") || path.contains("..") || z.index_for_name(path).is_none()
        {
            continue;
        }
        let size = z.by_name(path).map_err(err)?.size() as usize;
        *budget = budget.checked_sub(size).ok_or("ODT · floating images")?;
        let data = part(z, path)?;
        let kind = if data.starts_with(b"\x89PNG\r\n\x1a\n") {
            "png"
        } else if data.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) {
            "wmf"
        } else if data.starts_with(&[0xff, 0xd8, 0xff]) {
            "jpg"
        } else {
            continue;
        };
        let val = |node, key| length(attr(node, key)).unwrap_or_default();
        let (w, h) = (val(pic, "width"), val(pic, "height"));
        if w <= 0. || h <= 0. {
            continue;
        }
        let opacity = graphic(styles, pic, "image-opacity")
            .strip_suffix('%')
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(100)
            .min(100);
        result.push(Picture {
            data: data.into(),
            kind,
            width: val(frame, "width").max(0.1),
            height: val(container, "min-height").max(0.1),
            x: val(frame, "x"),
            y: val(frame, "y"),
            centered: graphic(styles, frame, "horizontal-pos") == "center",
            inner: [val(pic, "x"), val(pic, "y"), w, h],
            opacity,
        });
    }
    Ok(result)
}

pub(super) fn write<'a>(
    p: &'a Picture,
    body: &mut String,
    styles: &mut String,
    pics: &mut Vec<(String, &'a [u8])>,
) {
    let id = pics.len();
    let file = format!("Pictures/float{id}.{}", p.kind);
    let mut style = |key: &str, center: bool, opacity: u8| {
        let parent = if key == "Box" { "Frame" } else { "Graphics" };
        let pos = if center { "center" } else { "from-left" };
        *styles += &format!(
            r#"<style:style style:name="{key}{id}" style:parent-style-name="{parent}" style:family="graphic"><style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="paragraph" style:horizontal-pos="{pos}" style:horizontal-rel="paragraph" fo:padding="0pt" fo:border="none" draw:image-opacity="{opacity}%"/></style:style>"#
        );
    };
    let (x, y, w, h) = (p.x, p.y, p.width, p.height);

    style("Box", p.centered, 100);
    *body += &format!(
        r#"<draw:frame draw:style-name="Box{id}" text:anchor-type="paragraph" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt"><draw:text-box fo:min-height="{h}pt"><text:p>"#
    );
    let [x, y, w, h] = p.inner;
    style("Pic", false, p.opacity);
    *body += &format!(
        r#"<draw:frame draw:style-name="Pic{id}" text:anchor-type="paragraph" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
    );

    *body += "</text:p></draw:text-box></draw:frame>";
    pics.push((file, &p.data));
}

#[test]
fn nested_image_round_trip() {
    let mut doc = Doc::default();
    doc.paras[0].floating.push(Picture{
        data:Arc::from(glib::base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=")),
        kind:"png",width:120.,height:60.,x:0.,y:2.,centered:true,inner:[2.,3.,48.,40.],opacity:80,
    });
    let copy = exchange(&doc, "nested-picture");
    assert_eq!(copy.paras[0].floating, doc.paras[0].floating);
}

// Page frames live directly under office:text. Keep the local raster alternative
// when a producer supplies both a vector image and a PNG fallback.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageImage {
    page: u32,
    rect: [f64; 4],
    png: Arc<[u8]>,
    vector: Option<Arc<[u8]>>,
    relative: [Option<(u16, bool)>; 2],
    adjustments: [i16; 5],
    top: bool,
    centered: bool,
}

const ADJUST: [&str; 5] = ["luminance", "contrast", "red", "green", "blue"];
pub(super) fn page_images(
    root: Node,
    z: &mut Archive,
    styles: &Styles,
    budget: &mut usize,
) -> Result<Vec<PageImage>> {
    let mut result = Vec::new();
    for frame in root
        .children()
        .filter(|n| n.has_tag_name("frame") && attr(*n, "anchor-type") == "page")
    {
        let Some(page) = attr(frame, "anchor-page-number")
            .parse::<u32>()
            .ok()
            .filter(|v| (1..=10000).contains(v))
        else {
            continue;
        };
        let rect =
            ["x", "y", "width", "height"].map(|key| length(attr(frame, key)).unwrap_or_default());
        if rect[2] <= 0. || rect[3] <= 0. || rect.iter().any(|v| !v.is_finite() || v.abs() > 10000.)
        {
            continue;
        }
        let mut vector = None;
        for img in frame.children().filter(|n| n.has_tag_name("image")) {
            let path = attr(img, "href").trim_start_matches("./");
            if !path.starts_with("Pictures/")
                || path.contains("..")
                || !matches!(
                    path.rsplit_once('.')
                        .map(|(_, ext)| ext.to_ascii_lowercase())
                        .as_deref(),
                    Some("png" | "svg")
                )
                || z.index_for_name(path).is_none()
            {
                continue;
            }
            let size = z.by_name(path).map_err(err)?.size() as usize;
            *budget = budget.checked_sub(size).ok_or("ODT · page images")?;
            let data = part(z, path)?;
            if path.to_ascii_lowercase().ends_with(".svg") {
                vector = basic_svg(&data);
                continue;
            }
            if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
                continue;
            }
            result.push(PageImage {
                page,
                rect,
                png: data.into(),
                vector,
                top: graphic(styles, frame, "vertical-pos") == "top",
                relative: ["width", "height"].map(|axis| {
                    let name = attr(frame, "style-name");
                    if name.starts_with("PageFrame")
                        && name.ends_with("_HelionFullPage")
                        && attr(frame, &format!("rel-{axis}")).is_empty()
                    {
                        return Some((100, true));
                    }
                    if name.starts_with("PageFrame")
                        && attr(frame, &format!("rel-{axis}")).is_empty()
                        && let Some(percent) = name.split('_').find_map(|part| {
                            part.strip_prefix(&format!("Helion{axis}"))?
                                .parse::<u16>()
                                .ok()
                        })
                        && (1..=1000).contains(&percent)
                    {
                        return Some((percent, true));
                    }
                    let percent = attr(frame, &format!("rel-{axis}"))
                        .strip_suffix('%')?
                        .parse::<u16>()
                        .ok()?;
                    let base = graphic(styles, frame, &format!("rel-{axis}-rel"));
                    ((1..=1000).contains(&percent) && matches!(base, "" | "page" | "paragraph"))
                        .then_some((percent, base == "page"))
                }),
                adjustments: ADJUST.map(|key| {
                    graphic(styles, frame, key)
                        .strip_suffix('%')
                        .and_then(|n| n.parse::<i16>().ok())
                        .filter(|v| (-100..=100).contains(v))
                        .unwrap_or_default()
                }),
                centered: graphic(styles, frame, "horizontal-pos") == "center",
            });
            break;
        }
    }
    Ok(result)
}

pub(super) fn write_pages<'a>(
    images: &'a [PageImage],
    paper: &Paper,
    body: &mut String,
    styles: &mut String,
    pics: &mut Vec<(String, &'a [u8])>,
) {
    for (i, image) in images.iter().enumerate() {
        let [x, y, mut w, mut h] = image.rect;
        // Resolve each page-relative axis independently. Other ODF readers
        // get the current physical size. Keep the original percentages in the
        // generated style name for paper-size changes on reopening in Docs.
        let mut key = format!("PageFrame{i}");
        let file = format!("Pictures/page{i}.png");
        let mut size = String::new();
        let mut props = String::new();
        let vertical = if image.top { "top" } else { "from-top" };
        for ((axis, base, dimension), val) in
            [("width", paper.w, &mut w), ("height", paper.h, &mut h)]
                .into_iter()
                .zip(image.relative)
        {
            if let Some((percent, page)) = val {
                if page {
                    *dimension = base * (f64::from(percent) / 100.);
                    key += &format!("_Helion{axis}{percent}");
                } else {
                    size += &format!(r#" style:rel-{axis}="{percent}%""#);
                }
            }
        }
        for (key, n) in ADJUST.into_iter().zip(image.adjustments) {
            if n != 0 {
                props += &format!(r#" draw:{key}="{n}%""#);
            }
        }
        let pos = if image.centered {
            "center"
        } else {
            "from-left"
        };
        *styles += &format!(
            r#"<style:style style:name="{key}" style:family="graphic" style:parent-style-name="Graphics"><style:graphic-properties style:wrap="dynamic" style:horizontal-pos="{pos}" style:horizontal-rel="page" style:vertical-pos="{vertical}" style:vertical-rel="page"{props}/></style:style>"#
        );
        let mut primary = String::new();
        if let Some(bytes) = &image.vector {
            let svg = format!("Pictures/page{i}.svg");
            primary = format!(
                r#"<draw:image xlink:href="{svg}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
            );
            pics.push((svg, bytes));
        }
        *body += &format!(
            r#"<draw:frame draw:style-name="{key}"{size} text:anchor-type="page" text:anchor-page-number="{}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt">{primary}<draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
            image.page
        );
        pics.push((file, &image.png));
    }
}

#[test]
fn relative_page_frame() {
    let mut doc = Doc::default();
    doc.page_images.push(PageImage{vector:basic_svg(br#"<svg width="80" height="80"><circle r="20"/></svg>"#),page:1,rect:[0.,0.,200.,150.],centered:true,top:true,relative:[Some((100,true)),Some((80,false))],adjustments:[25,-10,90,0,0],png:Arc::from(glib::base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="))});
    let mut body = String::new();
    let mut styles = String::new();
    write_pages(
        &doc.page_images,
        &doc.initial.paper,
        &mut body,
        &mut styles,
        &mut Vec::new(),
    );
    assert!(!styles.contains("loext:"));
    assert!(body.contains(r#"style:rel-height="80%""#));
    assert!(!body.contains("style:rel-width"));
    assert!(!styles.contains("loext:rel-height-rel"));
    assert!(styles.contains(r#"style:parent-style-name="Graphics""#));
    let mut expected = doc.page_images.clone();
    expected[0].rect[2] = doc.initial.paper.w;
    assert_eq!(exchange(&doc, "relative-frame").page_images, expected);
    let mut tall = doc.clone();
    tall.page_images[0].relative = [Some((75, false)), Some((80, true))];
    let mut copy = exchange(&tall, "tall-frame.odt");
    copy.initial.paper.h = 720.;
    let resized = exchange(&copy, "resized-frame.odt");
    assert_eq!(resized.page_images[0].rect[3], 576.);
    assert_eq!(
        resized.page_images[0].relative,
        tall.page_images[0].relative
    );
    doc.page_images[0].relative = [Some((75, false)), Some((80, false))];
    styles.clear();
    body.clear();
    write_pages(
        &doc.page_images,
        &doc.initial.paper,
        &mut body,
        &mut styles,
        &mut Vec::new(),
    );
    assert!(!styles.contains("loext:"));
    assert!(body.contains(r#"style:rel-width="75%""#));
    assert_eq!(
        exchange(&doc, "standard-percent.odt").page_images,
        doc.page_images
    );
    doc.page_images[0].relative = [Some((100, true)); 2];
    styles.clear();
    body.clear();
    write_pages(
        &doc.page_images,
        &doc.initial.paper,
        &mut body,
        &mut styles,
        &mut Vec::new(),
    );
    assert!(!styles.contains("loext:"));
    let mut copy = exchange(&doc, "full-page");
    copy.initial.paper.w = 612.;
    let second = exchange(&copy, "full-page-letter");
    assert_eq!(second.page_images[0].rect[2], 612.);
    assert_eq!(second.page_images[0].relative, doc.page_images[0].relative);
}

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
                    "version"
                        | "width"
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
