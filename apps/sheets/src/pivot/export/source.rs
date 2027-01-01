use super::*;

// Give identical source ranges one ListObject, even across independent caches.
pub(super) fn register(m: &Book, s: u32, b: Block, parts: &mut Parts) -> Option<String> {
    for (sheet, range, name) in &parts.tables {
        if *sheet != s {
            continue;
        }
        if b == *range {
            return Some(name.clone());
        }
        if range.left <= b.right
            && range.right >= b.left
            && range.top <= b.bottom
            && range.bottom >= b.top
        {
            return None;
        }
    }
    if let Some(f) = m.settings(s).and_then(|d| d.filter.as_ref()) {
        let r = f.block;
        if r.left <= b.right
            && r.right >= b.left
            && r.top <= b.bottom
            && r.bottom >= b.top
            && (r.top != b.top || r.left != b.left || r.right != b.right || r.bottom > b.bottom)
        {
            return None;
        }
    }
    if m.get_merged_cells(s).ok()?.iter().any(|g| {
        g.row <= b.bottom
            && g.last_row() >= b.top
            && g.column <= b.right
            && g.last_column() >= b.left
    }) {
        return None;
    }
    let n = parts.tables.len() + 1;
    let name = format!("HelionData{n}");
    if m.get_model()
        .workbook
        .defined_names
        .iter()
        .any(|d| d.name.eq_ignore_ascii_case(&name))
    {
        return None;
    }
    let mut columns = String::new();
    for c in b.left..=b.right {
        let CellValue::String(v) = m.get_model().get_cell_value_by_index(s, b.top, c).ok()? else {
            return None;
        };
        if v.trim().is_empty() || v.encode_utf16().count() > 255 || v != value(m, s, b.top, c) {
            return None;
        }
        columns += &format!(
            r#"<tableColumn id="{}" name="{}"/>"#,
            c - b.left + 1,
            xml(&v)
        );
    }
    let span = format!("{}:{}", addr(b.top, b.left), addr(b.bottom, b.right));
    part(
        parts,
        format!("xl/tables/table{n}.xml"),
        "table",
        format!(
            r#"<table xmlns="{NS}" id="{n}" name="{name}" displayName="{name}" ref="{span}" totalsRowShown="0"><tableColumns count="{}">{columns}</tableColumns><tableStyleInfo showFirstColumn="0" showLastColumn="0" showRowStripes="0" showColumnStripes="0"/></table>"#,
            b.right - b.left + 1
        ),
    );
    link(
        parts,
        format!("xl/worksheets/_rels/sheet{}.xml.rels", s + 1),
        &format!("data{n}"),
        "table",
        &format!("../tables/table{n}.xml"),
    );
    parts.tables.push((s, b, name.clone()));
    Some(name)
}

#[test]
fn source_table_reuse_and_fixed_opt_out() {
    let mut m = crate::book::spanish_orders().unwrap();
    let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    p.fixed_range = true;
    let sheet = publish(&mut m, p.clone(), None).unwrap();
    let mut p = m.settings(sheet).unwrap().pivot.clone().unwrap();
    let mut out = Parts::default();
    assert!(
        serialize(&m, sheet, &p, &mut out)
            .unwrap()
            .cache
            .contains("worksheetSource ref=")
    );
    assert!(out.tables.is_empty());
    p.fixed_range = false;
    for _ in 0..2 {
        assert!(
            serialize(&m, sheet, &p, &mut out)
                .unwrap()
                .cache
                .contains(r#"worksheetSource name="HelionData1" sheet="Pedidos""#)
        );
    }
    assert_eq!(out.tables.len(), 1);
    let mut overlap = p.data;
    overlap.bottom -= 1;
    assert_eq!(register(&m, 0, overlap, &mut out), None);
}
