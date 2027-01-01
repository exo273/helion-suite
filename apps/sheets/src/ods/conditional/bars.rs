// ODF style maps select discrete number formats. Values and formulas
// remain numeric, and Helion rebuilds the continuous automatic rule.
use super::*;
use crate::{book::col, records::Block};

fn bands(b: Block, positive: &str, negative: &str) -> Option<Vec<(String, String, usize)>> {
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
            let channel = |shift: u32| 255 - (255 - ((value >> shift) & 255)) * n / 16;
            let bg = format!("#{:02X}{:02X}{:02X}", channel(16), channel(8), channel(0));
            rules.push((test, bg, n as usize));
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
    let mut xml = format!("<?helion-bar {} {pos} {neg} {is_gradient}?>", b.bottom);
    for (i, (condition, bg, n)) in bands(b, pos, neg)?.into_iter().enumerate() {
        let mut name = format!("Bar{key}x{i}");
        if i == 0 {
            name += &maps::named_hint(&xml);
        }
        let mark = "█".repeat(n / 2) + if n % 2 == 1 { "▌" } else { "" };
        *defs += &format!(
            r#"<number:number-style xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" style:name="N{name}">{number}<number:text> {mark}</number:text></number:number-style><style:style style:name="{name}" style:family="table-cell" style:data-style-name="N{name}"><style:table-cell-properties fo:background-color="{bg}"/><style:text-properties fo:color="{}"/></style:style>"#,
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
    if fields.next().is_some() || !(1..=crate::book::ROWS).contains(&bottom) {
        return None;
    }
    let mut maps = style
        .children()
        .filter(|n| n.has_tag_name("map"))
        .peekable();
    let base = attr(*maps.peek()?, "base-cell-address");
    let (top, left) = parse(base.rsplit_once('.')?.1)?;
    for (condition, bg, _) in bands(
        Block {
            left,
            right: left,
            top,
            bottom,
        },
        pos,
        neg,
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
