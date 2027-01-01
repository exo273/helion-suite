// Excel refresh reads worksheetSource again. Project mixed date axes into
// formula columns, leaving the user's original worksheet and values intact.
use super::*;
use std::fmt::Write;

// An Excel 365 spill anchor covers all future records in the source table.
// Existing records remain scalar so other readers can use their cached values.
fn cell(dst: &str, formula: &str, kind: &str, cached: &str, spill: bool) -> String {
    let (meta, array) = if spill {
        (" cm=\"1\"", format!(r#" t="array" ref="{dst}""#))
    } else {
        ("", String::new())
    };
    format!(
        r#"<c r="{dst}" t="{kind}"{meta}><f{array}>{}</f><v>{}</v></c>"#,
        xml(formula),
        xml(cached)
    )
}

fn bucket(
    src: &str,
    mode: usize,
    row: i32,
    start: i32,
    aux: &mut String,
    end: Option<&str>,
) -> String {
    let [text, day, serial, hour] = [0, 1, 2, 3].map(|i| reference("", row, start + i, end));
    // Parse the date components explicitly, independently of DATEVALUE locale.
    let clean =
        format!(r#"SUBSTITUTE(SUBSTITUTE(SUBSTITUTE(TRIM({src}),"T"," "),".","-"),"/","-")"#);
    let date = format!(r#"LEFT({text},FIND(" ",{text}&" ")-1)"#);
    let split = format!(r#"FIND("-",{day})"#);
    let second = format!(r#"FIND("-",{day},{split}+1)"#);
    let a = format!("LEFT({day},{split}-1)");
    let b = format!("MID({day},{split}+1,{second}-{split}-1)");
    let c = format!("MID({day},{second}+1,4)");
    let y = format!("IF({split}=5,{a},{c})");
    let d = format!("IF({split}=5,{c},{a})");
    let num = format!("IF(ISNUMBER({src}),INT({src}),DATE(--{y},--{b},--{d}))");
    let clock = format!(r#"MID({text},LEN({day})+2,32)"#);
    let time = format!(
        r#"IF(ISNUMBER({src}),HOUR({src}),IF({text}={day},0,HOUR(TIMEVALUE(LEFT({clock},FIND(":",{clock})+2)))))"#
    );
    for (i, f) in [clean, date, num, time].iter().enumerate() {
        *aux += &cell(
            &addr(row, start + i as i32),
            &format!(r#"IFERROR({f},"")"#),
            "str",
            "",
            end.is_some(),
        );
    }
    let year = format!(r#"YEAR({serial})&"""#);
    let month = format!(r#"{year}&"-"&RIGHT("0"&MONTH({serial}),2)"#);
    let date = format!(r#"{month}&"-"&RIGHT("0"&DAY({serial}),2)"#);
    let key = match mode {
        2 => year,
        3 => format!(r#"{year}&" T"&(INT((MONTH({serial})-1)/3)+1)"#),
        4 => month,
        5 => date,
        _ => format!(r#"{date}&" "&RIGHT("0"&{hour},2)&":00""#),
    };
    let valid = format!(
        r#"IF(ISNUMBER({src}),TRUE,((({split}=5)+(LEN({day})-{second}=4))>0)*(LEN({day})-{second}<=4)*(YEAR({serial})=--{y})*(MONTH({serial})=--{b})*(DAY({serial})=--{d}))"#
    );
    format!(
        r#"IF(LEN(TRIM({src}&""))=0,"(En blanco)",IFERROR(IF(ISNUMBER({serial})*ISNUMBER({hour})*{valid},{key},{src}),{src}))"#
    )
}

fn reference(prefix: &str, row: i32, column: i32, end: Option<&str>) -> String {
    let first = format!("{prefix}{}", addr(row, column));
    if let Some(end) = end {
        let c = crate::book::col(column);
        format!("({first}:INDEX({prefix}${c}:${c},{end}))")
    } else {
        first
    }
}

pub(super) fn timeline_name(m: &Book, s: u32, b: Block, c: i32) -> String {
    let mut name = format!("HelionTime{c}");
    while (b.left..=b.right).any(|k| value(m, s, b.top, k).eq_ignore_ascii_case(&name)) {
        name.push('_');
    }
    name
}
pub(super) fn project(
    m: &Book,
    source: u32,
    p: &Spec,
    axes: &BTreeMap<i32, usize>,
    finer: &BTreeMap<i32, usize>,
    parts: &mut Parts,
) -> Option<String> {
    let b = p.data;
    let signature = format!("{source}:{b:?}:{axes:?}:{finer:?}:{}", p.fixed_range);
    if let Some(name) = parts.projections.get(&signature) {
        return Some(name.clone());
    }
    let sheets = &m.get_model().workbook.worksheets;
    let id = (1u32..).find(|id| {
        !sheets
            .iter()
            .any(|s| s.sheet_id == *id || s.name.eq_ignore_ascii_case(&format!("_HelionDates{id}")))
            && !parts
                .projections
                .values()
                .any(|n| n == &format!("_HelionDates{id}"))
    })?;
    let name = format!("_HelionDates{id}");
    let sheet = sheets[source as usize].name.replace('\'', "''");
    // Excel refresh re-reads the named reference. Keep unused formulas
    // outside that reference so they cannot add blank records to the cache.
    let width = b.right - b.left + 1 + finer.len() as i32;
    let mut tail = None;
    if !p.fixed_range
        && b.bottom < ROWS
        && let Some(table) = source::register(m, source, b, parts)
    {
        let key = format!(
            "HelionRange{id}_{}_{width}",
            table.strip_prefix("HelionData")?
        );
        if !m
            .get_model()
            .workbook
            .defined_names
            .iter()
            .any(|d| d.name.eq_ignore_ascii_case(&key))
        {
            tail = Some(format!(
                "MAX({},ROWS({table}[#Data])+{})",
                b.bottom + 1,
                b.top
            ));
            let last = crate::book::col(width);
            let top = b.top;

            let formula = format!(
                "'{name}'!$A${top}:INDEX('{name}'!${last}:${last},ROWS({table}[#Data])+{top})"
            );
            parts.dynamic_sources.insert(name.clone(), (key, formula));
        }
    }
    let mut body = format!(r#"<worksheet xmlns="{NS}"><sheetData>"#);
    let prefix = format!("'{sheet}'!");
    for r in b.top..=b.bottom + i32::from(tail.is_some()) {
        let end = tail.as_deref().filter(|_| r > b.bottom);
        write!(body, r#"<row r="{r}">"#).unwrap();
        let mut aux = String::new();
        let mut start = b.right - b.left + 2 + finer.len() as i32;
        for c in b.left..=b.right {
            let dst = addr(r, c - b.left + 1);
            let src = reference(&prefix, r, c, end);
            let (formula, kind, cached) = if r > b.bottom {
                let f = if let Some(&mode) = axes.get(&c) {
                    let f = bucket(&src, mode, r, start, &mut aux, end);
                    start += 4;
                    f
                } else {
                    format!(r#"IF(ISBLANK({src}),"",{src})"#)
                };
                (f, "str", String::new())
            } else if r > b.top
                && let Some(&mode) = axes.get(&c)
            {
                let f = bucket(&src, mode, r, start, &mut aux, end);
                start += 4;
                (
                    f,
                    "str",
                    group(&dates::label(axes, m, source, r, c)).to_string(),
                )
            } else {
                let key = native::key(m, source, r, c)?;
                let (kind, val) = match key.as_bytes()[0] {
                    b'n' => ("n", key[1..].to_string()),
                    b'b' => ("b", u8::from(&key[1..] == "true").to_string()),
                    _ => ("str", key[1..].to_string()),
                };
                (format!(r#"IF(ISBLANK({src}),"",{src})"#), kind, val)
            };
            body += &cell(&dst, &formula, kind, &cached, end.is_some());
        }
        for (i, (&col, &mode)) in finer.iter().enumerate() {
            let dst = addr(r, b.right - b.left + 2 + i as i32);
            if r == b.top {
                write!(
                    body,
                    r#"<c r="{dst}" t="inlineStr"><is><t>{}</t></is></c>"#,
                    timeline_name(m, source, b, col)
                )
                .unwrap();
            } else {
                let src = reference(&prefix, r, col, end);
                let f = bucket(&src, mode, r, start, &mut aux, end);
                start += 4;
                let v = if r > b.bottom {
                    String::new()
                } else {
                    dates::period(m, source, r, col, mode)
                        .unwrap_or_else(|| group(&value(m, source, r, col)).to_string())
                };
                body += &cell(&dst, &f, "str", &v, end.is_some());
            }
        }
        body += &aux;
        body += "</row>";
    }
    body += "</sheetData></worksheet>";
    let path = format!("worksheets/helionDates{id}.xml");
    link(
        parts,
        "xl/_rels/workbook.xml.rels".into(),
        &format!("dates{id}"),
        "worksheet",
        &path,
    );
    part(parts, format!("xl/{path}"), "worksheet", body);
    write!(
        parts.date_sheets,
        r#"<sheet name="{name}" sheetId="{id}" state="veryHidden" r:id="dates{id}"/>"#
    )
    .unwrap();
    parts.projections.insert(signature, name.clone());
    Some(name)
}
