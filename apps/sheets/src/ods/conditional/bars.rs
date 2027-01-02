// ODF style maps use discrete fill intensity without suffixing printed values. Values and formulas
// remain numeric, and Helion rebuilds the continuous automatic rule.
use super::*;
use crate::{book::col, records::Block};

// Approximate the area-average color of a bar, including its uncovered
// background. Preserve the old white blend for existing map signatures.
fn bands(
    b: Block,
    positive: &str,
    negative: &str,
    base: Option<(u32, bool)>,
) -> Option<Vec<(String, String)>> {
    if b.top >= b.bottom || b.left != b.right {
        return None;
    }
    let c = col(b.left);
    let sample = format!("[.${c}${}:.${c}${}]", b.top, b.bottom);
    let cell = format!("[.{c}{}]", b.top);
    let span = format!("(MAX(0;{sample})-MIN(0;{sample}))");
    let mut rules = Vec::new();
    for (sign, rgb) in [(">", positive), ("<", negative)] {
        let raw = rgb.strip_prefix('#')?;
        if raw.len() != 6 {
            return None;
        }
        let value = u32::from_str_radix(raw, 16).ok()?;
        for n in (1..=8).rev() {
            let test = format!(
                "is-true-formula(AND(ISNUMBER({cell});{cell}{sign}0;ABS({cell})*8>{span}*{}))",
                n - 1
            );
            let channel = |shift: u32| {
                let ink = (value >> shift) & 255;
                if let Some((fill, gradient)) = base {
                    let paper = (fill >> shift) & 255;
                    let coverage = 2 * n - 1;
                    let bar = if gradient { (ink + 255) / 2 } else { ink };
                    (paper * (16 - coverage) + bar * coverage + 8) / 16
                } else {
                    255 - (255 - ink) * n / 16
                }
            };
            let bg = format!("#{:02X}{:02X}{:02X}", channel(16), channel(8), channel(0));
            rules.push((test, bg));
        }
    }
    Some(rules)
}
pub(super) fn export(
    b: Block,
    rule: &Stored,
    key: &str,
    base: &str,
    defs: &mut String,
    style: &Style,
) -> Option<String> {
    let Stored::DataBar {
        min: None,
        max: None,
        positive_color,
        negative_color,
        is_gradient,
        show_value: true,
        ..
    } = rule
    else {
        return None;
    };
    let number = if style.num_fmt == Style::default().num_fmt {
        r#"<number:number number:min-integer-digits="1"/>"#.to_string()
    } else {
        let (code, digits) = if style.num_fmt == r#""$" #,##0.00"# {
            ("$", 2)
        } else {
            money(style)?
        };
        format!(
            r#"<number:text>{code} </number:text><number:number number:grouping="true" number:decimal-places="{digits}" number:min-integer-digits="1"/>"#
        )
    };
    let (pos, neg) = (color(positive_color)?, color(negative_color)?);
    let fill = color(&style.fill.color)
        .and_then(|s| u32::from_str_radix(s.strip_prefix('#')?, 16).ok())
        .filter(|v| *v <= 0xffffff);
    let suffix = fill.map(|v| format!(" {v:06X}")).unwrap_or_default();
    let mut xml = format!(
        "<?helion-bar {} {pos} {neg} {is_gradient}{suffix}?>",
        b.bottom
    );
    for (i, (condition, bg)) in bands(b, pos, neg, fill.map(|v| (v, *is_gradient)))?
        .into_iter()
        .enumerate()
    {
        let mut name = format!("Bar{key}x{i}");
        if i == 0 {
            name += &maps::named_hint(&xml);
        }
        *defs += &format!(
            r#"<number:number-style xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" style:name="N{name}">{number}</number:number-style><style:style style:name="{name}" style:family="table-cell" style:data-style-name="N{name}"><style:table-cell-properties fo:background-color="{bg}"/><style:text-properties fo:color="{}"/></style:style>"#,
            crate::styles::contrast(&bg)
        );
        xml += &format!(
            r#"<style:map style:condition="{}" style:apply-style-name="{name}" style:base-cell-address="{base}"/>"#,
            esc(&condition)
        );
    }
    Some(xml)
}
pub(super) fn read(style: Node, formats: &HashMap<String, Style>) -> Option<Input> {
    let hint = maps::hint(style, "helion-bar")?;
    if hint.len() > 64 {
        return None;
    }
    let mut fields = hint.split_ascii_whitespace();
    let bottom = fields.next()?.parse().ok()?;
    let pos = fields.next()?;
    let neg = fields.next()?;
    let is_gradient = fields.next()?.parse().ok()?;
    let paper = match fields.next() {
        Some(raw) if raw.len() == 6 => Some((u32::from_str_radix(raw, 16).ok()?, is_gradient)),
        Some(_) => return None,
        None => None,
    };
    if fields.next().is_some() || !(1..=crate::book::ROWS).contains(&bottom) {
        return None;
    }
    let mut maps = style
        .children()
        .filter(|n| n.has_tag_name("map"))
        .peekable();
    let base = attr(*maps.peek()?, "base-cell-address");
    let (top, left) = parse(base.rsplit_once('.')?.1)?;
    for (condition, bg) in bands(
        Block {
            left,
            right: left,
            top,
            bottom,
        },
        pos,
        neg,
        paper,
    )? {
        let map = maps.next()?;
        if attr(map, "condition") != condition
            || attr(map, "base-cell-address") != base
            || !color(&formats.get(attr(map, "apply-style-name"))?.fill.color)?
                .eq_ignore_ascii_case(&bg)
        {
            return None;
        }
    }
    if maps.next().is_some() {
        return None;
    }
    Some(Input::DataBar {
        min: None,
        max: None,
        positive_color: Color::from_rgb(pos).ok()?,
        negative_color: Color::from_rgb(neg).ok()?,
        is_gradient,
        show_value: true,
    })
}
#[test]
fn hybrid_signed_data_bars() {
    let mut book = orders().unwrap();
    for (i, x) in ["-5", "0", "5"].iter().enumerate() {
        book.set_user_input(0, 2 + i as i32, 1, x).unwrap();
    }
    book.add_conditional_formatting(0, "A2:A4", crate::styles::rule(0, 1, "").unwrap())
        .unwrap();
    for hybrid in [false, false, true, true] {
        let bytes = if hybrid {
            crate::ods::hybrid(&book)
        } else {
            crate::ods::encode(&book)
        }
        .unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(!xml.contains(['█', '▌']));
        assert!(xml.contains("MAX(0;[.$A$2:.$A$4])") && !xml.contains("<calcext:"));
        book = crate::ods::read(&bytes, &|_| Ok(())).unwrap();
        let bar = |b: &Book, r| {
            b.get_model()
                .get_extended_style_for_cell(0, r, 1)
                .unwrap()
                .data_bar
                .unwrap()
        };
        assert!(bar(&book, 2).value < bar(&book, 2).axis_position);
        let before = bar(&book, 2).axis_position;
        book.set_user_input(0, 4, 1, "50").unwrap();
        assert!(bar(&book, 2).axis_position < before);
        book.set_user_input(0, 4, 1, "5").unwrap();
    }
}

#[test]
fn bar_background_uses_coverage_and_preserves_old_maps() {
    let range = Block {
        left: 1,
        right: 1,
        top: 2,
        bottom: 4,
    };
    let colors = |base| bands(range, "#00FF00", "#FF0000", base).unwrap();
    let dark = colors(Some((0, false)));
    assert_eq!(dark[0].1, "#00EF00");
    assert_eq!(dark[7].1, "#001000");
    assert_eq!(dark[8].1, "#EF0000");
    assert_eq!(colors(None)[0].1, "#80FF80");
    assert_ne!(colors(Some((0, true)))[0].1, dark[0].1);
}
