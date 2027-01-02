use super::*;
use table::CellBox;
const SIDES: [&str; 4] = ["border-left", "border-right", "border-top", "border-bottom"];
pub(super) fn read(cell: Node, styles: &Styles) -> Option<CellBox> {
    let mut name = attr(cell, "style-name");
    let mut direct = None;
    let mut mode = None;
    for _ in 0..16 {
        let Some(style) = styles.get(name) else { break };
        if let Some(n) = style
            .children()
            .find(|n| n.has_tag_name("table-cell-properties"))
        {
            direct.get_or_insert(n);
            mode = writing_mode(n);
            if mode.is_some() {
                break;
            }
        }
        name = attr(*style, "parent-style-name");
        if name.is_empty() {
            break;
        }
    }
    let props = direct?;
    let padding = length(attr(props, "padding")).filter(|n| *n >= 0.);
    let side_padding = SIDES.map(|side| {
        length(attr(props, &side.replace("border", "padding")))
            .filter(|v| v.is_finite() && *v >= 0.)
    });
    let double_widths = SIDES.map(|side| {
        let raw = attr(props, &side.replace("border", "border-line-width"));
        let raw = if raw.is_empty() {
            attr(props, "border-line-width")
        } else {
            raw
        };
        let mut iter = raw.split_whitespace();
        let widths = [
            length(iter.next()?)?,
            length(iter.next()?)?,
            length(iter.next()?)?,
        ];
        (iter.next().is_none() && widths.iter().all(|x| x.is_finite() && *x >= 0.))
            .then_some(widths)
    });
    let borders = SIDES.map(|side| {
        let v = attr(props, side);
        let mut parts = if v.is_empty() {
            attr(props, "border")
        } else {
            v
        }
        .split_whitespace();
        let w = length(parts.next()?)?;
        if !w.is_finite() || w <= 0. {
            return None;
        }
        let token = parts.next()?;
        let kind = [
            "solid",
            "double",
            "double-thin",
            "dashed",
            "dotted",
            "fine-dashed",
            "dash-dot",
            "dash-dot-dot",
            "groove",
            "ridge",
            "inset",
            "outset",
        ]
        .into_iter()
        .find(|v| *v == token)?;
        let rgb = parts.next()?.strip_prefix('#')?;
        if rgb.len() != 6 {
            return None;
        }
        Some((w, u32::from_str_radix(rgb, 16).ok()?, kind))
    });
    let writing_mode = mode;
    (writing_mode.is_some()
        || side_padding.iter().any(Option::is_some)
        || padding.is_some()
        || borders.iter().any(Option::is_some))
    .then_some(CellBox {
        indent: None,
        padding,
        side_padding,
        double_widths,
        borders,
        writing_mode,
    })
}

pub(super) fn write(v: &CellBox, styles: &mut String, i: usize, j: usize) -> String {
    let key = format!("Cell{i}_{j}");
    *styles += &format!(
        r#"<style:style style:name="{key}" style:family="table-cell"><style:table-cell-properties"#
    );
    if let Some(mode) = v.writing_mode {
        if matches!(mode, "bt-lr" | "tb-rl90") {
            *styles += &format!(
                r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:writing-mode="{mode}""#
            );
        } else {
            *styles += &format!(r#" style:writing-mode="{mode}""#);
        }
    }
    if let Some(p) = v.padding {
        *styles += &format!(r#" fo:padding="{p}pt""#);
    }
    for (i, (side, edge)) in SIDES.iter().zip(v.borders).enumerate() {
        if let Some(p) = v.side_padding[i] {
            *styles += &format!(r#" fo:{}="{p}pt""#, side.replace("border", "padding"));
        }
        if let Some((_, _, "double")) = edge
            && let Some([a, b, c]) = v.double_widths[i]
        {
            *styles += &format!(
                r#" style:{}="{a}pt {b}pt {c}pt""#,
                side.replace("border", "border-line-width")
            );
        }
        let line = edge.map_or_else(
            || "none".to_string(),
            |(w, rgb, kind)| format!("{w}pt {kind} #{rgb:06x}"),
        );
        *styles += &format!(r#" fo:{side}="{line}""#);
    }
    *styles += "/></style:style>";
    format!(r#" table:style-name="{key}""#)
}

#[test]
fn header_and_body_stay_together() {
    let mut doc = Doc::default();
    doc.text = "A\nB".into();
    doc.paras = vec![Para::default(); 2];
    doc.writer_legacy_spacing = true;
    doc.writer_cell_spacing = true;
    for (i, p) in doc.paras.iter_mut().enumerate() {
        let mut row = table::GridRow {
            repeat: i == 0,
            start: i == 0,
            height: 56.,
            ..Default::default()
        }
        .normalized(1);
        row.cells[0].odt_box = Some(CellBox {
            indent: None,
            padding: Some(3.),
            writing_mode: Some("bt-lr"),
            borders: [Some((1., 0x123456, "double")); 4],
            side_padding: [Some(4.), None, None, None],
            double_widths: [Some([0.25, 0.5, 0.25]); 4],
        });
        p.table = Some(row);
    }
    let copy = exchange(&doc, "header-box");
    assert!(copy.writer_cell_spacing);
    assert_eq!(copy.paras[0].table.as_ref().unwrap().height, 56.);
    assert!(!copy.table_start(1));
    assert!(copy.paras[0].table.as_ref().unwrap().repeat);
    assert_eq!(
        copy.paras[1].table.as_ref().unwrap().cells,
        doc.paras[1].table.as_ref().unwrap().cells
    );
}

// Explicit Writer column sizes include the part of a table extending
// into the page margin. Keep them only if all physical columns are known.
pub(super) fn columns(row: Node, styles: &Styles, count: usize) -> Option<(f64, Vec<f64>)> {
    let table = row.ancestors().find(|x| x.has_tag_name("table"))?;
    let props = styles
        .get(attr(table, "style-name"))?
        .children()
        .find(|x| x.has_tag_name("table-properties"))?;
    if attr(props, "align") != "left" {
        return None;
    }
    let width = length(attr(props, "width"))?;
    let left = length(attr(props, "margin-left")).unwrap_or_default();
    let mut widths = Vec::new();
    for col in table.children().filter(|x| x.has_tag_name("table-column")) {
        let repeats = attr(col, "number-columns-repeated")
            .parse::<usize>()
            .unwrap_or(1);
        if repeats == 0 || repeats > count - widths.len() {
            return None;
        }
        let p = styles
            .get(attr(col, "style-name"))?
            .children()
            .find(|x| x.has_tag_name("table-column-properties"))?;
        let w = length(attr(p, "column-width")).filter(|v| *v > 0.)?;
        widths.extend(std::iter::repeat_n(w, repeats));
    }
    (widths.len() == count && (widths.iter().sum::<f64>() - width).abs() < 0.2)
        .then_some((left, widths))
}
pub(super) fn table_open(
    row: &table::GridRow,
    i: usize,
    br: &str,
    styles: &mut String,
) -> Option<String> {
    let left = row.odt_left?;
    let width = row.widths.iter().sum::<f64>();
    if !width.is_finite() || width <= 0. || row.widths.iter().any(|w| *w <= 0.) {
        return None;
    }
    *styles += &format!(
        r#"<style:style style:name="Grid{i}" style:family="table"><style:table-properties style:width="{width}pt" fo:margin-left="{left}pt" table:align="left"{br}/></style:style>"#
    );
    let mut xml = format!(r#"<table:table table:name="Table{i}" table:style-name="Grid{i}">"#);
    for (j, w) in row.widths.iter().enumerate() {
        *styles += &format!(
            r#"<style:style style:name="Col{i}_{j}" style:family="table-column"><style:table-column-properties style:column-width="{w}pt"/></style:style>"#
        );
        xml += &format!(r#"<table:table-column table:style-name="Col{i}_{j}"/>"#);
    }
    Some(xml)
}

#[test]
fn vertical_columns_keep_independent_indents() {
    let mut d = Doc::default();
    d.replace(0..0, "AAA\tBBB\tCCC", &Font::default());
    let mut row = table::GridRow {
        odt_left: Some(-5.),
        widths: vec![100., 120., 140.],
        height: 58.,
        ..Default::default()
    }
    .normalized(3);
    for (i, mode) in [Some("bt-lr"), None, Some("tb-rl")].into_iter().enumerate() {
        row.cells[i].odt_box = Some(CellBox {
            writing_mode: mode,
            indent: (i == 1).then_some(0.),
            padding: Some(3.),
            borders: [None; 4],
            side_padding: [None; 4],
            double_widths: [None; 4],
        });
    }
    d.paras[0].indent = 5.;
    d.paras[0].table = Some(row.clone());
    let xml = unpack(&super::hybrid(&d).unwrap(), "text").unwrap().1;
    assert!(xml.contains(r#"style:vertical-align="bottom""#));
    assert!(xml.contains(r#"fo:margin-bottom="5.1pt""#));
    let copy = exchange(
        &exchange(&d, "mixed-vertical.odt"),
        "mixed-vertical-twice.odt",
    );
    let saved = copy.paras[0].table.as_ref().unwrap();
    assert_eq!(saved.widths, row.widths);
    assert_eq!(saved.odt_left, row.odt_left);
    assert_eq!(saved.cells, row.cells);
}

#[test]
fn inherited_direction_and_extension_precedence() {
    let xml=Document::parse(r#"<r xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0"><base><table-cell-properties style:writing-mode="tb-lr" loext:writing-mode="bt-lr"/></base><child parent-style-name="base"><table-cell-properties padding="2pt"/></child><c style-name="child"/></r>"#).unwrap();
    let root = xml.root_element();
    let styles = Styles {
        named: root.children().map(|n| (n.tag_name().name(), n)).collect(),
        faces: HashMap::new(),
    };
    let c = read(root.last_child().unwrap(), &styles).unwrap();
    assert_eq!(c.writing_mode, Some("bt-lr"));
    assert_eq!(c.padding, Some(2.));
}
