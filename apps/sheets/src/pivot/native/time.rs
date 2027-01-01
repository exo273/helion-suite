use super::*;
use ironcalc::base::formatter::dates::from_excel_date;

use timeline::serial;
pub(super) fn filters(p: &mut Spec, node: Node) -> Option<()> {
    for f in node.children().filter(|n| n.is_element()) {
        if f.attribute("type")? != "dateBetween" {
            return None;
        }
        let col = p
            .data
            .left
            .checked_add(i32::try_from(index(f, "fld")?).ok()?)?;
        let column = child(child(f, "autoFilter")?, "filterColumn")?;
        let terms = child(column, "customFilters")?;
        if !yes(terms, "and") {
            return None;
        }
        let values: Vec<_> = terms.children().filter(|n| n.is_element()).collect();
        let [lo, hi] = values.as_slice() else {
            return None;
        };
        if lo.attribute("operator")? != "greaterThanOrEqual"
            || hi.attribute("operator")? != "lessThan"
        {
            return None;
        }
        let date = |n: Node| {
            Some(
                from_excel_date(n.attribute("val")?.parse().ok()?)
                    .ok()?
                    .to_string(),
            )
        };
        let t = period(&date(*lo)?, &date(*hi)?, 5)?;
        p.timeline.insert(col, t);
    }
    Some(())
}

fn period(a: &str, b: &str, mode: usize) -> Option<timeline::Period> {
    // Excel uses an exclusive upper bound, Helion stores inclusive calendar bins.
    let first = from_excel_date(serial(a)?.into()).ok()?.to_string();
    let last = from_excel_date(serial(b)?.into())
        .ok()?
        .pred_opt()?
        .to_string();
    if first > last {
        return None;
    }
    let key = |v: &str| match mode {
        2 => v[..4].to_string(),
        3 => format!(
            "{} T{}",
            &v[..4],
            (v[5..7].parse::<u32>().unwrap() - 1) / 3 + 1
        ),
        4 => v[..7].to_string(),
        _ => v.to_string(),
    };
    let t = timeline::Period {
        mode,
        from: key(&first),
        to: key(&last),
    };
    if timeline::bounds(&t)? != (first.clone(), b.get(..10)?.to_string()) {
        return Some(timeline::Period {
            mode: 5,
            from: first,
            to: last,
        });
    }
    Some(t)
}
// A shared control can live on a dashboard other than the target sheet.
#[derive(Default)]
pub(super) struct Views {
    modes: BTreeMap<String, usize>,
    positions: BTreeMap<(u32, String), Pos>,
}
pub(super) fn levels(
    rels: Vec<(u32, String, String)>,
    read: &mut impl FnMut(&str) -> Res<String>,
) -> Option<Views> {
    let mut levels = Views::default();
    let mut positions = BTreeMap::new();
    for (s, _, path) in rels.iter().filter(|(_, k, _)| k == "drawing") {
        let Ok(body) = read(path) else { continue };
        let Ok(doc) = Document::parse(&body) else {
            continue;
        };
        for n in doc.descendants().filter(|n| n.has_tag_name("timeslicer")) {
            if let (Some(name), Some(pos)) = (n.attribute("name"), slicers::position(n)) {
                positions.insert((*s, name.to_owned()), pos);
            }
        }
    }
    for (s, _, path) in rels.into_iter().filter(|(_, k, _)| k == "timeline") {
        let body = read(&path).ok()?;
        let doc = Document::parse(&body).ok()?;
        for t in doc.descendants().filter(|n| n.has_tag_name("timeline")) {
            let level = index(t, "selectionLevel")?;
            if level <= 3 {
                let key = t.attribute("cache")?.to_owned();
                if let Some(pos) = positions.get(&(s, t.attribute("name")?.to_owned())) {
                    levels.positions.insert((s, key.clone()), *pos);
                }
                levels.modes.insert(key, level + 2);
            }
        }
    }
    Some(levels)
}

pub(super) fn load(
    m: &Book,
    s: u32,
    p: &mut Spec,
    levels: &Views,
    xml: &str,
    read: &mut impl FnMut(&str) -> Res<String>,
) -> Option<()> {
    let pivot = Document::parse(xml).ok()?;
    let name = pivot.root_element().attribute("name")?;
    let source = p.sheet(m).ok()?;
    if levels.modes.is_empty() {
        return None;
    }
    for (_, path) in parts("xl/workbook.xml", read)
        .into_iter()
        .filter(|(kind, _)| kind == "timelineCache")
    {
        let body = read(&path).ok()?;
        let doc = Document::parse(&body).ok()?;
        let root = doc.root_element();
        let Some(&mode) = levels.modes.get(root.attribute("name")?) else {
            continue;
        };
        if !root.descendants().any(|n| {
            n.has_tag_name("pivotTable")
                && n.attribute("name") == Some(name)
                && index(n, "tabId") == Some(m.id(s) as usize)
        }) {
            continue;
        }
        let label = root.attribute("sourceName")?;
        let c = (p.data.left..=p.data.right).find(|&c| value(m, source, p.data.top, c) == label)?;
        let ids: BTreeSet<_> = root
            .descendants()
            .filter(|n| n.has_tag_name("pivotTable"))
            .filter_map(|n| n.attribute("tabId")?.parse::<u32>().ok())
            .filter(|id| {
                m.get_model()
                    .workbook
                    .worksheets
                    .iter()
                    .any(|w| w.sheet_id == *id)
            })
            .collect();
        if ids.len() > 1 {
            p.set_connections(c, Some(ids));
        }
        // Restore local anchors in native-only files. For Helion files the
        // explicit panel list also records when a user closed a panel.
        if m.settings(s).is_none_or(|d| d.pivot.is_none()) && p.time_panels.len() < 6 {
            let key = root.attribute("name")?;
            if let Some(pos) = levels.positions.get(&(s, key.to_owned())) {
                p.time_panels.insert(c, (*pos, mode));
            }
        }
        let state = child(root, "state")?;
        if let Some(selection) = child(state, "selection") {
            let t = period(
                selection.attribute("startDate")?,
                selection.attribute("endDate")?,
                mode,
            )?;
            p.excluded.remove(&c);
            p.timeline.insert(c, t);
        } else if state.attribute("filterType") == Some("unknown") {
            p.timeline.remove(&c);
        }
    }
    Some(())
}

#[test]
fn native_calendar_levels_and_partial_selection() {
    for (mode, a, b, first, last) in [
        (2, "2025-01-01", "2027-01-01", "2025", "2026"),
        (3, "2025-10-01", "2026-04-01", "2025 T4", "2026 T1"),
        (4, "2024-02-01", "2024-03-01", "2024-02", "2024-02"),
        (5, "2024-02-29", "2024-03-01", "2024-02-29", "2024-02-29"),
    ] {
        let t = period(a, b, mode).unwrap();
        assert_eq!(t.from, first);
        assert_eq!(t.to, last);
        assert_eq!(timeline::bounds(&t).unwrap(), (a.into(), b.into()));
    }
    assert_eq!(period("2024-01-03", "2024-02-14", 4).unwrap().mode, 5);
    assert!(period("2024-02-01", "2024-02-01", 5).is_none());
    assert!(period("2024-02-31", "2024-03-02", 5).is_none());
}
