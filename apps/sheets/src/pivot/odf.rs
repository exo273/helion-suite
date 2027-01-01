use super::*;
use crate::{
    odf::{attr, esc},
    ods::ranges::{address, range},
};
use roxmltree::{Document, Node};
const FUNCTIONS: [&str; 9] = [
    "sum",
    "count",
    "average",
    "min",
    "max",
    "countnums",
    "product",
    "stdev",
    "var",
];

fn definition(m: &Book, n: Node) -> Option<(u32, Spec)> {
    let (s, dest) = range(m, 0, attr(n, "target-range-address"))?;
    let source = n.children().find(|x| x.has_tag_name("source-cell-range"))?;
    let (src, data) = range(m, 0, attr(source, "cell-range-address"))?;
    if data.right - data.left >= 256
        || data.bottom <= data.top
        || check(&data.range(src)).is_err()
        || (s == src
            && dest.top <= data.bottom
            && dest.bottom >= data.top
            && dest.left <= data.right
            && dest.right >= data.left)
        || n.descendants().any(|x| {
            matches!(
                x.tag_name().name(),
                "filter" | "data-pilot-groups" | "data-pilot-field-reference"
            ) || attr(x, "display") == "false"
        })
    {
        return None;
    }
    let mut p = Spec::new(m, src, data);
    let mut rows = vec![];
    let mut measure = None;
    for f in n.children().filter(|f| f.has_tag_name("data-pilot-field")) {
        let role = attr(f, "orientation");
        if role == "hidden" || attr(f, "is-data-layout-field") == "true" {
            continue;
        }
        let name = attr(f, "source-field-name");
        let mut found = (data.left..=data.right).filter(|&c| value(m, src, data.top, c) == name);
        let c = found.next()?;
        if found.next().is_some() {
            return None;
        }
        match role {
            "row" => rows.push(c),
            "column" if p.column.is_none() => p.column = Some(c),
            "data" if measure.is_none() => {
                measure = Some(c);
                p.op = FUNCTIONS.iter().position(|&x| x == attr(f, "function"))?;
            }
            _ => return None,
        }
    }
    p.measure = measure?;
    p.row = *rows.first()?;
    p.detail = rows.get(1).copied();
    p.deeper = rows.into_iter().skip(2).collect();
    p.visible = false;
    p.fixed_range = true;
    p.date_mode = 1;
    p.totals = match attr(n, "grand-total") {
        "" | "both" => true,
        "none" => false,
        _ => return None,
    };
    p.offset = (dest.top - 1, dest.left - 1);
    p.height = dest.bottom - dest.top + 1;
    p.width = dest.right - dest.left + 1;
    p.extra_header = p.column.is_some()
        && value(m, s, dest.top + 1, dest.left) == value(m, src, data.top, p.row);
    (p.valid() && p.width >= 2 && p.height >= 2).then_some((s, p))
}
pub(crate) fn load(m: &mut Book, doc: &Document) {
    for n in doc
        .descendants()
        .filter(|n| n.has_tag_name("data-pilot-table"))
    {
        if let Some((s, p)) = definition(m, n)
            && m.settings(s).is_none_or(|v| v.pivot.is_none())
        {
            m.settings_mut(s).pivot = Some(p);
        }
    }
}
pub(crate) fn write(m: &Book) -> String {
    let mut xml = String::new();
    for s in 0..m.get_worksheets_properties().len() as u32 {
        let Some(p) = m.settings(s).and_then(|v| v.pivot.as_ref()) else {
            continue;
        };
        let Ok(src) = p.sheet(m) else { continue };
        // Unsupported reports retain the displayed cells. Never replace a filtered total by an unfiltered one.
        if !p.valid()
            || p.height < 2
            || p.width < 2
            || !p.measures.is_empty()
            || p.filter.is_some()
            || !p.slices.is_empty()
            || !p.excluded.is_empty()
            || !p.timeline.is_empty()
            || p.show != 0
            || p.date_mode > 1
            || !p.subtotals.is_empty()
            || (p.visible
                && m.settings(src)
                    .and_then(|v| v.filter.as_ref())
                    .is_some_and(|f| !f.keep.is_empty()))
        {
            continue;
        }
        let target = Block::from(&area(s, p.offset.0 + 1, p.offset.1 + 1, p.height, p.width));
        let totals = if p.totals { "both" } else { "none" };
        let source = esc(&address(m, src, p.data));
        let dest = esc(&address(m, s, target));
        let names = (p.data.left..=p.data.right)
            .map(|c| value(m, src, p.data.top, c))
            .collect::<BTreeSet<_>>();
        if names.len() != (p.data.right - p.data.left + 1) as usize || names.contains("") {
            continue;
        }
        xml += &format!(
            r#"<table:data-pilot-table table:name="HelionPivot{s}" table:target-range-address="{dest}" table:grand-total="{totals}" table:show-filter-button="false"><table:source-cell-range table:cell-range-address="{source}"/>"#
        );
        let field = |c, role: &str, op: &str| {
            format!(
                r#"<table:data-pilot-field table:source-field-name="{}" table:orientation="{role}" table:function="{op}"><table:data-pilot-level table:show-empty="false"/></table:data-pilot-field>"#,
                esc(&value(m, src, p.data.top, c))
            )
        };
        for c in p.levels() {
            xml += &field(c, "row", "auto");
        }
        if let Some(c) = p.column {
            xml += &field(c, "column", "auto");
        }
        xml += &field(p.measure, "data", FUNCTIONS[p.op]);
        xml += "</table:data-pilot-table>";
    }
    if xml.is_empty() {
        xml
    } else {
        format!("<table:data-pilot-tables>{xml}</table:data-pilot-tables>")
    }
}
#[test]
fn update_source() {
    let mut m = orders().unwrap();
    let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    p.column = Some(3);
    let s = publish(&mut m, p, None).unwrap();
    let bytes = crate::ods::encode(&m).unwrap();
    if let Some(d) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&d).join("pilot.ods"), &bytes).unwrap();
    }
    let mut b = crate::ods::read(&bytes, &|_| Ok(())).unwrap();
    let p = b.settings(s).unwrap().pivot.clone().unwrap();
    assert_eq!(p.column, Some(3));
    b.set_user_input(0, 2, 4, "4").unwrap();
    b.record(1);
    b.set_selected_sheet(s).unwrap();
    publish(&mut b, p, Some(s)).unwrap();
    assert_eq!(b.get_cell_content(s, 5, 6).unwrap(), "3292");
}

#[test]
#[ignore = "requires Calc re-exports in HELION_INTEROP/external"]
fn calc_reports() {
    let dir =
        std::path::PathBuf::from(std::env::var_os("HELION_INTEROP").unwrap()).join("external");
    let open = |name: &str| {
        let bytes = std::fs::read(dir.join(format!("{name}.ods"))).unwrap();
        crate::ods::read(&bytes, &|_| Ok(())).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    let checks = open("checks");
    assert!(checks.validate(0, 2, 4, "1.5").is_err());
    assert!(checks.validate(0, 90014, 4, "no").is_err());
    assert!(checks.validate(0, 90014, 4, "C\"D").is_ok());
    assert!(matches!(
        checks.rule(0, 5, 10),
        Some(records::Rule::Range(..))
    ));
    let mut graphs = open("graphs");
    graphs.set_user_input(0, 2, 4, "4").unwrap();
    let charts = &graphs.settings(0).unwrap().charts;
    assert_eq!(charts.len(), 5);
    for (i, g) in charts.iter().enumerate() {
        assert_eq!(g.kind, i);
        assert_eq!(g.anchor, (10 + 16 * i as i32, 2));
        assert_eq!(g.points(&graphs, 0, false)[0].1, Some(128.));
    }
    let mut pilot = open("pilot");
    let p = pilot.settings(1).unwrap().pivot.clone().unwrap();
    pilot.set_user_input(0, 2, 4, "4").unwrap();
    pilot.record(1);
    pilot.set_selected_sheet(1).unwrap();
    publish(&mut pilot, p, Some(1)).unwrap();
    assert_eq!(pilot.get_cell_content(1, 5, 6).unwrap(), "3292");
    let mut b = open("conditional");
    assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 4);
    let style = |b: &Book, c| b.get_model().get_extended_style_for_cell(0, 2, c).unwrap();
    assert!(style(&b, 6).data_bar.is_some());
    for c in [2, 4] {
        assert_ne!(
            style(&b, c).style.fill,
            b.get_cell_style(0, 2, c).unwrap().fill
        );
    }
    b.set_user_input(0, 2, 5, "50,25").unwrap();
    assert_eq!(
        style(&b, 5).style.fill,
        b.get_cell_style(0, 2, 5).unwrap().fill
    );
    b.set_user_input(0, 2, 5, "51").unwrap();
    assert_ne!(
        style(&b, 5).style.fill,
        b.get_cell_style(0, 2, 5).unwrap().fill
    );
    if dir.join("reference.ods").exists() {
        let b = open("reference");
        assert_eq!(b.settings(0).unwrap().charts.len(), 2);
        assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 3);
        assert!(b.settings(1).unwrap().pivot.is_some());
    }
}
