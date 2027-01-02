// Hybrid ODF has no continuous color ramp. Emit ordered
// (first match wins) bands, with relative cells and an absolute sample range.
use super::*;
use crate::book::col;
use crate::records::Block;

const STEPS: usize = 8;
// Thresholds refer to one shared cell, not the position of each map.
static RULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^=(-?[0-9]{1,12})\*([A-Z]{1,3})([1-9][0-9]{0,6})([+-][0-9]{1,12})$").unwrap()
});
fn affine(expr: &str) -> Option<String> {
    let caps = RULE.captures(expr)?;
    parse(&format!("{}{}", &caps[2], &caps[3]))?;
    Some(format!(
        "({}*[.${}${}]{})",
        &caps[1], &caps[2], &caps[3], &caps[4]
    ))
}
fn bound(v: &Cfvo, range: &str) -> Option<String> {
    let min = format!("MIN({range})");
    let max = format!("MAX({range})");
    Some(match v {
        Cfvo::Formula(raw) => affine(raw)?,
        Cfvo::Min => min,
        Cfvo::Max => max,
        Cfvo::Number(x) if x.is_finite() => format!("({x})"),
        Cfvo::Percent(x) if (0.0..=100.).contains(x) => format!("({min}+({max}-{min})*{x}/100)"),
        Cfvo::Percentile(x) if (0.0..=100.).contains(x) => format!("PERCENTILE({range};{x}/100)"),
        _ => return None,
    })
}
// Sample the relative positions, not the displayed values. After an edit
// Calc still evaluates the live bounds. Limit both sorting and XML growth.
const MAX_EXTRA: usize = 8;
type Samples = [Vec<f64>; 2];

fn samples(
    (book, sheet): (&Book, u32),
    b: Block,
    stops: &[ColorScaleThreshold],
) -> Option<Samples> {
    if !(2..=3).contains(&stops.len()) || b.bottom - b.top >= 4096 {
        return None;
    }
    let number = |r, c| match book.get_model().get_cell_value_by_index(sheet, r, c).ok()? {
        CellValue::Number(x) if x.is_finite() => Some(x),
        _ => None,
    };
    let mut values: Vec<_> = (b.top..=b.bottom)
        .filter_map(|r| number(r, b.left))
        .collect();
    values.sort_by(f64::total_cmp);
    let (&low, &high) = (values.first()?, values.last()?);
    let resolve = |v: &Cfvo| -> Option<f64> {
        Some(match v {
            Cfvo::Min => low,
            Cfvo::Max => high,
            Cfvo::Number(x) => *x,
            Cfvo::Percent(x) => low + (high - low) * x / 100.,
            Cfvo::Percentile(x) if (0.0..=100.).contains(x) => {
                let p = (values.len() - 1) as f64 * x / 100.;
                let a = values[p.floor() as usize];
                a + (values[p.ceil() as usize] - a) * p.fract()
            }
            Cfvo::Formula(expr) => {
                let m = RULE.captures(expr)?;
                let (r, c) = parse(&format!("{}{}", &m[2], &m[3]))?;
                m[1].parse::<f64>().ok()? * number(r, c)? + m[4].parse::<f64>().ok()?
            }
            _ => return None,
        })
    };
    let mut result = Samples::default();
    for (i, pair) in stops.windows(2).enumerate() {
        let (a, z) = (resolve(&pair[0].cfvo)?, resolve(&pair[1].cfvo)?);
        if z <= a {
            return None;
        }
        let mut ratios: Vec<_> = values
            .iter()
            .map(|x| (x - a) / (z - a))
            .filter(|&t| t > 0. && t < 1. && (t * STEPS as f64).fract() != 0.)
            .collect();
        ratios.dedup();
        let count = ratios.len().min(MAX_EXTRA);
        result[i] = (0..count)
            .map(|j| ratios[j * ratios.len() / count])
            .collect();
    }
    Some(result)
}
fn bands(
    b: Block,
    stops: &[ColorScaleThreshold],
    samples: Option<&Samples>,
) -> Option<Vec<(String, String)>> {
    if !(2..=3).contains(&stops.len()) || b.left != b.right || b.top >= b.bottom {
        return None;
    }
    let c = col(b.left);
    let range = format!("[.${c}${}:.${c}${}]", b.top, b.bottom);
    let cell = format!("[.{c}{}]", b.top);
    let mut out = Vec::new();
    for (index, pair) in stops.windows(2).enumerate() {
        let lo = bound(&pair[0].cfvo, &range)?;
        let hi = bound(&pair[1].cfvo, &range)?;
        let rgb = |t: &ColorScaleThreshold| {
            u32::from_str_radix(color(&t.color)?.strip_prefix('#')?, 16).ok()
        };
        let (a, z) = (rgb(&pair[0])?, rgb(&pair[1])?);
        let mut points: Vec<_> = (0..=STEPS).map(|k| k as f64 / STEPS as f64).collect();
        if let Some(extra) = samples {
            points.extend_from_slice(&extra[index]);
            points.sort_by(f64::total_cmp);
            points.dedup();
        }
        for (k, step) in points.windows(2).enumerate() {
            let channel = |shift: u32| {
                let from = ((a >> shift) & 255) as i32;
                let to = ((z >> shift) & 255) as i32;
                // Calc truncates the signed channel delta towards zero.
                if samples.is_some() {
                    from + ((to - from) as f64 * step[0]) as i32
                } else {
                    (from as f64 + (to - from) as f64 * step[0]).round() as i32
                }
            };
            let bg = format!("#{:02X}{:02X}{:02X}", channel(16), channel(8), channel(0));
            // Retain RC60 conditions verbatim when validating old maps.
            let cutoff = if samples.is_some() {
                ((step[0] + step[1]) / 2.).to_string()
            } else {
                format!("{}/16", 2 * k + 1)
            };
            let test = format!(
                "is-true-formula(AND(ISNUMBER({cell});{cell}<({lo}+({hi}-{lo})*{cutoff})))"
            );
            out.push((test, bg));
        }
    }
    out.push((
        format!("is-true-formula(ISNUMBER({cell}))"),
        color(&stops.last()?.color)?.to_uppercase(),
    ));
    Some(out)
}

pub(super) fn export(
    source: (&Book, u32),
    b: Block,
    stops: &[ColorScaleThreshold],
    key: &str,
    base: &str,
    defs: &mut String,
) -> Option<String> {
    let extra = samples(source, b, stops).unwrap_or_default();
    let rules = bands(b, stops, Some(&extra))?;
    // The hint carries only bounded stops and RGB values. Import checks
    // the actual maps and colors before rebuilding a continuous native scale.
    let mut xml = format!("<?helion-scale {}", b.bottom);
    for t in stops {
        let (kind, v) = match &t.cfvo {
            Cfvo::Formula(raw) => ("affine", raw.clone()),
            _ => stop(&t.cfvo)?,
        };
        xml += &format!(" {kind}:{v}:{}", color(&t.color)?);
    }
    xml += " v2";
    for (index, points) in extra.iter().enumerate() {
        for ratio in points {
            xml += &format!(" {index}{:016x}", ratio.to_bits());
        }
    }
    if xml.len() > 512 {
        return None;
    }
    xml += "?>";
    for (i, (test, bg)) in rules.iter().enumerate() {
        let mut name = format!("Ramp{key}x{i}");
        if i == 0 {
            name += &maps::named_hint(&xml);
        }
        *defs += &format!(
            r#"<style:style style:name="{name}" style:family="table-cell"><style:table-cell-properties fo:background-color="{bg}"/></style:style>"#
        );
        xml += &format!(
            r#"<style:map style:condition="{}" style:apply-style-name="{name}" style:base-cell-address="{base}"/>"#,
            esc(test)
        );
    }
    Some(xml)
}

pub(super) fn read(style: Node, formats: &HashMap<String, Style>) -> Option<Input> {
    let hint = maps::hint(style, "helion-scale")?;
    if hint.len() > 512 {
        return None;
    }
    let mut parts = hint.split_ascii_whitespace();
    let bottom = parts.next()?.parse::<i32>().ok()?;
    if !(1..=crate::book::ROWS).contains(&bottom) {
        return None;
    }
    let mut thresholds = Vec::new();
    let mut extra = None;
    for part in parts.by_ref() {
        if part == "v2" {
            extra = Some(Samples::default());
            break;
        }
        let mut fields = part.split(':');
        let kind = fields.next()?;
        let raw = fields.next()?;
        let x = || raw.parse::<f64>().ok();
        let cfvo = match kind {
            "affine" => {
                affine(raw)?;
                Cfvo::Formula(raw.to_string())
            }
            "minimum" => Cfvo::Min,
            "maximum" => Cfvo::Max,
            "number" => Cfvo::Number(x()?),
            "percent" => Cfvo::Percent(x()?),
            "percentile" => Cfvo::Percentile(x()?),
            _ => return None,
        };
        thresholds.push(ColorScaleThreshold {
            cfvo,
            color: Color::from_rgb(fields.next()?).ok()?,
        });
    }
    if let Some(data) = &mut extra {
        for part in parts {
            if part.len() != 17 || !part.is_ascii() {
                return None;
            }
            let points = data.get_mut(part[..1].parse::<usize>().ok()?)?;
            let t = f64::from_bits(u64::from_str_radix(&part[1..], 16).ok()?);
            if points.len() >= MAX_EXTRA || !(t > 0. && t < 1.) {
                return None;
            }
            points.push(t);
        }
    }
    let mut maps = style
        .children()
        .filter(|n| n.has_tag_name("map"))
        .peekable();
    let base = attr(*maps.peek()?, "base-cell-address");
    let (top, left) = parse(base.rsplit_once('.')?.1)?;
    for (condition, bg) in bands(
        Block {
            top,
            bottom,
            left,
            right: left,
        },
        &thresholds,
        extra.as_ref(),
    )? {
        let n = maps.next()?;
        let format = formats.get(attr(n, "apply-style-name"))?;
        if attr(n, "condition") != condition
            || attr(n, "base-cell-address") != base
            || !color(&format.fill.color)?.eq_ignore_ascii_case(&bg)
        {
            return None;
        }
    }
    maps.next()
        .is_none()
        .then_some(Input::ColorScale { thresholds })
}

#[test]
fn hybrid_scale_reacts_to_new_maximum() {
    let mut book = orders().unwrap();
    for r in 2..=4 {
        book.set_user_input(0, r, 1, &(r - 2).to_string()).unwrap();
    }
    let thresholds = [
        (Cfvo::Min, "#FF0000"),
        (Cfvo::Percent(50.), "#00FF00"),
        (Cfvo::Max, "#0000FF"),
    ]
    .into_iter()
    .map(|(cfvo, c)| ColorScaleThreshold {
        cfvo,
        color: Color::from_rgb(c).unwrap(),
    })
    .collect();
    book.add_conditional_formatting(0, "A2:A4", Input::ColorScale { thresholds })
        .unwrap();
    for hybrid in [false, false, true, true] {
        let bytes = if hybrid {
            crate::ods::hybrid(&book)
        } else {
            crate::ods::encode(&book)
        }
        .unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(xml.contains("MIN([.$A$2:.$A$4])") && !xml.contains("<calcext:"));
        book = crate::ods::read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(book.get_conditional_formatting_list(0).unwrap().len(), 1);
        let tone = |b: &Book| {
            b.get_model()
                .get_extended_style_for_cell(0, 3, 1)
                .unwrap()
                .style
                .fill
                .color
        };
        let before = tone(&book);
        book.set_user_input(0, 4, 1, "10").unwrap();
        assert_ne!(before, tone(&book));
        book.set_user_input(0, 4, 1, "2").unwrap();
    }
}

#[test]
fn affine_scale_requires_one_local_cell() {
    assert_eq!(affine("=2*A1+2").as_deref(), Some("(2*[.$A$1]+2)"));
    for expr in ["=1*XFE1+2", "=1*A1+2+3", "=1*Sheet.A1+2", "=1*A1+2?>"] {
        assert!(affine(expr).is_none());
    }
}

#[test]
fn adaptive_scale_retains_thirds_and_checks_legacy_bands() {
    let mut book = orders().unwrap();
    for row in 2..=5 {
        book.set_user_input(0, row, 1, &(row - 1).to_string())
            .unwrap();
    }
    let thresholds = vec![
        ColorScaleThreshold {
            cfvo: Cfvo::Min,
            color: Color::from_rgb("#FF0000").unwrap(),
        },
        ColorScaleThreshold {
            cfvo: Cfvo::Max,
            color: Color::from_rgb("#0000FF").unwrap(),
        },
    ];
    let b = Block {
        top: 2,
        bottom: 5,
        left: 1,
        right: 1,
    };
    let legacy = bands(b, &thresholds, None).unwrap();
    assert_eq!(legacy[3].1, "#9F0060");
    assert!(legacy[3].0.contains("*7/16"));
    book.add_conditional_formatting(0, "A2:A5", Input::ColorScale { thresholds })
        .unwrap();
    for _ in 0..2 {
        let bytes = encode(&book).unwrap();
        let xml = unpack(&bytes, "spreadsheet").unwrap().1;
        assert!(!xml.contains("<calcext:"));
        let styles = std::io::Cursor::new(bytes.as_slice());
        let mut zip = zip::ZipArchive::new(styles).unwrap();
        let raw = part(&mut zip, "styles.xml").unwrap();
        let styles = std::str::from_utf8(&raw).unwrap();
        assert!(styles.contains("#AA0055") && styles.contains("#5500AA"));
        book = crate::ods::read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(book.get_conditional_formatting_list(0).unwrap().len(), 1);
    }
}
