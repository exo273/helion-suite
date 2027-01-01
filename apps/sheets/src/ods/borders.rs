use super::*;
use ironcalc::base::types::{Border, BorderItem, BorderStyle};
use std::sync::Arc;

const SIDES: [&str; 4] = ["left", "right", "top", "bottom"];
// Preserve dimensions below the resolution of IronCalc's line categories.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub(super) struct Detail {
    lines: [Option<(String, String)>; 4],
    padding: [Option<String>; 4],
}
fn measure(s: &str) -> bool {
    ["pt", "mm", "cm", "in", "pc", "px"].iter().any(|u| {
        s.strip_suffix(u)
            .and_then(|n| n.parse::<f64>().ok())
            .is_some_and(|v| (0.0..=4096.).contains(&v))
    })
}
fn parse(line: &str) -> Option<BorderItem> {
    let mut tokens = line.split_whitespace();
    let width = tokens.next()?;
    if !measure(width) {
        return None;
    }
    let pt = layout::points(width).unwrap_or_default();
    let style = match tokens.next()? {
        "double" => BorderStyle::Double,
        "dotted" => BorderStyle::Dotted,
        "dashed" => BorderStyle::MediumDashed,
        "solid" if pt >= 2. => BorderStyle::Thick,
        "solid" if pt >= 0.9 => BorderStyle::Medium,
        "solid" => BorderStyle::Thin,
        _ => return None,
    };
    let color = Color::from_rgb(tokens.next()?).ok()?;
    if tokens.next().is_some() {
        return None;
    }
    Some(BorderItem { style, color })
}
pub(super) fn read(n: Node, b: &mut Border, extra: &mut CellExtra) {
    if !n
        .attributes()
        .any(|a| a.name().starts_with("border") || a.name().starts_with("padding"))
    {
        return;
    }
    let mut detail = extra.edges.as_deref().cloned().unwrap_or_default();
    for (i, item) in [&mut b.left, &mut b.right, &mut b.top, &mut b.bottom]
        .into_iter()
        .enumerate()
    {
        let prop = |key: &str| {
            let side = attr(n, &format!("{key}-{}", SIDES[i]));
            if side.is_empty() { attr(n, key) } else { side }
        };
        let pad = prop("padding");
        if measure(pad) {
            detail.padding[i] = Some(pad.to_string())
        }
        let line = prop("border");
        if line == "none" {
            *item = None;
            detail.lines[i] = None;
        } else if let Some(edge) = parse(line) {
            let dims = prop("border-line-width");
            let keep = edge.style == BorderStyle::Double
                && dims.split_whitespace().count() == 3
                && dims.split_whitespace().all(measure);
            detail.lines[i] = Some((line.into(), if keep { dims.into() } else { String::new() }));
            *item = Some(edge);
        }
    }
    extra.edges = (detail != Detail::default()).then(|| Arc::new(detail));
}
pub(super) fn write(b: &Border, extra: &CellExtra) -> String {
    use BorderStyle::*;
    let mut xml = String::new();
    for (i, item) in [&b.left, &b.right, &b.top, &b.bottom]
        .into_iter()
        .enumerate()
    {
        let side = SIDES[i];
        if let Some(p) = extra.edges.as_ref().and_then(|v| v.padding[i].as_ref()) {
            xml += &format!(r#" fo:padding-{side}="{}""#, esc(p));
        }
        let Some(edge) = item else { continue };
        if let Some((line, width)) = extra.edges.as_ref().and_then(|v| v.lines[i].as_ref())
            && parse(line).as_ref() == Some(edge)
        {
            xml += &format!(r#" fo:border-{side}="{}""#, esc(line));
            if !width.is_empty() {
                xml += &format!(r#" style:border-line-width-{side}="{}""#, esc(width));
            }
            continue;
        }
        let line = match edge.style {
            Thin => "0.5pt solid",
            Medium => "1pt solid",
            Thick => "2pt solid",
            Double => "1.5pt double",
            Dotted => "0.5pt dotted",
            _ => "1pt dashed",
        };
        let color = if let Color::Rgb(s) = &edge.color {
            s.as_str()
        } else {
            "#000000"
        };
        xml += &format!(r#" fo:border-{side}="{line} {}""#, esc(color));
    }
    xml
}
#[test]
fn double_line_and_side_override() {
    let xml=Document::parse(r##"<cell border="1pt double #123456" border-line-width="0.2pt 0.6pt 0.2pt" border-top="none" padding-left="0.05in"/>"##).unwrap();
    let mut border = Border::default();
    let mut extra = CellExtra::default();
    read(xml.root_element(), &mut border, &mut extra);
    let out = write(&border, &extra);
    assert!(!out.contains("border-top"));
    assert!(out.contains("border-line-width-bottom"));
    assert!(out.contains("padding-left"));
    border.left = None;
    assert!(!write(&border, &extra).contains("border-left"));
}
