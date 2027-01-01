mod slicers;
mod time;
// Read only local OOXML parts. Leave Excel's saved grid intact until explicit refresh.
use super::*;
use roxmltree::{Document, Node};
type Tables = BTreeMap<String, (u32, Block)>;

fn block(reference: &str) -> Option<Block> {
    let text = reference.replace('$', "");
    let (a, b) = text.split_once(':')?;
    let (top, left) = parse(a)?;
    let (bottom, right) = parse(b)?;
    let b = Block {
        top,
        left,
        bottom,
        right,
    };
    check(&b.range(0)).ok()?;
    Some(b)
}
fn parts(path: &str, read: &mut impl FnMut(&str) -> Res<String>) -> Vec<(String, String)> {
    let Some((dir, name)) = path.rsplit_once('/') else {
        return vec![];
    };
    let Ok(xml) = read(&format!("{dir}/_rels/{name}.rels")) else {
        return vec![];
    };
    let Ok(doc) = Document::parse(&xml) else {
        return vec![];
    };
    doc.root_element()
        .children()
        .filter_map(|rel| {
            if rel.attribute("TargetMode") == Some("External") {
                return None;
            }
            let kind = rel.attribute("Type")?.rsplit('/').next()?;
            let target = rel.attribute("Target")?;
            let mut path = if target.starts_with('/') {
                vec![]
            } else {
                dir.split('/').collect::<Vec<_>>()
            };
            for part in target.split('/') {
                match part {
                    "" | "." => (),
                    ".." => {
                        path.pop()?;
                    }
                    _ => path.push(part),
                }
            }
            let path = path.join("/");
            (path.starts_with("xl/") && path.ends_with(".xml")).then(|| (kind.into(), path))
        })
        .collect()
}
pub(crate) fn import(
    m: &mut Book,
    paths: &[(u32, String)],
    read: &mut impl FnMut(&str) -> Res<String>,
) {
    let sheet_paths = paths;
    let mut tables = Tables::new();
    let mut controls = Vec::new();
    let mut pivots = BTreeMap::<u32, Vec<String>>::new();
    for (s, path) in paths {
        for (kind, part) in parts(path, read) {
            if kind == "timeline" || kind == "drawing" {
                controls.push((*s, kind, part));
                continue;
            }
            if kind == "pivotTable" {
                pivots.entry(*s).or_default().push(part);
                continue;
            }
            if kind == "table"
                && let Ok(xml) = read(&part)
                && let Ok(d) = Document::parse(&xml)
            {
                let t = d.root_element();
                if t.attribute("name")
                    .is_some_and(|name| name.starts_with("HelionData"))
                    && child(t, "autoFilter").is_some()
                    && m.settings(*s).is_none_or(|d| d.filter.is_none())
                {
                    let _ = crate::validation::parse_sheet(m, *s, &xml);
                }
                if let Some(mut b) = t.attribute("ref").and_then(block)
                    && t.attribute("headerRowCount") != Some("0")
                {
                    if t.attribute("totalsRowCount") == Some("1") {
                        b.bottom -= 1
                    }
                    for name in [t.attribute("name"), t.attribute("displayName")]
                        .into_iter()
                        .flatten()
                    {
                        tables.insert(name.to_uppercase(), (*s, b));
                    }
                }
            }
        }
    }
    // Reconstruct only our own named projections. Never execute arbitrary
    // defined-name expressions to locate a pivot source.
    let mut originals = Tables::new();
    if let Ok(xml) = read("xl/workbook.xml")
        && let Ok(wb) = Document::parse(&xml)
    {
        for node in wb.descendants().filter(|n| n.has_tag_name("definedName")) {
            let Some(key) = node.attribute("name") else {
                continue;
            };
            let Some(suffix) = key.strip_prefix("HelionRange") else {
                continue;
            };
            let mut nums = suffix.split('_').map(str::parse::<u32>);
            let (Some(Ok(id)), Some(Ok(number)), Some(Ok(width)), None) =
                (nums.next(), nums.next(), nums.next(), nums.next())
            else {
                continue;
            };
            let table = format!("HelionData{number}");
            let Some(&(src, b)) = tables.get(&table.to_uppercase()) else {
                continue;
            };
            let name = format!("_HelionDates{id}");
            let f = node.text().unwrap_or_default();
            if !(2..=256).contains(&width)
                || !f.contains(&name)
                || !f.contains(&format!("ROWS({table})"))
                    && !f.contains(&format!("ROWS({table}[#Data])"))
            {
                continue;
            }
            originals.insert(key.to_uppercase(), (src, b));
            if let Some(aux) = m
                .get_worksheets_properties()
                .iter()
                .position(|w| w.name == name)
            {
                tables.insert(
                    key.to_uppercase(),
                    (
                        aux as u32,
                        Block {
                            left: 1,
                            right: width as i32,
                            ..b
                        },
                    ),
                );
            }
        }
    }
    let levels = time::levels(controls, read).unwrap_or_default();
    for (s, paths) in pivots {
        if paths.len() != 1 {
            continue;
        }
        let path = &paths[0];
        let Some((_, cache)) = parts(path, read)
            .into_iter()
            .find(|(kind, _)| kind == "pivotCacheDefinition")
        else {
            continue;
        };
        let (Ok(xml), Ok(cache)) = (read(path), read(&cache)) else {
            continue;
        };
        // Excel may have extended the table or changed the selection while
        // preserving our extension. Only merge a matching local source.
        if let Some(mut p) = m.settings(s).and_then(|d| d.pivot.clone()) {
            if !p.fixed_range
                && let Ok(doc) = Document::parse(&cache)
                && let Some(name) = doc
                    .descendants()
                    .find(|n| n.has_tag_name("worksheetSource"))
                    .and_then(|n| n.attribute("name"))
                && let Some(&(sheet, b)) = originals
                    .get(&name.to_uppercase())
                    .or_else(|| tables.get(&name.to_uppercase()))
                && p.sheet(m) == Ok(sheet)
                && b.top == p.data.top
                && b.left == p.data.left
                && b.right == p.data.right
                && b.bottom > p.data.bottom
            {
                p.data.bottom = b.bottom;
            }
            let _ = time::load(m, s, &mut p, &levels, &xml, read);
            m.settings_mut(s).pivot = Some(p);
        } else if let Some(mut spec) = definition(m, &xml, &cache, &tables) {
            if let Some((_, ws)) = sheet_paths.iter().find(|(sheet, _)| *sheet == s) {
                let rels = parts(ws, read);
                let _ = time::load(m, s, &mut spec, &levels, &xml, read);
                let _ = slicers::load(m, s, &mut spec, &rels, &xml, &cache, read);
            }
            m.settings_mut(s).pivot = Some(spec);
        }
    }
}

fn yes(n: Node, key: &str) -> bool {
    matches!(n.attribute(key), Some("true" | "1"))
}
fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children().find(|c| c.has_tag_name(name))
}
fn index(n: Node, key: &str) -> Option<usize> {
    n.attribute(key)?.parse().ok()
}
fn operation(name: &str) -> Option<usize> {
    Some(match name {
        "sum" => 0,
        "count" | "countA" => 1,
        "average" | "avg" => 2,
        "min" => 3,
        "max" => 4,
        "countNums" => 5,
        "product" => 6,
        "stdDev" => 7,
        "var" => 8,
        _ => return None,
    })
}
fn definition(m: &Book, xml: &str, cache: &str, tables: &Tables) -> Option<Spec> {
    let doc = Document::parse(xml).ok()?;
    let t = doc.root_element();
    let cd = Document::parse(cache).ok()?;
    let root = cd.root_element();
    let source = child(root, "cacheSource")?;
    if source.attribute("type")? != "worksheet" || child(t, "calculatedItems").is_some() {
        return None;
    }
    let ws = child(source, "worksheetSource")?;
    if ws.attributes().any(|a| a.name() == "id") {
        return None;
    }
    let (s, b) = if let Some(name) = ws.attribute("name") {
        *tables.get(&name.to_uppercase())?
    } else {
        let name = ws.attribute("sheet")?;
        let i = m
            .get_worksheets_properties()
            .iter()
            .position(|w| w.name == name)?;
        (i as u32, block(ws.attribute("ref")?)?)
    };
    if b.bottom <= b.top || b.right <= b.left || b.right - b.left >= 256 {
        return None;
    }
    let location = child(t, "location")?;
    let dest = block(location.attribute("ref")?)?;
    let headers = index(location, "firstDataRow")?;
    if !matches!(headers, 1 | 2) || index(location, "firstDataCol")? != 1 {
        return None;
    }
    let mut p = Spec::new(m, s, b);
    if let Some(filters) = child(t, "filters") {
        time::filters(&mut p, filters)?;
    }
    p.date_mode = 1;
    p.offset = (dest.top - 1, dest.left - 1);
    p.height = dest.bottom - dest.top + 1;
    p.width = dest.right - dest.left + 1;
    p.extra_header = headers == 2;
    if p.height <= headers as i32 || p.width < 2 {
        return None;
    }
    let field = |i: usize| (i <= (b.right - b.left) as usize).then(|| b.left + i as i32);
    let cache_fields = child(root, "cacheFields")?
        .children()
        .filter(|c| c.has_tag_name("cacheField"))
        .collect::<Vec<_>>();
    let physical = (b.right - b.left + 1) as usize;
    if !(physical..=physical + 12).contains(&cache_fields.len()) {
        return None;
    }
    // Excel exposes a virtual year and a period as consecutive fields.
    // Collapse the pair into one Helion axis only if they share a date base.
    let mut grouped = BTreeMap::new();
    let mut axes = |n: Node| {
        let mut out = Vec::new();
        let mut previous = None;
        for f in n.children().filter(|v| v.has_tag_name("field")) {
            let id = f.attribute("x")?.parse::<i32>().ok()?;
            if id < physical as i32 {
                out.push(id);
                previous = None;
                continue;
            }
            let group = child(*cache_fields.get(id as usize)?, "fieldGroup")?;
            let base = index(group, "base")?;
            if base >= physical {
                return None;
            }
            let mode = match child(group, "rangePr")?.attribute("groupBy")? {
                "years" => 2,
                "quarters" => 3,
                "months" => 4,
                _ => return None,
            };
            if previous != Some(base) {
                out.push(base as i32);
            }
            grouped.insert(base, mode);
            previous = Some(base);
        }
        Some(out)
    };
    let rows = axes(child(t, "rowFields")?)?;
    if !(1..=4).contains(&rows.len()) {
        return None;
    }
    p.row = field(usize::try_from(rows[0]).ok()?)?;
    if rows.len() >= 2 {
        for &i in &rows[2..] {
            p.deeper.push(field(usize::try_from(i).ok()?)?);
        }
        p.detail = Some(field(usize::try_from(rows[1]).ok()?)?);
        for row in child(t, "rowItems")?
            .children()
            .filter(|n| n.has_tag_name("i"))
        {
            let depth = index(row, "r").unwrap_or(0);
            if depth >= rows.len() {
                return None;
            }
            match row.attribute("t").unwrap_or("data") {
                "data" => p.layout.push(if depth + 1 == rows.len() {
                    -1
                } else {
                    -2 - depth as i32
                }),
                "grand" => (),
                kind => {
                    let op = if kind == "default" {
                        15
                    } else {
                        match kind {
                            "count" => 5,
                            "countA" => 1,
                            _ => operation(kind)? as i32,
                        }
                    };
                    p.layout.push(op + 16 * depth as i32);
                }
            }
        }
    }
    let mut values_axis = false;
    if let Some(cols) = child(t, "colFields") {
        for c in axes(cols)? {
            if c == -2 && !values_axis {
                values_axis = true
            } else if !values_axis && p.column.is_none() {
                p.column = Some(field(usize::try_from(c).ok()?)?)
            } else {
                return None;
            }
        }
    }
    if let Some(&mode) = grouped.values().next() {
        if grouped.values().any(|&m| m != mode) {
            return None;
        }
        p.date_mode = mode;
    }
    let measures = child(t, "dataFields")?
        .children()
        .filter(|n| n.has_tag_name("dataField"))
        .collect::<Vec<_>>();
    if measures.is_empty() || measures.len() > 3 || (measures.len() > 1 && !values_axis) {
        return None;
    }
    let operands = cache_fields[..physical]
        .iter()
        .map(|n| {
            Some(format!(
                "'{}'",
                n.attribute("name")?.replace(char::from(39), "''")
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    for (i, data) in measures.into_iter().enumerate() {
        let fld = index(data, "fld")?;
        let (measure, calc) = if fld < physical {
            (field(fld)?, None)
        } else {
            if i == 0 {
                return None;
            }
            let formula = cache_fields.get(fld)?.attribute("formula")?;
            let (left, tail) = operands
                .iter()
                .enumerate()
                .filter_map(|(idx, name)| Some((idx, formula.strip_prefix(name)?)))
                .find(|(_, tail)| MATH.iter().any(|op| tail.starts_with(op)))?;
            let operator = MATH.iter().position(|op| tail.starts_with(op))?;
            let right = field(operands.iter().position(|name| name == &tail[1..])?)?;
            (field(left)?, Some(Calculation { right, operator }))
        };
        let caption = data.attribute("name").map(str::to_string);
        let op = operation(data.attribute("subtotal").unwrap_or("sum"))?;
        let show = match data.attribute("showDataAs").unwrap_or("normal") {
            "normal" => 0,
            "percentOfTotal" => 1,
            "percentOfRow" => 2,
            "percentOfCol" => 3,
            _ => return None,
        };
        if i == 0 {
            p.op = op;
            p.measure = measure;
            p.caption = caption;
            p.show = show
        } else if show == p.show {
            p.measures.push(Measure {
                calc,
                field: measure,
                op,
                caption,
            })
        } else {
            return None;
        }
    }
    for role in &mut p.layout {
        if *role % 16 == 15 {
            *role += p.op as i32 - 15
        }
        if *role >= 0 && !p.subtotals.contains(&(*role as usize % 16)) {
            p.subtotals.push(*role as usize % 16)
        }
    }
    p.visible = false;
    let enabled = |k: &str| !matches!(t.attribute(k), Some("0" | "false"));
    p.totals = enabled("colGrandTotals");
    if p.column.is_some() && p.totals != enabled("rowGrandTotals") {
        return None;
    }
    let fields = child(t, "pivotFields")?
        .children()
        .filter(|c| c.has_tag_name("pivotField"))
        .collect::<Vec<_>>();
    if fields.len() != cache_fields.len() {
        return None;
    }
    let mut pages = BTreeMap::new();
    if let Some(pf) = child(t, "pageFields") {
        for page in pf.children().filter(|c| c.has_tag_name("pageField")) {
            let i = index(page, "fld")?;
            field(i)?;
            if page.attribute("item").is_some() {
                pages.insert(i, index(page, "item")?);
            }
        }
    }
    for (i, pf) in fields.into_iter().enumerate() {
        let cf = cache_fields[i];
        if i >= physical {
            if child(cf, "fieldGroup").is_none() {
                cf.attribute("formula")?;
            }
            continue;
        }
        let c = field(i)?;
        if cf.attribute("formula").is_some()
            || (child(cf, "fieldGroup").is_some() && !grouped.contains_key(&i))
            || yes(pf, "autoShow")
            || cf.attribute("name")?.to_uppercase() != value(m, s, b.top, c).to_uppercase()
        {
            return None;
        }
        let Some(items) = child(pf, "items") else {
            if pages.contains_key(&i) {
                return None;
            }
            continue;
        };
        let items = items
            .children()
            .filter(|n| n.has_tag_name("item"))
            .collect::<Vec<_>>();
        if let Some(shared) = child(cf, "sharedItems") {
            let values = shared
                .children()
                .filter(|n| n.is_element())
                .collect::<Vec<_>>();
            for (position, item) in items.iter().enumerate() {
                if let Some(v) = index(*item, "x").and_then(|x| values.get(x))
                    && v.has_tag_name("s")
                    && let Some(text) = v.attribute("v")
                {
                    p.rank
                        .entry(c)
                        .or_default()
                        .insert(text.to_uppercase(), position);
                }
            }
        }
        let selected = pages.get(&i).copied();
        if let Some(j) = selected {
            index(*items.get(j)?, "x")?;
        }
        if selected.is_none() && !items.iter().any(|n| yes(*n, "h")) {
            continue;
        }
        let values = child(cf, "sharedItems")?
            .children()
            .filter(|n| n.is_element())
            .collect::<Vec<_>>();
        for (j, item) in items.iter().enumerate() {
            if yes(*item, "h")
                || (selected.is_some_and(|k| j != k) && item.attribute("x").is_some())
            {
                let v = values.get(index(*item, "x")?)?;
                p.excluded.entry(c).or_default().insert(cache_key(*v)?);
            }
        }
    }
    p.valid().then_some(p)
}
fn cache_key(n: Node) -> Option<String> {
    let v = n.attribute("v").unwrap_or_default();
    Some(match n.tag_name().name() {
        "s" => format!("s{v}"),
        "m" => "m".into(),
        "n" => format!("n{}", v.parse::<f64>().ok()?),
        "b" => format!("b{}", yes(n, "v")),
        "d" => {
            let mut serial = f64::from(timeline::serial(v)?);
            if let Some((_, stamp)) = v.split_once('T') {
                let mut parts = stamp.split(':');
                let h = parts.next()?.parse::<f64>().ok()?;
                let m = parts.next()?.parse::<f64>().ok()?;
                let sec = parts.next()?.parse::<f64>().ok()?;
                serial += (3600. * h + 60. * m + sec) / 86400.;
            }
            format!("n{serial}")
        }
        _ => return None,
    })
}
pub(super) fn key(m: &Book, s: u32, r: i32, c: i32) -> Option<String> {
    Some(match m.get_model().get_cell_value_by_index(s, r, c).ok()? {
        CellValue::Number(n) => format!("n{n}"),
        CellValue::Boolean(b) => format!("b{b}"),
        CellValue::String(t) => format!("s{t}"),
        CellValue::None => "m".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_source_only() {
        let mut m = empty();
        paste(&mut m, 0, 1, 1, "Group\tValue\na\t10\nb\t20", 9).unwrap();
        let sheet = m.get_worksheets_properties()[0].name.clone();
        let cache = format!(
            r#"<pivotCacheDefinition><cacheSource type="worksheet"><worksheetSource sheet="{sheet}" ref="A1:B3"/></cacheSource><cacheFields><cacheField name="Group"/><cacheField name="Value"/></cacheFields></pivotCacheDefinition>"#
        );
        let xml = r#"<pivotTableDefinition><location ref="D5:E8" firstDataRow="1" firstDataCol="1"/><pivotFields><pivotField/><pivotField/></pivotFields><rowFields><field x="0"/></rowFields><dataFields><dataField name="Total Value" fld="1" subtotal="sum"/></dataFields></pivotTableDefinition>"#;
        let parse = |x: &str, c: &str| definition(&m, x, c, &Tables::new());
        assert!(parse(xml, &cache.replace("worksheet", "external")).is_none());
        assert!(parse(&xml.replace("sum", "unknown"), &cache).is_none());
        assert!(
            parse(
                &xml.replace("</rowFields>", r#"<field x="1"/></rowFields>"#),
                &cache
            )
            .is_none()
        );
        let p = parse(xml, &cache).unwrap();
        assert_eq!(p.offset, (4, 3));
        m.settings_mut(0).pivot = Some(p.clone());
        publish(&mut m, p, Some(0)).unwrap();
        assert_eq!(value(&m, 0, 1, 1), "Group");
        let f = crate::formulas::translate(&m, 0, (1, 7), r#"=GETPIVOTDATA("Total Value",D5)"#);
        m.set_user_input(0, 1, 7, &f).unwrap();
        let copy = decode(&encode(&m).unwrap()).unwrap();
        assert_eq!(value(&copy, 0, 1, 7), "30");
        let mut p = copy.settings(0).unwrap().pivot.clone().unwrap();
        p.data.bottom = 4;
        let mut m = copy;
        m.set_user_input(0, 4, 1, "c").unwrap();
        m.set_user_input(0, 4, 2, "5").unwrap();
        m.set_user_input(0, 9, 4, "Keep").unwrap();
        assert!(publish(&mut m, p, Some(0)).is_err());
        assert_eq!(value(&m, 0, 9, 4), "Keep");
    }
    #[test]
    #[ignore = "Set SHEETS_NATIVE_PIVOTS to the directory of reference workbooks"]
    fn excel_pivots() {
        let dir = std::path::PathBuf::from(std::env::var("SHEETS_NATIVE_PIVOTS").unwrap());
        for (name, expected) in [
            ("poi", 2),
            ("PivotTableWithBorder", 1),
            ("LoadPivotTables", 3),
            ("PivotTableWithTableSource", 1),
        ] {
            let mut m = decode(&fs::read(dir.join(format!("{name}.xlsx"))).unwrap()).unwrap();
            let mut count = 0;
            for s in 0..m.get_worksheets_properties().len() as u32 {
                let Some(p) = m.settings(s).and_then(|d| d.pivot.clone()) else {
                    continue;
                };
                count += 1;
                let (r, c) = p.offset;
                let numeric = |m: &Book, row, col| {
                    m.get_model().get_cell_value_by_index(s, row, col).unwrap()
                };
                let original = numeric(&m, r + p.height, c + p.width);
                let dims = (p.height, p.width);
                let original_cells = if p.detail.is_some() {
                    (1..=p.height)
                        .flat_map(|rr| (2..=p.width).map(move |cc| (rr, cc)))
                        .filter_map(|(rr, cc)| match numeric(&m, r + rr, c + cc) {
                            CellValue::Number(x) => Some((rr, cc, x)),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                } else {
                    vec![]
                };
                println!("{name} {s} origin {r},{c} total {original:?}");
                m.set_selected_sheet(s).unwrap();
                publish(&mut m, p, Some(s)).unwrap();
                let p = m.settings(s).unwrap().pivot.clone().unwrap();
                let current = numeric(&m, r + p.height, c + p.width);
                if p.detail.is_some() {
                    assert_eq!(dims, (p.height, p.width));
                    println!("reference cells {}", original_cells.len());
                    for (rr, cc, x) in original_cells {
                        let v = numeric(&m, r + rr, c + cc);
                        assert!(
                            matches!(v,CellValue::Number(y) if (x-y).abs()<1e-8),
                            "{name} {rr},{cc} expected {x}, got {v:?}"
                        );
                    }
                } else {
                    assert!(
                        matches!((original,current),(CellValue::Number(a),CellValue::Number(b)) if (a-b).abs()<1e-8)
                    );
                }
                if name == "poi" && s == 1 {
                    m.set_user_input(0, 2, 2, "11").unwrap();
                    publish(&mut m, p, Some(s)).unwrap();
                    assert!(matches!(numeric(&m, 7, 4), CellValue::Number(14.)));
                }
                let copy = decode(&encode(&m).unwrap()).unwrap();
                assert_eq!(
                    copy.settings(s).unwrap().pivot.as_ref().unwrap().offset,
                    (r, c)
                );
            }
            assert_eq!(count, expected, "{name}");
            let bytes = crate::pivot::tests::native_only(encode(&m).unwrap());
            let restored = decode(&bytes).unwrap();
            for s in 0..m.get_worksheets_properties().len() as u32 {
                if let Some(original) = m.settings(s).and_then(|d| d.pivot.as_ref()) {
                    let p = restored.settings(s).unwrap().pivot.as_ref().unwrap();
                    assert_eq!(p.levels(), original.levels());
                    assert_eq!(p.all().len(), original.all().len());
                    assert_eq!(
                        summarize(&restored, p).unwrap().rows,
                        summarize(&m, original).unwrap().rows,
                        "{name}"
                    );
                }
            }
            let zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
            assert_eq!(
                zip.file_names()
                    .flatten()
                    .filter(|n| n.starts_with("xl/pivotTables/pivotTable"))
                    .count(),
                expected,
                "{name}"
            );
            if let Some(dir) = std::env::var_os("SHEETS_PIVOT_EXPORT_DIR") {
                std::fs::write(
                    std::path::PathBuf::from(dir).join(format!("{name}.xlsx")),
                    bytes,
                )
                .unwrap();
            }
        }
    }
}
