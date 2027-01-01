use super::*;
use crate::records::Block;

pub(crate) fn address(book: &Book, s: u32, b: Block) -> String {
    let sheet = &book.get_model().workbook.worksheets[s as usize].name;
    format!(
        "'{0}'.{1}:'{0}'.{2}",
        sheet.replace('\'', "''"),
        addr(b.top, b.left),
        addr(b.bottom, b.right)
    )
}
pub(crate) fn range(book: &Book, default: u32, input: &str) -> Option<(u32, Block)> {
    model_range(book.get_model(), default, input)
}
pub(super) fn model_range(model: &Model, default: u32, input: &str) -> Option<(u32, Block)> {
    let cell = |part: &str, fallback: u32| {
        let (name, cell) = part.rsplit_once('.').unwrap_or(("", part));
        let s = if name.is_empty() {
            fallback
        } else {
            let name = name.strip_prefix('$').unwrap_or(name);
            let name = name
                .strip_prefix('\'')
                .and_then(|v| v.strip_suffix('\''))
                .unwrap_or(name)
                .replace("''", "'");
            model
                .workbook
                .worksheets
                .iter()
                .position(|w| w.name == name)? as u32
        };
        let (r, c) = parse(&cell.replace('$', ""))?;
        Some((s, r, c))
    };
    let (a, b) = input.split_once(':').unwrap_or((input, input));
    let (s, top, left) = cell(a, default)?;
    let (end, bottom, right) = cell(b, s)?;
    (s == end && top <= bottom && left <= right).then_some((
        s,
        Block {
            top,
            left,
            bottom,
            right,
        },
    ))
}

fn absolute(r: i32, c: i32) -> String {
    format!("${}${}", col(c), r)
}
pub(super) fn load_names(m: &mut Model, root: Node, sheets: &[Node]) {
    for (scope, parent) in std::iter::once((None, root))
        .chain(sheets.iter().enumerate().map(|(s, n)| (Some(s as u32), *n)))
    {
        for n in parent
            .children()
            .filter(|n| n.has_tag_name("named-expressions"))
            .flat_map(|n| n.children())
            .filter(|n| n.has_tag_name("named-range"))
        {
            let Some((s, b)) = model_range(m, scope.unwrap_or(0), attr(n, "cell-range-address"))
            else {
                continue;
            };
            let sheet = m.workbook.worksheets[s as usize].name.replace('\'', "''");
            let mut target = format!("'{sheet}'!{}", absolute(b.top, b.left));
            if b.top != b.bottom || b.left != b.right {
                target += &format!(":{}", absolute(b.bottom, b.right));
            }
            // Unsupported identifiers stay covered by the compatibility report.
            let _ = m.new_defined_name(attr(n, "name"), scope, &target);
        }
    }
}
pub(super) fn names(m: &Model) -> HashMap<Option<u32>, String> {
    let mut groups = HashMap::new();
    for (name, scope, formula) in m.get_defined_name_list() {
        let Some((sheet, refs)) = formula.trim_start_matches('=').rsplit_once('!') else {
            continue;
        };
        let sheet = sheet
            .strip_prefix('\'')
            .and_then(|s| s.strip_suffix('\''))
            .unwrap_or(sheet)
            .replace("''", "'");
        if !m.workbook.worksheets.iter().any(|w| w.name == sheet) {
            continue;
        }
        let Some((_, b)) = model_range(m, 0, refs) else {
            continue;
        };
        let prefix = format!("$'{}'.", esc(&sheet.replace('\'', "''")));
        let first = format!("{prefix}{}", absolute(b.top, b.left));
        let address = if b.top == b.bottom && b.left == b.right {
            first.clone()
        } else {
            format!("{first}:{prefix}{}", absolute(b.bottom, b.right))
        };
        let xml = groups
            .entry(scope)
            .or_insert_with(|| "<table:named-expressions>".to_owned());
        xml.push_str(&format!(r#"<table:named-range table:name="{}" table:base-cell-address="{first}" table:cell-range-address="{address}"/>"#,esc(&name)));
    }
    for xml in groups.values_mut() {
        xml.push_str("</table:named-expressions>");
    }
    groups
}
#[test]
fn named_totals() {
    let mut m = Model::new_empty("Libro", "en", "UTC", "en").unwrap();
    m.rename_sheet_by_index(0, "Data 1").unwrap();
    m.new_defined_name("Sales", None, "'Data 1'!$A$1:$A$2")
        .unwrap();
    m.new_defined_name("BaseRate", Some(0), "'Data 1'!$A$1")
        .unwrap();
    m.update_cell_with_number(0, 1, 1, 2.).unwrap();
    m.update_cell_with_number(0, 2, 1, 5.).unwrap();
    m.update_cell_with_formula(0, 1, 2, "=SUM(Sales)+BaseRate".into())
        .unwrap();
    let b = Book::new(UserModel::from_model(m));
    let bytes = encode(&b).unwrap();
    let mut copy = read(&bytes, &|_| Ok(())).unwrap();
    assert_eq!(copy.get_defined_name_list().len(), 2);
    assert_eq!(value(&copy, 0, 1, 2), "9");
    copy.set_user_input(0, 1, 1, "4").unwrap();
    assert_eq!(value(&copy, 0, 1, 2), "13");
}
