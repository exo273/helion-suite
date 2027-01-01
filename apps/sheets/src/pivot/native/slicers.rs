use super::*;

pub(super) fn position(n: Node) -> Option<Pos> {
    let a = n.ancestors().find(|v| {
        matches!(
            v.tag_name().name(),
            "absoluteAnchor" | "oneCellAnchor" | "twoCellAnchor"
        )
    })?;
    if let Some(pos) = child(a, "pos") {
        let coord =
            |k| Some((pos.attribute(k)?.parse::<i64>().ok()? / 9525).clamp(0, 32000) as i32);
        return Some((coord("x")?, coord("y")?));
    }
    let from = child(a, "from")?;
    let cell = |k, size| Some(child(from, k)?.text()?.parse::<i32>().ok()?.clamp(0, 300) * size);
    Some((cell("col", 64)?, cell("row", 20)?))
}

// Read local tabular slicers. External dashboard caches and
// timelines cannot be represented by independent per-sheet filters.
pub(super) fn load(
    m: &Book,
    s: u32,
    p: &mut Spec,
    rels: &[(String, String)],
    table: &str,
    cache: &str,
    read: &mut impl FnMut(&str) -> Res<String>,
) -> Option<()> {
    let table = Document::parse(table).ok()?;
    let title = table.root_element().attribute("name")?;
    let cache = Document::parse(cache).ok()?;
    let id = cache
        .descendants()
        .find_map(|n| n.attribute("pivotCacheId"))?;
    let fields = child(cache.root_element(), "cacheFields")?
        .children()
        .filter(|v| v.has_tag_name("cacheField"))
        .collect::<Vec<_>>();
    let mut controls = BTreeMap::new();
    let mut positions = BTreeMap::new();
    for (kind, path) in rels {
        if !matches!(kind.as_str(), "slicer" | "drawing") {
            continue;
        }
        let text = read(path).ok()?;
        let doc = Document::parse(&text).ok()?;
        for node in doc.descendants().filter(|n| n.has_tag_name("slicer")) {
            let name = node.attribute("name")?.to_string();
            if kind == "slicer" {
                controls.insert(node.attribute("cache")?.to_string(), name);
            } else if let Some(pos) = position(node) {
                positions.insert(name, pos);
            }
        }
    }

    let src = p.sheet(m).ok()?;
    for (kind, path) in parts("xl/workbook.xml", read) {
        if kind != "slicerCache" || p.floating.len() >= 6 {
            continue;
        }
        let text = read(&path).ok()?;
        let doc = Document::parse(&text).ok()?;
        let root = doc.root_element();
        let name = root.attribute("name").and_then(|n| controls.get(n));
        let tables = doc
            .descendants()
            .filter(|t| t.has_tag_name("pivotTable"))
            .collect::<Vec<_>>();
        if !tables.iter().any(|t| {
            t.attribute("name") == Some(title)
                && index(*t, "tabId")
                    == Some(m.get_model().workbook.worksheets[s as usize].sheet_id as usize)
        }) {
            continue;
        }
        let Some(tab) = doc
            .descendants()
            .find(|n| n.has_tag_name("tabular") && n.attribute("pivotCacheId") == Some(id))
        else {
            continue;
        };
        let idx = fields
            .iter()
            .position(|v| v.attribute("name") == root.attribute("sourceName"))?;
        let col = p.data.left + idx as i32;
        if col > p.data.right {
            continue;
        }
        let vals = child(fields[idx], "sharedItems")?
            .children()
            .filter(|v| v.is_element())
            .collect::<Vec<_>>();
        let mut selected = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for it in tab.descendants().filter(|v| v.has_tag_name("i")) {
            let x = index(it, "x")?;
            if !seen.insert(x) {
                return None;
            }
            if yes(it, "s") {
                selected.insert(cache_key(*vals.get(x)?)?);
            }
        }
        if seen.len() != vals.len() || selected.is_empty() {
            continue;
        }
        if selected.len() != vals.len() {
            let labels = (p.data.top + 1..=p.data.bottom)
                .filter(|&r| key(m, src, r, col).is_some_and(|k| selected.contains(&k)))
                .map(|r| value(m, src, r, col))
                .collect::<BTreeSet<_>>();
            if labels.is_empty() {
                continue;
            }
            p.slices.insert(col, labels);
            p.excluded.remove(&col);
        }
        if tables.len() > 1 {
            p.set_connections(
                col,
                Some(
                    tables
                        .iter()
                        .filter_map(|t| u32::try_from(index(*t, "tabId")?).ok())
                        .collect(),
                ),
            );
        }
        let Some(name) = name else {
            continue;
        };
        let pos = positions
            .get(name)
            .copied()
            .unwrap_or((540, 36 + 230 * p.floating.len() as i32));
        p.floating.insert(col, pos);
    }
    Some(())
}
