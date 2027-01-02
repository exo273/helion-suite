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

// Calc reserves an inset inside the plot as well as the external margin.
// Keep a 2.9 pt inset on wide gradients. Larger extensions can obscure
// the last digits of the maximum value when Calc paints the plot on top.
fn plot_width(width: f64, gradient: bool) -> f64 {
    width - if gradient && width >= 108. { 2.9 } else { 7. }
}

// One linked, transparent plot per range. A fixed axis maximum would become
// stale after editing. Let the chart engine rescale it as the values change.
pub(in crate::ods) struct Live {
    b: Block,
    range: String,
    w: f64,
    h: f64,
    pos: String,
    neg: String,
    gradient: bool,
}
impl Live {
    pub(super) fn new(book: &Book, s: u32, b: Block, rule: &Stored) -> Option<Self> {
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
        if b.left != b.right || !(3..=128).contains(&(b.bottom - b.top + 1)) {
            return None;
        }
        let ws = &book.get_model().workbook.worksheets[s as usize];
        let width = ws.get_column_width(b.left).ok()? * 0.75;
        let row_height = book.get_row_height(s, b.top).ok()? / ironcalc::base::ROW_HEIGHT_FACTOR;
        let height = row_height * f64::from(b.bottom - b.top + 1);
        if !(80.0..=600.).contains(&width)
            || !(40.0..=1800.).contains(&height)
            || book.settings(s).is_some_and(|v| {
                v.odf_filtered
                    .iter()
                    .any(|r| r.top <= b.bottom && r.bottom >= b.top)
            })
        {
            return None;
        }
        let mut positive = false;
        for r in b.top..=b.bottom {
            if (book.get_row_height(s, r).ok()? / ironcalc::base::ROW_HEIGHT_FACTOR - row_height)
                .abs()
                > 0.01
            {
                return None;
            }
            let CellValue::Number(n) = book
                .get_model()
                .get_cell_value_by_index(s, r, b.left)
                .ok()?
            else {
                return None;
            };
            if !n.is_finite() || n < 0. {
                return None;
            }
            positive |= n > 0.;
        }
        if !positive {
            return None;
        }
        let rgb = |color: &Color| match color {
            Color::Rgb(v)
                if v.len() == 7
                    && v.starts_with('#')
                    && v[1..].bytes().all(|b| b.is_ascii_hexdigit()) =>
            {
                Some(v.clone())
            }
            _ => None,
        };
        Some(Self {
            b,
            range: esc(&ranges::address(book, s, b)),
            // Offset the plot inset and leave space for right-aligned values.
            w: plot_width(width, *is_gradient),
            h: height,
            pos: rgb(positive_color)?,
            neg: rgb(negative_color)?,
            gradient: *is_gradient,
        })
    }
    pub(in crate::ods) fn write(
        &self,
        styles: &mut String,
        objects: &mut Vec<(String, String)>,
        frames: &mut std::collections::BTreeMap<Pos, String>,
    ) {
        let Self {
            b,
            range,
            w,
            h,
            pos,
            neg,
            gradient,
        } = self;
        // Calc strips processing instructions on save but keeps the object path.
        let path = format!("HelionBars{}N{}", objects.len() + 1, &neg[1..]);
        // The plot leaves the end of the cell free for the value. Match the
        // final tint to the visible fraction of the ramp in Calc.
        // A translucent gradient gets composited against the row fill in
        // Calc. The gradient itself already contains the tint.
        let opacity = if *gradient { 100 } else { 91 };
        let paint = if *gradient {
            let rgb = u32::from_str_radix(&pos[1..], 16).expect("validated RGB");
            // Sample just inside the ramp to reduce the darker first band
            // in Calc. Keep the exact rule color in draw:fill-color so this
            // adjustment never accumulates across import/export cycles.
            let start = gradient_tint(rgb, 1, 256);
            let end = if *w >= 105. {
                gradient_tint(rgb, 26, 31)
            } else {
                gradient_tint(rgb, 5, 6)
            };
            let xml = format!(
                r##"<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" office:version="1.3"><office:styles><draw:gradient draw:name="BarInk" draw:style="linear" draw:start-color="{start}" draw:end-color="{end}" draw:angle="90deg"/></office:styles></office:document-styles>"##
            );
            objects.push((format!("{path}/styles.xml"), xml));
            r#"draw:fill="gradient" draw:fill-gradient-name="BarInk""#
        } else {
            r#"draw:fill="solid""#
        };
        let defs = format!(
            r#"
<style:style style:name="blank" style:family="chart"><style:graphic-properties draw:fill="none" draw:stroke="none"/></style:style>
<style:style style:name="axis" style:family="chart"><style:chart-properties chart:display-label="false" chart:reverse-direction="true" chart:gap-width="5"/><style:graphic-properties draw:stroke="none"/></style:style>
<style:style style:name="value" style:family="chart"><style:chart-properties chart:display-label="false" chart:minimum="0" chart:gap-width="5"/><style:graphic-properties draw:stroke="none"/></style:style>
<style:style style:name="plot" style:family="chart"><style:chart-properties chart:auto-size="false" chart:auto-position="false" chart:vertical="true" chart:gap-width="5" chart:data-label-number="none"/><style:graphic-properties draw:fill="none" draw:stroke="none"/></style:style>
<style:style style:name="series" style:family="chart"><style:chart-properties chart:data-label-number="none"/><style:graphic-properties draw:opacity="{opacity}%" {paint} draw:fill-color="{pos}" draw:stroke="none"/></style:style>
"#
        );
        let plot = format!(
            r#"<chart:chart chart:style-name="blank" chart:class="chart:bar" svg:width="{w:.3}pt" svg:height="{h:.3}pt" xlink:type="simple" xlink:href=".."><chart:plot-area chart:style-name="plot" svg:x="0pt" svg:y="0pt" svg:width="{w:.3}pt" svg:height="{h:.3}pt"><chart:coordinate-region svg:x="0pt" svg:y="0pt" svg:width="{w:.3}pt" svg:height="{h:.3}pt"/><chart:axis chart:style-name="axis" chart:dimension="x"/><chart:axis chart:style-name="value" chart:dimension="y"/><chart:series chart:style-name="series" chart:values-cell-range-address="{range}" chart:class="chart:bar"/><chart:wall chart:style-name="blank"/></chart:plot-area></chart:chart>"#
        );
        objects.push((
            format!("{path}/content.xml"),
            content("chart", &defs, &plot),
        ));
        *styles += &format!(
            r#"<style:style style:name="{path}" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none"/></style:style>"#
        );
        // Calc insets the plot inside its frame. Extend a gradient frame by
        // 0.4 pt at each end to keep the middle rows centred, without changing
        // the row heights, value axis or width available for the numbers.
        let (x, y, extra) = if *gradient {
            // Offset a quarter of the extra tenth of a point at the leading edge.
            let left = if *w >= 105. { -3.775 } else { -3.75 };
            (left, -4.25, 4.2)
        } else {
            (-3.6, -3.4, 3.4)
        };
        let frame_h = h + extra;
        let frame = format!(
            r#"<draw:frame draw:name="{path}" draw:style-name="{path}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w:.3}pt" svg:height="{frame_h:.3}pt"><draw:object draw:notify-on-update-of-ranges="{range}" xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
        );
        frames.entry((b.top, b.left)).or_default().push_str(&frame);
    }
}

pub(in crate::ods) fn import_chart(
    book: &Book,
    s: u32,
    anchor: Pos,
    path: &str,
    xml: &str,
) -> Option<(String, Input)> {
    let (id, hex) = path
        .strip_prefix("HelionBars")?
        .strip_suffix("/content.xml")?
        .split_once('N')?;
    if id.parse::<usize>().is_err() || hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let neg = format!("#{hex}");
    let doc = Document::parse(xml).ok()?;
    let chart = doc
        .descendants()
        .find(|n| n.has_tag_name("chart") && attr(*n, "class") == "chart:bar")?;
    let mut series = chart.descendants().filter(|n| n.has_tag_name("series"));
    let first = series.next()?;
    let (sheet, b) = ranges::range(book, s, attr(first, "values-cell-range-address"))?;
    if sheet != s
        || anchor != (b.top, b.left)
        || b.left != b.right
        || !(3..=128).contains(&(b.bottom - b.top + 1))
        || series.next().is_some()
    {
        return None;
    }
    let props = doc
        .descendants()
        .find(|n| n.has_tag_name("style") && attr(*n, "name") == attr(first, "style-name"))?
        .children()
        .find(|n| n.has_tag_name("graphic-properties"))?;
    Some((
        crate::styles::range(&b.range(s)),
        Input::DataBar {
            min: None,
            max: None,
            positive_color: Color::from_rgb(attr(props, "fill-color")).ok()?,
            negative_color: Color::from_rgb(&neg).ok()?,
            is_gradient: attr(props, "fill") == "gradient",
            show_value: true,
        },
    ))
}

#[test]
fn strict_linked_bars_recalculate_without_extra_charts() {
    let mut b = overview().unwrap();
    for amount in [96., 480.] {
        let bytes = crate::ods::hybrid(&b).unwrap();
        let (mut z, xml) = unpack(&bytes, "spreadsheet").unwrap();
        assert!(xml.contains("HelionBars") && !xml.contains("calcext:data-bar"));
        let key = z
            .file_names()
            .flatten()
            .find(|n| n.starts_with("HelionBars") && n.ends_with("/content.xml"))
            .unwrap()
            .into_owned();
        let plot = String::from_utf8(crate::odf::part(&mut z, &key).unwrap()).unwrap();
        assert!(
            plot.contains("chart:values-cell-range-address=") && !plot.contains("chart:maximum=")
        );
        if plot.contains(r#"draw:fill="gradient""#) {
            assert!(plot.contains(r#"draw:opacity="100%""#));
            assert!(xml.contains(r#"svg:y="-4.25pt""#));
        }
        let charts = b.settings(0).unwrap().charts.len();
        b = crate::ods::read(&bytes, &|_| Ok(())).unwrap();
        assert_eq!(b.settings(0).unwrap().charts.len(), charts);
        assert_eq!(b.get_conditional_formatting_list(0).unwrap().len(), 2);
        assert!(
            matches!(b.get_model().get_cell_value_by_index(0,2,6).unwrap(),CellValue::Number(n) if n==amount)
        );
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("bars-{amount}.ods")),
                &bytes,
            )
            .unwrap();
        }
        b.set_user_input(0, 2, 4, "15").unwrap();
    }
}

fn gradient_tint(rgb: u32, numerator: u32, denominator: u32) -> String {
    let tint = |shift: u32| {
        let ink = (rgb >> shift) & 255;
        ink + ((255 - ink) * numerator + denominator / 2) / denominator
    };
    format!("#{:02x}{:02x}{:02x}", tint(16), tint(8), tint(0))
}

#[test]
fn only_wide_gradients_reclaim_the_plot_inset() {
    assert_eq!(plot_width(108., true), 105.1);
    assert_eq!(plot_width(107., true), 100.);
    assert_eq!(plot_width(108., false), 101.);
    assert_eq!(gradient_tint(0x20ab82, 26, 31), "#dbf1eb");
}

#[test]
fn gradient_sampling_preserves_channel_bounds() {
    for (numerator, denominator) in [(1, 256), (5, 6)] {
        assert_eq!(gradient_tint(0xffffff, numerator, denominator), "#ffffff");
    }
    assert_eq!(gradient_tint(0x000000, 1, 256), "#010101");
    assert_eq!(gradient_tint(0xff0080, 1, 256), "#ff0180");
    assert_eq!(gradient_tint(0x000000, 5, 6), "#d5d5d5");
}

#[test]
fn linked_gradient_preserves_the_source_color() {
    let mut bar = Live {
        b: Block {
            top: 2,
            bottom: 9,
            left: 6,
            right: 6,
        },
        range: "Orders.F2:Orders.F9".into(),
        w: 104.,
        h: 100.,
        pos: "#20ab82".into(),
        neg: "#e85959".into(),
        gradient: true,
    };
    let mut wide_frames = Default::default();
    bar.w = plot_width(108., true);
    bar.write(&mut String::new(), &mut Vec::new(), &mut wide_frames);
    assert!(
        wide_frames[&(2, 6)].contains(r#"svg:x="-3.775pt" svg:y="-4.25pt" svg:width="105.100pt""#)
    );
    bar.w = 104.;
    for gradient in [true, false] {
        bar.gradient = gradient;
        let mut parts = Vec::new();
        let mut frames = Default::default();
        bar.write(&mut String::new(), &mut parts, &mut frames);
        let frame = &frames[&(2, 6)];
        let (x, y, height) = if gradient {
            ("-3.75", "-4.25", "104.200")
        } else {
            ("-3.6", "-3.4", "103.400")
        };
        assert!(frame.contains(&format!(
            r#"svg:x="{x}pt" svg:y="{y}pt" svg:width="104.000pt" svg:height="{height}pt""#
        )));
        let (_, plot) = parts
            .iter()
            .find(|(name, _)| name.ends_with("/content.xml"))
            .unwrap();
        assert!(plot.contains(&format!(r#"draw:fill-color="{}""#, bar.pos)));
        let styles = parts.iter().find(|(name, _)| name.ends_with("/styles.xml"));
        assert_eq!(styles.is_some(), gradient);
        if let Some((_, xml)) = styles {
            let doc = Document::parse(xml).unwrap();
            let fill = doc
                .descendants()
                .find(|n| n.has_tag_name("gradient"))
                .unwrap();
            assert_eq!(attr(fill, "start-color"), "#21ab82");
            assert_eq!(attr(fill, "end-color"), "#daf1ea");
        }
    }
}
