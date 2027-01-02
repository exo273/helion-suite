// ODF style maps attach to cell styles. Keep Calc's range representation
// when materialising blank cells or mixing priorities would change semantics.
use super::*;
use crate::records::Block;
#[derive(Default)]
pub(in crate::ods) struct Maps(
    std::collections::BTreeMap<(i32, i32), (i32, String)>,
    pub(in crate::ods) std::collections::BTreeSet<usize>,
);
impl Maps {
    pub(in crate::ods) fn at(&self, c: i32, r: i32) -> Option<(i32, &str)> {
        let ((_, top), (bottom, xml)) = self.0.range((c, 1)..=(c, r)).next_back()?;
        (r <= *bottom).then_some((*top, xml))
    }
}

pub(in crate::ods) fn export(
    book: &Book,
    s: u32,
    defs: &mut String,
    hybrid: bool,
    calc: bool,
) -> Option<Maps> {
    let mut ranges = Maps::default();
    let mut scale_budget = 16 * 1024 * 1024usize;
    let mut budget = 65536usize;
    let mut named = String::new();
    // Group equal targets. Freeze a whole group on any unsupported rule,
    // and never split a partially overlapping priority chain.
    let views = book.get_conditional_formatting_list(s).ok()?;
    let mut groups = std::collections::BTreeMap::new();
    for view in &views {
        let (sheet, b) = ranges::range(book, s, &view.range)?;
        if sheet != s {
            return None;
        }
        groups
            .entry((b.left, b.top, b.right, b.bottom))
            .or_insert_with(Vec::new)
            .push(view);
    }
    let ws = &book.get_model().workbook.worksheets[s as usize];
    let mut blocked = std::collections::BTreeSet::new();
    {
        // Bound the pairwise overlap check on hostile workbooks.
        if groups.len() > 1024 {
            return None;
        }
        for &a in groups.keys() {
            for &b in groups.keys() {
                if a != b && a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3 {
                    blocked.insert(a);
                    break;
                }
            }
        }
    }
    for (key, rules) in groups {
        let (left, top, right, bottom) = key;
        if blocked.contains(&key) {
            if !hybrid {
                ranges.1.extend(rules.iter().map(|view| view.index));
            }
            continue;
        }
        // Keep independent bars continuous without replacing unrelated
        // standard maps. Overlapping chains retain the hybrid fallback.
        if calc && rules.len() == 1 && matches!(rules[0].cf_rule, Stored::DataBar { .. }) {
            let view = rules[0];
            let rule = &ws.conditional_formatting.get(view.index)?.cf_rule;
            if rule_xml(book, s, view.index, rule, "", &mut String::new()).is_some() {
                budget = budget.checked_sub((right - left + 1) as usize)?;
                for col in left..=right {
                    ranges.0.insert((col, top), (bottom, String::new()));
                }
                ranges.1.insert(view.index);
                continue;
            }
        }
        let mut defs_for_group = String::new();
        let built = (|| {
            if !hybrid && (left != right || ranges.at(left, top).is_some()) {
                return None;
            }
            let cells = (right - left + 1) as usize;
            budget = budget.checked_sub(cells.checked_mul((bottom - top + 1) as usize)?)?;
            let mut entries = Vec::new();
            for col in left..=right {
                let b = Block {
                    left: col,
                    right: col,
                    top,
                    bottom,
                };
                for r in top..=bottom {
                    ws.cell(r, col)?;
                }
                let mut maps = String::new();
                for view in &rules {
                    if rules.len() == 1
                        && matches!(
                            view.cf_rule,
                            Stored::ColorScale { .. } | Stored::DataBar { .. }
                        )
                    {
                        if left != right {
                            return None;
                        }
                        let base = esc(ranges::address(book, s, b).split(':').next()?);
                        let key = format!("{s}x{}", view.index);
                        maps = if let Stored::ColorScale { thresholds } = &view.cf_rule {
                            scale::export(
                                (book, s),
                                b,
                                thresholds,
                                &key,
                                &base,
                                &mut defs_for_group,
                            )?
                        } else {
                            let style = book.get_cell_style(s, top, col).ok()?;
                            for r in top + 1..=bottom {
                                if book.get_cell_style(s, r, col).ok()?.num_fmt != style.num_fmt {
                                    return None;
                                }
                            }
                            bars::export(
                                b,
                                &view.cf_rule,
                                &key,
                                &base,
                                &mut defs_for_group,
                                &style,
                            )?
                        };
                        scale_budget = scale_budget
                            .checked_sub(maps.len().checked_mul((bottom - top + 1) as usize)?)?;
                        continue;
                    }
                    let condition = match &view.cf_rule {
                        Stored::CellIs {
                            operator: op @ (Op::Between | Op::NotBetween),
                            formula,
                            formula2: Some(last),
                            ..
                        } => {
                            let prefix = if *op == Op::Between { "" } else { "not-" };
                            format!(
                                "cell-content-is-{prefix}between({},{})",
                                number(formula)?,
                                number(last)?
                            )
                        }
                        Stored::DuplicateValues { .. } | Stored::UniqueValues { .. }
                            if left == right =>
                        {
                            frequency(
                                top,
                                bottom,
                                col,
                                matches!(view.cf_rule, Stored::UniqueValues { .. }),
                            )
                        }
                        Stored::CellIs {
                            operator, formula, ..
                        } => {
                            let sign = OPS.iter().find(|(_, op)| op == operator)?.0;
                            format!("cell-content(){sign}{}", number(formula)?)
                        }
                        Stored::Text {
                            operator: TextOperator::Contains,
                            value,
                            ..
                        } if !value.is_empty()
                            && value.is_ascii()
                            && !value.chars().any(char::is_control) =>
                        {
                            // FIND treats wildcards as literals. Relative references follow the range.
                            contains(value, &addr(b.top, b.left))
                        }
                        _ => return None,
                    };
                    let base = esc(ranges::address(book, s, b).split(':').next()?);
                    if col == left {
                        rule_xml(
                            book,
                            s,
                            view.index,
                            &view.cf_rule,
                            &base,
                            &mut defs_for_group,
                        )?;
                    }
                    maps += &format!(
                        r#"<style:map style:condition="{}" style:apply-style-name="Cond{s}x{}" style:base-cell-address="{base}"/>"#,
                        esc(&condition),
                        view.index
                    );
                }
                entries.push(((col, top), (bottom, maps)));
            }
            Some(entries)
        })();
        match built {
            Some(entries) => {
                ranges.0.extend(entries);
                named += &defs_for_group;
            }
            None if hybrid => continue,
            // A range-only feature (e.g. continuous bars) should not
            // force unrelated numeric comparisons into Calc extensions.
            None => ranges.1.extend(rules.iter().map(|view| view.index)),
        }
    }
    if ranges.0.is_empty() {
        return None;
    }
    *defs += &named;
    Some(ranges)
}

// Calc drops processing instructions on save but retains named cell styles.
// Encode the same bounded hint on the first band. Readers still verify every
// threshold and color before combining the bands into one editable rule.
pub(super) fn named_hint(xml: &str) -> String {
    let payload = xml.split_once(' ').unwrap().1.strip_suffix("?>").unwrap();
    let mut suffix = String::from("HelionV1");
    for byte in payload.bytes() {
        use std::fmt::Write;
        write!(&mut suffix, "{byte:02x}").unwrap();
    }
    suffix
}

pub(super) fn hint(style: Node, target: &str) -> Option<String> {
    if let Some(pi) = style
        .children()
        .filter_map(|n| n.pi())
        .find(|p| p.target == target)
    {
        return pi.value.filter(|v| v.len() <= 512).map(str::to_owned);
    }
    let first = style.children().find(|n| n.has_tag_name("map"))?;
    let name = attr(first, "apply-style-name");
    let prefix = if target == "helion-scale" {
        "Ramp"
    } else {
        "Bar"
    };
    let (_, hex) = name.strip_prefix(prefix)?.split_once("HelionV1")?;
    if hex.len() > 1024 || hex.len() % 2 != 0 || !hex.is_ascii() {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

#[derive(Default)]
pub(in crate::ods) struct Import {
    styles: HashMap<String, Vec<Input>>,
    signatures: HashMap<String, Vec<(String, String, String)>>,
    starts: HashMap<(u32, i32, i32), usize>,
    runs: Vec<(u32, Block, String)>,
    latest: HashMap<(u32, i32, i32), usize>,
    extended: HashMap<u32, Vec<(Block, Input)>>,
}
impl Import {
    pub(super) fn record(&mut self, s: u32, b: Block, rule: &Input) {
        if !self.runs.is_empty() {
            self.extended.entry(s).or_default().push((b, rule.clone()));
        }
    }
    pub(in crate::ods) fn collect(
        &mut self,
        doc: &Document,
        formats: &HashMap<String, Style>,
        fonts: &HashMap<String, DxfFont>,
    ) {
        for style in doc
            .descendants()
            .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "table-cell")
        {
            let rules: Vec<_> = if let Some(rule) =
                scale::read(style, formats).or_else(|| bars::read(style, formats))
            {
                vec![rule]
            } else {
                style
                    .children()
                    .filter(|n| n.has_tag_name("map"))
                    .filter_map(|n| decode(n, formats, fonts))
                    .collect()
            };
            if !rules.is_empty() {
                self.signatures.insert(
                    attr(style, "name").into(),
                    style
                        .children()
                        .filter(|n| n.has_tag_name("map"))
                        .map(|n| {
                            (
                                attr(n, "base-cell-address").to_owned(),
                                attr(n, "condition").to_owned(),
                                attr(n, "apply-style-name").to_owned(),
                            )
                        })
                        .collect(),
                );
                self.styles.insert(attr(style, "name").into(), rules);
            }
        }
    }
    pub(in crate::ods) fn push(&mut self, s: u32, b: Block, name: &str) -> Res<()> {
        if !self.styles.contains_key(name) {
            return Ok(());
        }
        // Rows are interleaved across columns. Extend each vertical run independently.
        let columns = (s, b.left, b.right);
        if let Some(&index) = self.latest.get(&columns)
            && let (_, prev, key) = &mut self.runs[index]
            && (key == name
                || (self.signatures.get(key) == self.signatures.get(name)
                    && self.styles.get(key) == self.styles.get(name)))
            && prev.bottom + 1 == b.top
        {
            prev.bottom = b.bottom;
        } else {
            if self.runs.len() >= 65536 {
                return Err("ODS · style maps".into());
            }
            self.starts.insert((s, b.top, b.left), self.runs.len());
            self.latest.insert(columns, self.runs.len());
            self.runs.push((s, b, name.into()));
        }
        Ok(())
    }
    // Calc mirrors ODF maps as range formulas. Prefer a reconstructed rule
    // only when the whole range, order, bases, formulas and styles agree.
    pub(super) fn mirrors_formulas(&self, s: u32, b: Block, group: Node) -> bool {
        let Some(&index) = self.starts.get(&(s, b.top, b.left)) else {
            return false;
        };
        let (_, area, key) = &self.runs[index];
        if *area != b
            || !matches!(
                self.styles[key].as_slice(),
                [Input::DataBar { .. }
                    | Input::ColorScale { .. }
                    | Input::DuplicateValues { .. }
                    | Input::UniqueValues { .. }]
            )
        {
            return false;
        }
        let mut entries = group.children().filter(Node::is_element);
        self.signatures[key].iter().all(|(base, condition, name)| {
            entries.next().is_some_and(|entry| {
                entry.has_tag_name("condition")
                    && attr(entry, "base-cell-address") == base
                    && attr(entry, "apply-style-name") == name
                    && attr(entry, "value")
                        .strip_prefix("formula-is(")
                        .is_some_and(|expr| {
                            condition.strip_prefix("is-true-formula(") == Some(expr)
                        })
            })
        }) && entries.next().is_none()
    }

    pub(in crate::ods) fn apply(self, book: &mut Book) -> Res<()> {
        for (s, b, name) in self.runs {
            let span = crate::styles::range(&b.range(s));
            for rule in self.styles[&name].iter().rev() {
                // Calc can mirror a range rule in multiple alternating cell styles.
                // Keep distinct styles and maps outside the covered range.
                if self.extended.get(&s).is_some_and(|rules| {
                    rules.iter().any(|(area, existing)| {
                        area.contains(b.top, b.left)
                            && area.contains(b.bottom, b.right)
                            && existing == rule
                    })
                }) {
                    continue;
                }
                book.add_conditional_formatting(s, &span, rule.clone())?;
            }
        }
        Ok(())
    }
}

#[test]
fn numeric_maps_remain_live_and_scoped() {
    let mut b = orders().unwrap();
    for r in 2..=4 {
        b.set_user_input(0, r, 1, "1").unwrap();
    }
    b.add_conditional_formatting(
        0,
        "A2:A3",
        Input::CellIs {
            operator: Op::Equal,
            formula: "1".into(),
            formula2: None,
            format: Dxf {
                font: Some(DxfFont {
                    color: Color::from_rgb("#CC0033").unwrap(),
                    ..Default::default()
                }),
                ..Default::default()
            },
            stop_if_true: false,
        },
    )
    .unwrap();
    let red = |b: &Book, r| {
        b.get_model()
            .get_extended_style_for_cell(0, r, 1)
            .unwrap()
            .style
            .font
            .color
            == Color::from_rgb("#CC0033").unwrap()
    };
    for _ in 0..2 {
        let bytes = encode(&b).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(xml.contains("cell-content()=1") && !xml.contains("calcext:condition"));
        b = read(&bytes, &|_| Ok(())).unwrap();
        assert!(red(&b, 2) && red(&b, 3) && !red(&b, 4));
        assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 1);
    }
    b.set_user_input(0, 2, 1, "2").unwrap();
    assert!(!red(&b, 2) && red(&b, 3));
}

fn frequency(top: i32, bottom: i32, c: i32, unique: bool) -> String {
    let letter = crate::book::col(c);
    let test = if unique { "=1" } else { ">1" };
    format!(
        "is-true-formula(SUMPRODUCT([.${letter}${top}:.${letter}${bottom}]=[.{letter}{top}]){test})"
    )
}
pub(super) fn frequency_rule(n: Node) -> Option<&'static str> {
    let (top, c) = parse(attr(n, "base-cell-address").rsplit_once('.')?.1)?;
    let v = attr(n, "condition");
    let end = v
        .split_once(']')?
        .0
        .rsplit_once('$')?
        .1
        .parse::<i32>()
        .ok()?;
    if !(top..=crate::book::ROWS).contains(&end) {
        return None;
    }
    [(true, "unique"), (false, "duplicate")]
        .into_iter()
        .find_map(|(flag, key)| (v == frequency(top, end, c, flag)).then_some(key))
}
fn contains(value: &str, cell: &str) -> String {
    format!(
        r#"is-true-formula(ISNUMBER(FIND(LOWER("{}");LOWER([.{cell}]))))"#,
        value.replace('"', "\"\"")
    )
}

pub(super) fn literal(n: Node) -> Option<String> {
    let s = attr(n, "condition");
    let cell = attr(n, "base-cell-address").rsplit_once('.')?.1;
    parse(cell)?;
    let value = s
        .strip_prefix(r#"is-true-formula(ISNUMBER(FIND(LOWER(""#)?
        .strip_suffix(&format!(r#"");LOWER([.{cell}]))))"#))?
        .replace("\"\"", "\"");
    (contains(&value, cell) == s).then_some(value)
}

#[test]
fn distinct_targets_keep_their_own_maps() {
    let mut b = orders().unwrap();
    let add = |b: &mut Book, area: &str, value: &str| {
        b.add_conditional_formatting(
            0,
            area,
            Input::CellIs {
                operator: Op::Equal,
                formula: value.into(),
                formula2: None,
                format: Dxf {
                    font: Some(DxfFont {
                        color: Color::from_rgb("#CC0033").unwrap(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                stop_if_true: false,
            },
        )
        .unwrap();
    };
    for r in 2..=6 {
        for c in 1..=2 {
            b.set_user_input(0, r, c, "1").unwrap();
        }
    }
    add(&mut b, "A2:A3", "1");
    add(&mut b, "A5:A6", "2");
    add(&mut b, "B2:B3", "3");
    for _ in 0..2 {
        let bytes = encode(&b).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(!xml.contains("calcext:condition") && xml.contains("style:map"));
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            std::fs::write(std::path::PathBuf::from(dir).join("disjoint.ods"), &bytes).unwrap();
        }
        b = read(&bytes, &|_| Ok(())).unwrap();
        let red = |r, c| {
            b.get_model()
                .get_extended_style_for_cell(0, r, c)
                .unwrap()
                .style
                .font
                .color
                == Color::from_rgb("#CC0033").unwrap()
        };
        assert!(red(2, 1) && !red(4, 1) && !red(5, 1) && !red(2, 2));
        assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 3);
    }
    add(&mut b, "A3:A5", "4");
    let mixed = export(&b, 0, &mut String::new(), false, false).unwrap();
    assert_eq!(mixed.1.len(), 3);
    assert!(mixed.at(1, 2).is_none() && mixed.at(1, 5).is_none());
    assert!(mixed.at(2, 2).unwrap().1.contains("cell-content()=3"));
    for _ in 0..2 {
        let bytes = encode(&b).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert_eq!(xml.matches("<calcext:condition ").count(), 3);
        assert!(xml.contains("cell-content()=3"));
        b = read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 4);
    }
}

#[test]
fn hybrid_intervals_and_unique_values_survive_repeated_saves() {
    let mut b = orders().unwrap();
    let red = Color::from_rgb("#CC0033").unwrap();
    let format = Dxf {
        font: Some(DxfFont {
            color: red.clone(),
            ..Default::default()
        }),
        ..Default::default()
    };
    for r in 2..=4 {
        for c in 1..=3 {
            b.set_user_input(0, r, c, "3").unwrap();
        }
    }
    b.add_conditional_formatting(
        0,
        "A2:B4",
        Input::CellIs {
            operator: Op::Between,
            formula: "2".into(),
            formula2: Some("4".into()),
            format: format.clone(),
            stop_if_true: false,
        },
    )
    .unwrap();
    b.add_conditional_formatting(
        0,
        "C2:C4",
        Input::UniqueValues {
            format,
            stop_if_true: false,
        },
    )
    .unwrap();
    for ordinary in [true, false] {
        for _ in 0..2 {
            let bytes = if ordinary {
                encode(&b).unwrap()
            } else {
                crate::ods::hybrid(&b).unwrap()
            };
            let xml = unpack(&bytes, "spreadsheet").unwrap().1;
            assert!(xml.contains("SUMPRODUCT("));
            assert!(!xml.contains("calcext:value=\"unique\""));

            b = read(&bytes, &|_| Ok(())).unwrap();
            let active = |b: &Book, c| {
                b.get_model()
                    .get_extended_style_for_cell(0, 2, c)
                    .unwrap()
                    .style
                    .font
                    .color
                    == red
            };
            for (v, inside) in [("3", true), ("5", false)] {
                for c in 1..=3 {
                    b.set_user_input(0, 2, c, v).unwrap();
                    assert_eq!(active(&b, c), if c == 3 { !inside } else { inside });
                }
            }
        }
    }
}

#[test]
fn ordinary_export_keeps_independent_maps_for_bars_scales_and_comparisons() {
    let mut book = overview().unwrap();
    book.set_user_input(0, 2, 10, "1").unwrap();
    book.add_conditional_formatting(
        0,
        "J2",
        Input::CellIs {
            operator: Op::Equal,
            formula: "1".into(),
            formula2: None,
            format: Dxf {
                font: Some(DxfFont {
                    color: Color::from_rgb("#CC0033").unwrap(),
                    ..Default::default()
                }),
                ..Default::default()
            },
            stop_if_true: true,
        },
    )
    .unwrap();
    for _ in 0..2 {
        let bytes = encode(&book).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(xml.contains("cell-content()=1"));
        assert!(xml.contains("helion-bar") && !xml.contains("<calcext:"));
        assert!(xml.contains("helion-scale"));
        book = read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(book.get_conditional_formatting_list(0).unwrap().len(), 3);
        assert_eq!(
            book.get_model()
                .get_extended_style_for_cell(0, 2, 10)
                .unwrap()
                .style
                .font
                .color,
            Color::from_rgb("#CC0033").unwrap()
        );
    }
}

#[test]
fn calc_style_names_preserve_checked_bands_without_processing_instructions() {
    let bytes = encode(&overview().unwrap()).unwrap();
    let mut xml = unpack(&bytes, "spreadsheet").unwrap().1;
    for prefix in ["<?helion-bar ", "<?helion-scale "] {
        assert!(xml.contains(prefix));
        while let Some(i) = xml.find(prefix) {
            let end = i + xml[i..].find("?>").unwrap() + 2;
            xml.replace_range(i..end, "");
        }
    }
    let doc = Document::parse(&xml).unwrap();
    for (prefix, target) in [("Bar", "helion-bar"), ("Ramp", "helion-scale")] {
        let style = doc
            .descendants()
            .find(|n| n.has_tag_name("map") && attr(*n, "apply-style-name").starts_with(prefix))
            .unwrap()
            .parent()
            .unwrap();
        assert!(hint(style, target).is_some());
    }
}
