use super::*;
use crate::records::{Block, Rule};
pub(super) fn definitions(book: &Book) -> Res<String> {
    let mut xml = String::new();
    for s in 0..book.get_worksheets_properties().len() as u32 {
        let Some(settings) = book.settings(s) else {
            continue;
        };
        for (i, (b, rule)) in settings.rules.iter().enumerate() {
            let condition = match rule {
                Rule::List(v) => format!(
                    "cell-content-is-in-list({})",
                    v.iter()
                        .map(|x| format!("\"{}\"", x.replace('"', "\"\"")))
                        .collect::<Vec<_>>()
                        .join(";")
                ),
                Rule::Range(id, range) => {
                    let x = crate::validation::reference(book, s, *id, *range)
                        .ok_or("ODS · validation source")?;
                    let f = formula(&x, true)?;
                    format!("cell-content-is-in-list({})", &f[4..])
                }
                Rule::Between(integer, a, z) => format!(
                    "cell-content-is-{}() and cell-content-is-between({a},{z})",
                    if *integer {
                        "whole-number"
                    } else {
                        "decimal-number"
                    }
                ),
            };
            let show = if rule.is_list() { "unsorted" } else { "none" };
            let base = ranges::address(book, s, *b)
                .split(':')
                .next()
                .unwrap()
                .to_string();
            xml += &format!(
                r#"<table:content-validation table:name="v{s}_{i}" table:condition="of:{}" table:base-cell-address="{}" table:allow-empty-cell="true" table:display-list="{show}"><table:error-message table:display="true" table:message-type="stop"/></table:content-validation>"#,
                esc(&condition),
                esc(&base)
            );
        }
    }
    Ok(if xml.is_empty() {
        xml
    } else {
        format!("<table:content-validations>{xml}</table:content-validations>")
    })
}
fn decode(book: &Book, s: u32, cond: &str) -> Option<Rule> {
    let cond = cond.strip_prefix("of:").unwrap_or(cond);
    if let Some(list) = cond
        .strip_prefix("cell-content-is-in-list(")
        .and_then(|x| x.strip_suffix(')'))
    {
        if list.starts_with('"') {
            let mut rest = list;
            let mut items = vec![];
            while !rest.is_empty() {
                rest = rest.strip_prefix('"')?;
                let mut item = String::new();
                loop {
                    let (piece, tail) = rest.split_once('"')?;
                    item += piece;
                    rest = tail;
                    if let Some(next) = rest.strip_prefix('"') {
                        item.push('"');
                        rest = next;
                    } else {
                        break;
                    }
                }
                items.push(item);
                if !rest.is_empty() {
                    rest = rest.strip_prefix(';')?.trim_start();
                }
            }
            return Some(Rule::List(items));
        }
        let f = formula(&format!("={list}"), false).ok()?;
        return crate::validation::source(book, s, &f);
    }
    let (ty, limits) = cond.split_once(" and ")?;
    let int = match ty {
        "cell-content-is-whole-number()" => true,
        "cell-content-is-decimal-number()" => false,
        _ => return None,
    };
    let (a, z) = limits
        .strip_prefix("cell-content-is-between(")?
        .strip_suffix(')')?
        .split_once([',', ';'])?;
    let (a, z) = (a.trim().parse::<f64>().ok()?, z.trim().parse::<f64>().ok()?);
    (a.is_finite() && z.is_finite() && a <= z).then_some(Rule::Between(int, a, z))
}
pub(super) fn apply(book: &mut Book, doc: &Document, spans: Vec<(u32, Block, &str)>) -> Res<()> {
    let defs = doc
        .descendants()
        .filter(|n| n.has_tag_name("content-validation"))
        .map(|n| (attr(n, "name"), attr(n, "condition")))
        .collect::<HashMap<_, _>>();
    // Row-major input interleaves validation columns. Coalesce contiguous
    // spans before cloning list items or scanning them during a later save.
    let mut spans = spans;
    spans.sort_unstable_by_key(|(s, b, _)| (*s, b.left, b.right, b.top));
    let mut budget = 16_000_000usize;
    let mut previous = None;
    for (s, b, name) in spans {
        if previous == Some((s, name))
            && let Some((last, _)) = book.settings_mut(s).rules.last_mut()
            && last.bottom + 1 == b.top
            && last.left == b.left
            && last.right == b.right
        {
            last.bottom = b.bottom;
            continue;
        }
        previous = None;
        let condition = defs.get(name).copied().unwrap_or_default();
        budget = budget
            .checked_sub(condition.len() + 64)
            .ok_or("ODS · validations")?;
        if let Some(rule) = decode(book, s, condition) {
            book.settings_mut(s).rules.push((b, rule));
            previous = Some((s, name));
        } else if !book.compatibility.contains(&tr("Validación de datos")) {
            book.compatibility.push(tr("Validación de datos"));
        }
    }
    Ok(())
}
#[test]
fn blank_ranges_and_lists() {
    let mut b = orders().unwrap();
    b.set_rule(
        &area(0, 15, 3, 90000, 2),
        Some(Rule::List(vec!["A;B".into(), "C\"D".into()])),
    );
    b.set_rule(
        &area(0, 4, 10, 5, 1),
        Some(Rule::Range(b.id(0), Block::from(&area(0, 2, 2, 8, 1)))),
    );
    let bytes = encode(&b).unwrap();
    assert!(bytes.len() < 50000);
    let copy = read(&bytes, &|_| Ok(())).unwrap();
    assert!(copy.validate(0, 90014, 4, "C\"D").is_ok());
    assert!(copy.validate(0, 90014, 4, "no").is_err());
    assert!(copy.validate(0, 2, 4, "1.5").is_err());
    assert!(copy.validate(0, 2, 4, "2").is_ok());
    assert!(matches!(copy.rule(0, 5, 10), Some(Rule::Range(..))));
    if let Some(d) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&d).join("checks.ods"), bytes).unwrap();
    }
}

#[test]
fn adjacent_ranges_in_reverse_order() {
    let mut b = orders().unwrap();
    b.set_rule(&area(0, 6, 12, 2, 1), Some(Rule::Between(true, 5., 10.)));
    b.set_rule(&area(0, 4, 12, 2, 1), Some(Rule::Between(true, 1., 4.)));
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    assert!(copy.validate(0, 5, 12, "6").is_err());
    assert!(copy.validate(0, 6, 12, "3").is_err());
    assert!(copy.validate(0, 6, 12, "6").is_ok());
    assert!(copy.rule(0, 8, 12).is_none());
}
