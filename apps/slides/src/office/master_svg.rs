use super::*;

// Rebuild only static vector artwork. Metadata, foreign resources, scripts
// and CSS selectors must never reach the renderer or the exported package.
fn fragment(v: &str) -> bool {
    v.strip_prefix('#').is_some_and(|id| {
        !id.is_empty()
            && id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
    })
}
fn property(key: &str, value: &str) -> bool {
    if !matches!(
        key,
        "fill"
            | "stroke"
            | "stroke-width"
            | "fill-opacity"
            | "stroke-opacity"
            | "stop-color"
            | "stop-opacity"
            | "opacity"
            | "fill-rule"
    ) {
        return false;
    }
    if let Some(id) = value.strip_prefix("url(").and_then(|v| v.strip_suffix(')')) {
        return matches!(key, "fill" | "stroke") && fragment(id);
    }
    value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b" .,+-#%()".contains(&c))
        && !value.to_ascii_lowercase().contains("url")
}
fn emit(node: N, depth: usize, out: &mut String) -> Option<()> {
    if depth > 24 {
        return None;
    }
    let tag = node.tag_name().name();
    if tag == "metadata" || tag == "title" || tag == "desc" {
        return Some(());
    }
    if !(if depth == 0 {
        tag == "svg"
    } else {
        matches!(
            tag,
            "g" | "defs"
                | "linearGradient"
                | "radialGradient"
                | "stop"
                | "rect"
                | "path"
                | "circle"
                | "ellipse"
                | "polygon"
                | "polyline"
                | "line"
        )
    }) {
        return None;
    }
    out.push('<');
    out.push_str(tag);
    if depth == 0 {
        out.push_str(
            r#" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink""#,
        );
    }
    for a in node.attributes() {
        let k = a.name();
        let v = a.value().trim();
        let name = match k {
            "href" if matches!(tag, "linearGradient" | "radialGradient") && fragment(v) => {
                "xlink:href"
            }
            _ if a.namespace().is_some() => return None,
            "style"
                if v.split(';').filter(|s| !s.trim().is_empty()).all(|p| {
                    p.split_once(':')
                        .is_some_and(|(k, v)| property(k.trim(), v.trim()))
                }) =>
            {
                k
            }
            "width"
            | "height"
            | "viewBox"
            | "version"
            | "id"
            | "cx"
            | "cy"
            | "x"
            | "y"
            | "rx"
            | "ry"
            | "r"
            | "fx"
            | "fy"
            | "x1"
            | "x2"
            | "y1"
            | "y2"
            | "points"
            | "d"
            | "transform"
            | "gradientUnits"
            | "gradientTransform"
            | "spreadMethod"
            | "offset"
            | "preserveAspectRatio"
                if v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b" _.,+-()#%".contains(&c)) =>
            {
                k
            }
            _ if property(k, v) => k,
            _ => return None,
        };
        if depth == 0
            && matches!(k, "width" | "height")
            && !(0.0..=4096.).contains(&v.trim_end_matches("px").parse::<f64>().ok()?)
        {
            return None;
        }
        out.push_str(&format!(r#" {name}="{}""#, esc(v)));
    }
    out.push('>');
    for child in node.children().filter(Node::is_element) {
        emit(child, depth + 1, out)?;
    }
    out.push_str(&format!("</{tag}>"));
    Some(())
}
pub(super) fn clean(data: &[u8]) -> Option<String> {
    if data.len() > 1_048_576 {
        return None;
    }
    let doc = Document::parse(std::str::from_utf8(data).ok()?).ok()?;
    let mut out = String::new();
    emit(doc.root_element(), 0, &mut out)?;
    if out.len() > 1_048_576 {
        return None;
    }
    Document::parse(&out).ok()?;
    Some(out)
}
pub(super) fn load(z: &mut Z, frame: N, d: &Deck) -> Option<Arc<String>> {
    let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| unit(attr(frame, k)));
    if x.abs() > 0.1
        || y.abs() > 0.1
        || (w - d.w).abs() > 0.1
        || (h - d.h).abs() > 0.1
        || !attr(frame, "transform").is_empty()
    {
        return None;
    }
    let path = attr(find(frame, "image")?, "href").trim_start_matches("./");
    if !path.starts_with("Pictures/")
        || path.contains("..")
        || !path.to_ascii_lowercase().ends_with(".svg")
    {
        return None;
    }
    let mut data = Vec::new();
    z.by_name(path)
        .ok()?
        .take(1_048_577)
        .read_to_end(&mut data)
        .ok()?;
    let svg = clean(&data)?;
    Some(Arc::new(glib::base64_encode(svg.as_bytes()).into()))
}
#[test]
fn static_gradients_only() {
    let svg=br##"<svg width="100" height="100"><defs><linearGradient id="g"><stop style="stop-color:#ac0012;stop-opacity:1"/></linearGradient><radialGradient id="r" href="#g"/></defs><rect width="100" height="100" style="fill:url(#r)"/></svg>"##;
    let saved = clean(svg).unwrap();
    assert_eq!(clean(saved.as_bytes()).unwrap(), saved);
    for bad in [
        r#"<svg><script/></svg>"#,
        r#"<svg><rect style="fill:url(https://example.com)"/></svg>"#,
        r#"<svg><linearGradient href="remote.svg"/></svg>"#,
    ] {
        assert!(clean(bad.as_bytes()).is_none());
    }
}

pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    de: D,
) -> Result<Arc<String>, D::Error> {
    let encoded = <String as serde::Deserialize>::deserialize(de)?;
    if encoded.is_empty() {
        return Ok(Arc::default());
    }
    if encoded.len() <= 1_400_000
        && let Some(svg) = clean(&glib::base64_decode(encoded.as_str()))
    {
        return Ok(Arc::new(glib::base64_encode(svg.as_bytes()).into()));
    }
    Err(serde::de::Error::custom("Invalid master SVG"))
}

#[test]
fn local_background_roundtrip() {
    let mut d = Deck::default();
    let mut local = d.style_only();
    local.master_svg = Arc::new(
        glib::base64_encode(
            br#"<svg width="100" height="100"><rect width="100" height="100" fill="green"/></svg>"#,
        )
        .into(),
    );
    local
        .frames
        .insert("master_svg".into(), [0., 0., 0.99997, 1., 0.01]);
    let mut slide = Slide::default();
    slide.local = Some(local.brand());
    d.slides.push(slide);
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for _ in 0..2 {
        write(&d, &path, true).unwrap();
        d = read(&path).unwrap();
        assert!(d.master_svg.is_empty());
        let copy = d.local_style(1).unwrap();
        assert!(!copy.master_svg.is_empty());
        assert!((copy.master_bounds()[2] - local.master_bounds()[2]).abs() < 0.001);
    }
    std::fs::remove_file(path).unwrap();
}
