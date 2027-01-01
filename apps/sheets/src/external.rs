//! Turn embedded Excel link caches into ordinary local lookup sheets.
//! Never open an external workbook, URI or relationship target outside this ZIP.
use crate::{
    book::{LIMIT, Res, parse},
    validation::xml,
};
use roxmltree::Document;
use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Write},
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const WB: &str = "xl/workbook.xml";
const REL: &str = "xl/_rels/workbook.xml.rels";
const NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
fn part(z: &mut Archive<'_>, name: &str) -> Option<String> {
    let mut s = String::new();
    z.by_name(name)
        .ok()?
        .take(8_388_609)
        .read_to_string(&mut s)
        .ok()?;
    (s.len() <= 8_388_608).then_some(s)
}
struct Snapshot {
    name: String,
    last: i32,
    body: String,
    used: bool,
}
fn cache(text: &str, index: usize, map: &mut BTreeMap<String, Snapshot>, budget: &mut i64) {
    let Ok(doc) = Document::parse(text) else {
        return;
    };
    let names: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("sheetName"))
        .map(|n| n.attribute("val"))
        .collect();
    for sheet in doc
        .descendants()
        .filter(|n| n.has_tag_name("sheetData") && n.attribute("refreshError") != Some("1"))
    {
        let Some(Some(title)) = sheet
            .attribute("sheetId")
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| names.get(i))
        else {
            continue;
        };
        let mut rows = BTreeMap::<i32, BTreeMap<i32, String>>::new();
        for c in sheet.descendants().filter(|n| n.has_tag_name("cell")) {
            *budget -= 1;
            if *budget < 0 {
                return;
            }
            let Some((r, col)) = c.attribute("r").and_then(parse) else {
                continue;
            };
            let Some(v) = c
                .children()
                .find(|n| n.has_tag_name("v"))
                .and_then(|n| n.text())
            else {
                continue;
            };
            let t = match c.attribute("t").unwrap_or("n") {
                "str" => "str",
                "b" => "b",
                "e" => "e",
                "n" if v.parse::<f64>().is_ok_and(f64::is_finite) => "n",
                _ => continue,
            };
            rows.entry(r).or_default().insert(
                col,
                format!(
                    r#"<c r="{}" t="{t}"><v>{}</v></c>"#,
                    crate::book::addr(r, col),
                    xml(v)
                ),
            );
        }
        if rows.is_empty() {
            continue;
        }
        let last = *rows.keys().next_back().unwrap();
        let mut body = String::from(
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
        );
        for (r, cells) in rows {
            body.push_str(&format!("<row r=\"{r}\">"));
            for c in cells.into_values() {
                body.push_str(&c)
            }
            body.push_str("</row>")
        }
        body.push_str("</sheetData></worksheet>");
        map.insert(
            format!("[{index}]{title}").to_lowercase(),
            Snapshot {
                name: String::new(),
                last,
                body,
                used: false,
            },
        );
    }
}
fn patch(
    text: &str,
    map: &mut BTreeMap<String, Snapshot>,
    pattern: &regex::Regex,
) -> Option<String> {
    if !text.contains('[') {
        return None;
    }
    let doc = Document::parse(text).ok()?;
    let mut out = String::new();
    let mut start = 0;
    for node in doc
        .descendants()
        .filter(|n| n.has_tag_name("f"))
        .filter_map(|n| n.first_child())
        .filter(|n| n.is_text())
    {
        let f = node.text()?;
        if !f.contains('[') {
            continue;
        }
        let changed = pattern.replace_all(f, |cap: &regex::Captures<'_>| {
            if let Some(key) = cap.get(1).or_else(|| cap.get(2))
                && let Some(s) = map.get_mut(&key.as_str().replace("''", "'").to_lowercase())
            {
                s.used = true;
                // A snapshot has no rows beyond the final cached record.
                if let (Some(a), Some(b)) = (cap.get(3), cap.get(4)) {
                    return format!("'{}'!{}$1:{}${}", s.name, a.as_str(), b.as_str(), s.last);
                }
                return format!("'{}'!", s.name);
            }
            cap[0].to_owned()
        });
        if changed != f {
            let range = node.range();
            out.push_str(&text[start..range.start]);
            out.push_str(&xml(&changed));
            start = range.end;
        }
    }
    if start == 0 {
        return None;
    }
    out.push_str(&text[start..]);
    Some(out)
}
pub fn localize(data: &[u8]) -> Res<Option<Vec<u8>>> {
    let mut z = ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
    if !z
        .file_names()
        .flatten()
        .any(|p| p.starts_with("xl/externalLinks/"))
    {
        return Ok(None);
    }
    let (Some(wb), Some(rel)) = (part(&mut z, WB), part(&mut z, REL)) else {
        return Ok(None);
    };
    let book = Document::parse(&wb).map_err(|e| e.to_string())?;
    let links = Document::parse(&rel).map_err(|e| e.to_string())?;
    let mut map = BTreeMap::new();
    let mut budget = LIMIT;
    for (i, n) in book
        .descendants()
        .filter(|n| n.has_tag_name("externalReference"))
        .take(64)
        .enumerate()
    {
        let Some(id) = n.attribute((NS, "id")) else {
            continue;
        };
        let Some(target) = links
            .descendants()
            .find(|r| {
                r.attribute("Id") == Some(id) && r.attribute("TargetMode") != Some("External")
            })
            .and_then(|n| n.attribute("Target"))
        else {
            continue;
        };
        let path = format!("xl/{}", target.trim_start_matches("/xl/"));
        if path.starts_with("xl/externalLinks/")
            && let Some(s) = part(&mut z, &path)
        {
            cache(&s, i + 1, &mut map, &mut budget)
        }
        if budget <= 0 {
            break;
        }
    }
    if map.is_empty() || !wb.contains("</sheets>") || !rel.contains("</Relationships>") {
        return Ok(None);
    }
    let mut serial = 0;
    let sheets = book.descendants().filter(|n| n.has_tag_name("sheet"));
    let mut id = sheets
        .clone()
        .filter_map(|n| n.attribute("sheetId")?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    for s in map.values_mut() {
        loop {
            serial += 1;
            s.name = format!("Vínculo {serial}");
            if !sheets.clone().any(|n| {
                n.attribute("name")
                    .is_some_and(|t| t.to_lowercase() == s.name.to_lowercase())
            }) {
                break;
            }
        }
    }
    // Consume Excel string literals and quoted local sheet names as whole tokens.
    let re=regex::Regex::new(r#""(?:[^"]|"")*"|(?:'(\[\d+\](?:[^']|'')+)'|(\[\d+\][\w.]+))!(?:(\$?[a-zA-Z]{1,3}):(\$?[a-zA-Z]{1,3})\b)?|'(?:[^']|'')+'!"#).unwrap();
    let mut dest = ZipWriter::new(Cursor::new(Vec::new()));
    let put = |z: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, s: &str| -> Res<()> {
        z.start_file(name, SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        z.write_all(s.as_bytes()).map_err(|e| e.to_string())
    };
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let path = f.name().map_err(|e| e.to_string())?.into_owned();
        if path == WB || path == REL {
            continue;
        }
        if path.starts_with("xl/worksheets/")
            && path.ends_with(".xml")
            && f.size() < 64 * 1024 * 1024
        {
            let mut t = String::new();
            f.read_to_string(&mut t).map_err(|e| e.to_string())?;
            put(
                &mut dest,
                &path,
                patch(&t, &mut map, &re).as_deref().unwrap_or(&t),
            )?;
        } else {
            dest.raw_copy_file(f).map_err(|e| e.to_string())?
        }
    }
    let mut added = String::new();
    let mut refs = String::new();
    for s in map.into_values().filter(|s| s.used) {
        id = id.checked_add(1).ok_or("Identificador de hoja inválido")?;
        let path = format!("worksheets/helionCache{id}.xml");
        let rid = format!("helionCache{id}");
        if z.by_name(&format!("xl/{path}")).is_ok() || rel.contains(&rid) {
            return Ok(None);
        }
        added.push_str(&format!(
            r#"<sheet xmlns:r="{NS}" name="{}" sheetId="{id}" r:id="{rid}"/>"#,
            s.name
        ));
        refs.push_str(&format!(
            r#"<Relationship Id="{rid}" Type="{NS}/worksheet" Target="{path}"/>"#
        ));
        put(&mut dest, &format!("xl/{path}"), &s.body)?;
    }
    if added.is_empty() {
        return Ok(None);
    }
    put(
        &mut dest,
        WB,
        &wb.replace("</sheets>", &(added + "</sheets>")),
    )?;
    put(
        &mut dest,
        REL,
        &rel.replace("</Relationships>", &(refs + "</Relationships>")),
    )?;
    Ok(Some(dest.finish().map_err(|e| e.to_string())?.into_inner()))
}

#[test]
fn snapshot_keeps_literals_and_coordinates() {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let worksheet = "xl/worksheets/sheet1.xml";
    for (p,s) in [
 (WB,format!(r#"<workbook xmlns:r="{NS}"><sheets><sheet name="Vínculo 1" sheetId="1"/></sheets><externalReferences><externalReference r:id="x"/></externalReferences></workbook>"#)),
 (REL,r#"<Relationships><Relationship Id="x" Target="externalLinks/externalLink7.xml"/></Relationships>"#.into()),
 ("xl/externalLinks/externalLink7.xml",r#"<externalLink><sheetNames><sheetName val="Mi tabla"/></sheetNames><sheetData sheetId="0"><row r="3"><cell r="A3" t="str"><v>A&amp;B</v></cell><cell r="B3"><v>42</v></cell></row></sheetData></externalLink>"#.into()),
 (worksheet,r#"<worksheet><f>VLOOKUP(A1,'[1]Mi tabla'!$A:$B,2,FALSE)</f><f>"'[1]Mi tabla'!A1"</f><f>'[1]Mi tabla'!B3</f></worksheet>"#.into())]{
 z.start_file(p,SimpleFileOptions::default()).unwrap();z.write_all(s.as_bytes()).unwrap();
 }
    let out = localize(&z.finish().unwrap().into_inner())
        .unwrap()
        .unwrap();
    let mut input = ZipArchive::new(Cursor::new(out.as_slice())).unwrap();
    let result = part(&mut input, worksheet).unwrap();
    assert!(result.contains("'Vínculo 2'!$A$1:$B$3"));
    assert!(result.contains(r#""'[1]Mi tabla'!A1""#));
    assert!(result.contains("'Vínculo 2'!B3"));
    assert!(
        part(&mut input, "xl/worksheets/helionCache2.xml")
            .unwrap()
            .contains("A&amp;B")
    );
}

#[test]
fn approximate_text_and_deleted_reference() {
    use crate::book::*;
    let mut m = empty();
    for (i, key) in ["A", "C", "B", "D"].iter().enumerate() {
        let r = i as i32 + 1;
        m.set_user_input(0, r, 1, key).unwrap();
        m.set_user_input(0, r, 2, &r.to_string()).unwrap();
    }
    m.set_user_input(0, 1, 3, r#"=BUSCARV("C";A1:B4;2)"#)
        .unwrap();
    m.set_user_input(0, 2, 3, r#"=BUSCARV("B";A1:B4;2;FALSO)"#)
        .unwrap();
    m.set_user_input(0, 3, 3, "=+'Otra hoja'!#¡REF!").unwrap();
    assert_eq!(value(&m, 0, 1, 3), "2");
    assert_eq!(value(&m, 0, 2, 3), "3");
    assert_eq!(value(&m, 0, 3, 3), "#¡REF!");
}

// Only discard our own trailing projections when the editor can recreate
// every pivot from its original range. External/native-only files need them.
pub(crate) fn remove_projections(data: &[u8], wb: &mut ironcalc::base::types::Workbook) {
    let Some(last) = wb.worksheets.last() else {
        return;
    };
    if !last.name.starts_with("_HelionDates") {
        return;
    }
    let Ok(mut z) = ZipArchive::new(Cursor::new(data)) else {
        return;
    };
    let Some(rels) = part(&mut z, REL) else {
        return;
    };
    let ids = z
        .file_names()
        .flatten()
        .filter_map(|p| {
            p.strip_prefix("xl/pivotTables/pivotTable")?
                .strip_suffix(".xml")?
                .parse::<u32>()
                .ok()
        })
        .collect::<Vec<_>>();
    if ids.is_empty()
        || !ids.iter().all(|id| {
            part(&mut z, &format!("xl/worksheets/sheet{id}.xml"))
                .is_some_and(|xml| xml.contains(r#"<hp:summary xmlns:hp="urn:helion:pivot:1">"#))
        })
    {
        return;
    }
    while let Some(w) = wb.worksheets.last() {
        let id = w.sheet_id;
        if w.name != format!("_HelionDates{id}")
            || w.state != ironcalc::base::types::SheetState::VeryHidden
            || !rels.contains(&format!(r#"Target="worksheets/helionDates{id}.xml""#))
            || z.by_name(&format!("xl/worksheets/helionDates{id}.xml"))
                .is_err()
        {
            break;
        }
        wb.defined_names.retain(|d| {
            !(d.name.starts_with(&format!("HelionRange{id}_")) && d.formula.contains(&w.name))
        });
        wb.worksheets.pop();
    }
}

// When only native Excel parts survive, expand our very-hidden projection
// using the preceding row's relative R1C1 formulas. IronCalc doesn't evaluate
// Excel's reference-valued INDEX spill bounds in these array anchors.
pub(crate) fn expand_projections(wb: &mut ironcalc::base::types::Workbook) -> Res<()> {
    use ironcalc::base::types::SheetState;
    for w in &mut wb.worksheets {
        if w.state != SheetState::VeryHidden || w.name != format!("_HelionDates{}", w.sheet_id) {
            continue;
        }
        let prefix = format!("HelionRange{}_", w.sheet_id);
        let Some((table, formula)) = wb.defined_names.iter().find_map(|n| {
            let id = n
                .name
                .strip_prefix(&prefix)?
                .split_once('_')?
                .0
                .parse::<u32>()
                .ok()?;
            let table = wb
                .tables
                .values()
                .find(|t| t.name == format!("HelionData{id}"))?;
            Some((table, &n.formula))
        }) else {
            continue;
        };
        if !formula.contains(&w.name) || !formula.contains(&table.name) {
            continue;
        }
        let Some((_, last)) = table.reference.split_once(':') else {
            continue;
        };
        let Some((bottom, _)) = parse(&last.replace('$', "")) else {
            continue;
        };
        let Some(start) = w.sheet_data.cells().find_map(|(r, c, cell)| {
            if c != 1 || r < 3 {
                return None;
            }
            let f = w.shared_formulas.get(cell.get_formula()? as usize)?;
            (f.contains("INDEX(") && f.contains(&table.name)).then_some(r)
        }) else {
            continue;
        };
        let row = w
            .sheet_data
            .cells_in_row(start - 1)
            .into_iter()
            .map(|(c, cell)| (c, cell.into_owned()))
            .collect::<Vec<_>>();
        if row.is_empty() || row.iter().any(|(_, v)| v.get_formula().is_none()) {
            continue;
        }
        if i64::from(bottom - start + 1) * row.len() as i64 > LIMIT {
            return Err(
                "La proyección de fechas supera el límite de celdas de importación.".into(),
            );
        }
        for r in start..=bottom {
            for (c, cell) in &row {
                w.sheet_data.set_cell(r, *c, cell.clone());
            }
        }
    }
    Ok(())
}
