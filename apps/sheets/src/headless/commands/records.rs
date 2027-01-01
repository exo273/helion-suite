use super::*;

fn collect(rows: impl IntoIterator<Item = Res<Vec<String>>>) -> Res<Value> {
    let mut rows = rows.into_iter();
    let header = rows.next().ok_or("Missing header row")??;
    let names = header.iter().map(|s| s.trim()).collect::<Vec<_>>();
    let mut seen = HashSet::new();
    for name in &names {
        if name.is_empty() || !seen.insert(name.to_lowercase()) {
            return Err(format!("Blank or duplicate column: {name}"));
        }
    }
    let mut result = vec![];
    for (i, row) in rows.enumerate() {
        let row = row?;
        if row.len() != names.len() || (i + 2) * names.len() > book::LIMIT as usize {
            return Err(format!(
                "Inconsistent width or cell limit exceeded at row {}",
                i + 2
            ));
        }
        if row.iter().all(|s| s.trim().is_empty()) {
            continue;
        }
        let record = names
            .iter()
            .zip(row)
            .map(|(k, v)| (k.to_string(), Value::String(v)))
            .collect();
        result.push(Value::Object(record));
    }
    if result.is_empty() {
        return Err("No data rows".into());
    }
    Ok(Value::Array(result))
}

pub(super) fn read(a: &Args) -> Res<Value> {
    let ext = extension(&a.input);
    if matches!(ext.as_str(), "csv" | "tsv") {
        if a.sheet.is_some() || a.index.is_some_and(|n| n != 0) {
            return Err("CSV has a single unnamed sheet".into());
        }
        let text = std::fs::read_to_string(&a.input).map_err(|e| e.to_string())?;
        let (sep, src) = book::detect_with_quote(text.trim_start_matches('\u{feff}'), b'"', 0);
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .delimiter(if ext == "tsv" { b'\t' } else { sep })
            .from_reader(src.as_bytes());
        return collect(reader.records().map(|r| {
            r.map(|r| r.iter().map(str::to_owned).collect())
                .map_err(|e| e.to_string())
        }));
    }
    if !matches!(ext.as_str(), "xlsx" | "xlsm" | "ods" | "ots") {
        return Err("Expected CSV, TSV, XLSX, XLSM or ODS".into());
    }
    let mut m = files::import(&a.input, &|_| Ok(()))?;
    let s = match &a.sheet {
        Some(name) => sheet(&m, name)?,
        None => u32::try_from(a.index.unwrap_or(0)).map_err(|_| "Sheet index out of range")?,
    };
    if s as usize >= m.get_worksheets_properties().len() {
        return Err("Sheet not found".into());
    }
    m.evaluate();
    let (h, w) = book::dim(&m, s);
    book::check(&book::area(s, 1, 1, h, w))?;
    collect((1..=h).map(|r| {
        (1..=w)
            .map(|c| {
                if m.get_model().get_cell_type(s, r, c)?
                    == ironcalc::base::types::CellType::ErrorValue
                {
                    return Err(format!("Calculation error at {}", addr(r, c)));
                }
                m.get_formatted_cell_value(s, r, c)
            })
            .collect()
    }))
}

#[test]
fn require_distinct_headers_and_skip_empty_rows() {
    let row = |a: &str, b: &str| Ok(vec![a.to_string(), b.to_string()]);
    assert!(collect([row("A", " a "), row("1", "2")]).is_err());
    assert_eq!(
        collect([row("id", "name"), row("", ""), row("001", "=2+2")]).unwrap(),
        json!([{"id":"001","name":"=2+2"}])
    );
}
