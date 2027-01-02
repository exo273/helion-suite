// IronCalc handles the workbook. Supplement worksheet XML with range rules and value filters.
use super::*;
use crate::records::{Block, Filter, Rule};
use roxmltree::Document;
use std::io::{Cursor, Read, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub(crate) fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn span(b: Block) -> String {
    format!("{}:{}", addr(b.top, b.left), addr(b.bottom, b.right))
}
fn block(t: &str) -> Option<Block> {
    let t = t.replace('$', "");
    let (a, b) = t.split_once(':').unwrap_or((&t, &t));
    let (top, left) = parse(a)?;
    let (bottom, right) = parse(b)?;
    (top <= bottom && left <= right).then_some(Block {
        top,
        left,
        bottom,
        right,
    })
}
pub fn source(m: &Book, s: u32, f: &str) -> Option<Rule> {
    let f = f.trim().trim_start_matches('=');
    let (id, range) = if let Some((name, range)) = f.rsplit_once('!') {
        let name = name
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
            .unwrap_or(name)
            .replace("''", "'");
        (
            m.get_model()
                .workbook
                .worksheets
                .iter()
                .find(|w| w.name.to_lowercase() == name.to_lowercase())?
                .sheet_id,
            range,
        )
    } else {
        (m.id(s), f)
    };
    let b = block(range)?;
    (b.top == b.bottom || b.left == b.right).then_some(Rule::Range(id, b))
}
pub fn reference(m: &Book, s: u32, id: u32, b: Block) -> Option<String> {
    let name = if m.id(s) == id {
        String::new()
    } else {
        let sheet = m
            .get_model()
            .workbook
            .worksheets
            .iter()
            .find(|w| w.sheet_id == id)?;
        format!("'{}'!", sheet.name.replace('\'', "''"))
    };
    Some(format!(
        "{name}${}${}:${}${}",
        col(b.left),
        b.top,
        col(b.right),
        b.bottom
    ))
}
fn patch(m: &Book, s: u32, mut text: String, extra: &mut drawing::Parts) -> String {
    let slicer = extra.slicer_sheets.get(&s);
    let Some(d) = m.settings(s) else { return text };
    if let Some(f) = &d.filter {
        let mut filter = format!("<autoFilter ref=\"{}\">", span(f.block));
        for (&c, set) in &f.keep {
            filter += &format!(
                "<filterColumn colId=\"{}\"><filters blank=\"{}\">",
                c - f.block.left,
                u8::from(set.contains(""))
            );
            // Excel stores numbers without the localized currency and decimal formatting.
            let mut raw = std::collections::BTreeSet::new();
            for r in f.block.top + 1..=f.block.bottom {
                let displayed = value(m, s, r, c);
                if set.contains(&displayed) && !displayed.is_empty() {
                    raw.insert(match m.get_model().get_cell_value_by_index(s, r, c) {
                        Ok(CellValue::Number(v)) => v.to_string(),
                        _ => displayed,
                    });
                }
            }
            if raw.is_empty() {
                raw.extend(set.iter().cloned());
            }
            for v in raw.iter().filter(|t| !t.is_empty()) {
                filter += &format!("<filter val=\"{}\"/>", xml(v))
            }
            filter += "</filters></filterColumn>";
        }
        filter += "</autoFilter>";
        // Excel cannot have a worksheet filter overlapping a ListObject.
        if let Some((i, (_, b, _))) = extra.tables.iter().enumerate().find(|(_, (sheet, b, _))| {
            *sheet == s
                && b.left == f.block.left
                && b.top == f.block.top
                && b.right == f.block.right
                && b.bottom >= f.block.bottom
        }) {
            let body = extra
                .files
                .get_mut(&format!("xl/tables/table{}.xml", i + 1))
                .unwrap();
            let filter = filter.replacen(&span(f.block), &span(*b), 1);
            body.insert_str(body.find("<tableColumns").unwrap(), &filter);
        } else {
            text = text.replacen("</sheetData>", &format!("</sheetData>{filter}"), 1);
        }
        if !f.keep.is_empty() {
            let mut result = String::new();
            let mut rest = text.as_str();
            while let Some((before, after)) = rest.split_once("<row r=\"") {
                result += before;
                result += "<row r=\"";
                rest = after;
                if let Some((n, tail)) = after.split_once('"')
                    && let Ok(r) = n.parse::<i32>()
                    && r > f.block.top
                    && r <= f.block.bottom
                    && !tail.split('>').next().unwrap_or("").contains("hidden=")
                    && f.keep.iter().any(|(&c, v)| !v.contains(&value(m, s, r, c)))
                {
                    result += n;
                    result += "\" hidden=\"1\"";
                    rest = tail;
                }
            }
            result += rest;
            text = result;
        }
    }
    if !d.rules.is_empty() {
        let mut rules = String::new();
        let mut extended = String::new();
        let mut count = 0;
        let mut extra = 0;
        for (b, v) in &d.rules {
            let (kind, formula) = match v {
                Rule::List(items) => (
                    "list",
                    format!("<formula1>\"{}\"</formula1>", xml(&items.join(","))),
                ),
                Rule::Range(id, area) => {
                    let Some(f) = reference(m, s, *id, *area) else {
                        continue;
                    };
                    if *id != m.id(s) {
                        extended += &format!(
                            r#"<x14:dataValidation type="list" allowBlank="1" showErrorMessage="1"><x14:formula1><xm:f>{}</xm:f></x14:formula1><xm:sqref>{}</xm:sqref></x14:dataValidation>"#,
                            xml(&f),
                            span(*b)
                        );
                        extra += 1;
                        continue;
                    }
                    ("list", format!("<formula1>{}</formula1>", xml(&f)))
                }
                Rule::Between(whole, a, b) => (
                    if *whole { "whole" } else { "decimal" },
                    format!("<formula1>{a}</formula1><formula2>{b}</formula2>"),
                ),
            };
            count += 1;
            rules += &format!(
                "<dataValidation type=\"{kind}\" allowBlank=\"1\" showErrorMessage=\"1\" sqref=\"{}\">{formula}</dataValidation>",
                span(*b)
            )
        }
        if extra > 0 {
            let ext = format!(
                r#"<ext uri="{{CCE6A557-97BC-4B89-ADB6-D9C93CAAB3DF}}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:dataValidations xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main" count="{extra}">{extended}</x14:dataValidations></ext>"#
            );
            if let Some(i) = text.rfind("</extLst>") {
                text.insert_str(i, &ext)
            } else if let Some(i) = text.rfind("</worksheet>") {
                text.insert_str(i, &format!("<extLst>{ext}</extLst>"))
            }
        }
        let rules = if count == 0 {
            String::new()
        } else {
            format!(r#"<dataValidations count="{count}">{rules}</dataValidations>"#)
        };
        if let Some(pos) = ["<hyperlinks", "<extLst", "</worksheet>"]
            .iter()
            .filter_map(|v| text.find(v))
            .min()
        {
            text.insert_str(pos, &rules)
        }
    }
    if !d.charts.is_empty() || slicer.is_some() {
        let pos = text
            .rfind("<extLst")
            .or_else(|| text.rfind("</worksheet>"))
            .unwrap_or(text.len());
        text.insert_str(pos, r#"<drawing r:id="rHelionDrawing"/>"#);
    }
    if let Some(p) = &d.pivot {
        crate::pivot::write(m, p, &mut text);
        if let Some(ext) = slicer
            && let Some(i) = text.rfind("</extLst>")
        {
            text.insert_str(i, ext);
        }
    }
    // Insert last so the filter patch above cannot precede sheetProtection.
    if let Some(attributes) = &d.xlsx_protection {
        let mut tag = String::from("<sheetProtection");
        for (name, value) in attributes {
            tag.push_str(&format!(" {name}=\"{}\"", xml(value)));
        }
        tag.push_str("/>");
        text = text.replacen("</sheetData>", &format!("</sheetData>{tag}"), 1);
    }
    text
}
pub fn write(m: &Book, bytes: Vec<u8>, filename: &str) -> Res<Vec<u8>> {
    let sheets = m.get_worksheets_properties().len() as u32;
    let mut src = ZipArchive::new(Cursor::new(bytes)).map_err(err)?;
    let mut dest = ZipWriter::new(Cursor::new(Vec::new()));
    let mut extra = drawing::Parts::build(m);
    let caches = crate::pivot::export::build(m, &mut extra, filename);
    for i in 0..src.len() {
        let mut f = src.by_index(i).map_err(err)?;
        let name = f.name().map_err(err)?.into_owned();
        if name == "xl/sharedStrings.xml" && !m.get_model().phonetics.is_empty() {
            let mut t = String::new();
            f.read_to_string(&mut t).map_err(err)?;
            dest.start_file(name, SimpleFileOptions::default())
                .map_err(err)?;
            let mut parts = t.split("</si>").peekable();
            let mut index = 0;
            while let Some(part) = parts.next() {
                dest.write_all(part.as_bytes()).map_err(err)?;
                if parts.peek().is_some() {
                    if let Some(runs) = m.get_model().phonetics.get(&index) {
                        for (sb, eb, reading) in runs {
                            write!(
                                dest,
                                r#"<rPh sb="{sb}" eb="{eb}"><t>{}</t></rPh>"#,
                                xml(reading)
                            )
                            .map_err(err)?;
                        }
                    }
                    dest.write_all(b"</si>").map_err(err)?;
                    index += 1;
                }
            }
        } else if name == "xl/workbook.xml" {
            let mut xml = String::new();
            f.read_to_string(&mut xml).map_err(err)?;
            dest.start_file(name, SimpleFileOptions::default())
                .map_err(err)?;
            if !extra.date_sheets.is_empty() {
                xml = xml.replacen("</sheets>", &(extra.date_sheets.clone() + "</sheets>"), 1);
            }
            for (name, formula) in extra.dynamic_sources.values() {
                if let Some(pos) = xml.find("</definedNames>") {
                    xml.insert_str(
                        pos,
                        &format!(
                            r#"<definedName name="{name}" hidden="1">{formula}</definedName>"#
                        ),
                    );
                }
            }
            let marker = r#"<extLst><ext uri="{CA46FCE5-75EC-4FD5-97BC-754C07D5DAA8}"><h:textNumbers xmlns:h="urn:helion:sheets" region="en-US"/></ext></extLst></workbook>"#;
            let mut marker = marker.to_string();
            if !extra.slicer_names.is_empty() {
                let mut refs = String::new();
                for (i, key) in extra.slicer_names.iter().enumerate() {
                    refs += &format!(r#"<x14:slicerCache r:id="sliceCache{}"/>"#, i + 1);
                    if !xml.contains(&format!(r#"name="{key}""#))
                        && let Some(pos) = xml.find("</definedNames>")
                    {
                        xml.insert_str(
                            pos,
                            &format!(r#"<definedName name="{key}">#N/A</definedName>"#),
                        );
                    }
                }
                let extension = format!(
                    r#"<ext uri="{{BBE1A952-AA13-448e-AADC-164F8A28A991}}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:slicerCaches>{refs}</x14:slicerCaches></ext>"#
                );
                marker = marker.replace("</extLst>", &(extension + "</extLst>"));
            }
            if !extra.timeline_names.is_empty() {
                let mut refs = String::new();
                for (i, key) in extra.timeline_names.iter().enumerate() {
                    refs += &format!(r#"<x15:timelineCacheRef r:id="timeCache{}"/>"#, i + 1);
                    if !xml.contains(&format!(r#"name="{key}""#))
                        && let Some(pos) = xml.find("</definedNames>")
                    {
                        xml.insert_str(
                            pos,
                            &format!(r#"<definedName name="{key}">#N/A</definedName>"#),
                        );
                    }
                }
                let extension = format!(
                    r#"<ext uri="{{D0CA8CA8-9F24-4464-BF8E-62219DCF47F9}}" xmlns:x15="http://schemas.microsoft.com/office/spreadsheetml/2010/11/main"><x15:timelineCacheRefs>{refs}</x15:timelineCacheRefs></ext>"#
                );
                marker = marker.replace("</extLst>", &(extension + "</extLst>"));
            }
            let region = if m.us_text_numbers() {
                "en-US"
            } else {
                "es-ES"
            };
            dest.write_all(
                xml.replacen(
                    "</workbook>",
                    &(caches.clone() + &marker.replace("en-US", region)),
                    1,
                )
                .as_bytes(),
            )
            .map_err(err)?;
        } else if name == "[Content_Types].xml" && !extra.types.is_empty() {
            let mut t = String::new();
            f.read_to_string(&mut t).map_err(err)?;
            dest.start_file(name, SimpleFileOptions::default())
                .map_err(err)?;
            dest.write_all(
                t.replace("</Types>", &format!("{}</Types>", extra.types))
                    .as_bytes(),
            )
            .map_err(err)?;
        } else if let Some(link) = extra.files.remove(&name) {
            let mut t = String::new();
            f.read_to_string(&mut t).map_err(err)?;
            dest.start_file(name, SimpleFileOptions::default())
                .map_err(err)?;
            let rel = link.split_once('>').ok_or("Relación no válida")?.1;
            dest.write_all(t.replace("</Relationships>", rel).as_bytes())
                .map_err(err)?;
        } else if let Some(s) = name
            .strip_prefix("xl/worksheets/sheet")
            .and_then(|s| s.strip_suffix(".xml"))
            .and_then(|v| v.parse::<u32>().ok())
            .and_then(|n| n.checked_sub(1))
            && s < sheets
        {
            let mut t = String::new();
            f.read_to_string(&mut t).map_err(err)?;
            dest.start_file(name, SimpleFileOptions::default())
                .map_err(err)?;
            let mut t = patch(m, s, t, &mut extra);
            let mut refs = String::new();
            let mut count = 0;
            for (i, (sheet, _, _)) in extra.tables.iter().enumerate() {
                if *sheet == s {
                    count += 1;
                    refs += &format!(r#"<tablePart r:id="data{}"/>"#, i + 1);
                }
            }
            if count > 0
                && let Some(pos) = t.rfind("<extLst").or_else(|| t.rfind("</worksheet>"))
            {
                t.insert_str(
                    pos,
                    &format!(r#"<tableParts count="{count}">{refs}</tableParts>"#),
                );
            }
            dest.write_all(t.as_bytes()).map_err(err)?;
        } else {
            dest.raw_copy_file(f).map_err(err)?
        }
    }
    for (name, xml) in extra.files {
        dest.start_file(name, SimpleFileOptions::default())
            .map_err(err)?;
        dest.write_all(xml.as_bytes()).map_err(err)?;
    }
    Ok(dest.finish().map_err(err)?.into_inner())
}
pub(crate) fn parse_sheet(m: &mut Book, s: u32, t: &str) -> Res<()> {
    let doc = Document::parse(t).map_err(err)?;
    let root = doc.root_element();
    if let Some(node) = root.children().find(|n| {
        n.has_tag_name("sheetProtection") && n.tag_name().namespace() == root.tag_name().namespace()
    }) {
        m.settings_mut(s).xlsx_protection = Some(
            node.attributes()
                .filter(|a| a.namespace().is_none())
                .map(|a| (a.name().to_owned(), a.value().to_owned()))
                .collect(),
        );
    }
    for n in doc
        .descendants()
        .filter(|n| n.has_tag_name("dataValidation"))
    {
        let formula = |name: &str| {
            n.children()
                .find(|v| v.has_tag_name(name))
                .and_then(|v| {
                    v.descendants()
                        .find(|q| q.has_tag_name("f"))
                        .unwrap_or(v)
                        .text()
                })
                .unwrap_or("")
        };
        let f = formula("formula1");
        let rule = match n.attribute("type") {
            Some("list") if f.len() > 2 && f.starts_with('"') && f.ends_with('"') => {
                Rule::List(f[1..f.len() - 1].split(',').map(str::to_string).collect())
            }
            Some("list") => {
                let Some(rule) = source(m, s, f) else {
                    continue;
                };
                rule
            }
            Some(kind @ ("whole" | "decimal"))
                if n.attribute("operator").unwrap_or("between") == "between" =>
            {
                let (Ok(a), Ok(b)) = (f.parse(), formula("formula2").parse()) else {
                    continue;
                };
                Rule::Between(kind == "whole", a, b)
            }
            _ => continue,
        };
        for b in n
            .attribute("sqref")
            .or_else(|| {
                n.children()
                    .find(|q| q.has_tag_name("sqref"))
                    .and_then(|q| q.text())
            })
            .unwrap_or("")
            .split_whitespace()
            .filter_map(block)
        {
            m.settings_mut(s).rules.push((b, rule.clone()))
        }
    }
    if let Some(n) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("autoFilter"))
        && let Some(b) = n.attribute("ref").and_then(block)
        && check(&b.range(s)).is_ok()
    {
        let mut f = Filter {
            block: b,
            keep: Default::default(),
        };
        for node in n.children().filter(|n| n.has_tag_name("filterColumn")) {
            if let Some(i) = node
                .attribute("colId")
                .and_then(|x| x.parse::<i32>().ok())
                .filter(|i| *i >= 0 && *i <= b.right - b.left)
                && let Some(list) = node.children().find(|n| n.has_tag_name("filters"))
            {
                let mut set = std::collections::BTreeSet::new();
                if matches!(list.attribute("blank"), Some("1" | "true")) {
                    set.insert(String::new());
                }
                for item in list.children().filter_map(|n| n.attribute("val")) {
                    set.insert(item.to_owned());
                }
                if !set.is_empty() {
                    let c = b.left + i;
                    let mut displayed = std::collections::BTreeSet::new();
                    for r in b.top + 1..=b.bottom {
                        let label = value(m, s, r, c);
                        if set.contains(&label)
                            || matches!(m.get_model().get_cell_value_by_index(s,r,c),Ok(CellValue::Number(v)) if set.contains(&v.to_string()))
                        {
                            displayed.insert(label);
                        }
                    }
                    f.keep
                        .insert(c, if displayed.is_empty() { set } else { displayed });
                }
            }
        }
        if !f.keep.is_empty() {
            m.pause_evaluation();
            for r in b.top + 1..=b.bottom {
                if m.get_model().is_row_hidden(s, r)?
                    && f.keep
                        .iter()
                        .any(|(&c, set)| !set.contains(&value(m, s, r, c)))
                {
                    m.set_rows_hidden(s, r, r, false)?;
                }
            }
            m.resume_evaluation();
        }
        m.settings_mut(s).filter = Some(f)
    }
    Ok(())
}
pub fn read(m: &mut Book, bytes: &[u8], stage: &crate::book::Progress<'_>) -> Res<()> {
    let mut src = ZipArchive::new(Cursor::new(bytes)).map_err(err)?;
    stage("Comprobando compatibilidad…")?;
    m.compatibility = crate::files::compatibility(src.file_names().flatten());
    let native_slicers = src
        .file_names()
        .flatten()
        .filter(|name| name.starts_with("xl/slicerCaches/slicerCache") && name.ends_with(".xml"))
        .count();
    let native_tables = src
        .file_names()
        .flatten()
        .filter(|name| name.starts_with("xl/pivotTables/pivotTable") && name.ends_with(".xml"))
        .count();
    m.macros = crate::macros::embedded(&mut src);
    let mut read = |name: &str| -> Res<String> {
        let mut t = String::new();
        src.by_name(name)
            .map_err(err)?
            .read_to_string(&mut t)
            .map_err(err)?;
        Ok(t)
    };
    if let Ok(t) = read("xl/sharedStrings.xml")
        && t.contains("rPh")
    {
        let doc = Document::parse(&t).map_err(err)?;
        let mut map = std::collections::HashMap::new();
        for (i, si) in doc
            .descendants()
            .filter(|n| n.has_tag_name("si"))
            .enumerate()
        {
            for run in si.children().filter(|n| n.has_tag_name("rPh")) {
                if let (Some(sb), Some(eb), Some(text)) = (
                    run.attribute("sb").and_then(|s| s.parse::<usize>().ok()),
                    run.attribute("eb").and_then(|s| s.parse::<usize>().ok()),
                    run.children()
                        .find(|n| n.has_tag_name("t"))
                        .and_then(|n| n.text()),
                ) {
                    map.entry(i as i32)
                        .or_insert_with(Vec::new)
                        .push((sb, eb, text.to_owned()));
                }
            }
        }
        if !map.is_empty() {
            m.set_phonetics(map);
        }
    }
    let workbook = read("xl/workbook.xml")?;
    let rels = read("xl/_rels/workbook.xml.rels")?;
    let rels = Document::parse(&rels).map_err(err)?;
    let wb = Document::parse(&workbook).map_err(err)?;
    let profile = wb
        .descendants()
        .find(|n| n.has_tag_name(("urn:helion:sheets", "textNumbers")))
        .and_then(|n| n.attribute("region"))
        .filter(|r| matches!(*r, "en-US" | "es-ES"));
    let mut paths = vec![];
    let mut pending = vec![];
    let mut probes = Vec::new();
    if profile == Some("en-US") {
        m.set_us_text_numbers(true);
    }
    for (i, sheet) in wb
        .descendants()
        .filter(|n| n.has_tag_name("sheet"))
        .enumerate()
        .take(m.get_worksheets_properties().len())
    {
        stage("Cargando filtros y gráficos…")?;
        let Some(id) = sheet.attributes().find(|a| a.name() == "id") else {
            continue;
        };
        let Some(path) = rels
            .descendants()
            .find(|n| n.attribute("Id") == Some(id.value()))
            .and_then(|r| r.attribute("Target"))
        else {
            continue;
        };
        let path = if path.starts_with('/') {
            path.trim_start_matches('/').to_owned()
        } else {
            format!("xl/{path}")
        };
        paths.push((i as u32, path.clone()));
        let t = read(&path)?;
        if profile.is_none()
            && ["VALUE(", "DOLLAR(", "TEXT(", "FIXED("]
                .iter()
                .any(|name| t.contains(name) || t.contains(&name.to_ascii_lowercase()))
        {
            collect_probes(&mut probes, i as u32, &t);
        }
        if t.contains("urn:helion:pivot:1") {
            crate::pivot::read(m, i as u32, &t);
        }
        if t.contains("drawing") {
            drawing::read(m, i as u32, &mut pending, &path, &t, &mut read)
        }
        if t.contains("dataValidation") || t.contains("autoFilter") || t.contains("sheetProtection") {
            parse_sheet(m, i as u32, &t)?
        }
    }
    if m.compatibility
        .contains(&"Tablas dinámicas nativas de Excel")
    {
        let own = paths
            .iter()
            .filter(|(s, _)| m.settings(*s).is_some_and(|d| d.pivot.is_some()))
            .count();
        if own > 0
            && own == native_tables
            && wb
                .descendants()
                .filter(|n| n.has_tag_name("pivotCache"))
                .filter(|n| {
                    n.attribute((
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                        "id",
                    ))
                    .is_some_and(|id| id.starts_with("pivot"))
                })
                .count()
                == wb
                    .descendants()
                    .filter(|n| n.has_tag_name("pivotCache"))
                    .count()
        {
            m.compatibility
                .retain(|t| *t != "Tablas dinámicas nativas de Excel");
            let pinned = paths
                .iter()
                .filter_map(|(s, _)| m.settings(*s)?.pivot.as_ref())
                .map(crate::pivot::Spec::panel_count)
                .sum::<usize>();
            if pinned > 0
                && pinned >= native_slicers
                && native_slicers > 0
                && wb
                    .descendants()
                    .filter(|n| n.has_tag_name("slicerCache"))
                    .filter_map(|n| n.attributes().find(|a| a.name() == "id"))
                    .filter(|v| v.value().starts_with("sliceCache"))
                    .count()
                    == native_slicers
            {
                m.compatibility.retain(|t| *t != "Segmentaciones de datos");
            }
        }
        crate::pivot::import(m, &paths, &mut read);
    }
    // Resolve measure slots only after importing the native pivot definitions.
    for (s, index) in pending {
        let d = m.settings_mut(s);
        if let Some(p) = &d.pivot
            && let Ok((area, first)) = p.chart_area()
            && let Some(ch) = d.charts.get_mut(index)
            && (ch.category, ch.start, ch.end) == (area.left, area.top + 1, area.bottom)
            && (first..=area.right).contains(&ch.values)
        {
            ch.pivot = Some((ch.values - first) as usize);
        }
    }
    infer_profile(m, &probes);
    m.loaded();
    let first = m
        .get_worksheets_properties()
        .iter()
        .position(|s| s.state.eq_ignore_ascii_case("visible"))
        .unwrap_or(0) as u32;
    let _ = m.set_selected_sheet(first);
    m.refilter();

    Ok(())
}

#[test]
fn drag_keeps_validation_sources_contiguous_across_sheets() {
    for rows in [true, false] {
        let mut m = empty();
        m.rename_sheet(0, "Datos").unwrap();
        m.new_sheet().unwrap();
        for (i, v) in (1..).zip(["Pan", "Arroz", "Leche", "Otro"]) {
            let (r, c) = if rows { (i, 1) } else { (1, i) };
            m.set_user_input(0, r, c, v).unwrap();
        }
        let range = if rows { "Datos!A1:A3" } else { "Datos!A1:C1" };
        let rule = source(&m, 1, range).unwrap();
        m.set_rule(&area(1, 1, 1, 1, 1), Some(rule));
        m.loaded();
        let check = |book: &Book| {
            assert_eq!(book.rule(1, 1, 1).unwrap().options(book), ["Pan", "Arroz", "Leche"]);
            assert!(book.validate(1, 1, 1, "Otro").is_err());
        };
        assert!(m.move_span(0, rows, 2, 1, 2).is_err());
        check(&m);
        m.move_span(0, rows, 1, 3, 1).unwrap();
        m.record(1);
        check(&m);
        m.travel(true).unwrap();
        check(&m);
    }
}

#[test]
fn range_lists_roundtrip() {
    let mut m = empty();
    m.rename_sheet(0, "L' Origen").unwrap();
    m.new_sheet().unwrap();
    for (i, v) in ["Pan", "Arroz", "", "Pan"].iter().enumerate() {
        m.set_user_input(0, i as i32 + 1, 1, v).unwrap();
    }
    let r = source(&m, 1, "='L'' Origen'!$A$1:$A$4").unwrap();
    m.set_rule(&area(1, 2, 3, 5, 1), Some(r.clone()));
    m.set_rule(&area(1, 10, 3, 3, 1), Some(r));
    m.set_rule(&area(0, 1, 2, 1, 1), source(&m, 0, "A1:A4"));
    m.rename_sheet(0, "Datos de prueba").unwrap();
    let mut m = decode(&encode(&m).unwrap()).unwrap();
    assert_eq!(m.rule(0, 1, 2).unwrap().options(&m), ["Pan", "Arroz"]);
    assert!(m.rule(1, 7, 3).is_none());
    assert!(m.validate(1, 11, 3, "Otra").is_err());
    m.set_user_input(0, 2, 1, "Queso").unwrap();
    assert!(m.validate(1, 2, 3, "Queso").is_ok());
    assert!(m.validate(1, 2, 3, "Arroz").is_err());
    m.restructure(&area(0, 1, 1, 1, 1), true, true).unwrap();
    assert_eq!(m.rule(1, 4, 3).unwrap().options(&m), ["Pan", "Queso"]);
}

// Cached results are evidence of a possible region mismatch, never inputs to
// Compare independently calculated values. Caches never become cell inputs.
struct Probe {
    sheet: u32,
    row: i32,
    col: i32,
    func: &'static str,
    saved: CellValue,
}
fn collect_probes(out: &mut Vec<Probe>, sheet: u32, xml: &str) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    out.extend(
        doc.descendants()
            .filter(|n| n.has_tag_name("c"))
            .filter_map(|c| {
                let child = |tag: &str| c.children().find(|n| n.has_tag_name(tag))?.text();
                let f = child("f")?.trim().split_once('(')?.0.to_ascii_uppercase();
                let func = match f.trim_start_matches("_XLFN.") {
                    "VALUE" => "VALOR",
                    "DATEVALUE" => "FECHANUMERO",
                    "NUMBERVALUE" => "VALOR.NUMERO",
                    "DOLLAR" => "MONEDA",
                    "TEXT" => "TEXTO",
                    "FIXED" => "FIJO",
                    _ => return None,
                };
                let raw = child("v")?;
                let saved = match c.attribute("t").unwrap_or("n") {
                    "str" if raw.len() <= 512 => CellValue::String(raw.into()),
                    "n" => CellValue::Number(raw.parse().ok()?),
                    _ => return None,
                };
                let (row, col) = parse(c.attribute("r")?)?;
                Some(Probe {
                    sheet,
                    row,
                    col,
                    func,
                    saved,
                })
            })
            .take(4097usize.saturating_sub(out.len())),
    );
}
impl Probe {
    fn matches(&self, m: &Book) -> bool {
        match (
            &self.saved,
            m.get_model()
                .get_cell_value_by_index(self.sheet, self.row, self.col),
        ) {
            (CellValue::Number(a), Ok(CellValue::Number(b))) => {
                (a - b).abs() <= 1e-12 * a.abs().max(1.)
            }
            (CellValue::String(a), Ok(CellValue::String(b))) => *a == b,
            _ => false,
        }
    }
    fn warning(&self, m: &Book) -> String {
        let name = &m.get_model().workbook.worksheets[self.sheet as usize].name;
        let address = addr(self.row, self.col);
        let saved = match &self.saved {
            CellValue::Number(n) => n.to_string(),
            CellValue::String(t) => t.clone(),
            _ => String::new(),
        };
        format!(
            "{name}!{address} · {}\n{}   {saved}\nHelion Sheets   {}",
            self.func,
            tr("Original"),
            value(m, self.sheet, self.row, self.col)
        )
    }
}
fn infer_profile(m: &mut Book, probes: &[Probe]) {
    let local: Vec<_> = probes.iter().map(|p| p.matches(m)).collect();
    let mut differences = probes
        .iter()
        .zip(&local)
        .filter(|(_, ok)| !**ok)
        .map(|(p, _)| p);
    let Some(first) = differences.next() else {
        return;
    };
    m.number_warning = Some(first.warning(m));
    // A single ambiguous amount or stale result must never flip the workbook.
    if probes.len() > 4096 || differences.count() < 2 {
        return;
    }
    m.set_us_text_numbers(true);
    let mut votes = std::collections::BTreeSet::new();
    let mut families = std::collections::BTreeSet::new();
    for (p, &ok) in probes.iter().zip(&local) {
        if !p.matches(m) {
            m.set_us_text_numbers(false);
            return;
        }
        if !ok {
            votes.insert((p.sheet, p.row, p.col));
            families.insert(p.func);
        }
    }
    if votes.len() < 3 || families.len() < 2 {
        m.set_us_text_numbers(false);
        return;
    }
    m.number_warning = Some(format!(
        "{}\n{}   {} / {}\n{}   {} / {}",
        tr("Detección automática · Coincidencias"),
        tr("Coma decimal"),
        local.iter().filter(|ok| **ok).count(),
        local.len(),
        tr("Punto decimal"),
        local.len(),
        local.len()
    ));
}

#[cfg(test)]
fn number_warning(m: &Book, sheet: u32, xml: &str) -> Option<String> {
    let mut probes = vec![];
    collect_probes(&mut probes, sheet, xml);
    probes.iter().find(|p| !p.matches(m)).map(|p| p.warning(m))
}

#[test]
fn warn_on_value_mismatch() {
    let mut m = empty();
    m.set_user_input(0, 1, 1, r#"=VALOR("$1,000")"#).unwrap();
    let xml = r#"<worksheet><c r="A1"><f>VALUE("$1,000")</f><v>1000</v></c></worksheet>"#;
    assert!(number_warning(&m, 0, xml).unwrap().contains("!A1"));
    assert_eq!(value(&m, 0, 1, 1), "1");
    m.set_us_text_numbers(true);
    assert!(number_warning(&m, 0, xml).is_none());
}

#[test]
fn warn_on_ambiguous_date_and_number() {
    let mut m = empty();
    for (local, stored, expected) in [
        (
            r#"FECHANUMERO("03/04/2025")"#,
            r#"DATEVALUE("03/04/2025")"#,
            45720,
        ),
        (
            r#"VALOR.NUMERO("1,000")"#,
            r#"_xlfn.NUMBERVALUE("1,000")"#,
            1000,
        ),
    ] {
        m.set_us_text_numbers(false);
        m.set_user_input(0, 1, 1, &format!("={local}")).unwrap();
        let xml =
            format!(r#"<worksheet><c r="A1"><f>{stored}</f><v>{expected}</v></c></worksheet>"#);
        assert!(number_warning(&m, 0, &xml).is_some());
        m.set_us_text_numbers(true);
        assert!(number_warning(&m, 0, &xml).is_none(), "{stored}");
    }
}

#[test]
fn require_consistent_regional_evidence() {
    let mut m = empty();
    for (i, f) in [
        r#"=VALOR("1,000")"#,
        "=MONEDA(1)",
        "=MONEDA(2)",
        r#"=VALOR("2,000")"#,
    ]
    .iter()
    .enumerate()
    {
        m.set_user_input(0, i as i32 + 1, 1, f).unwrap();
    }
    let mut probes = vec![];
    collect_probes(
        &mut probes,
        0,
        r#"<worksheet>
        <c r="A1"><f>VALUE("1,000")</f><v>1000</v></c>
        <c r="A2" t="str"><f>DOLLAR(1)</f><v>$1.00</v></c>
        <c r="A3" t="str"><f>DOLLAR(2)</f><v>$2.00</v></c>
        <c r="A4"><f>VALUE("2,000")</f><v>2</v></c>
    </worksheet>"#,
    );
    infer_profile(&mut m, &probes[..1]);
    assert!(!m.us_text_numbers());
    infer_profile(&mut m, &probes);
    assert!(!m.us_text_numbers());
    infer_profile(&mut m, &probes[..3]);
    assert!(m.us_text_numbers());
    for us in [true, false] {
        m.set_us_text_numbers(us);
        let copy = decode(&encode(&m).unwrap()).unwrap();
        assert_eq!(copy.us_text_numbers(), us);
        assert_eq!(value(&copy, 0, 1, 1), if us { "1000" } else { "1" });
        assert!(copy.number_warning.is_none());
    }
}

#[test]
fn worksheet_protection_survives_xlsx_roundtrip() {
    let mut original = empty();
    original.new_sheet().unwrap();
    parse_sheet(&mut original, 0, r#"<x:worksheet xmlns:x="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
        <x:sheetData/><x:sheetProtection sheet="1" objects="1" scenarios="1" password="ABCD" sort="0"/>
    </x:worksheet>"#).unwrap();
    let mut book = decode(&encode(&original).unwrap()).unwrap();
    book.set_user_input(0, 3, 1, "edited").unwrap();
    let mut zip = ZipArchive::new(Cursor::new(encode(&book).unwrap())).unwrap();
    for i in 1..=2 {
        let mut text = String::new();
        zip.by_name(&format!("xl/worksheets/sheet{i}.xml")).unwrap()
            .read_to_string(&mut text).unwrap();
        let doc = Document::parse(&text).unwrap();
        let nodes: Vec<_> = doc.root_element().children()
            .filter(|n| n.has_tag_name("sheetProtection")).collect();
        if i == 1 {
            assert_eq!(nodes.len(), 1);
            assert!(nodes[0].prev_sibling_element().unwrap().has_tag_name("sheetData"));
            assert_eq!(nodes[0].attribute("password"), Some("ABCD"));
            assert_eq!(nodes[0].attribute("sort"), Some("0"));
            assert_eq!(nodes[0].attribute("sheet"), Some("1"));
        } else {
            assert!(nodes.is_empty());
        }
    }
}
