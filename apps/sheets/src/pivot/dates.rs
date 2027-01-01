use super::*;
use ironcalc::base::formatter::dates::{date_to_serial_number, from_excel_date};
pub(super) const MODES: [&str; 7] = [
    "Automático",
    "Sin agrupar",
    "Años",
    "Trimestres",
    "Meses",
    "Días",
    "Horas",
];
type Axes = BTreeMap<i32, usize>;

fn text_date(input: &str) -> Option<f64> {
    let t = input.trim();
    let (date, time) = t.split_once(['T', ' ']).unwrap_or((t, "00:00"));
    let fields = date.split(['-', '/', '.']).collect::<Vec<_>>();
    let [a, b, c] = fields.as_slice() else {
        return None;
    };
    let (year, day) = if a.len() == 4 {
        (a, c)
    } else if c.len() == 4 {
        (c, a)
    } else {
        return None;
    };
    let serial =
        date_to_serial_number(day.parse().ok()?, b.parse().ok()?, year.parse().ok()?).ok()?;
    let mut parts = time.trim().split(':');
    let hour = parts.next()?.parse::<u32>().ok()?;
    let min = parts.next()?.parse::<u32>().ok()?;
    let sec = parts.next().unwrap_or("0").parse::<f64>().ok()?;
    if parts.next().is_some() || hour >= 24 || min >= 60 || !(0.0..60.).contains(&sec) {
        return None;
    }
    Some(serial as f64 + ((hour * 60 + min) as f64 * 60. + sec) / 86400.)
}
pub(super) fn timestamp(m: &Book, s: u32, r: i32, c: i32) -> Option<(String, u32)> {
    let serial = match m.get_model().get_cell_value_by_index(s, r, c).ok()? {
        CellValue::Number(n) => {
            let fmt = m.get_cell_style(s, r, c).ok()?.num_fmt;
            let mut quoted = false;
            let mut chars = fmt.chars();
            loop {
                match chars.next()? {
                    '"' => quoted = !quoted,
                    '\\' | '_' | '*' => {
                        chars.next()?;
                    }
                    '[' if !quoted => {
                        chars.by_ref().find(|v| *v == ']')?;
                    }
                    'd' | 'D' | 'y' | 'Y' if !quoted => break,
                    ';' if !quoted => return None,
                    _ => {}
                }
            }
            n
        }
        CellValue::String(t) => text_date(&t)?,
        _ => return None,
    };
    let dt = from_excel_date(serial.floor() as i64).ok()?.to_string();
    Some((dt, ((serial.fract() * 86400. + 0.00001) as u32).min(86399)))
}
fn month(dt: &str) -> Option<i32> {
    Some(dt[..4].parse::<i32>().ok()? * 12 + dt[5..7].parse::<i32>().ok()? - 1)
}
pub(super) fn axes(m: &Book, s: u32, p: &Spec) -> Axes {
    if p.date_mode == 1 {
        return Axes::new();
    }
    p.levels()
        .into_iter()
        .chain(p.column)
        .filter_map(|c| {
            let (mut low, mut high) = (i32::MAX, i32::MIN);
            for r in p.data.top + 1..=p.data.bottom {
                if let Some(n) = timestamp(m, s, r, c).and_then(|(dt, _)| month(&dt)) {
                    low = low.min(n);
                    high = high.max(n);
                } else if p.date_mode == 0 && !value(m, s, r, c).trim().is_empty() {
                    return None;
                }
            }
            if high < low {
                return None;
            }
            let mode = if p.date_mode != 0 {
                p.date_mode
            } else {
                match high - low {
                    0 => return None,
                    1..=11 => 4,
                    12..=35 => 3,
                    _ => 2,
                }
            };
            Some((c, mode))
        })
        .collect()
}
pub(super) fn period(m: &Book, s: u32, r: i32, c: i32, mode: usize) -> Option<String> {
    let (dt, sec) = timestamp(m, s, r, c)?;
    let n = month(&dt)?;
    let year = n / 12;
    Some(match mode {
        2 => year.to_string(),
        3 => format!("{year} T{}", n % 12 / 3 + 1),
        5 => dt,
        6 => format!("{dt} {:02}:00", sec / 3600),
        _ => format!("{year}-{:02}", n % 12 + 1),
    })
}
pub(super) fn label(a: &Axes, m: &Book, s: u32, r: i32, c: i32) -> String {
    if let Some(&mode) = a.get(&c)
        && let Some(label) = period(m, s, r, c, mode)
    {
        return label;
    }
    let raw = value(m, s, r, c);
    if a.contains_key(&c) && raw.trim().is_empty() {
        String::new()
    } else {
        raw
    }
}
#[test]
fn mixed_hours_and_blanks() {
    assert!(text_date("31/02/2024").is_none());
    assert!(text_date("2024-03-01 24:00").is_none());
    let mut m = crate::book::spanish_orders().unwrap();
    m.set_user_input(0, 1, 1, "Fecha").unwrap();

    let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    p.row = 1;
    p.column = None;
    p.date_mode = 6;
    for (r, v) in [
        "'2024-02-29T13:55:00",
        "'29/02/2024 13:00",
        "'29.02.2024 14:00",
        "",
        "",
        "'2024-03-01",
        "Pendiente",
        "=45351+55/100",
    ]
    .iter()
    .enumerate()
    {
        m.set_user_input(0, r as i32 + 2, 1, v).unwrap();
    }
    m.update_range_style(&area(0, 9, 1, 1, 1), "num_fmt", "yyyy-mm-dd hh:mm")
        .unwrap();
    m.evaluate();
    assert_eq!(timestamp(&m, 0, 9, 1).unwrap().1, 47520);
    let r = summarize(&m, &p).unwrap();
    assert_eq!(r.records, 8);
    assert!(r.rows.iter().any(|(label, _)| label == "Pendiente"));
    assert!(r.rows.iter().any(|(label, _)| label == group("")));
    assert!(
        r.rows
            .iter()
            .any(|(label, v)| label == "2024-02-29 13:00" && v[0].unwrap() >= 546.)
    );
    assert_eq!(r.rows.last().unwrap().1[0], Some(3260.));
    let sheet = publish(&mut m, p, None).unwrap();
    let data = encode(&m).unwrap();
    if let Some(path) = std::env::var_os("SHEETS_MIXED_SAMPLE") {
        std::fs::write(path, &data).unwrap();
    }
    let mut native = decode(&super::tests::native_only(data.clone())).unwrap();
    assert_eq!(native.get_worksheets_properties().len(), 3);
    for row in 2..=9 {
        let key = label(
            &axes(&m, 0, m.settings(sheet).unwrap().pivot.as_ref().unwrap()),
            &m,
            0,
            row,
            1,
        );
        assert_eq!(value(&native, 2, row, 1), group(&key), "row {row}");
    }
    native.set_user_input(0, 5, 1, "'2026-07-01T09:45").unwrap();
    native.evaluate();
    assert_eq!(value(&native, 2, 5, 1), "2026-07-01 09:00");
    let imported = native.settings(sheet).unwrap().pivot.clone().unwrap();
    native.set_selected_sheet(sheet).unwrap();
    publish(&mut native, imported.clone(), Some(sheet)).unwrap();
    assert!(
        summarize(&native, &imported)
            .unwrap()
            .rows
            .iter()
            .any(|(label, _)| label == "2026-07-01 09:00")
    );
    // Simulate an external editor resizing the Excel table and appending
    // an ISO timestamp, a label and an empty date, without updating the cache.
    let expanded = resize_mixed(&data, 0);
    for bytes in [&expanded, &super::tests::native_only(expanded.clone())] {
        let reloaded = decode(bytes).unwrap();
        let spec = reloaded.settings(sheet).unwrap().pivot.as_ref().unwrap();
        assert_eq!(spec.data.bottom, 12);
        let r = summarize(&reloaded, spec).unwrap();
        assert_eq!(r.records, 11);
        assert_eq!(r.rows.last().unwrap().1[0], Some(3320.));
        assert!(
            r.rows
                .iter()
                .any(|(k, v)| k == "2026-07-01 09:00" && v[0] == Some(10.))
        );
    }
    let large = resize_mixed(&data, 600);
    if let Some(path) = std::env::var_os("SHEETS_EXPANDED_SAMPLE") {
        std::fs::write(path, &large).unwrap();
    }
    for bytes in [&large, &super::tests::native_only(large.clone())] {
        let book = decode(bytes).unwrap();
        let spec = book.settings(sheet).unwrap().pivot.as_ref().unwrap();
        let r = summarize(&book, spec).unwrap();
        assert_eq!(spec.data.bottom, 612);
        assert_eq!(r.records, 611);
        assert_eq!(r.rows.last().unwrap().1[0], Some(4520.));
        assert!(
            r.rows
                .iter()
                .any(|(k, v)| k == "2026-08-05 12:00" && v[0] == Some(1200.))
        );
    }
    // Compare an external resize against two complete exports with identical data.
    let mut full = decode(&large).unwrap();
    for (fixed, output) in [
        (false, "SHEETS_COMPLETE_SAMPLE"),
        (true, "SHEETS_FIXED_SAMPLE"),
    ] {
        let mut spec = full.settings(sheet).unwrap().pivot.clone().unwrap();
        spec.fixed_range = fixed;
        full.set_selected_sheet(sheet).unwrap();
        publish(&mut full, spec, Some(sheet)).unwrap();
        let bytes = encode(&full).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        assert_eq!(zip.by_name("xl/tables/table1.xml").is_ok(), !fixed);
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut zip.by_name("xl/workbook.xml").unwrap(), &mut xml)
            .unwrap();
        assert_eq!(xml.contains("ROWS(HelionData1[#Data])"), !fixed);
        if let Some(path) = std::env::var_os(output) {
            std::fs::write(path, &bytes).unwrap();
        }
        let saved = decode(&bytes).unwrap();
        let pivot = saved.settings(sheet).unwrap().pivot.as_ref().unwrap();
        let summary = summarize(&saved, pivot).unwrap();
        assert_eq!(summary.records, 611);
        assert_eq!(summary.rows.last().unwrap().1[0], Some(4520.));
    }
    let copy = decode(&data).unwrap();
    assert_eq!(copy.get_worksheets_properties().len(), 2);
    let q = copy.settings(sheet).unwrap().pivot.as_ref().unwrap();
    assert_eq!(
        decode(&encode(&copy).unwrap())
            .unwrap()
            .get_worksheets_properties()
            .len(),
        2
    );
    for (mode, expected) in [
        (2, "2024"),
        (3, "2024 T1"),
        (4, "2024-02"),
        (5, "2024-02-29"),
    ] {
        let mut draft = q.clone();
        draft.date_mode = mode;
        m.set_selected_sheet(sheet).unwrap();
        publish(&mut m, draft, Some(sheet)).unwrap();
        let raw = decode(&super::tests::native_only(encode(&m).unwrap())).unwrap();
        assert_eq!(value(&raw, 2, 2, 1), expected);
        assert_eq!(value(&raw, 2, 5, 1), group(""));
        assert_eq!(value(&raw, 2, 8, 1), "Pendiente");
    }
    assert_eq!(q.date_mode, 6);
    assert_eq!(summarize(&copy, q).unwrap().rows, r.rows);
}

#[test]
fn time_buckets() {
    let mut m = crate::book::spanish_orders().unwrap();
    m.set_user_input(0, 1, 1, "Fecha").unwrap();

    let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    p.row = 1;
    p.column = None;
    for (i, (year, month)) in [
        (2023, 12),
        (2024, 1),
        (2024, 2),
        (2024, 3),
        (2024, 4),
        (2024, 5),
        (2024, 6),
        (2025, 1),
    ]
    .into_iter()
    .enumerate()
    {
        m.set_user_input(
            0,
            2 + i as i32,
            1,
            &date_to_serial_number(1, month, year).unwrap().to_string(),
        )
        .unwrap();
    }
    assert!(axes(&m, 0, &p).is_empty());
    m.update_range_style(&area(0, 2, 1, 8, 1), "num_fmt", "yyyy-mm-dd")
        .unwrap();
    assert_eq!(axes(&m, 0, &p)[&1], 3);
    for (mode, first, count) in [
        (0, "2023 T4", 4),
        (2, "2023", 3),
        (4, "2023-12", 8),
        (1, "2023-12-01", 8),
    ] {
        p.date_mode = mode;
        let report = summarize(&m, &p).unwrap();
        assert_eq!(report.rows[0].0, first);
        assert_eq!(report.rows.len(), count + usize::from(p.totals));
        assert_eq!(report.rows.last().unwrap().1[0], Some(3260.));
    }
    let mut quarterly = p.clone();
    quarterly.date_mode = 0;
    quarterly.floating.insert(2, (795, 42));
    let sheet = publish(&mut m, quarterly, None).unwrap();
    let (b, values) = m
        .settings(sheet)
        .unwrap()
        .pivot
        .as_ref()
        .unwrap()
        .chart_area()
        .unwrap();
    m.settings_mut(sheet).charts.push(charts::Chart {
        pivot: Some(0),
        title: "Ventas por trimestre".into(),
        kind: 0,
        palette: 0,
        finish: 1,
        depth: false,
        projection: Default::default(),
        labels: true,
        start: b.top + 1,
        end: b.bottom,
        category: b.left,
        values,
        anchor: (2, 4),
    });
    let bytes = encode_named(&m, "Helion-Sheets-RC23-Ejemplo.xlsx").unwrap();
    let mut native = decode(&super::tests::native_only(bytes.clone())).unwrap();
    let d = native.settings(sheet).unwrap();
    let q = d.pivot.as_ref().unwrap();
    assert_eq!(q.date_mode, 3);
    assert_eq!(q.floating.get(&2), Some(&(795, 42)));
    assert_eq!(d.charts[0].pivot, Some(0));
    assert_eq!(summarize(&native, q).unwrap().rows.len(), 5);
    // Change a source date outside the original range and refresh without
    // any private settings. The new year must be visible in the series.
    let q = q.clone();
    native
        .set_user_input(
            0,
            9,
            1,
            &date_to_serial_number(1, 7, 2026).unwrap().to_string(),
        )
        .unwrap();
    native.set_selected_sheet(sheet).unwrap();
    publish(&mut native, q, Some(sheet)).unwrap();
    let changed = decode(&super::tests::native_only(encode(&native).unwrap())).unwrap();
    let pts = changed.settings(sheet).unwrap().charts[0].points(&changed, sheet, false);
    assert_eq!(pts.last(), Some(&("2026 T3".into(), Some(540.))));
    let mut reopened = decode(&bytes).unwrap();
    assert!(!reopened.compatibility.contains(&"Segmentaciones de datos"));
    let mut q = reopened.settings(sheet).unwrap().pivot.clone().unwrap();
    q.slices.insert(2, BTreeSet::from(["Norte".into()]));
    reopened.set_selected_sheet(sheet).unwrap();
    publish(&mut reopened, q, Some(sheet)).unwrap();
    let points = reopened.settings(sheet).unwrap().charts[0].points(&reopened, sheet, false);
    assert_eq!(
        points,
        vec![
            ("2024 T1".into(), Some(706.)),
            ("2024 T2".into(), Some(470.))
        ]
    );
    if let Some(path) = std::env::var_os("SHEETS_QUARTERLY_SAMPLE") {
        std::fs::write(path, bytes).unwrap();
    }
    m.set_selected_sheet(0).unwrap();
    p.row = 2;
    p.column = Some(1);
    p.date_mode = 2;
    let s = publish(&mut m, p, None).unwrap();
    let copy = decode(&encode(&m).unwrap()).unwrap();
    let p = copy.settings(s).unwrap().pivot.as_ref().unwrap();
    assert_eq!(p.date_mode, 2);
    assert_eq!(summarize(&copy, p).unwrap().headings.len(), 5);
}

#[cfg(test)]
fn resize_mixed(data: &[u8], extra: i32) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    let mut input = zip::ZipArchive::new(Cursor::new(data)).unwrap();
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut f = input.by_index(i).unwrap();
        let path = f.name().unwrap().into_owned();
        if !matches!(
            path.as_str(),
            "xl/tables/table1.xml" | "xl/worksheets/sheet1.xml"
        ) {
            out.raw_copy_file(f).unwrap();
            continue;
        }
        let mut xml = String::new();
        f.read_to_string(&mut xml).unwrap();
        xml = xml.replace("A1:G9", &format!("A1:G{}", 12 + extra));
        if path.starts_with("xl/worksheets") {
            let rows = r#"<row r="10"><c r="A10" t="inlineStr"><is><t>2026-07-01T09:45</t></is></c><c r="F10"><v>10</v></c></row><row r="11"><c r="A11" t="inlineStr"><is><t>Pendiente</t></is></c><c r="F11"><v>20</v></c></row><row r="12"><c r="F12"><v>30</v></c></row>"#;
            let mut rows = rows.to_owned();
            for r in 13..13 + extra {
                rows += &format!(
                    r#"<row r="{r}"><c r="A{r}" t="inlineStr"><is><t>2026-08-05T12:35</t></is></c><c r="F{r}"><v>2</v></c></row>"#
                );
            }
            xml.insert_str(xml.find("</sheetData>").unwrap(), &rows);
        }
        out.start_file(path, zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(xml.as_bytes()).unwrap();
    }
    out.finish().unwrap().into_inner()
}
