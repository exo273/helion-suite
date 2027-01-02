// Calc stores conditional formats in its extended ODF namespace.
use super::*;
pub(super) mod bars;
pub(super) mod maps;
mod scale;
use ironcalc::base::{
    cf_types::{
        CfRule as Stored, CfRuleInput as Input, Cfvo, ColorScaleThreshold, TextOperator,
        ValueOperator as Op,
    },
    types::{Dxf, DxfFont},
};
const OPS: [(&str, Op); 6] = [
    (">=", Op::GreaterThanOrEqual),
    ("<=", Op::LessThanOrEqual),
    ("!=", Op::NotEqual),
    ("=", Op::Equal),
    (">", Op::GreaterThan),
    ("<", Op::LessThan),
];
fn color(c: &Color) -> Option<&str> {
    match c {
        Color::Rgb(s) => Some(s),
        _ => None,
    }
}
fn number(s: &str) -> Option<f64> {
    s.trim_start_matches('=')
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}
fn stop(v: &Cfvo) -> Option<(&'static str, String)> {
    let (kind, number) = match v {
        Cfvo::Min => ("minimum", 0.),
        Cfvo::Max => ("maximum", 0.),
        Cfvo::Number(x) => ("number", *x),
        Cfvo::Percent(x) => ("percent", *x),
        Cfvo::Percentile(x) => ("percentile", *x),
        Cfvo::Formula(raw) => {
            let of = formula(raw, true).ok()?;
            return Some(("formula", esc(of.strip_prefix("of:")?)));
        }
    };
    Some((kind, number.to_string()))
}
const TEXT_OPS: [(&str, TextOperator); 4] = [
    ("contains-text", TextOperator::Contains),
    ("not-contains-text", TextOperator::DoesNotContain),
    ("begins-with", TextOperator::BeginsWith),
    ("ends-with", TextOperator::EndsWith),
];
fn text_rule(v: &str) -> Option<(TextOperator, String)> {
    let (name, rest) = v.split_once('(')?;
    let op = TEXT_OPS.iter().find(|(k, _)| *k == name)?.1.clone();
    let body = rest.strip_prefix('"')?.strip_suffix("\")")?;
    let value = body.replace("\"\"", "\"");
    (value.replace('"', "\"\"") == body).then_some((op, value))
}
fn rule_xml(
    book: &Book,
    s: u32,
    i: usize,
    rule: &Stored,
    base: &str,
    defs: &mut String,
) -> Option<String> {
    match rule {
        Stored::ColorScale { thresholds } => {
            let mut xml = "<calcext:color-scale>".to_owned();
            for t in thresholds {
                let (ty, v) = stop(&t.cfvo)?;
                xml += &format!(
                    r#"<calcext:color-scale-entry calcext:type="{ty}" calcext:value="{v}" calcext:color="{}"/>"#,
                    esc(color(&t.color)?)
                );
            }
            Some(xml + "</calcext:color-scale>")
        }
        Stored::DataBar {
            min,
            max,
            positive_color,
            negative_color,
            is_gradient,
            show_value,
            ..
        } => {
            let mut xml = format!(
                r#"<calcext:data-bar calcext:min-length="0" calcext:max-length="100" calcext:positive-color="{}" calcext:negative-color="{}" calcext:gradient="{is_gradient}" calcext:show-value="{show_value}">"#,
                esc(color(positive_color)?),
                esc(color(negative_color)?)
            );
            for (limit, auto) in [(min, "auto-minimum"), (max, "auto-maximum")] {
                let (ty, v) = if let Some(x) = limit {
                    stop(x)?
                } else {
                    (auto, "0".into())
                };
                xml += &format!(
                    r#"<calcext:formatting-entry calcext:type="{ty}" calcext:value="{v}"/>"#
                );
            }
            Some(xml + "</calcext:data-bar>")
        }
        _ => {
            let condition = match rule {
                Stored::CellIs {
                    operator,
                    formula,
                    formula2,
                    ..
                } => {
                    let first = number(formula)?;
                    if matches!(operator, Op::Between | Op::NotBetween) {
                        let op = if *operator == Op::Between {
                            "between"
                        } else {
                            "not-between"
                        };
                        format!("{op}({first},{})", number(formula2.as_deref()?)?)
                    } else {
                        let sign = OPS.iter().find(|(_, op)| op == operator)?.0;
                        format!("{sign}{first}")
                    }
                }
                Stored::Formula { formula: raw, .. } => format!(
                    "formula-is({})",
                    formula(raw, true).ok()?.strip_prefix("of:=")?
                ),
                Stored::Text {
                    operator, value, ..
                } => {
                    let op = TEXT_OPS.iter().find(|(_, o)| o == operator)?.0;
                    format!(r#"{op}("{}")"#, value.replace('"', "\"\""))
                }
                Stored::DuplicateValues { .. } => "duplicate".into(),
                Stored::UniqueValues { .. } => "unique".into(),
                Stored::Errors { .. } => "is-error".into(),
                Stored::NoErrors { .. } => "is-no-error".into(),
                Stored::AboveAverage { .. } => "above-average".into(),
                Stored::BelowAverage { .. } => "below-average".into(),
                Stored::Top10 { rank, percent, .. } | Stored::Bottom10 { rank, percent, .. } => {
                    let end = if matches!(rule, Stored::Top10 { .. }) {
                        "top"
                    } else {
                        "bottom"
                    };
                    let unit = if *percent { "percent" } else { "elements" };
                    format!("{end}-{unit}({rank})")
                }
                _ => return None,
            };
            let dxf = book
                .get_dxf_for_conditional_formatting(s, i as u32)
                .ok()??;
            let mut props = String::new();
            if let Some(bg) = dxf.fill.as_ref().and_then(|f| color(&f.color)) {
                props += &format!(
                    r#"<style:table-cell-properties fo:background-color="{}"/>"#,
                    esc(bg)
                );
            }
            if let Some(f) = &dxf.font {
                let mut attrs = String::new();
                if let Some(ink) = color(&f.color) {
                    attrs += &format!(r#" fo:color="{}""#, esc(ink));
                }
                if let Some(size) = f.sz {
                    attrs += &format!(r#" fo:font-size="{size}pt""#);
                }
                for (flag, k, on, off) in [
                    (f.b, "fo:font-weight", "bold", "normal"),
                    (f.i, "fo:font-style", "italic", "normal"),
                    (f.u, "style:text-underline-style", "solid", "none"),
                    (f.strike, "style:text-line-through-style", "solid", "none"),
                ] {
                    if let Some(v) = flag {
                        attrs += &format!(r#" {k}="{}""#, if v { on } else { off });
                    }
                }
                if !attrs.is_empty() {
                    props += &format!("<style:text-properties{attrs}/>");
                }
            }
            if props.is_empty() {
                return None;
            }
            let style = format!("Cond{s}x{i}");
            *defs += &format!(
                r#"<style:style style:name="{style}" style:family="table-cell">{props}</style:style>"#
            );
            Some(format!(
                r#"<calcext:condition calcext:apply-style-name="{style}" calcext:value="{}" calcext:base-cell-address="{base}"/>"#,
                esc(&condition)
            ))
        }
    }
}
pub(super) fn write(book: &Book, s: u32, defs: &mut String) -> Res<String> {
    write_selected(book, s, defs, None)
}
pub(super) fn write_selected(
    book: &Book,
    s: u32,
    defs: &mut String,
    selected: Option<&std::collections::BTreeSet<usize>>,
) -> Res<String> {
    let mut xml = String::new();
    let mut previous = None;
    for view in book.get_conditional_formatting_list(s)? {
        if selected.is_some_and(|ids| !ids.contains(&view.index)) {
            continue;
        }
        for piece in view.range.split_whitespace() {
            let Some((sheet, b)) = ranges::range(book, s, piece) else {
                continue;
            };
            if sheet != s {
                continue;
            }
            let target = esc(&ranges::address(book, s, b));
            let Some(inner) = rule_xml(
                book,
                s,
                view.index,
                match &view.cf_rule {
                    // OpenFormula needs internal function names and decimal points.
                    Stored::ColorScale { .. } | Stored::DataBar { .. } | Stored::Formula { .. } => {
                        &book.get_model().workbook.worksheets[s as usize].conditional_formatting
                            [view.index]
                            .cf_rule
                    }
                    v => v,
                },
                target.split(':').next().unwrap(),
                defs,
            ) else {
                continue;
            };
            // Keep adjacent rules in one Calc priority chain. Do not move
            // a rule past another target, which may overlap this one.
            if previous.as_ref() != Some(&target) {
                if previous.is_some() {
                    xml += "</calcext:conditional-format>";
                }
                xml += &format!(
                    r#"<calcext:conditional-format calcext:target-range-address="{target}">"#
                );
                previous = Some(target);
            }
            xml += &inner;
        }
    }
    if previous.is_some() {
        xml += "</calcext:conditional-format>";
    }
    Ok(if xml.is_empty() {
        xml
    } else {
        format!(
            r#"<calcext:conditional-formats xmlns:calcext="urn:org:documentfoundation:names:experimental:calc:xmlns:calcext:1.0">{xml}</calcext:conditional-formats>"#
        )
    })
}
pub(super) fn styles(defs: String, pages: String, font: Option<&DefaultFont>) -> String {
    if defs.is_empty() && pages.is_empty() && font.is_none() {
        return defs;
    }
    let (faces, default) = font.map(DefaultFont::xml).unwrap_or_default();
    format!(
        r#"<office:document-styles xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3">{faces}<office:styles>{default}{defs}</office:styles>{pages}</office:document-styles>"#
    )
}
fn threshold(n: Node) -> Option<Cfvo> {
    let v = || number(attr(n, "value"));
    Some(match attr(n, "type") {
        "minimum" => Cfvo::Min,
        "maximum" => Cfvo::Max,
        "number" => Cfvo::Number(v()?),
        "percent" => Cfvo::Percent(v()?),
        "percentile" => Cfvo::Percentile(v()?),
        "formula" => Cfvo::Formula(formula(attr(n, "value"), false).ok()?),
        _ => return None,
    })
}

// A conditional style is a patch. An absent font property must not reset
// an existing cell's size, weight or decorations to the workbook defaults.
pub(super) fn fonts(doc: &Document, fonts: &mut HashMap<String, DxfFont>) {
    for node in doc
        .descendants()
        .filter(|v| v.has_tag_name("style") && attr(*v, "family") == "table-cell")
    {
        let Some(t) = node.children().find(|x| x.has_tag_name("text-properties")) else {
            continue;
        };
        let flag = |k: &str, positive: &str| match attr(t, k) {
            "" => None,
            "normal" | "none" => Some(false),
            v if positive.is_empty() || v == positive => Some(true),
            _ => None,
        };
        let font = DxfFont {
            b: flag("font-weight", "bold"),
            i: flag("font-style", "italic"),
            u: flag("text-underline-style", ""),
            strike: flag("text-line-through-style", ""),
            sz: layout::points(attr(t, "font-size"))
                .filter(|n| n.is_finite() && (1.0..=409.).contains(n))
                .map(|v| v.round() as i32),
            ..Default::default()
        };
        for key in ["name", "display-name"] {
            let name = attr(node, key);
            if !name.is_empty() {
                fonts.insert(name.to_string(), font.clone());
            }
        }
    }
}
fn decode(
    n: Node,
    formats: &HashMap<String, Style>,
    fonts: &HashMap<String, DxfFont>,
) -> Option<Input> {
    match n.tag_name().name() {
        "color-scale" => {
            let thresholds = n
                .children()
                .filter(Node::is_element)
                .map(|e| {
                    Some(ColorScaleThreshold {
                        cfvo: threshold(e)?,
                        color: Color::from_rgb(attr(e, "color")).ok()?,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            (2..=3)
                .contains(&thresholds.len())
                .then_some(Input::ColorScale { thresholds })
        }
        "data-bar" => {
            let mut entries = n.children().filter(|e| e.has_tag_name("formatting-entry"));
            let limit = |e: Node| {
                if attr(e, "type").starts_with("auto-") {
                    Some(None)
                } else {
                    threshold(e).map(Some)
                }
            };
            Some(Input::DataBar {
                min: limit(entries.next()?)?,
                max: limit(entries.next()?)?,
                positive_color: Color::from_rgb(attr(n, "positive-color")).ok()?,
                negative_color: Color::from_rgb(attr(n, "negative-color"))
                    .unwrap_or(Color::Rgb("#E85959".into())),
                is_gradient: attr(n, "gradient") != "false",
                show_value: attr(n, "show-value") != "false",
            })
        }
        "condition" | "map" => {
            let style = formats.get(attr(n, "apply-style-name"))?;
            let format = Dxf {
                fill: color(&style.fill.color).map(|_| style.fill.clone()),
                font: {
                    let mut patch = fonts.get(attr(n, "apply-style-name")).cloned();
                    if color(&style.font.color).is_some() {
                        patch.get_or_insert_with(Default::default).color = style.font.color.clone();
                    }
                    patch
                },
                ..Default::default()
            };
            let v = if n.has_tag_name("map") {
                if let Some(value) = maps::literal(n) {
                    return Some(Input::Text {
                        operator: TextOperator::Contains,
                        value,
                        format,
                        stop_if_true: false,
                    });
                }
                if let Some(rule) = maps::frequency_rule(n) {
                    return Some(if rule == "unique" {
                        Input::UniqueValues {
                            format,
                            stop_if_true: false,
                        }
                    } else {
                        Input::DuplicateValues {
                            format,
                            stop_if_true: false,
                        }
                    });
                }
                for (key, operator) in [
                    ("cell-content-is-between(", Op::Between),
                    ("cell-content-is-not-between(", Op::NotBetween),
                ] {
                    if let Some(args) = attr(n, "condition")
                        .strip_prefix(key)
                        .and_then(|s| s.strip_suffix(')'))
                    {
                        let (a, b) = args.split_once(',')?;
                        return Some(Input::CellIs {
                            operator,
                            formula: number(a)?.to_string().replace('.', ","),
                            formula2: Some(number(b)?.to_string().replace('.', ",")),
                            format,
                            stop_if_true: false,
                        });
                    }
                }
                let test = attr(n, "condition").strip_prefix("cell-content()")?.trim();
                let (op, _) = OPS.iter().find(|(op, _)| test.starts_with(op))?;
                number(&test[op.len()..])?;
                test
            } else {
                attr(n, "value")
            };
            if let Some((operator, value)) = text_rule(v) {
                return Some(Input::Text {
                    operator,
                    value,
                    format,
                    stop_if_true: false,
                });
            }
            let stop_if_true = false;
            match v {
                "duplicate" => {
                    return Some(Input::DuplicateValues {
                        format,
                        stop_if_true,
                    });
                }
                "unique" => {
                    return Some(Input::UniqueValues {
                        format,
                        stop_if_true,
                    });
                }
                "is-error" => {
                    return Some(Input::Errors {
                        format,
                        stop_if_true,
                    });
                }
                "is-no-error" => {
                    return Some(Input::NoErrors {
                        format,
                        stop_if_true,
                    });
                }
                "above-average" => {
                    return Some(Input::AboveAverage {
                        format,
                        stop_if_true,
                    });
                }
                "below-average" => {
                    return Some(Input::BelowAverage {
                        format,
                        stop_if_true,
                    });
                }
                _ => (),
            }
            if let Some((op, args)) = v.strip_suffix(')').and_then(|raw| raw.split_once('(')) {
                return Some(match op {
                    "formula-is" if !args.trim().is_empty() => Input::Formula {
                        formula: formula(
                            &format!("={}", args.strip_prefix('=').unwrap_or(args)),
                            false,
                        )
                        .ok()?,
                        format,
                        stop_if_true,
                    },
                    "between" | "not-between" => {
                        let (a, b) = args.split_once(',')?;
                        if b.contains(',') {
                            return None;
                        }
                        Input::CellIs {
                            operator: if op == "between" {
                                Op::Between
                            } else {
                                Op::NotBetween
                            },
                            formula: number(a.trim())?.to_string().replace('.', ","),
                            formula2: Some(number(b.trim())?.to_string().replace('.', ",")),
                            format,
                            stop_if_true,
                        }
                    }
                    "top-elements" | "bottom-elements" | "top-percent" | "bottom-percent" => {
                        let rank = args.parse::<u32>().ok()?;
                        let percent = op.ends_with("percent");
                        if rank == 0 || (percent && rank > 100) {
                            return None;
                        }
                        if op.starts_with("top") {
                            Input::Top10 {
                                rank,
                                percent,
                                format,
                                stop_if_true,
                            }
                        } else {
                            Input::Bottom10 {
                                rank,
                                percent,
                                format,
                                stop_if_true,
                            }
                        }
                    }
                    _ => return None,
                });
            }
            let (sign, op) = OPS.iter().find(|(sign, _)| v.starts_with(sign))?;
            Some(Input::CellIs {
                operator: op.clone(),
                formula: number(&v[sign.len()..])?.to_string().replace('.', ","),
                formula2: None,
                format,
                stop_if_true: false,
            })
        }
        _ => None,
    }
}
pub(super) fn load(
    book: &mut Book,
    s: u32,
    table: Node,
    formats: &HashMap<String, Style>,
    fonts: &HashMap<String, DxfFont>,
    maps: &mut maps::Import,
) -> Res<()> {
    let mut missing = false;
    for n in table
        .descendants()
        .filter(|n| n.has_tag_name("conditional-format"))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let Some((sheet, b)) = ranges::range(book, s, attr(n, "target-range-address")) else {
            missing = true;
            continue;
        };
        if sheet != s {
            missing = true;
            continue;
        }
        if maps.mirrors_formulas(s, b, n) {
            continue;
        }
        let span = crate::styles::range(&b.range(s));
        for entry in n
            .children()
            .filter(Node::is_element)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            if let Some(mut rule) = decode(entry, formats, fonts) {
                let localize = |v: &mut Cfvo| {
                    if let Cfvo::Formula(raw) = v {
                        *raw = crate::formulas::translate(book, s, (1, 1), raw);
                    }
                };
                match &mut rule {
                    Input::Formula { formula, .. } => {
                        let base = attr(entry, "base-cell-address");
                        if !base.is_empty()
                            && !ranges::range(book, s, base).is_some_and(|(sheet, start)| {
                                sheet == s && start.top == b.top && start.left == b.left
                            })
                        {
                            missing = true;
                            continue;
                        }
                        *formula = crate::formulas::translate(book, s, (b.top, b.left), formula);
                    }
                    Input::ColorScale { thresholds } => {
                        for stop in thresholds {
                            localize(&mut stop.cfvo)
                        }
                    }
                    Input::DataBar { min, max, .. } => {
                        for v in min.iter_mut().chain(max) {
                            localize(v)
                        }
                        book.settings_mut(s).odf_native_bars = true;
                    }
                    _ => (),
                }
                maps.record(s, b, &rule);
                book.add_conditional_formatting(s, &span, rule)?;
            } else {
                missing = true;
            }
        }
    }
    if missing && !book.compatibility.contains(&tr("Formato condicional")) {
        book.compatibility.push(tr("Formato condicional"));
    }
    Ok(())
}
#[test]
fn dynamic_styles() {
    let mut b = overview().unwrap();
    for (i, c) in [(3, 5), (5, 2)] {
        crate::styles::conditional_rule(
            &mut b,
            &area(0, 2, c, 8, 1),
            Some(crate::styles::rule(i, 1, "50.5").unwrap()),
        )
        .unwrap();
    }
    let hybrid = super::hybrid(&b).unwrap();
    let xml = unpack(&hybrid, "spreadsheet").unwrap().1;
    assert!(!xml.contains("<calcext:") && xml.contains("table:formula="));
    let mut mixed = read(&hybrid, &|_| Ok(())).unwrap();
    assert_eq!(mixed.get_conditional_formatting_list(0).unwrap().len(), 4);
    let marked = |m: &Book, c| {
        m.get_model()
            .get_extended_style_for_cell(0, 2, c)
            .unwrap()
            .style
            .fill
            != m.get_cell_style(0, 2, c).unwrap().fill
    };
    assert!(marked(&mixed, 2));
    mixed.set_user_input(0, 2, 2, "unique-50").unwrap();
    assert!(!marked(&mixed, 2));
    for (v, yes) in [("51", true), ("50", false)] {
        mixed.set_user_input(0, 2, 5, v).unwrap();
        assert_eq!(marked(&mixed, 5), yes);
    }
    let bytes = encode(&b).unwrap();
    assert!(
        unpack(&bytes, "spreadsheet")
            .unwrap()
            .1
            .contains("&gt;50.5")
    );
    if let Some(d) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&d).join("conditional.ods"), &bytes).unwrap();
    }
    let mut copy = read(&bytes, &|_| Ok(())).unwrap();
    assert_eq!(copy.get_conditional_formatting_list(0).unwrap().len(), 4);
    let style = |b: &Book, c| b.get_model().get_extended_style_for_cell(0, 2, c).unwrap();
    assert!(style(&copy, 6).data_bar.is_some());
    for c in [2, 4] {
        assert_ne!(
            style(&copy, c).style.fill,
            copy.get_cell_style(0, 2, c).unwrap().fill
        );
    }
    assert_eq!(
        style(&copy, 5).style.fill,
        copy.get_cell_style(0, 2, 5).unwrap().fill
    );
    copy.set_user_input(0, 2, 5, "50,25").unwrap();
    assert_eq!(
        style(&copy, 5).style.fill,
        copy.get_cell_style(0, 2, 5).unwrap().fill
    );
    copy.set_user_input(0, 2, 5, "51").unwrap();
    assert_ne!(
        style(&copy, 5).style.fill,
        copy.get_cell_style(0, 2, 5).unwrap().fill
    );
}

#[test]
fn text_conditions_keep_literal_and_color() {
    let mut b = orders().unwrap();
    let literal = "Tea & \"mint\"";
    let ink = Color::from_rgb("#006600").unwrap();
    let format = Dxf {
        font: Some(DxfFont {
            color: ink.clone(),
            ..Default::default()
        }),
        ..Default::default()
    };
    b.add_conditional_formatting(
        0,
        "A1:A4",
        Input::Text {
            operator: TextOperator::Contains,
            value: literal.into(),
            format,
            stop_if_true: false,
        },
    )
    .unwrap();
    for r in 1..=4 {
        b.set_user_input(0, r, 1, "Coffee").unwrap();
    }
    let data = encode(&b).unwrap();
    let xml = unpack(&data, "spreadsheet").unwrap().1;
    assert!(xml.contains("ISNUMBER(FIND(") && !xml.contains("calcext:condition"));
    let mut copy = read(&data, &|_| Ok(())).unwrap();
    copy.set_user_input(0, 2, 1, literal).unwrap();
    let current = copy
        .get_model()
        .get_extended_style_for_cell(0, 2, 1)
        .unwrap();
    assert_eq!(current.style.font.color, ink);
    copy.set_user_input(0, 2, 1, "Coffee").unwrap();
    assert_ne!(
        copy.get_model()
            .get_extended_style_for_cell(0, 2, 1)
            .unwrap()
            .style
            .font
            .color,
        ink
    );
    for (key, op) in TEXT_OPS {
        let (actual, value) = text_rule(&format!("{key}(\"X\")")).unwrap();
        assert_eq!(actual, op);
        assert_eq!(value, "X");
    }
}

#[test]
fn scale_formula_survives_localized_roundtrip() {
    let mut b = orders().unwrap();
    let rule = Input::ColorScale {
        thresholds: vec![
            ColorScaleThreshold {
                cfvo: Cfvo::Min,
                color: Color::from_rgb("#000000").unwrap(),
            },
            ColorScaleThreshold {
                cfvo: Cfvo::Formula("=2*A1+3".into()),
                color: Color::from_rgb("#0000ff").unwrap(),
            },
        ],
    };
    b.add_conditional_formatting(0, "B2:B5", rule).unwrap();
    for _ in 0..2 {
        let bytes = encode(&b).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(xml.contains("(2*[.$A$1]+3)") && !xml.contains("<calcext:"));
        b = read(&bytes, &|_| Ok(())).unwrap();
    }
}

#[test]
fn calc_conditions_roundtrip() {
    let mut b = orders().unwrap();
    let ink = Color::from_rgb("#006600").unwrap();
    let fmt = || Dxf {
        font: Some(DxfFont {
            color: ink.clone(),
            b: Some(true),
            i: Some(false),
            sz: Some(14),
            ..Default::default()
        }),
        ..Default::default()
    };
    let stop_if_true = false;
    for (i, rule) in [
        Input::CellIs {
            operator: Op::Between,
            formula: "1,5".into(),
            formula2: Some("5,5".into()),
            format: fmt(),
            stop_if_true,
        },
        Input::CellIs {
            operator: Op::NotBetween,
            formula: "1".into(),
            formula2: Some("5".into()),
            format: fmt(),
            stop_if_true,
        },
        Input::UniqueValues {
            format: fmt(),
            stop_if_true,
        },
        Input::Errors {
            format: fmt(),
            stop_if_true,
        },
        Input::NoErrors {
            format: fmt(),
            stop_if_true,
        },
        Input::AboveAverage {
            format: fmt(),
            stop_if_true,
        },
        Input::BelowAverage {
            format: fmt(),
            stop_if_true,
        },
        Input::Top10 {
            rank: 2,
            percent: false,
            format: fmt(),
            stop_if_true,
        },
        Input::Bottom10 {
            rank: 10,
            percent: true,
            format: fmt(),
            stop_if_true,
        },
        Input::Formula {
            formula: "=A2>2".into(),
            format: fmt(),
            stop_if_true,
        },
    ]
    .into_iter()
    .enumerate()
    {
        let col = (b'A' + i as u8) as char;
        b.add_conditional_formatting(0, &format!("{col}2:{col}8"), rule)
            .unwrap();
    }
    let bytes = encode(&b).unwrap();
    if let Some(d) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&d).join("rules.ods"), &bytes).unwrap();
    }
    let mut copy = read(&bytes, &|_| Ok(())).unwrap();
    assert_eq!(copy.get_conditional_formatting_list(0).unwrap().len(), 10);
    let check = |b: &Book, c| {
        b.get_model()
            .get_extended_style_for_cell(0, 2, c)
            .unwrap()
            .style
            .font
            .color
            == ink
    };
    let base_size = copy
        .get_model()
        .get_style_for_cell(0, 2, 1)
        .unwrap()
        .font
        .sz;
    for (value, between, formula) in [("1", false, false), ("3", true, true), ("6", false, true)] {
        copy.set_user_input(0, 2, 1, value).unwrap();
        assert_eq!(check(&copy, 1), between);
        let size = copy
            .get_model()
            .get_extended_style_for_cell(0, 2, 1)
            .unwrap()
            .style
            .font
            .sz;
        assert_eq!(size, if between { 14 } else { base_size });
        if between {
            let font = copy
                .get_model()
                .get_extended_style_for_cell(0, 2, 1)
                .unwrap()
                .style
                .font;
            assert!(font.b && !font.i);
            assert_eq!(font.sz, 14);
            let rules = copy.get_conditional_formatting_list(0).unwrap();
            let rule = rules
                .iter()
                .find(|r| {
                    matches!(
                        r.cf_rule,
                        Stored::CellIs {
                            operator: Op::Between,
                            ..
                        }
                    )
                })
                .unwrap();
            let patch = copy
                .get_dxf_for_conditional_formatting(0, rule.index as u32)
                .unwrap()
                .unwrap();
            assert_eq!(patch.font.unwrap().sz, Some(14));
        }
        assert_eq!(check(&copy, 10), formula);
    }
}

#[test]
fn same_target_keeps_first_matching_color() {
    let mut b = orders().unwrap();
    for hex in ["#006600", "#CC0033"] {
        b.add_conditional_formatting(
            0,
            "A2:A8",
            Input::CellIs {
                operator: Op::Equal,
                formula: "1".into(),
                formula2: None,
                format: Dxf {
                    font: Some(DxfFont {
                        color: Color::from_rgb(hex).unwrap(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                stop_if_true: true,
            },
        )
        .unwrap();
    }
    b.set_user_input(0, 2, 1, "1").unwrap();
    let xml = write(&b, 0, &mut String::new()).unwrap();
    assert_eq!(xml.matches("<calcext:conditional-format ").count(), 1);
    assert_eq!(xml.matches("<calcext:condition ").count(), 2);
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    let color = |book: &Book| {
        book.get_model()
            .get_extended_style_for_cell(0, 2, 1)
            .unwrap()
            .style
            .font
            .color
            .clone()
    };
    assert_eq!(color(&b), Color::from_rgb("#CC0033").unwrap());
    assert_eq!(color(&b), color(&copy));
}

#[test]
fn calc_profile_keeps_native_rules_together() {
    let mut book = overview().unwrap();
    for cycle in 0..3 {
        let bytes = if cycle == 0 {
            super::calc_hybrid(&book)
        } else {
            encode(&book)
        }
        .unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert_eq!(xml.matches("<calcext:data-bar ").count(), 1);
        assert!(xml.contains("<calcext:color-scale>") && !xml.contains("<style:map "));
        book = read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(book.get_conditional_formatting_list(0).unwrap().len(), 2);
        let fraction = |b: &Book| {
            b.get_model()
                .get_extended_style_for_cell(0, 2, 6)
                .unwrap()
                .data_bar
                .unwrap()
                .value
        };
        book.set_user_input(0, 2, 6, "96").unwrap();
        let first = fraction(&book);
        book.set_user_input(0, 2, 6, "97").unwrap();
        assert!(fraction(&book) > first && fraction(&book) - first < 0.01);
    }
    let portable = super::hybrid(&book).unwrap();
    let xml = unpack(&portable, "spreadsheet").unwrap().1;
    assert!(xml.contains("helion-scale") && xml.contains("HelionBars"));
    assert!(!xml.contains("<calcext:"));
    let copy = read(&portable, &|_| Ok(())).unwrap();
    assert_eq!(copy.get_conditional_formatting_list(0).unwrap().len(), 2);
}
