mod appearance;
mod borders;
mod checks;
mod conditional;
pub(crate) mod graphs;
mod layout;
mod masks;
pub(crate) mod notes;
pub(crate) mod print;
pub(crate) mod ranges;
pub(crate) mod shapes;
use super::*;
use crate::odf::*;
use ironcalc::base::{
    Model, UserModel,
    expressions::{parser::stringify::to_english_string, types::CellReferenceRC},
    formatter::dates::{date_to_serial_number, from_excel_date},
    types::{Color, HorizontalAlignment, Style, VerticalAlignment},
};
use regex::Regex;
use roxmltree::{Document, Node};
use std::{collections::HashMap, sync::LazyLock};
pub const WARNING: &str = "ODS conserva datos, fórmulas compatibles y estilos básicos. Revisa los cálculos. Guarda también un XLSX para conservar gráficos, filtros y tablas dinámicas.";

// Quoted strings are single tokens. Separators and cell-like text within them are literal.
fn formula(s: &str, export: bool) -> Res<String> {
    static EXCEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?x)"(?:[^"]|"")*"|(?:(?:'(?:[^']|'')+'|[\w.]+)!)?\$?[A-Za-z]{1,3}\$?[0-9]+(?::\$?[A-Za-z]{1,3}\$?[0-9]+)?|[,;{}\[\]]"#).unwrap()
    });
    static ODF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#""(?:[^"]|"")*"|\[[^\]]+\]|[;{}|]"#).unwrap());
    let mut out = String::from(if export { "of:=" } else { "=" });
    let s = if export {
        s.strip_prefix('=').unwrap_or(s)
    } else {
        s.strip_prefix("of:=")
            .or_else(|| s.strip_prefix("oooc:="))
            .or_else(|| s.strip_prefix('='))
            .ok_or("OpenFormula")?
    };
    // Match function names only outside strings, sheet names and references.
    static FUNCTIONS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)"(?:[^"]|"")*"|'(?:[^']|'')*'|\[[^\]]+\]|\b(?:COM\.MICROSOFT\.|_xlfn\.)?(SORT|UNIQUE)\("#).unwrap()
    });
    let mapped = FUNCTIONS.replace_all(s, |cap: &regex::Captures| {
        let Some(name) = cap.get(1) else {
            return cap[0].to_owned();
        };
        let prefix = if export { "COM.MICROSOFT." } else { "" };
        format!("{prefix}{}(", name.as_str().to_ascii_uppercase())
    });
    let s = mapped.as_ref();
    // The third argument only affects negatives. The conventional Excel
    // functions take two arguments. Simplify only known non-negative literals.
    if !export {
        static ROUND: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(?i)^(FLOOR|CEILING)\(([0-9]+(?:\.[0-9]+)?);([0-9]+(?:\.[0-9]+)?);[01]\)$")
                .unwrap()
        });
        if let Some(c) = ROUND.captures(s)
            && c[3].parse::<f64>().is_ok_and(|v| v > 0.)
        {
            return Ok(format!("={}({},{})", &c[1], &c[2], &c[3]));
        }
    }
    let mut array = false;
    let mut start = 0;
    for m in (if export { &EXCEL } else { &ODF }).find_iter(s) {
        out += &s[start..m.start()];
        let token = m.as_str();
        start = m.end();
        match token {
            "{" if !array => {
                array = true;
                out.push('{');
            }
            "}" if array => {
                array = false;
                out.push('}');
            }
            "|" if array && !export => out.push(';'),
            ";" if array && export => out.push('|'),
            "," => out.push(';'),
            ";" if !export => out.push(','),
            "|" | "{" | "}" | "[" | "]" | ";" => return Err(format!("OpenFormula · {s}")),
            _ if token.starts_with('"') => out += token,
            _ if export => {
                let ident = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
                if s[..m.start()].ends_with(ident)
                    || s[start..].starts_with(ident)
                    || s[start..].starts_with('(')
                {
                    out += token;
                    continue;
                }
                let (prefix, reference) = token.rsplit_once('!').unwrap_or(("", token));
                out.push('[');
                for (i, cell) in reference.split(':').enumerate() {
                    if i > 0 {
                        out.push(':')
                    }
                    out += prefix;
                    out.push('.');
                    out += cell;
                }
                out.push(']');
            }
            _ => {
                let mut previous = String::new();
                for (i, part) in token[1..token.len() - 1].split(':').enumerate() {
                    let (sheet, cell) = part.rsplit_once('.').ok_or("OpenFormula · reference")?;
                    let sheet = sheet.trim_start_matches('$');
                    if sheet.contains('#') || parse(&cell.replace('$', "")).is_none() {
                        return Err(format!("OpenFormula · {token}"));
                    }
                    if i == 0 {
                        if !sheet.is_empty() {
                            out += sheet;
                            out.push('!')
                        }
                        previous = sheet.to_owned()
                    } else if sheet.is_empty() || sheet == previous {
                        out.push(':')
                    } else {
                        return Err(format!("OpenFormula · {token}"));
                    }
                    out += cell;
                }
            }
        }
    }
    if array {
        return Err("OpenFormula · array".into());
    }
    out += &s[start..];
    Ok(out)
}

fn date(v: &str) -> Res<f64> {
    use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Timelike};
    // Unzoned spreadsheet dates are wall times. Normalize explicit offsets before
    // converting to serial days so a midnight crossing changes the date too.
    let dt = if !v.contains('T') {
        NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .map_err(err)?
            .and_hms_opt(0, 0, 0)
            .ok_or("ODS · date")?
    } else if let Ok(dt) = DateTime::parse_from_rfc3339(v) {
        dt.naive_utc()
    } else {
        NaiveDateTime::parse_from_str(v, "%Y-%m-%dT%H:%M:%S%.f").map_err(err)?
    };
    let day = date_to_serial_number(dt.day(), dt.month(), dt.year())?;
    if day < 1 || dt.year() > 9999 || dt.nanosecond() >= 1_000_000_000 {
        return Err("ODS · date".into());
    }
    Ok(f64::from(day)
        + (f64::from(dt.num_seconds_from_midnight()) + f64::from(dt.nanosecond()) / 1e9) / 86400.)
}

const DAY_US: i64 = 86_400_000_000;
fn temporal_value(kind: &str, v: f64) -> Res<String> {
    let split = |days: f64| {
        let us = (days * DAY_US as f64).round() as i64;
        let fraction = format!(".{:06}", us % 1_000_000);
        (
            us / 1_000_000,
            fraction
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned(),
        )
    };
    if kind == "Time" {
        if !v.is_finite() || v.abs() >= i64::MAX as f64 / DAY_US as f64 {
            return Err("ODS · duration".into());
        }
        let (secs, frac) = split(v.abs());
        let sign = if v < 0. { "-" } else { "" };
        return Ok(format!(
            r#" office:value-type="time" office:time-value="{sign}PT{}H{}M{}{frac}S""#,
            secs / 3600,
            secs / 60 % 60,
            secs % 60
        ));
    }
    let (secs, frac) = split(v.fract());
    let serial = v as i64 + secs / 86400;
    // Excel serial 60 has no Gregorian representation.
    if serial == 60 {
        return Err("ODS · 1900-02-29".into());
    }
    let day = from_excel_date(serial)?;
    let time = if matches!(kind, "Date" | "ShortDate") && secs % 86400 == 0 && frac.is_empty() {
        String::new()
    } else {
        format!(
            "T{:02}:{:02}:{:02}{frac}",
            secs / 3600 % 24,
            secs / 60 % 60,
            secs % 60
        )
    };
    Ok(format!(
        r#" office:value-type="date" office:date-value="{day}{time}""#
    ))
}
fn duration(v: &str) -> Res<f64> {
    static TIME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(-?)P(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:(\d+(?:\.\d+)?)S)?)?$").unwrap()
    });
    let parts = TIME.captures(v).ok_or("ODS · time")?;
    if v.ends_with('T') || v.ends_with('P') {
        return Err("ODS · time".into());
    }
    let num = |i| {
        parts
            .get(i)
            .map_or("0", |m| m.as_str())
            .parse::<f64>()
            .map_err(err)
    };
    let sign = if &parts[1] == "-" { -1. } else { 1. };
    Ok(sign * (num(2)? + num(3)? / 24. + num(4)? / 1440. + num(5)? / 86400.))
}
fn repeats(n: Node, name: &str, max: i32) -> Res<i32> {
    let s = attr(n, name);
    if s.is_empty() {
        return Ok(1);
    }
    s.parse()
        .ok()
        .filter(|k| (1..=max).contains(k))
        .ok_or_else(|| format!("ODS · {name}"))
}
fn string(n: Node) -> Res<String> {
    if let Some(v) = n.attributes().find(|a| a.name() == "string-value") {
        return Ok(v.value().into());
    }
    let mut value = String::new();
    for (i, p) in n.children().filter(|v| v.has_tag_name("p")).enumerate() {
        if i > 0 {
            value.push('\n')
        }
        for el in p.descendants() {
            if el.is_text() {
                value += el.text().unwrap_or("")
            }
            match el.tag_name().name() {
                "s" => value += &" ".repeat(repeats(el, "c", 32767)? as usize),
                "tab" => value.push('\t'),
                "line-break" => value.push('\n'),
                _ => (),
            }
            if value.len() > 1_000_000 {
                return Err("ODS · text".into());
            }
        }
    }
    Ok(value)
}
// ODF presentation metadata outside IronCalc's alignment and number models.
#[derive(Default, Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct CellExtra {
    edges: Option<std::sync::Arc<borders::Detail>>,
    rotation: u16,
    thai: bool,
    explicit_size: bool,
    us_dollar: bool,
    auto_formula: Option<(i32, i32)>,
}
fn styles(
    extras: &mut HashMap<String, CellExtra>,
    dollars: &mut std::collections::HashSet<String>,
    thai: &mut std::collections::HashSet<String>,
    xml: &Document,
    faces: &mut HashMap<String, String>,
    shared: &HashMap<String, Style>,
    compact: &mut HashMap<String, String>,
) -> HashMap<String, Style> {
    // style:font-name references a font-face declaration, not necessarily
    // an installed family. Local declarations override the shared aliases.
    for node in xml.descendants().filter(|n| n.has_tag_name("font-face")) {
        let name = attr(node, "name");
        let family = attr(node, "font-family");
        if !name.is_empty() && !family.is_empty() && family.len() <= 257 {
            faces.insert(name.into(), family.into());
        }
    }
    for n in xml.descendants().filter(|n| {
        matches!(
            n.tag_name().name(),
            "text-style"
                | "date-style"
                | "time-style"
                | "number-style"
                | "percentage-style"
                | "currency-style"
        )
    }) {
        let name = attr(n, "name");
        dollars.remove(name);
        if n.has_tag_name("currency-style") {
            let mut fields = n
                .children()
                .filter(|c| c.has_tag_name("currency-symbol") || c.has_tag_name("number"));
            if fields.next().is_some_and(|v| {
                v.has_tag_name("currency-symbol")
                    && attr(v, "country") == "US"
                    && v.text() == Some("$")
            }) && fields.next().is_some_and(|v| v.has_tag_name("number"))
            {
                dollars.insert(name.to_owned());
            }
        }
        thai.remove(name);
        if attr(n, "transliteration-format") == "๑" && attr(n, "transliteration-language") == "th"
        {
            thai.insert(name.to_owned());
        }
        compact.remove(name);
        if attr(n, "truncate-on-overflow") != "false"
            && let Some(mask) = masks::read(n)
        {
            compact.insert(name.to_string(), mask);
            continue;
        }
        if !n.has_tag_name("date-style") {
            continue;
        }
        // Match the complete short-date pattern, not dates with a time suffix.
        let mut parts = n.children().filter(Node::is_element);
        let short = |v: Node| attr(v, "style") != "long";
        let dash = |v: Node| v.has_tag_name("text") && v.text() == Some("-");
        if parts
            .next()
            .is_some_and(|v| v.has_tag_name("day") && short(v))
            && parts.next().is_some_and(dash)
            && parts.next().is_some_and(|v| {
                v.has_tag_name("month") && short(v) && attr(v, "textual") == "true"
            })
            && parts.next().is_some_and(dash)
            && parts
                .next()
                .is_some_and(|v| v.has_tag_name("year") && short(v))
            && parts.next().is_none()
        {
            compact.insert(name.to_string(), "d-mmm-yy".into());
        }
    }
    let nodes: HashMap<_, _> = xml
        .descendants()
        .filter(|x| x.has_tag_name("style") && attr(*x, "family") == "table-cell")
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut styles = HashMap::new();
    for &name in nodes.keys() {
        let mut chain = Vec::new();
        let mut parent = name;
        // Walk from the cell to its ancestors, even when parents follow children.
        while let Some(&node) = nodes.get(parent) {
            if chain.len() == 32 || chain.contains(&node) {
                break;
            }
            chain.push(node);
            parent = attr(node, "parent-style-name");
            if parent.is_empty() {
                break;
            }
        }
        let mut extra = extras.get(parent).cloned().unwrap_or_default();
        let mut style = shared.get(parent).cloned().unwrap_or_default();
        for n in chain.into_iter().rev() {
            let data = attr(n, "data-style-name");
            if !data.is_empty() {
                extra.us_dollar = dollars.contains(data);
                extra.thai = thai.contains(data);
                style.num_fmt = if let Some(mask) = compact.get(data) {
                    mask.clone()
                } else {
                    Style::default().num_fmt
                };
            }
            let fixed = n
                .children()
                .any(|child| attr(child, "text-align-source") == "fix");
            if let Some(props) = n
                .children()
                .find(|p| p.has_tag_name("table-cell-properties"))
            {
                borders::read(props, &mut style.border, &mut extra);
            }
            for a in n.children().flat_map(|child| child.attributes()) {
                match a.name() {
                    "rotation-angle" => {
                        if let Ok(angle) = a.value().parse::<i32>() {
                            extra.rotation = angle.rem_euclid(360) as u16;
                        }
                    }
                    "wrap-option" if matches!(a.value(), "wrap" | "no-wrap") => {
                        style
                            .alignment
                            .get_or_insert_with(Default::default)
                            .wrap_text = a.value() == "wrap";
                    }
                    "vertical-align" => {
                        let v = match a.value() {
                            "middle" => VerticalAlignment::Center,
                            "top" => VerticalAlignment::Top,
                            "bottom" if style.alignment.is_some() => VerticalAlignment::Bottom,
                            _ => continue,
                        };
                        style
                            .alignment
                            .get_or_insert_with(Default::default)
                            .vertical = v;
                    }
                    "text-align" if fixed || matches!(a.value(), "left" | "right" | "center") => {
                        let align = match a.value() {
                            "start" | "left" => HorizontalAlignment::Left,
                            "end" | "right" => HorizontalAlignment::Right,
                            "center" => HorizontalAlignment::Center,
                            _ => continue,
                        };
                        style
                            .alignment
                            .get_or_insert_with(Default::default)
                            .horizontal = align;
                    }
                    "font-size" => {
                        if let Some(sz) = layout::points(a.value()) {
                            extra.explicit_size = sz.round() as i32 == Style::default().font.sz;
                            style.font.sz = sz.round().clamp(1., 409.) as i32;
                        }
                    }
                    "font-name" | "font-family" => {
                        let value = if a.name() == "font-name" {
                            faces
                                .get(a.value())
                                .map(String::as_str)
                                .unwrap_or(a.value())
                        } else {
                            a.value()
                        };
                        let face = value.trim_matches(['\'', '"']);
                        if !face.is_empty() && face.len() <= 255 {
                            style.font.name = face.into();
                            style.font.scheme = ironcalc::base::types::FontScheme::None;
                        }
                    }
                    "font-weight" => style.font.b = a.value() == "bold",
                    "font-style" => style.font.i = a.value() == "italic",
                    "text-underline-style" => style.font.u = a.value() != "none",
                    "text-line-through-style" => style.font.strike = a.value() != "none",
                    "color" => {
                        if let Ok(c) = Color::from_rgb(a.value()) {
                            style.font.color = c
                        }
                    }
                    "background-color" if a.value() == "transparent" => {
                        style.fill.color = Style::default().fill.color
                    }
                    "background-color" => {
                        if let Ok(c) = Color::from_rgb(a.value()) {
                            style.fill.color = c
                        }
                    }
                    _ => (),
                }
            }
        }
        let display = attr(nodes[name], "display-name");
        if !display.is_empty() {
            extras.insert(display.into(), extra.clone());
            styles.insert(display.into(), style.clone());
        }
        extras.insert(name.into(), extra);
        styles.insert(name.into(), style);
    }
    styles
}
// A bare dollar sign does not identify a currency. Only carry explicit codes.
fn currency_code(code: &str) -> Option<&str> {
    (code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase())).then_some(code)
}
fn currency_mask(code: &str) -> String {
    let decimals = match code {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX"
        | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => "",
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => ".000",
        "CLF" | "UYW" => ".0000",
        _ => ".00",
    };
    format!(r#""{code}" #,##0{decimals}"#)
}
fn money(style: &Style) -> Option<(&str, usize)> {
    let (code, tail) = style.num_fmt.strip_prefix('"')?.split_once(r#"" #,##0"#)?;
    let digits = if tail.is_empty() {
        ""
    } else {
        tail.strip_prefix('.')?
    };
    if digits.len() > 15 || !digits.bytes().all(|v| v == b'0') {
        return None;
    }
    Some((currency_code(code)?, digits.len()))
}
fn risks(doc: &Document) -> Vec<&'static str> {
    let mut found = std::collections::BTreeSet::new();
    for node in doc.descendants().filter(Node::is_element) {
        match node.tag_name().name() {
            "table-cell" => {
                if attr(node, "value-type") == "currency"
                    && currency_code(attr(node, "currency")).is_none()
                {
                    found.insert("Moneda");
                }
                if ["number-columns-spanned", "number-rows-spanned"]
                    .iter()
                    .any(|key| attr(node, key).parse::<u32>().unwrap_or(1) > 1)
                {
                    found.insert("Celdas combinadas");
                }
                continue;
            }
            "covered-table-cell" => found.insert("Celdas combinadas"),
            "annotation" => found.insert("Comentarios"),
            "named-range" | "named-expression" => found.insert("Rangos con nombre"),
            "data-pilot-table" => found.insert("Tablas dinámicas"),
            "chart" | "object" => found.insert("Gráficos"),

            _ => continue,
        };
    }
    found.into_iter().map(tr).collect()
}
#[test]
fn warn_about_ods_losses_once_per_feature() {
    let doc = Document::parse(r#"<doc><table-cell currency="EUR" number-columns-spanned="2"/><covered-table-cell/><named-range/><annotation/></doc>"#).unwrap();
    assert_eq!(risks(&doc).len(), 3);
    assert!(risks(&Document::parse("<doc><table-cell/></doc>").unwrap()).is_empty());
}
pub fn read(bytes: &[u8], stage: &Progress<'_>) -> Res<Book> {
    let (mut zip, xml) = unpack(bytes, "spreadsheet")?;
    let doc = Document::parse(&xml).map_err(err)?;
    let mut widths = HashMap::new();
    let mut default_font = None;
    let mut shape_defaults = (0x729fcf, 0x3465a4);
    let mut anchored = Vec::new();
    let mut faces = HashMap::new();
    let mut pages = print::Pages::default();
    let mut heights = HashMap::new();
    let mut formats = HashMap::new();
    let mut rule_fonts = HashMap::new();
    let mut maps = conditional::maps::Import::default();
    let mut extras = HashMap::new();
    let mut dollars = std::collections::HashSet::new();
    let mut thai = std::collections::HashSet::new();
    let mut metadata = HashMap::new();
    let mut compact = HashMap::new();
    if zip.index_for_name("styles.xml").is_some() {
        let xml = String::from_utf8(part(&mut zip, "styles.xml")?).map_err(err)?;
        let shared = Document::parse(&xml).map_err(err)?;
        conditional::fonts(&shared, &mut rule_fonts);
        default_font = DefaultFont::read(&shared);
        shape_defaults = shapes::defaults(&shared);
        pages.collect(&shared);
        heights.extend(layout::heights(&shared));
        widths = layout::columns(&shared);
        formats = styles(
            &mut extras,
            &mut dollars,
            &mut thai,
            &shared,
            &mut faces,
            &HashMap::new(),
            &mut compact,
        );
        maps.collect(&shared, &formats, &rule_fonts);
    }
    pages.collect(&doc);
    heights.extend(layout::heights(&doc));
    widths.extend(layout::columns(&doc));
    formats.extend(styles(
        &mut extras,
        &mut dollars,
        &mut thai,
        &doc,
        &mut faces,
        &formats,
        &mut compact,
    ));
    conditional::fonts(&doc, &mut rule_fonts);
    maps.collect(&doc, &formats, &rule_fonts);
    let root = doc
        .descendants()
        .find(|n| n.has_tag_name("spreadsheet"))
        .ok_or("ODS · office:spreadsheet")?;
    let sheets = root
        .children()
        .filter(|n| n.has_tag_name("table"))
        .collect::<Vec<_>>();
    if sheets.is_empty() {
        return Err("ODS · table".into());
    }
    let mut model = Model::new_empty("Libro", "en", "UTC", "en")?;
    for (i, sheet) in sheets.iter().enumerate() {
        let name = attr(*sheet, "name");
        if i == 0 {
            if model.workbook.worksheets[0].name != name {
                model.rename_sheet_by_index(0, name)?
            }
        } else {
            model.add_sheet(name)?
        }
    }
    ranges::load_names(&mut model, root, &sheets);
    let mut graphs = Vec::new();
    let mut spans = Vec::new();
    let mut runs = Vec::new();
    let mut automatic = Vec::new();
    let mut inherited_masks = Vec::new();
    let mut matrices = Vec::new();
    let mut filtered = Vec::new();
    let mut visible_notes = Vec::new();
    let object_styles: HashMap<_, _> = doc
        .descendants()
        .filter(|n| {
            n.has_tag_name("style") && matches!(attr(*n, "family"), "graphic" | "paragraph")
        })
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut budget = 64_000_000i64;
    for (index, sheet) in sheets.iter().enumerate() {
        let s = index as u32;
        let defaults = layout::widths(&mut model, s, *sheet, &widths)?;
        let rows = sheet.descendants().filter(|n| {
            n.has_tag_name("table-row")
                && n.ancestors().find(|a| a.has_tag_name("table")).as_ref() == Some(sheet)
        });
        // Calc can split trailing blank padding across several runs, including
        // a separate final row. Never materialize an entire column of defaults.
        let mut total = 0;
        let mut used = 0;
        for row in rows.clone() {
            total += repeats(row, "number-rows-repeated", ROWS)?;
            if total > ROWS {
                return Err("ODS · rows".into());
            }
            if row.children().any(|cell| {
                cell.is_element()
                    && (cell.children().any(|n| n.is_element())
                        || ["value-type", "formula", "style-name"]
                            .iter()
                            .any(|key| !attr(cell, key).is_empty()))
            }) {
                used = total;
            }
        }
        let mut r = 1;
        for row in rows {
            if r % 1024 == 1 {
                stage("Leyendo registros…")?;
            }
            let h = repeats(row, "number-rows-repeated", ROWS)?;
            if r + h - 1 > ROWS {
                return Err("ODS · rows".into());
            }
            if matches!(attr(row, "visibility"), "filter" | "collapse") {
                budget -= i64::from(h) * 48;
                if budget < 0 {
                    return Err("ODS · filtered rows".into());
                }
                filtered.push((s, crate::records::Block::from(&area(s, r, 1, h, 1))));
            }
            let mut populated = false;
            let mut c = 1;
            for cell in row
                .children()
                .filter(|n| n.has_tag_name("table-cell") || n.has_tag_name("covered-table-cell"))
            {
                let w = repeats(cell, "number-columns-repeated", COLS)?;
                if c + w - 1 > COLS {
                    return Err("ODS · columns".into());
                }
                for node in cell.children().filter(Node::is_element) {
                    if let Some(shape) =
                        shapes::Shape::read(node, &object_styles, shape_defaults, s, (r, c), &model)
                    {
                        if anchored.len() >= 4096 {
                            return Err("ODS · shapes".into());
                        }
                        anchored.push((s, shape));
                    }
                }
                for obj in cell
                    .children()
                    .filter(|n| n.has_tag_name("frame"))
                    .flat_map(|n| n.children())
                    .filter(|n| n.has_tag_name("object"))
                {
                    let path = attr(obj, "href")
                        .trim_start_matches("./")
                        .trim_end_matches('/');
                    if !path.is_empty() && !path.contains('/') && graphs.len() < 256 {
                        graphs.push((s, (r, c), format!("{path}/content.xml")));
                    }
                }
                layout::cell(&mut model, s, cell, r, c, h, w)?;
                if let Some(a) = cell
                    .children()
                    .find(|a| a.has_tag_name("annotation") && attr(*a, "display") == "true")
                {
                    visible_notes.push((
                        s,
                        (
                            crate::records::Block::from(&area(s, r, c, 1, 1)),
                            notes::Note::read(a, &object_styles),
                        ),
                    ));
                }
                let validation = attr(cell, "content-validation-name");
                if !validation.is_empty() {
                    spans.push((
                        s,
                        crate::records::Block::from(&area(s, r, c, h, w)),
                        validation,
                    ));
                }
                let ty = attr(cell, "value-type");
                let f = attr(cell, "formula");
                let matrix = !attr(cell, "number-matrix-columns-spanned").is_empty()
                    || !attr(cell, "number-matrix-rows-spanned").is_empty();
                if matrix {
                    let width = repeats(cell, "number-matrix-columns-spanned", COLS)?;
                    let height = repeats(cell, "number-matrix-rows-spanned", ROWS)?;
                    budget -= i64::from(width) * i64::from(height) * 64;
                    if f.is_empty()
                        || h != 1
                        || w != 1
                        || r + height - 1 > ROWS
                        || c + width - 1 > COLS
                        || budget < 0
                    {
                        return Err("ODS · matrix range".into());
                    }
                    matrices.push((s, r, c, width, height, formula(f, false)?));
                }
                let mut name = attr(cell, "style-name");
                if name.is_empty() {
                    name = attr(row, "default-cell-style-name");
                }
                // Calc can move the alternating row style to a column default.
                let map_style = if name.is_empty() && w == 1 {
                    defaults.get(c as usize).copied().unwrap_or("")
                } else {
                    name
                };
                maps.push(
                    s,
                    crate::records::Block::from(&area(s, r, c, h, w)),
                    map_style,
                )?;
                let mut style = formats.get(name).cloned().unwrap_or_default();
                if name.is_empty()
                    && w == 1
                    && h == 1
                    && defaults
                        .get(c as usize)
                        .and_then(|key| formats.get(*key))
                        .is_none_or(|v| v.num_fmt == Style::default().num_fmt)
                    && let Some(reference) =
                        f.strip_prefix("of:=[.").and_then(|v| v.strip_suffix(']'))
                    && let Some((row, col)) = parse(&reference.replace('$', ""))
                {
                    inherited_masks.push((s, r, c, row, col));
                }
                // Keep Calc's implicit display formatting for direct references and
                // volatile dates, without flattening an explicit column style.
                if name.is_empty()
                    && w == 1
                    && h == 1
                    && !matrix
                    && defaults
                        .get(c as usize)
                        .is_none_or(|v| matches!(*v, "" | "Default"))
                    && (matches!(f, "of:=NOW()" | "of:=TODAY()")
                        || f.strip_prefix("of:=[.")
                            .and_then(|s| s.strip_suffix(']'))
                            .and_then(|s| parse(&s.replace('$', "")))
                            .is_some())
                {
                    automatic.push((s, r, c));
                }
                let blank =
                    ty.is_empty() && f.is_empty() && !cell.children().any(|n| n.has_tag_name("p"));
                // Calc often stores a band of filled blank cells as a column default.
                // Skip untouched padding runs without expanding an entire empty sheet.
                if blank && name.is_empty() {
                    if cell.has_tag_name("covered-table-cell") || (total == ROWS && r > used) {
                        c += w;
                        continue;
                    }
                    for x in c..c + w {
                        let Some(key) = defaults.get(x as usize).copied() else {
                            break;
                        };
                        if matches!(key, "" | "Default") {
                            continue;
                        }
                        let Some(base) = formats.get(key) else {
                            continue;
                        };
                        if base == &Style::default() {
                            continue;
                        }
                        budget -= i64::from(h) * 64;
                        if budget < 0 {
                            return Err("ODS · sheet too large".into());
                        }
                        for y in r..r + h {
                            model.set_cell_style(s, y, x, base)?;
                            if let Some(extra) = extras.get(key)
                                && *extra != CellExtra::default()
                            {
                                metadata.insert((s, y, x), extra.clone());
                            }
                        }
                        populated = true;
                    }
                    c += w;
                    continue;
                }
                if blank && (name == "Default" || style == Style::default()) {
                    c += w;
                    continue;
                }
                populated = true;
                match ty {
                    "time" if !masks::temporal(ty, &style.num_fmt) => {
                        let raw = attr(cell, "time-value");
                        let elapsed = duration(raw).is_ok_and(|d| d.abs() >= 1. || d < 0.);
                        style.num_fmt = match (elapsed, raw.contains('.')) {
                            (true, true) => "[h]:mm:ss.000000",
                            (true, false) => "[h]:mm:ss",
                            (false, true) => "hh:mm:ss.000000",
                            (false, false) => "hh:mm:ss",
                        }
                        .into()
                    }
                    "date" if !masks::temporal(ty, &style.num_fmt) => {
                        style.num_fmt = if attr(cell, "date-value").contains('.') {
                            "yyyy-mm-dd hh:mm:ss.000000"
                        } else if attr(cell, "date-value").contains('T') {
                            "yyyy-mm-dd hh:mm:ss"
                        } else {
                            "yyyy-mm-dd"
                        }
                        .into()
                    }
                    "currency" => {
                        if let Some(code) = currency_code(attr(cell, "currency")) {
                            style.num_fmt = currency_mask(code);
                        }
                    }
                    "percentage" if !style.num_fmt.ends_with('%') => style.num_fmt = "0.00%".into(),
                    _ => (),
                }
                let value = if !f.is_empty() {
                    formula(f, false)?
                } else if ty == "date" {
                    date(attr(cell, "date-value"))?.to_string()
                } else if ty == "time" {
                    duration(attr(cell, "time-value"))?.to_string()
                } else if ty == "boolean" {
                    match attr(cell, "boolean-value") {
                        "1" | "true" => "true".into(),
                        "0" | "false" => "false".into(),
                        // Some Calc files store a nonzero integer alongside a TRUE label.
                        raw if raw.parse::<i64>().is_ok_and(|v| v != 0)
                            && string(cell)?.trim().eq_ignore_ascii_case("true") =>
                        {
                            "true".into()
                        }
                        _ => return Err("ODS · boolean".into()),
                    }
                } else if matches!(ty, "float" | "currency" | "percentage") {
                    attr(cell, "value").to_string()
                } else if matches!(ty, "" | "string") {
                    string(cell)?
                } else {
                    return Err(format!("ODS · {ty}"));
                };
                budget -= (i64::from(h) * i64::from(w)).saturating_mul(64 + value.len() as i64);
                if budget < 0 {
                    return Err("ODS · sheet too large".into());
                }
                for y in r..r + h {
                    for x in c..c + w {
                        let key = if name.is_empty() {
                            defaults.get(x as usize).copied().unwrap_or("")
                        } else {
                            name
                        };
                        if let Some(extra) = extras.get(key)
                            && *extra != CellExtra::default()
                        {
                            metadata.insert((s, y, x), extra.clone());
                        }
                        if blank {
                            model.set_cell_style(s, y, x, &style)?;
                            continue;
                        }
                        if !f.is_empty() {
                            // Resolve relative references from the first instance, preserving $ anchors.
                            let expression = if (y, x) == (r, c) {
                                value.clone()
                            } else {
                                model.extend_to(s, r, c, y, x)?
                            };
                            if !matrix {
                                // A standalone range in a scalar ODF cell intersects its row or column.
                                let bare = f.strip_prefix("of:=").unwrap_or(f);
                                let expression = if bare.starts_with('[')
                                    && bare.ends_with(']')
                                    && bare.contains(':')
                                    && bare.matches('[').count() == 1
                                    && !expression.starts_with("=@")
                                {
                                    format!("=@{}", expression.trim_start_matches('='))
                                } else {
                                    expression
                                };
                                model.update_cell_with_formula(s, y, x, expression)?;
                            }
                        } else if ty == "boolean" {
                            model.update_cell_with_bool(
                                s,
                                y,
                                x,
                                value.parse::<bool>().map_err(err)?,
                            )?
                        } else if matches!(ty, "" | "string") {
                            model.update_cell_with_text(s, y, x, &value)?
                        } else {
                            let num = value.parse::<f64>().map_err(err)?;
                            if !num.is_finite() {
                                return Err("ODS · number".into());
                            }
                            model.update_cell_with_number(s, y, x, num)?
                        }
                        // A repeated cell can straddle several column defaults.
                        let inherited = name
                            .is_empty()
                            .then(|| defaults.get(x as usize).and_then(|v| formats.get(*v)))
                            .flatten();
                        let mut resolved;
                        let effective = if let Some(base) = inherited {
                            resolved = base.clone();
                            if style.num_fmt != Style::default().num_fmt
                                && !masks::temporal(ty, &base.num_fmt)
                            {
                                resolved.num_fmt.clone_from(&style.num_fmt);
                            }
                            &resolved
                        } else {
                            &style
                        };
                        if effective != &Style::default() {
                            model.set_cell_style(s, y, x, effective)?
                        }
                    }
                }
                c += w;
            }
            if let Some(&(height, optimal)) = heights.get(attr(row, "style-name"))
                && (populated || !optimal)
            {
                if !populated && h > 256 {
                    runs.push((s, crate::records::Block::from(&area(s, r, 1, h, 1)), height));
                    r += h;
                    continue;
                }
                // IronCalc stores row heights in points. Append in document order, avoiding a linear lookup per row.
                budget -= i64::from(h) * 40;
                if budget < 0 {
                    return Err("ODS · row metadata".into());
                }
                model.workbook.worksheets[index]
                    .rows
                    .extend((r..r + h).map(|r| ironcalc::base::types::Row {
                        r,
                        height,
                        custom_height: !optimal,
                        custom_format: false,
                        s: 0,
                        hidden: false,
                    }));
            }
            r += h;
        }
        layout::Layout::new(&model.workbook.worksheets[index].merged_cells, &[])?.validate()?;
    }
    // Calc inherits the number format of an unstyled direct reference.
    for (s, r, c, row, col) in inherited_masks {
        let source = model.get_style_for_cell(s, row, col)?;
        if source.num_fmt != Style::default().num_fmt {
            let mut style = model.get_style_for_cell(s, r, c)?;
            if metadata.get(&(s, row, col)).is_some_and(|v| v.us_dollar) {
                metadata.entry((s, r, c)).or_default().us_dollar = true;
            }
            style.num_fmt = source.num_fmt;
            model.set_cell_style(s, r, c, &style)?;
        }
    }
    // Replace cached descendants only after reading their individual styles.
    for (sheet, row, col, width, height, expression) in matrices {
        let ws = &model.workbook.worksheets[sheet as usize];
        for y in row..row + height {
            for x in col..col + width {
                if ws
                    .cell(y, x)
                    .is_some_and(|cell| cell.get_formula().is_some())
                {
                    return Err("ODS · overlapping matrix".into());
                }
            }
        }
        model.set_user_array_formula(sheet, row, col, width, height, &expression)?;
    }
    for (s, r, c) in automatic {
        if let Some(cell) = model.workbook.worksheets[s as usize].cell(r, c)
            && let Some(formula) = cell.get_formula()
        {
            metadata.entry((s, r, c)).or_default().auto_formula = Some((cell.get_style(), formula));
        }
    }
    stage("Calculando fórmulas…")?;
    model.set_language("es")?;
    model.set_locale("es")?;
    let mut book = Book::new(UserModel::from_model(model));
    book.ods_font = default_font;
    for (s, shape) in anchored {
        book.settings_mut(s).odf_shapes.push(shape);
    }
    for (s, b) in filtered {
        book.settings_mut(s).odf_filtered.push(b);
    }
    for ((s, r, c), extra) in metadata {
        let key = (r, c);
        book.settings_mut(s).odf_extra.insert(key, extra);
    }
    for (s, b) in visible_notes {
        book.settings_mut(s).odf_visible_notes.push(b);
    }
    for (s, b, height) in runs {
        book.settings_mut(s).odf_heights.push((b, height));
    }
    for (i, sheet) in sheets.iter().enumerate() {
        if attr(*sheet, "print") == "false" {
            book.settings_mut(i as u32).odf_skip_print = true;
        }
        if let Some(page) = pages.page(*sheet) {
            book.settings_mut(i as u32).odf_page = Some(page);
        }
    }
    book.compatibility.push(tr(WARNING));
    book.compatibility.extend(risks(&doc));
    checks::apply(&mut book, &doc, spans)?;
    crate::pivot::odf::load(&mut book, &doc);
    let mut graph_budget = 64 * 1024 * 1024usize;
    let mut remaining = 256usize.saturating_sub(graphs.len());
    for (s, sheet) in sheets.iter().enumerate() {
        let s = s as u32;
        for frame in sheet
            .children()
            .filter(|v| v.has_tag_name("shapes"))
            .flat_map(|v| v.children())
            .filter(|v| v.has_tag_name("frame"))
        {
            let Some(obj) = frame.children().find(|v| v.has_tag_name("object")) else {
                continue;
            };
            let path = attr(obj, "href")
                .trim_start_matches("./")
                .trim_end_matches('/');
            if path.is_empty()
                || path.contains(['/', ':', '\\'])
                || path.contains("..")
                || remaining == 0
            {
                continue;
            }
            remaining -= 1;
            let key = format!("{path}/content.xml");
            let Ok(size) = zip.by_name(&key).map(|f| f.size() as usize) else {
                continue;
            };
            graph_budget = graph_budget.checked_sub(size).ok_or("ODS · charts")?;
            let bytes = part(&mut zip, &key)?;
            if let Ok(xml) = std::str::from_utf8(&bytes)
                && let Some(chart) = graphs::SheetChart::parse(
                    &book,
                    s,
                    frame,
                    xml,
                    object_styles.get(attr(frame, "style-name")).copied(),
                )
            {
                book.settings_mut(s).odf_charts.push(chart);
            }
        }
    }
    let mut live_bars = Vec::new();
    for (s, anchor, path) in graphs {
        if let Ok(bytes) = part(&mut zip, &path) {
            graph_budget = graph_budget
                .checked_sub(bytes.len())
                .ok_or("ODS · charts")?;
            if let Ok(xml) = std::str::from_utf8(&bytes) {
                if let Some(bar) = conditional::bars::import_chart(&book, s, anchor, &path, xml) {
                    live_bars.push((s, bar));
                } else if let Some(g) = graphs::read_chart(&book, s, anchor, xml) {
                    book.settings_mut(s).charts.push(g);
                }
            }
        }
    }
    for (s, table) in sheets.iter().enumerate() {
        conditional::load(
            &mut book,
            s as u32,
            *table,
            &formats,
            &rule_fonts,
            &mut maps,
        )?;
    }
    maps.apply(&mut book)?;
    for (s, (range, rule)) in live_bars {
        book.add_conditional_formatting(s, &range, rule)?;
        book.settings_mut(s).odf_native_bars = true;
    }
    book.refilter();
    book.loaded();
    Ok(book)
}
fn numeric_style(style: &Style) -> &'static str {
    let fmt = style.num_fmt.to_lowercase();
    if fmt == "d-mmm-yy" {
        "ShortDate"
    } else if matches!(fmt.as_str(), "mmm, yy" | "mm-dd") || fmt.contains("yy") && fmt.contains('d')
    {
        if fmt.contains('h') {
            "DateTime"
        } else {
            "Date"
        }
    } else if fmt.contains("h:") || fmt.contains("[h]:") {
        "Time"
    } else if fmt.contains('%') {
        "Percent"
    } else {
        ""
    }
}
fn make_style(index: &str, style: &Style, extra: CellExtra, rules: &str) -> String {
    let align = style.alignment.as_ref().and_then(|a| match a.horizontal {
        HorizontalAlignment::Left => Some("start"),
        HorizontalAlignment::Right => Some("end"),
        HorizontalAlignment::Center => Some("center"),
        _ => None,
    });
    let fixed = if align.is_some() {
        r#" style:text-align-source="fix""#
    } else {
        ""
    };
    let paragraph = align
        .map(|key| format!(r#"<style:paragraph-properties fo:text-align="{key}"/>"#))
        .unwrap_or_default();
    let mut props = String::new();
    if style.font.name != Style::default().font.name
        || style.font.scheme == ironcalc::base::types::FontScheme::None
    {
        props += &format!(r#" fo:font-family="{}""#, esc(&style.font.name));
    }
    if extra.explicit_size || style.font.sz != Style::default().font.sz {
        props += &format!(r#" fo:font-size="{}pt""#, style.font.sz);
    }
    if style.font.b {
        props += " fo:font-weight=\"bold\""
    }
    if style.font.i {
        props += " fo:font-style=\"italic\""
    }
    if style.font.u {
        props += r#" style:text-underline-style="solid""#;
    }
    if style.font.strike {
        props += r#" style:text-line-through-style="solid""#;
    }
    if let Color::Rgb(color) = &style.font.color {
        props += &format!(" fo:color=\"{}\"", esc(color))
    }
    let bg = if let Color::Rgb(color) = &style.fill.color {
        format!(" fo:background-color=\"{}\"", esc(color))
    } else {
        String::new()
    };
    let kind = numeric_style(style);
    let kind = match kind {
        "Time" | "DateTime" => {
            let elapsed = style.num_fmt.starts_with("[h]");
            let precise = style.num_fmt.contains("ss.0");
            match (kind, elapsed, precise) {
                ("DateTime", _, true) => "DateTimeUs",
                ("Time", true, true) => "ElapsedUs",
                ("Time", true, false) => "Elapsed",
                ("Time", false, true) => "TimeUs",
                _ => kind,
            }
        }
        _ => kind,
    };
    let edges = borders::write(&style.border, &extra);
    let rotation = if extra.rotation > 0 {
        format!(r#" style:rotation-angle="{}""#, extra.rotation)
    } else {
        String::new()
    };
    let wrap = if style.alignment.as_ref().is_some_and(|a| a.wrap_text) {
        r#" fo:wrap-option="wrap""#
    } else {
        ""
    };
    let vertical = match style.alignment.as_ref().map(|a| &a.vertical) {
        Some(VerticalAlignment::Center) => r#" style:vertical-align="middle""#,
        Some(VerticalAlignment::Top) => r#" style:vertical-align="top""#,
        _ => "",
    };
    let mut number_style = String::new();
    let data = if let Some(mask) = masks::write(&style.num_fmt) {
        number_style = mask.replace("MASK", &format!("Mask{index}"));
        if extra.thai {
            number_style=number_style.replacen("<number:number-style ",r#"<number:number-style number:language="th" number:country="TH" number:transliteration-format="๑" number:transliteration-language="th" number:transliteration-country="TH" number:transliteration-style="short" "#,1);
        }
        format!(r#" style:data-style-name="Mask{index}""#)
    } else if let Some((code, places)) = money(style) {
        let symbol = if code == "USD" && extra.us_dollar {
            r#"<number:currency-symbol number:language="en" number:country="US">$</number:currency-symbol>"#.to_owned()
        } else {
            format!(
                "<number:currency-symbol>{code}</number:currency-symbol><number:text> </number:text>"
            )
        };
        number_style = format!(
            r#"<number:currency-style style:name="Money{index}">{symbol}<number:number number:decimal-places="{places}" number:min-integer-digits="1" number:grouping="true"/></number:currency-style>"#
        );
        format!(r#" style:data-style-name="Money{index}""#)
    } else if kind.is_empty() {
        String::new()
    } else {
        format!(r#" style:data-style-name="{kind}""#)
    };
    format!(
        r#"{number_style}<style:style style:name="C{index}" style:family="table-cell"{data}><style:table-cell-properties{bg}{fixed}{vertical}{wrap}{rotation}{edges}/>{paragraph}<style:text-properties{props}/>{rules}</style:style>"#
    )
}
pub fn encode(book: &Book) -> Res<Vec<u8>> {
    encode_mode(book, helion_core::styles::strict_odf(), false)
}
pub(crate) fn hybrid(book: &Book) -> Res<Vec<u8>> {
    encode_mode(book, true, false)
}
pub(crate) fn calc_hybrid(book: &Book) -> Res<Vec<u8>> {
    encode_mode(book, true, true)
}
fn encode_mode(book: &Book, strict: bool, calc: bool) -> Res<Vec<u8>> {
    let m = book.get_model();
    let mut body = checks::definitions(book)?;
    let date = r#"<number:year number:style="long"/><number:text>-</number:text><number:month number:style="long"/><number:text>-</number:text><number:day number:style="long"/>"#;
    let time = r#"<number:hours number:style="long"/><number:text>:</number:text><number:minutes number:style="long"/><number:text>:</number:text><number:seconds number:style="long"/>"#;
    let mut styles = format!(
        r#"<number:date-style style:name="ShortDate"><number:day/><number:text>-</number:text><number:month number:textual="true"/><number:text>-</number:text><number:year/></number:date-style><number:date-style style:name="Date">{date}</number:date-style><number:date-style style:name="DateTime">{date}<number:text> </number:text>{time}</number:date-style><number:time-style style:name="Time">{time}</number:time-style><number:percentage-style style:name="Percent"><number:number number:decimal-places="2" number:min-integer-digits="1"/><number:text>%</number:text></number:percentage-style>"#
    );
    let precise = time.replace(
        "<number:seconds ",
        r#"<number:seconds number:decimal-places="6" "#,
    );
    styles += &format!(
        r#"<number:date-style style:name="DateTimeUs">{date}<number:text> </number:text>{precise}</number:date-style><number:time-style style:name="TimeUs">{precise}</number:time-style><number:time-style style:name="Elapsed" number:truncate-on-overflow="false">{time}</number:time-style><number:time-style style:name="ElapsedUs" number:truncate-on-overflow="false">{precise}</number:time-style>"#
    );
    let mut used = HashMap::new();
    let mut defs = String::new();
    let mut objects = vec![];
    let mut widths = HashMap::new();
    let mut names = ranges::names(m);
    let mut row_ids = HashMap::new();
    let mut pages = print::Output::default();
    for (index, sheet) in m.workbook.worksheets.iter().enumerate() {
        let s = index as u32;
        // Calc ignores standard maps on sheets containing native rules.
        // Keep imported continuous bars together with the other rules on
        // that sheet. Explicit portable export always uses standard maps.
        let native = (calc || (!strict && book.settings(s).is_some_and(|v| v.odf_native_bars)))
            && sheet
                .conditional_formatting
                .iter()
                .any(|v| matches!(v.cf_rule, ironcalc::base::cf_types::CfRule::DataBar { .. }));
        let strict = strict && !native;
        let maps = if native {
            None
        } else {
            conditional::maps::export(book, s, &mut defs, strict)
        };
        let snapshot = strict && !book.get_conditional_formatting_list(s)?.is_empty();
        let extras = book
            .settings(s)
            .map(|st| &st.odf_extra)
            .filter(|x| !x.is_empty());
        let mut print = pages.table(
            s,
            book.settings(s).and_then(|v| v.odf_page.as_ref()),
            &mut styles,
        );
        if book.settings(s).is_some_and(|v| v.odf_skip_print) {
            print += r#" table:print="false""#;
        }
        body += &format!("<table:table table:name=\"{}\"{print}>", esc(&sheet.name));
        if let Some(settings) = book.settings(s) {
            let shapes: String = settings
                .odf_charts
                .iter()
                .filter_map(|chart| chart.write(book, &mut objects, &mut styles))
                .collect();
            if !shapes.is_empty() {
                body += &format!("<table:shapes>{shapes}</table:shapes>");
            }
        }
        // ODF requires column declarations before rows, even on a blank sheet.
        let rules = book
            .settings(s)
            .map(|v| v.rules.as_slice())
            .unwrap_or_default();
        let mut frames = graphs::frames(book, s, &mut objects)?;
        shapes::write(book, s, &mut styles, &mut frames);
        if let Some(maps) = &maps {
            for bar in &maps.2 {
                bar.write(&mut styles, &mut objects, &mut frames);
            }
        }
        let mut layout = layout::Layout::new(&sheet.merged_cells, &sheet.comments)?;
        let columns = sheet
            .dimension()
            .max_column
            .max(layout.last)
            .max(frames.keys().map(|p| p.1).max().unwrap_or(1))
            .max(1)
            .max(rules.iter().map(|(b, _)| b.right).max().unwrap_or(1));
        let mut first = 1;
        while first <= columns {
            let width = sheet.get_column_width(first)?;
            let mut end = first + 1;
            while end <= columns && sheet.get_column_width(end)? == width {
                end += 1;
            }
            let points = format!("{:.3}", width * 0.75);
            let id = widths.len();
            let style = widths.entry(points.clone()).or_insert_with(|| {
                styles += &format!(r#"<style:style style:name="Col{id}" style:family="table-column"><style:table-column-properties style:column-width="{points}pt"/></style:style>"#);
                id
            });
            body += &format!(
                r#"<table:table-column table:style-name="Col{style}" table:number-columns-repeated="{}"/>"#,
                end - first
            );
            first = end;
        }
        // Split empty spans only at metadata boundaries, even for whole columns.
        use std::collections::BTreeSet;
        let mut rows = BTreeSet::from([1, 2]);
        layout.rows(&mut rows);
        let mut row_styles = HashMap::new();
        let mut runs = Vec::new();
        if let Some(settings) = book.settings(s) {
            for b in &settings.odf_filtered {
                rows.extend([b.top, b.bottom + 1]);
            }
            for (b, format) in &settings.odf_visible_notes {
                if let Some(note) = layout.notes.get_mut(&(b.top, b.left)) {
                    *note = note.replacen(
                        "<office:annotation>",
                        r#"<office:annotation office:display="true">"#,
                        1,
                    );
                    format.write(note, &mut styles, &format!("Note{s}_{}_{}", b.top, b.left));
                }
            }
            for (b, height) in &settings.odf_heights {
                let id = row_ids.len();
                let style=row_ids.entry((height.to_bits(),true)).or_insert_with(||{
                    styles+=&format!(r#"<style:style style:name="Row{id}" style:family="table-row"><style:table-row-properties style:row-height="{height}pt" style:use-optimal-row-height="false"/></style:style>"#);
                    id
                });
                rows.extend([b.top, b.bottom + 1]);
                runs.push((b, *style));
            }
        }
        for row in &sheet.rows {
            if !row.height.is_finite() || row.height <= 0. {
                continue;
            }
            let id = row_ids.len();
            let key = (row.height.to_bits(), row.custom_height);
            let style=row_ids.entry(key).or_insert_with(||{
                styles+=&format!(r#"<style:style style:name="Row{id}" style:family="table-row"><style:table-row-properties style:row-height="{}pt" style:use-optimal-row-height="{}"/></style:style>"#,row.height,!row.custom_height);
                id
            });
            row_styles.insert(row.r, *style);
            rows.extend([row.r, row.r + 1]);
        }
        for &(r, _) in frames.keys() {
            rows.extend([r, r + 1]);
        }
        for r in sheet.sheet_data.rows() {
            rows.extend([r, r + 1]);
        }
        let mut events = std::collections::BTreeMap::<i32, Vec<(usize, bool)>>::new();
        let mut active = std::collections::BTreeMap::new();
        for (id, (b, _)) in rules.iter().enumerate() {
            events.entry(b.top).or_default().push((id, true));
            events.entry(b.bottom + 1).or_default().push((id, false));
            rows.extend([b.top, b.bottom + 1]);
        }
        let mut rows = rows.into_iter().peekable();
        while let Some(r) = rows.next() {
            let Some(&next) = rows.peek() else { break };
            let visibility = if book.settings(s).is_some_and(|v| {
                let ranges = &v.odf_filtered;
                ranges
                    .get(ranges.partition_point(|b| b.bottom < r))
                    .is_some_and(|b| b.top <= r)
            }) {
                r#" table:visibility="collapse""#
            } else {
                ""
            };
            let row_style = row_styles
                .get(&r)
                .or_else(|| {
                    runs.get(runs.partition_point(|(b, _)| b.bottom < r))
                        .filter(|(b, _)| b.top <= r)
                        .map(|(_, id)| id)
                })
                .map_or_else(String::new, |id| format!(r#" table:style-name="Row{id}""#));
            body += &format!(
                r#"<table:table-row{row_style}{visibility} table:number-rows-repeated="{}">"#,
                next - r
            );
            let mut cells = sheet.sheet_data.cells_in_row(r).into_iter().peekable();
            let mut cuts = BTreeSet::from([1, 2]);
            layout.cuts(r, &mut cuts)?;
            for (&(_, c), _) in frames.range((r, 1)..=(r, COLS)) {
                cuts.extend([c, c + 1]);
            }
            for (c, _) in sheet.sheet_data.cells_in_row(r) {
                cuts.extend([c, c + 1]);
            }
            for &(id, enter) in events.get(&r).into_iter().flatten() {
                let b = rules[id].0;
                if enter {
                    active.insert(b.left, (id, b.right));
                } else if active
                    .get(&b.left)
                    .is_some_and(|&(current, _)| current == id)
                {
                    active.remove(&b.left);
                }
            }
            for (&left, &(_, right)) in &active {
                cuts.extend([left, right + 1]);
            }
            let mut cuts = cuts.into_iter().peekable();
            while let Some(c) = cuts.next() {
                let Some(&end) = cuts.peek() else { break };
                let mut attrs = String::new();
                if let Some((_, &(i, right))) = active.range(..=c).next_back()
                    && c <= right
                {
                    attrs = format!(r#" table:content-validation-name="v{s}_{i}""#);
                }
                let mut frame = layout.notes.get(&(r, c)).cloned().unwrap_or_default();
                frame += frames.get(&(r, c)).map(String::as_str).unwrap_or("");
                let mut tag = "table-cell";
                if let Some(m) = layout.at(r, c) {
                    if (r, c) == (m.row, m.column) {
                        attrs += &format!(
                            r#" table:number-columns-spanned="{}" table:number-rows-spanned="{}""#,
                            m.width, m.height
                        );
                    } else {
                        tag = "covered-table-cell";
                    }
                }
                let Some((_, cell)) = cells.next_if(|(x, _)| *x == c) else {
                    if !frame.is_empty() {
                        body += &format!("<table:{tag}{attrs}>{frame}</table:{tag}>");
                        continue;
                    }
                    body += &format!(
                        r#"<table:{tag}{attrs} table:number-columns-repeated="{}"/>"#,
                        end - c
                    );
                    continue;
                };
                let id = cell.get_style();
                let mapped = maps.as_ref().and_then(|rules| rules.at(c, r));
                let snapshot = snapshot && mapped.is_none();
                let style = if snapshot {
                    // Keep cell values and formulas. Freeze only the appearance of Calc rules
                    // which cannot be written as standard ODF style maps.
                    let ext = m.get_extended_style_for_cell(s, r, c)?;
                    let mut st = ext.style;
                    if let Some(bar) = ext.data_bar {
                        let color = book.resolve_color(if bar.value < bar.axis_position {
                            &bar.negative_color
                        } else {
                            &bar.positive_color
                        });
                        let weight = (bar.value - bar.axis_position).abs().clamp(0., 1.);
                        if let Ok(rgb) = u32::from_str_radix(color.trim_start_matches('#'), 16) {
                            let tint = |shift: u32| {
                                (255. - weight * (255. - ((rgb >> shift) & 255) as f64)).round()
                                    as u8
                            };
                            let bg = format!("#{:02X}{:02X}{:02X}", tint(16), tint(8), tint(0));
                            st.fill.color = Color::from_rgb(&bg)?;
                            st.font.color = Color::from_rgb(crate::styles::contrast(&bg))?;
                        }
                    }
                    st
                } else {
                    m.get_style_for_cell(s, r, c)?
                };
                let extra = extras
                    .and_then(|map| map.get(&(r, c)))
                    .cloned()
                    .unwrap_or_default();

                if !snapshot
                    && mapped.is_none()
                    && extra.auto_formula.is_some_and(|(style, formula)| {
                        id == style && cell.get_formula() == Some(formula)
                    })
                {
                    body += &format!("<table:{tag}{attrs}");
                } else {
                    let extra = CellExtra {
                        auto_formula: None,
                        ..extra
                    };
                    let next = used.len();
                    let id = used
                        .entry((
                            id,
                            extra.clone(),
                            mapped.map(|(top, _)| (s, c, top)),
                            snapshot.then(|| make_style("", &style, extra.clone(), "")),
                        ))
                        .or_insert_with(|| {
                            let key =
                                if !snapshot && extra == CellExtra::default() && mapped.is_none() {
                                    id.to_string()
                                } else {
                                    format!("{id}x{next}")
                                };
                            styles += &make_style(
                                &key,
                                &style,
                                extra,
                                mapped.map_or("", |(_, rules)| rules),
                            );
                            key
                        });
                    body += &format!("<table:{tag}{attrs} table:style-name=\"C{id}\"");
                }
                if let ironcalc::base::types::Cell::ArrayFormula { r: (w, h), .. } = &*cell {
                    body += &format!(
                        r#" table:number-matrix-columns-spanned="{w}" table:number-matrix-rows-spanned="{h}""#
                    );
                }
                if let Some(i) = cell.get_formula() {
                    let (node, _) = m.parsed_formulas[index]
                        .get(i as usize)
                        .ok_or("ODS · formula")?;
                    let expression = to_english_string(
                        node,
                        &CellReferenceRC {
                            sheet: sheet.name.clone(),
                            row: r,
                            column: c,
                        },
                    );
                    let mut of = formula(&expression, true)?;
                    if of.starts_with("of:=@[") && of.ends_with(']') && of.matches('[').count() == 1
                    {
                        of.remove(4);
                    }
                    body += &format!(" table:formula=\"{}\"", esc(&of));
                }
                let value = m.get_cell_value_by_index(s, r, c)?;
                let display = match value {
                    CellValue::None => {
                        body += &format!(">{frame}</table:{tag}>");
                        continue;
                    }
                    CellValue::Number(v) => {
                        let kind = numeric_style(&style);
                        if let Some((code, _)) = money(&style) {
                            body += &format!(
                                r#" office:value-type="currency" office:currency="{code}" office:value="{v}""#
                            );
                        } else if kind == "Time"
                            || (matches!(kind, "Date" | "DateTime" | "ShortDate") && v >= 1.)
                        {
                            body += &temporal_value(kind, v)?;
                        } else {
                            let ty = if kind == "Percent" {
                                "percentage"
                            } else {
                                "float"
                            };
                            body += &format!(r#" office:value-type="{ty}" office:value="{v}""#)
                        }
                        value_display(book, s, r, c)
                    }
                    CellValue::Boolean(v) => {
                        body +=
                            &format!(r#" office:value-type="boolean" office:boolean-value="{v}""#);
                        v.to_string()
                    }
                    CellValue::String(v) => {
                        use ironcalc::base::types::{Cell, FormulaValue, SpillValue};
                        body += " office:value-type=\"string\"";
                        // Never translate a literal that merely looks like an error.
                        match &*cell {
                            Cell::CellFormula {
                                v: FormulaValue::Error { ei, .. },
                                ..
                            }
                            | Cell::ArrayFormula {
                                v: FormulaValue::Error { ei, .. },
                                ..
                            }
                            | Cell::SpillCell {
                                v: SpillValue::Error(ei),
                                ..
                            } => {
                                body += r#" office:string-value="""#;
                                ei.to_string()
                            }
                            _ => {
                                // Use the current evaluated value, never the stale input cache.
                                if cell.get_formula().is_some() && !v.contains(['\n', '\r', '\t']) {
                                    body += &format!(r#" office:string-value="{}""#, esc(&v));
                                }
                                v
                            }
                        }
                    }
                };
                body += &format!(">{frame}<text:p>{}</text:p></table:{tag}>", text(&display));
            }
            body += "</table:table-row>"
        }
        if let Some(n) = names.remove(&Some(s)) {
            body += &n;
        }
        if let Some(m) = &maps
            && !m.1.is_empty()
        {
            body += &conditional::write_selected(book, s, &mut defs, Some(&m.1))?;
        }
        if !strict && maps.is_none() {
            body += &conditional::write(book, s, &mut defs)?;
        }
        body += "</table:table>";
    }
    if let Some(n) = names.remove(&None) {
        body += &n;
    }
    body += &crate::pivot::odf::write(book);
    package(
        "spreadsheet",
        content("spreadsheet", &styles, &body),
        &conditional::styles(defs, pages.xml(), book.ods_font.as_ref()),
        &objects
            .iter()
            .map(|(name, xml)| (name.clone(), xml.as_bytes()))
            .collect::<Vec<_>>(),
    )
}
fn value_display(book: &Book, s: u32, r: i32, c: i32) -> String {
    value(book, s, r, c)
}

#[test]
fn format_exchange() {
    let mut m = Model::new_empty("Libro", "en", "UTC", "en").unwrap();
    m.rename_sheet_by_index(0, "Datos 1").unwrap();
    m.add_sheet("Resumen").unwrap();
    m.update_cell_with_number(0, 1, 1, 2.5).unwrap();
    m.update_cell_with_number(0, 2, 1, 7.).unwrap();
    m.update_cell_with_text(0, 2, 3, "Área  & datos").unwrap();
    m.update_cell_with_bool(0, 2, 4, true).unwrap();
    m.update_cell_with_formula(1, 3, 2, "=SUM('Datos 1'!A1:A2)+1.5".into())
        .unwrap();
    for (c, v, fmt) in [
        (1, 45292.5, "yyyy-mm-dd hh:mm:ss"),
        (2, 0.5, "hh:mm:ss"),
        (3, 0.25, "0.00%"),
    ] {
        m.update_cell_with_number(0, 4, c, v).unwrap();
        m.set_cell_style(
            0,
            4,
            c,
            &Style {
                num_fmt: fmt.into(),
                ..Default::default()
            },
        )
        .unwrap();
    }
    m.evaluate();
    let bytes = encode(&Book::new(UserModel::from_model(m))).unwrap();
    let check = |data: &[u8]| {
        let book = read(data, &|_| Ok(())).unwrap();
        assert_eq!(value(&book, 0, 2, 3), "Área  & datos");
        assert_eq!(value(&book, 1, 3, 2), "11");
        for (c, expected) in [(1, 45292.5), (2, 0.5), (3, 0.25)] {
            assert!(
                matches!(book.get_model().get_cell_value_by_index(0,4,c).unwrap(),CellValue::Number(v) if (v-expected).abs()<1e-8)
            );
        }
    };
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("test.ods"), &bytes).unwrap();
        for name in ["external/test.ods", "external/test.ots"] {
            let external = dir.join(name);
            if external.exists() {
                check(&std::fs::read(external).unwrap())
            }
        }
    }
    check(&bytes);
    assert_eq!(
        formula(r#"=IF(A1,"A1,B2",0)"#, true).unwrap(),
        r#"of:=IF([.A1];"A1,B2";0)"#
    );
}

#[test]
fn styled_blanks_and_boolean_literals() {
    let styles = r##"<style:style style:name="accent" style:family="table-cell"><style:table-cell-properties fo:background-color="#123456"/></style:style>"##;
    let body = r#"<table:table table:name="Datos"><table:table-row>
      <table:table-cell table:style-name="accent" table:number-columns-repeated="2"/>
      <table:table-cell office:value-type="boolean" office:boolean-value="1"/>
      <table:table-cell office:value-type="boolean" office:boolean-value="0"/>
      <table:table-cell office:value-type="boolean" office:boolean-value="8"><text:p>TRUE</text:p></table:table-cell>
    </table:table-row></table:table>"#;
    let bytes = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let book = read(&bytes, &|_| Ok(())).unwrap();
    let copy = read(&encode(&book).unwrap(), &|_| Ok(())).unwrap();
    for b in [&book, &copy] {
        let m = b.get_model();
        for c in [1, 2] {
            assert!(matches!(
                m.get_cell_value_by_index(0, 1, c).unwrap(),
                CellValue::None
            ));
            assert_eq!(
                m.get_style_for_cell(0, 1, c).unwrap().fill.color,
                Color::from_rgb("#123456").unwrap()
            );
        }
        for (c, expected) in [(3, true), (4, false), (5, true)] {
            assert!(
                matches!(m.get_cell_value_by_index(0,1,c).unwrap(), CellValue::Boolean(v) if v==expected)
            );
        }
    }
}

#[test]
fn repeated_relative_and_fixed_references() {
    let body = r#"<table:table table:name="Data">
    <table:table-row><table:table-cell office:value-type="float" office:value="2"/><table:table-cell office:value-type="float" office:value="3"/><table:table-cell office:value-type="float" office:value="5"/></table:table-row>
    <table:table-row table:number-rows-repeated="2"><table:table-cell office:value-type="float" office:value="10"/><table:table-cell table:number-columns-repeated="2" table:formula="of:=[.$A2]+[.B$1]+[.$A$1]+[.B1]" office:value-type="float" office:value="0"/></table:table-row>
    </table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(
            std::path::Path::new(&dir).join("expanded.ods"),
            encode(&b).unwrap(),
        )
        .unwrap();
    }
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        for (r, c, n) in [(2, 2, "18"), (2, 3, "22"), (3, 2, "33"), (3, 3, "39")] {
            assert_eq!(value(book, 0, r, c), n);
        }
    }
}

#[test]
fn inherited_cell_colors_and_overrides() {
    let shared = r##"<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"><office:styles>
 <style:style style:name="Base" style:family="table-cell"><style:table-cell-properties fo:background-color="#123456"/><style:text-properties fo:font-weight="bold" fo:color="#abcdef"/></style:style>
 </office:styles></office:document-styles>"##;
    let local = r#"<style:style style:name="Child" style:family="table-cell" style:parent-style-name="Middle"><style:text-properties fo:font-weight="normal"/></style:style>
 <style:style style:name="Middle" style:family="table-cell" style:parent-style-name="Base"><style:text-properties fo:font-style="italic" style:text-underline-style="solid" style:text-line-through-style="solid"/></style:style>"#;
    let body = r#"<table:table table:name="Data"><table:table-row><table:table-cell table:style-name="Child" office:value-type="float" office:value="1"/></table:table-row></table:table>"#;
    let data = package(
        "spreadsheet",
        content("spreadsheet", local, body),
        shared,
        &[],
    )
    .unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        let style = book.get_model().get_style_for_cell(0, 1, 1).unwrap();
        assert_eq!(style.fill.color, Color::from_rgb("#123456").unwrap());
        assert_eq!(style.font.color, Color::from_rgb("#abcdef").unwrap());
        assert!(style.font.i && !style.font.b && style.font.u && style.font.strike);
    }
}

#[test]
fn columns_before_rows_even_when_empty() {
    let mut m = Model::new_empty("Libro", "en", "UTC", "en").unwrap();
    m.add_sheet("Empty").unwrap();
    m.update_cell_with_number(0, 1, 7, 2.).unwrap();
    let bytes = encode(&Book::new(UserModel::from_model(m))).unwrap();
    let (_, xml) = unpack(&bytes, "spreadsheet").unwrap();
    let doc = Document::parse(&xml).unwrap();
    let counts = doc
        .descendants()
        .filter(|n| n.has_tag_name("table"))
        .map(|t| {
            let first = t.children().find(|n| n.is_element()).unwrap();
            assert!(first.has_tag_name("table-column"));
            attr(first, "number-columns-repeated").to_string()
        })
        .collect::<Vec<_>>();
    assert_eq!(counts, ["7", "1"]);
}

#[test]
fn literal_arrays() {
    let of = r#"of:=IF(1;SUM({1;2|3;4});"A1;|{}")"#;
    let xl = r#"=IF(1,SUM({1,2;3,4}),"A1;|{}")"#;
    assert_eq!(formula(of, false).unwrap(), xl);
    assert_eq!(formula(xl, true).unwrap(), of);
    for invalid in ["of:={1;2", "of:=1|2", "of:={{1}}"] {
        assert!(formula(invalid, false).is_err());
    }
    let body = r#"<table:table table:name="Data"><table:table-column table:number-columns-repeated="2"/><table:table-row>
    <table:table-cell table:formula="of:=SUM({1;2|3;4})" office:value-type="float" office:value="999"/>
    <table:table-cell table:formula="of:=INDEX({1;2|3;4};2;1)" office:value-type="float" office:value="999"/>
    </table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let bytes = encode(&b).unwrap();
    let (_, xml) = unpack(&bytes, "spreadsheet").unwrap();
    assert!(xml.contains("SUM({1;2|3;4})"), "{xml}");
    let copy = read(&bytes, &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        assert_eq!(value(book, 0, 1, 1), "10");
        assert_eq!(value(book, 0, 1, 2), "3");
    }
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&dir).join("arrays.ods"), bytes).unwrap();
    }
}

#[test]
fn offsets_and_elapsed_time() {
    assert_eq!(
        date("2026-05-01T10:30:00+02:00"),
        date("2026-05-01T08:30:00Z")
    );
    assert_eq!(
        date("2024-03-01T00:30:00+02:00").unwrap(),
        date("2024-02-29T22:30:00").unwrap()
    );
    assert_eq!(
        date("2025-12-31T23:30:00-02:00").unwrap(),
        date("2026-01-01T01:30:00").unwrap()
    );
    for bad in [
        "2026-02-29",
        "2026-01-01T25:00:00",
        "2026-01-01T10:00:00+24:00",
    ] {
        assert!(date(bad).is_err());
    }
    assert!(temporal_value("Date", 60.).is_err());
    for bad in ["P", "PT", "P2DT"] {
        assert!(duration(bad).is_err());
    }
    assert_eq!(duration("P2D").unwrap(), 2.);
    assert!(
        temporal_value("Time", duration("-P1DT2H3M4.125S").unwrap())
            .unwrap()
            .contains("-PT26H3M4.125S")
    );
}

#[test]
fn temporal_roundtrip() {
    let body = r#"<table:table table:name="Data"><table:table-column table:number-columns-repeated="4"/><table:table-row>
    <table:table-cell office:value-type="date" office:date-value="2026-05-01T10:30:00+02:00"/>
    <table:table-cell office:value-type="time" office:time-value="PT1H2M3.75S"/>
    <table:table-cell office:value-type="date" office:date-value="2024-03-01T00:30:01.125+02:00"/>
    <table:table-cell office:value-type="time" office:time-value="-P1DT2H3M4.125S"/>
    </table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let bytes = encode(&b).unwrap();
    let (_, xml) = unpack(&bytes, "spreadsheet").unwrap();
    for key in [
        "2026-05-01T08:30:00",
        "PT1H2M3.75S",
        "2024-02-29T22:30:01.125",
        "-PT26H3M4.125S",
    ] {
        assert!(xml.contains(key), "{key}: {xml}");
    }
    let copy = read(&bytes, &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        assert_eq!(value(book, 0, 1, 1), "2026-05-01 08:30:00");
        assert_eq!(value(book, 0, 1, 2), "01:02:03,750000");
        assert_eq!(value(book, 0, 1, 3), "2024-02-29 22:30:01,125000");
        assert_eq!(value(book, 0, 1, 4), "-26:03:04,125000");
    }
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&dir).join("temporal.ods"), bytes).unwrap();
    }
}

#[test]
fn monetary_values_stay_numeric() {
    let body = r#"<table:table table:name="Data"><table:table-column table:number-columns-repeated="5"/><table:table-row>
    <table:table-cell office:value-type="currency" office:currency="EUR" office:value="125.67"/>
    <table:table-cell office:value-type="currency" office:currency="CLP" office:value="8750"/>
    <table:table-cell office:value-type="currency" office:currency="KWD" office:value="-0.123"/>
    <table:table-cell office:value-type="currency" office:currency="EUR" office:value="0" table:formula="of:=[.A1]*2"/>
    <table:table-cell office:value-type="float" office:value="0.123456789012345"/>
    </table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let bytes = encode(&b).unwrap();
    let (_, xml) = unpack(&bytes, "spreadsheet").unwrap();
    assert_eq!(xml.matches("office:currency=").count(), 4);
    assert_eq!(xml.matches("office:currency=\"EUR\"").count(), 2);
    let copy = read(&bytes, &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        for (c, n) in [
            (1, 125.67),
            (2, 8750.),
            (3, -0.123),
            (4, 251.34),
            (5, 0.123456789012345),
        ] {
            assert!(
                matches!(book.get_model().get_cell_value_by_index(0,1,c).unwrap(),CellValue::Number(v) if v==n)
            );
        }
        for (c, code) in [(1, "EUR"), (2, "CLP"), (3, "KWD"), (4, "EUR")] {
            assert!(
                value(book, 0, 1, c).contains(code),
                "{}",
                value(book, 0, 1, c)
            );
        }
    }
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&dir).join("money.ods"), bytes).unwrap();
    }
}

#[test]
#[ignore = "requires Calc re-exports in HELION_INTEROP/external"]
fn external_odf_precision() {
    let dir = std::env::var_os("HELION_INTEROP").expect("set HELION_INTEROP");
    let dir = std::path::Path::new(&dir);
    for (name, expected) in [
        ("matrix", vec![10.]),
        ("time", vec![date("2026-05-01T08:30:00").unwrap()]),
        ("precision", vec![3723.75 / 86400.]),
        ("functions", vec![2., 4., 7., 6.]),
        ("input", vec![2., 125.67, 2.]),
        ("arrays", vec![10., 3.]),
        (
            "temporal",
            vec![
                date("2026-05-01T08:30:00").unwrap(),
                3723.75 / 86400.,
                date("2024-02-29T22:30:01.125").unwrap(),
                -93784.125 / 86400.,
            ],
        ),
        (
            "money",
            vec![125.67, 8750., -0.123, 251.34, 0.123456789012345],
        ),
    ] {
        let path = dir.join(format!("external/{name}.ods"));
        if !path.is_file() {
            assert!(
                !matches!(name, "arrays" | "temporal" | "money"),
                "missing {}",
                path.display()
            );
            continue;
        }
        let book = read(&std::fs::read(&path).unwrap(), &|_| Ok(()))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let bytes = encode(&book).unwrap();
        if name == "input" {
            assert!(
                unpack(&bytes, "spreadsheet")
                    .unwrap()
                    .1
                    .contains("office:currency=\"EUR\"")
            );
        }
        let copy = read(&bytes, &|_| Ok(())).unwrap();
        for b in [&book, &copy] {
            for (i, x) in expected.iter().enumerate() {
                let v = b
                    .get_model()
                    .get_cell_value_by_index(0, 1, i as i32 + 1)
                    .unwrap();
                assert!(
                    matches!(v, CellValue::Number(n) if (n-x).abs()<=1e-11),
                    "{name} column {i}: expected {x}, got {}",
                    value(b, 0, 1, i as i32 + 1)
                );
            }
        }
    }
}

#[test]
#[ignore = "requires a local OpenDocument corpus"]
fn audit_odf_corpus() {
    let input = std::path::PathBuf::from(std::env::var_os("HELION_CORPUS").unwrap());
    let out = std::path::PathBuf::from(std::env::var_os("HELION_RESULTS").unwrap());
    assert_ne!(input.canonicalize().unwrap(), out.canonicalize().unwrap());
    let mut count = 0;
    for entry in std::fs::read_dir(input).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|v| v.to_str()) != Some("ods") {
            continue;
        }
        if let Some(dir) = std::env::var_os("HELION_LIBREOFFICE") {
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                calc_hybrid(&read(&std::fs::read(&path).unwrap(), &|_| Ok(())).unwrap()).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_HYBRID") {
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                hybrid(&read(&std::fs::read(&path).unwrap(), &|_| Ok(())).unwrap()).unwrap(),
            )
            .unwrap();
        }
        let result = (|| -> std::result::Result<Vec<u8>, String> {
            encode(&read(&std::fs::read(&path).map_err(err)?, &|_| Ok(()))?)
        })();
        let data = result.unwrap_or_else(|e| panic!("{} {e}", path.display()));
        use std::io::Write as _;
        std::fs::File::create_new(out.join(path.file_name().unwrap()))
            .unwrap()
            .write_all(&data)
            .unwrap();
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn repeated_cells_use_column_then_row_then_cell_defaults() {
    let local = r##"<style:style style:name="Blue" style:family="table-cell"><style:table-cell-properties fo:background-color="#123456"/></style:style>
    <style:style style:name="Bold" style:family="table-cell"><style:text-properties fo:font-weight="bold"/></style:style>"##;
    let body = r#"<table:table table:name="Data">
    <table:table-column table:default-cell-style-name="Blue"/><table:table-column table:default-cell-style-name="Bold"/>
    <table:table-row><table:table-cell table:number-columns-repeated="2" office:value-type="float" office:value="2"/></table:table-row>
    <table:table-row table:default-cell-style-name="Bold"><table:table-cell office:value-type="float" office:value="3"/><table:table-cell table:style-name="Blue" office:value-type="float" office:value="4"/></table:table-row>
    <table:table-row table:number-rows-repeated="257"><table:table-cell table:number-columns-repeated="2"/></table:table-row>
    <table:table-row><table:table-cell table:style-name="Default"/></table:table-row>
    </table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", local, body), "", &[]).unwrap();
    let book = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&book).unwrap(), &|_| Ok(())).unwrap();
    for b in [&book, &copy] {
        let m = b.get_model();
        assert_eq!(
            m.get_style_for_cell(0, 260, 1).unwrap().fill,
            Style::default().fill
        );
        for (r, c) in [(1, 1), (2, 2), (3, 1), (259, 1)] {
            let style = m.get_style_for_cell(0, r, c).unwrap();
            assert_eq!(style.fill.color, Color::from_rgb("#123456").unwrap());
            assert!(!style.font.b);
            assert!(m.get_style_for_cell(0, r, 3 - c).unwrap().font.b);
        }
    }
}

#[test]
fn abbreviated_date_in_column_survives_export() {
    let local = r#"<number:date-style style:name="N"><number:day/><number:text>-</number:text><number:month number:textual="true"/><number:text>-</number:text><number:year/></number:date-style><style:style style:name="DateCell" style:family="table-cell" style:data-style-name="N"/>"#;
    let body = r#"<table:table table:name="Data"><table:table-column table:default-cell-style-name="DateCell"/><table:table-row><table:table-cell office:value-type="date" office:date-value="2011-02-01"/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", local, body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    for book in [&b, &copy] {
        assert_eq!(
            book.get_model()
                .get_style_for_cell(0, 1, 1)
                .unwrap()
                .num_fmt,
            "d-mmm-yy"
        );
    }
}

#[test]
fn row_heights_and_fixed_number_alignment() {
    let styles = r#"<style:style style:name="row" style:family="table-row"><style:table-row-properties style:row-height="0.25in"/></style:style><style:style style:name="cell" style:family="table-cell"><style:table-cell-properties fo:wrap-option="wrap" style:text-align-source="fix"/><style:paragraph-properties fo:text-align="start"/><style:text-properties fo:font-family="Calibri" fo:font-size="11pt"/></style:style>"#;
    let body = r#"<table:table table:name="A"><table:table-row table:style-name="row" table:number-rows-repeated="2"><table:table-cell table:style-name="cell" office:value-type="float" office:value="10"/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    let m = copy.get_model();
    let st = m.get_style_for_cell(0, 2, 1).unwrap();
    assert_eq!(st.font.name, "Calibri");
    assert_eq!(st.font.sz, 11);
    assert!(st.alignment.as_ref().unwrap().wrap_text);
    assert_eq!(st.alignment.unwrap().horizontal, HorizontalAlignment::Left);
    assert_eq!(m.workbook.worksheets[0].rows[1].height, 18.);
}

#[test]
fn sparse_fixed_heights_survive_edit() {
    let styles = r#"<style:style style:name="Tall" style:family="table-row"><style:table-row-properties style:row-height="32pt" style:use-optimal-row-height="false"/></style:style>"#;
    let body = r#"<table:table table:name="Data"><table:table-row table:style-name="Tall" table:number-rows-repeated="1048576"><table:table-cell/></table:table-row></table:table>"#;
    let bytes = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let mut b = read(&bytes, &|_| Ok(())).unwrap();
    assert!(b.get_model().workbook.worksheets[0].rows.len() < 5);
    b.set_user_input(0, 512, 1, "abc").unwrap();
    let data = encode(&b).unwrap();
    assert!(data.len() < 100000);
    let copy = read(&data, &|_| Ok(())).unwrap();
    for i in [1, 512, 513, 1048576] {
        assert_eq!(copy.get_row_height(0, i).unwrap(), 50.);
    }
}

#[test]
fn filtered_rows_and_visible_comments_after_edit() {
    let body = r#"<table:table table:name="Data" table:print="false">
    <table:table-row><table:table-cell office:value-type="string"><text:p>Label</text:p></table:table-cell></table:table-row>
    <table:table-row table:visibility="filter" table:number-rows-repeated="2"><table:table-cell/></table:table-row>
    <table:table-row><table:table-cell><office:annotation office:display="true" svg:x="2cm" draw:caption-point-x="-1mm"><text:p>Note</text:p></office:annotation></table:table-cell></table:table-row></table:table>"#;
    let bytes = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let mut b = read(&bytes, &|_| Ok(())).unwrap();
    b.set_user_input(0, 1, 1, "Edited").unwrap();
    let mut copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    assert_eq!(copy.hidden, std::collections::BTreeSet::from([2, 3]));
    let settings = copy.settings(0).unwrap();
    assert!(settings.odf_skip_print);
    assert_eq!(settings.odf_visible_notes[0].0.top, 4);
    assert_eq!(
        settings.odf_visible_notes,
        b.settings(0).unwrap().odf_visible_notes
    );
    copy.settings_mut(0).odf_filtered.clear();
    copy.refilter();
    assert!(copy.hidden.is_empty());
}

#[test]
fn ods_fixed_arrays_recalculate_after_edit() {
    let body = r#"<table:table table:name="Data">
    <table:table-row><table:table-cell office:value-type="float" office:value="3"/>
    <table:table-cell table:formula="of:=COM.MICROSOFT.SORT([.A1:.A2])" table:number-matrix-columns-spanned="1" table:number-matrix-rows-spanned="2" office:value-type="float" office:value="99"/>
    <table:table-cell table:formula="of:=[.A1:.A2]"/></table:table-row>
    <table:table-row><table:table-cell office:value-type="float" office:value="1"/>
    <table:table-cell office:value-type="float" office:value="99"/>
    <table:table-cell table:formula="of:=[.A1:.A2]"/></table:table-row></table:table>"#;
    let bytes = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let mut b = read(&bytes, &|_| Ok(())).unwrap();
    let check = |book: &Book, r, c, expected| {
        assert!(
            matches!(book.get_model().get_cell_value_by_index(0,r,c).unwrap(),CellValue::Number(v) if v==expected)
        )
    };
    check(&b, 1, 2, 1.);
    check(&b, 2, 2, 3.);
    check(&b, 1, 3, 3.);
    check(&b, 2, 3, 1.);
    b.set_user_input(0, 2, 1, "7").unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    check(&copy, 1, 2, 3.);
    check(&copy, 2, 2, 7.);
    check(&copy, 2, 3, 7.);
    assert_eq!(
        formula(r#"of:="COM.MICROSOFT.SORT(""x"")""#, false).unwrap(),
        r#"="COM.MICROSOFT.SORT(""x"")""#
    );
    let bad = body.replace("rows-spanned=\"2\"", "rows-spanned=\"1048577\"");
    let bytes = package("spreadsheet", content("spreadsheet", "", &bad), "", &[]).unwrap();
    assert!(read(&bytes, &|_| Ok(())).is_err());
}

#[test]
fn positive_rounding_mode_does_not_change_negative_calls() {
    assert_eq!(
        formula("of:=FLOOR(20.2345;2;1)", false).unwrap(),
        "=FLOOR(20.2345,2)"
    );
    assert_eq!(
        formula("of:=CEILING(-12;2;1)", false).unwrap(),
        "=CEILING(-12,2,1)"
    );
}

#[test]
fn rotated_and_localized_numbers_stay_distinct() {
    let styles = r#"<number:number-style style:name="Thai" number:transliteration-format="๑" number:transliteration-language="th"><number:number number:decimal-places="2" number:min-integer-digits="1"/></number:number-style>
    <style:style style:name="Local" style:family="table-cell" style:data-style-name="Thai"><style:table-cell-properties style:rotation-angle="90"/></style:style>"#;
    let body = r#"<table:table table:name="A"><table:table-row><table:table-cell table:style-name="Local" office:value-type="float" office:value="1"/><table:table-cell office:value-type="float" office:value="1"/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    let map = &copy.settings(0).unwrap().odf_extra;
    assert_eq!(map.len(), 1);
    assert_eq!(
        map[&(1, 1)],
        CellExtra {
            rotation: 90,
            thai: true,
            explicit_size: false,
            us_dollar: false,
            auto_formula: None,
            edges: None
        }
    );
}

#[test]
fn explicit_default_font_in_column() {
    let styles = r#"<style:style style:name="Size" style:family="table-cell"><style:text-properties fo:font-size="12pt"/></style:style>"#;
    let body = r#"<table:table table:name="A"><table:table-column table:default-cell-style-name="Size"/><table:table-row><table:table-cell office:value-type="string"><text:p>Example</text:p></table:table-cell></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    assert!(copy.settings(0).unwrap().odf_extra[&(1, 1)].explicit_size);
}

#[test]
fn dollar_symbol_does_not_change_currency() {
    let mut style = Style::default();
    style.num_fmt = currency_mask("USD");
    let extra = CellExtra {
        us_dollar: true,
        ..Default::default()
    };
    assert!(make_style("1", &style, extra.clone(), "").contains(">$</number:currency-symbol>"));
    style.num_fmt = currency_mask("CAD");
    assert!(make_style("1", &style, extra, "").contains(">CAD</number:currency-symbol>"));
}

#[test]
fn implicit_reference_format_yields_to_edits() {
    let xml = r#"<table:table table:name="Data"><table:table-row><table:table-cell office:value-type="percentage" office:value="1"/><table:table-cell table:formula="of:=[.A1]" office:value-type="percentage" office:value="1"/><table:table-cell table:formula="of:=NOW()" office:value-type="date" office:date-value="2025-01-01T12:00:00"/></table:table-row></table:table>"#;
    let input = package("spreadsheet", content("spreadsheet", "", xml), "", &[]).unwrap();
    let mut b = read(&input, &|_| Ok(())).unwrap();
    let snapshot = |b: &Book| unpack(&encode(b).unwrap(), "spreadsheet").unwrap().1;
    let saved = snapshot(&b);
    assert!(saved.contains(r#"<table:table-cell table:formula="of:=[.A1]""#));
    assert!(saved.contains(r#"<table:table-cell table:formula="of:=NOW()""#));
    b.update_range_style(&area(0, 1, 2, 1, 1), "num_fmt", "0.000%")
        .unwrap();
    assert!(!snapshot(&b).contains(r#"<table:table-cell table:formula="of:=[.A1]""#));
    b.set_user_input(0, 1, 2, "123").unwrap();
    let edited = snapshot(&b);
    assert!(!edited.contains("of:=[.A1]"));
}

// Calc resolves the default cell face through styles.xml, including print bands.
#[derive(Debug, PartialEq)]
pub(crate) struct DefaultFont {
    named_family: Option<String>,
    family: String,
    generic: String,
    pitch: String,
    size: Option<f64>,
}
impl DefaultFont {
    fn read(doc: &Document) -> Option<Self> {
        let style = doc
            .descendants()
            .find(|n| n.has_tag_name("default-style") && attr(*n, "family") == "table-cell")?;
        let props = style
            .children()
            .find(|n| n.has_tag_name("text-properties"))?;
        let name = attr(props, "font-name");
        let face = doc
            .descendants()
            .find(|n| n.has_tag_name("font-face") && attr(*n, "name") == name && !name.is_empty());
        let get = |key| face.map_or("", |n| attr(n, key));
        let family = [get("font-family"), attr(props, "font-family"), name]
            .into_iter()
            .map(|s| s.trim().trim_matches(['\'', '"']))
            .find(|s| !s.is_empty() && s.len() <= 255)?;
        let generic = get("font-family-generic");
        let pitch = get("font-pitch");
        Some(Self {
            // Calc print bands can use the named Default override.
            named_family: doc
                .descendants()
                .find(|n| {
                    n.has_tag_name("style")
                        && attr(*n, "family") == "table-cell"
                        && attr(*n, "name") == "Default"
                })
                .and_then(|n| n.children().find(|v| v.has_tag_name("text-properties")))
                .map(|t| attr(t, "font-family"))
                .filter(|v| !v.is_empty() && v.len() <= 255)
                .map(str::to_owned),
            family: family.into(),
            generic: if matches!(
                generic,
                "roman" | "swiss" | "modern" | "decorative" | "script" | "system"
            ) {
                generic
            } else {
                ""
            }
            .into(),
            pitch: if matches!(pitch, "fixed" | "variable") {
                pitch
            } else {
                ""
            }
            .into(),
            size: layout::points(attr(props, "font-size")).filter(|n| (1.0..=409.).contains(n)),
        })
    }
    fn xml(&self) -> (String, String) {
        let named=self.named_family.as_ref().map(|f|format!(r#"<style:style style:name="Default" style:family="table-cell"><style:text-properties fo:font-family="{}"/></style:style>"#,esc(f))).unwrap_or_default();
        let mut fields = String::new();
        for (key, value) in [
            ("font-family-generic", &self.generic),
            ("font-pitch", &self.pitch),
        ] {
            if !value.is_empty() {
                fields += &format!(r#" style:{key}="{}""#, esc(value));
            }
        }
        let size = self
            .size
            .map(|n| format!(r#" fo:font-size="{n}pt""#))
            .unwrap_or_default();
        (
            format!(
                r#"<office:font-face-decls xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"><style:font-face style:name="HelionDefault" svg:font-family="&apos;{}&apos;"{fields}/></office:font-face-decls>"#,
                esc(&self.family)
            ),
            format!(
                r#"<style:default-style style:family="table-cell"><style:text-properties style:font-name="HelionDefault"{size}/></style:default-style>{named}"#
            ),
        )
    }
}
#[test]
fn default_font_alias_round_trip() {
    let xml=Document::parse(r#"<doc><font-face name="A" font-family="'A &amp; B'" font-family-generic="swiss"/><default-style family="table-cell"><text-properties font-name="A" font-size="12pt"/></default-style><style family="table-cell" name="Default"><text-properties font-family="Carlito"/></style></doc>"#).unwrap();
    let mut b = orders().unwrap();
    b.ods_font = DefaultFont::read(&xml);
    assert_eq!(b.ods_font.as_ref().unwrap().family, "A & B");
    assert_eq!(
        b.ods_font.as_ref().unwrap().named_family.as_deref(),
        Some("Carlito")
    );
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    assert_eq!(b.ods_font, copy.ods_font);
}

#[test]
fn ods_font_aliases_are_not_literal_family_names() {
    let styles = r#"<style:font-face style:name="Sans1" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" svg:font-family="'Liberation Sans'"/><style:style style:name="A" style:family="table-cell"><style:text-properties style:font-name="Sans1"/></style:style><style:style style:name="B" style:family="table-cell"><style:text-properties fo:font-family="Sans1"/></style:style>"#;
    let body = r#"<table:table table:name="A"><table:table-row><table:table-cell table:style-name="A" office:value-type="float" office:value="1"/><table:table-cell table:style-name="B" office:value-type="float" office:value="2"/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let book = read(&data, &|_| Ok(())).unwrap();
    let copy = read(&encode(&book).unwrap(), &|_| Ok(())).unwrap();
    for b in [&book, &copy] {
        assert_eq!(
            b.get_model().get_style_for_cell(0, 1, 1).unwrap().font.name,
            "Liberation Sans"
        );
        assert_eq!(
            b.get_model().get_style_for_cell(0, 1, 2).unwrap().font.name,
            "Sans1"
        );
    }
}

#[test]
fn split_trailing_rows_do_not_expand_column_defaults() {
    let local = r#"<style:style style:name="Bold" style:family="table-cell"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let body = r#"<table:table table:name="Data"><table:table-column table:default-cell-style-name="Bold"/>
    <table:table-row><table:table-cell office:value-type="float" office:value="1"/></table:table-row>
    <table:table-row table:number-rows-repeated="1048574"><table:table-cell/></table:table-row>
    <table:table-row><table:table-cell/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", local, body), "", &[]).unwrap();
    let b = read(&data, &|_| Ok(())).unwrap();
    assert!(b.get_model().get_style_for_cell(0, 1, 1).unwrap().font.b);
    assert!(encode(&b).unwrap().len() < 100_000);
}

#[test]
fn typed_formula_cache_tracks_edits() {
    let styles = r#"<number:text-style style:name="txt"><number:text-content/></number:text-style><style:style style:family="table-cell" style:name="T" style:data-style-name="txt"/>"#;
    let body = r#"<table:table table:name="Sheet1"><table:table-row><table:table-cell table:style-name="T" office:value-type="float" office:value="9"/><table:table-cell table:formula="of:=[.A1]" office:value-type="float" office:value="72"/><table:table-cell table:formula="of:=&quot;x&quot;&amp;[.A1]" office:value-type="string" office:string-value="stale"/></table:table-row></table:table>"#;
    let data = package("spreadsheet", content("spreadsheet", styles, body), "", &[]).unwrap();
    let mut b = read(&data, &|_| Ok(())).unwrap();
    for val in [9, 13] {
        if val == 13 {
            b.set_user_input(0, 1, 1, "13").unwrap();
            b.update_range_style(&area(0, 1, 1, 1, 1), "num_fmt", "General")
                .unwrap();
        }
        let bytes = encode(&b).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        let doc = Document::parse(&xml).unwrap();
        let cells: Vec<_> = doc
            .descendants()
            .filter(|v| !attr(*v, "formula").is_empty())
            .collect();
        if val == 9 {
            assert!(xml.contains("<number:text-style"));
        }
        assert_eq!(attr(cells[0], "value"), val.to_string());
        assert_eq!(attr(cells[1], "string-value"), format!("x{val}"));
        b = read(&bytes, &|_| Ok(())).unwrap();
    }
}
