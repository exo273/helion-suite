use super::*;
use crate::{charts::Chart, records::Block};
const TYPES: [&str; 5] = ["bar", "bar", "line", "circle", "ring"];
pub(super) fn frames(
    book: &Book,
    s: u32,
    objects: &mut Vec<(String, String)>,
) -> Res<std::collections::BTreeMap<Pos, String>> {
    let mut out = std::collections::BTreeMap::new();
    let Some(settings) = book.settings(s) else {
        return Ok(out);
    };
    for g in &settings.charts {
        if !g.valid() {
            return Err("ODS · chart".into());
        }
        let range = |c| {
            esc(&ranges::address(
                book,
                s,
                Block {
                    top: g.start,
                    bottom: g.end,
                    left: c,
                    right: c,
                },
            ))
        };
        let (x, y) = (range(g.category), range(g.values));
        let kind = TYPES[g.kind];
        let series = if kind == "ring" { "circle" } else { kind };
        let id = objects.len() + 1;
        let path = format!("Chart{id}");
        let label = if g.labels { "value" } else { "none" };
        let style = format!(
            r#"<style:style style:name="plot" style:family="chart"><style:chart-properties chart:auto-size="true" chart:auto-position="true" chart:vertical="{}" chart:data-label-number="{label}"/></style:style><style:style style:name="series" style:family="chart"><style:chart-properties chart:data-label-number="{label}"/><style:graphic-properties draw:fill="solid" draw:fill-color="{}"/></style:style>"#,
            g.kind == 1,
            crate::charts::COLORS[g.palette][0]
        );
        let chart = format!(
            r#"<chart:chart chart:class="chart:{kind}" svg:width="405pt" svg:height="208.5pt" xlink:type="simple" xlink:href=".."><chart:title><text:p>{}</text:p></chart:title><chart:plot-area chart:style-name="plot" svg:x="15pt" svg:y="35pt" svg:width="375pt" svg:height="155pt"><chart:axis chart:dimension="x"><chart:categories table:cell-range-address="{x}"/></chart:axis><chart:axis chart:dimension="y"/><chart:series chart:style-name="series" chart:values-cell-range-address="{y}" chart:class="chart:{series}"/></chart:plot-area></chart:chart>"#,
            esc(&g.title)
        );
        objects.push((
            format!("{path}/content.xml"),
            content("chart", &style, &chart),
        ));
        let frame = format!(
            r##"<draw:frame draw:name="{path}" svg:width="405pt" svg:height="208.5pt" svg:x="4pt" svg:y="4pt"><draw:object draw:notify-on-update-of-ranges="{x} {y}" xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"##
        );
        out.entry(g.anchor)
            .or_insert_with(String::new)
            .push_str(&frame);
    }
    Ok(out)
}
pub(super) fn read_chart(book: &Book, s: u32, anchor: Pos, xml: &str) -> Option<Chart> {
    let doc = Document::parse(xml).ok()?;
    let root = doc
        .descendants()
        .find(|n| n.has_tag_name("chart") && !attr(*n, "class").is_empty())?;
    let prop = |key: &str, val: &str| {
        doc.descendants()
            .any(|n| n.has_tag_name("chart-properties") && attr(n, key) == val)
    };
    let class = attr(root, "class").split(':').next_back()?;
    let mut kind = TYPES.iter().position(|v| *v == class)?;
    if kind == 0 && prop("vertical", "true") {
        kind = 1;
    }
    let title = root
        .children()
        .find(|n| n.has_tag_name("title"))
        .map(|n| {
            n.descendants()
                .filter(Node::is_text)
                .filter_map(|n| n.text())
                .collect()
        })
        .unwrap_or_default();
    let mut series = root.descendants().filter(|n| n.has_tag_name("series"));
    let (sheet, y) = ranges::range(book, s, attr(series.next()?, "values-cell-range-address"))?;
    if series.next().is_some() || sheet != s || y.left != y.right {
        return None;
    }
    let cat = root.descendants().find(|n| n.has_tag_name("categories"))?;
    let (sheet, x) = ranges::range(book, s, attr(cat, "cell-range-address"))?;
    if sheet != s || x.left != x.right || x.top != y.top || x.bottom != y.bottom {
        return None;
    }
    let palette = crate::charts::COLORS
        .iter()
        .position(|colors| {
            doc.descendants()
                .any(|n| attr(n, "fill-color").eq_ignore_ascii_case(colors[0]))
        })
        .unwrap_or(0);
    let g = Chart {
        kind,
        title,
        category: x.left,
        values: y.left,
        start: y.top,
        end: y.bottom,
        anchor,
        pivot: None,
        depth: false,
        projection: Default::default(),
        palette,
        finish: 0,
        labels: prop("data-label-number", "value") || prop("data-label-number", "percentage"),
    };
    g.valid().then_some(g)
}
#[test]
fn editable_charts() {
    let mut b = orders().unwrap();
    for kind in 0..5 {
        b.settings_mut(0).charts.push(Chart {
            kind,
            title: format!("Orders & {kind}"),
            category: 1,
            values: 6,
            start: 2,
            end: 9,
            anchor: (10 + kind as i32 * 16, 2),
            pivot: None,
            depth: false,
            projection: Default::default(),
            palette: 1,
            finish: 0,
            labels: true,
        });
    }
    let bytes = encode(&b).unwrap();
    if let Some(d) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::Path::new(&d).join("graphs.ods"), &bytes).unwrap();
    }
    let mut copy = read(&bytes, &|_| Ok(())).unwrap();
    assert_eq!(
        copy.settings(0).unwrap().charts,
        b.settings(0).unwrap().charts
    );
    copy.set_user_input(0, 2, 4, "4").unwrap();
    assert_eq!(
        copy.settings(0).unwrap().charts[0].points(&copy, 0, false)[0].1,
        Some(128.)
    );
}

// Sheet-level charts can use a horizontal series or a different source sheet.
// Rebuild from typed references, never copy embedded XML or resolve external links.
#[derive(Clone)]
pub(crate) struct SheetChart {
    borderless: bool,
    appearance: appearance::Appearance,
    // Index of each values range and its optional label in the editable range list.
    series: Vec<Series>,
    pub ranges: Vec<(u32, Block)>,
    rect: [f64; 4],
    canvas: [f64; 2],
    legend: Option<String>,
    title: String,
    kind: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Series {
    values: usize,
    label: Option<usize>,
    class: &'static str,
    secondary: bool,
}

impl SheetChart {
    pub(super) fn parse(
        book: &Book,
        sheet: u32,
        frame: Node,
        xml: &str,
        frame_style: Option<Node>,
    ) -> Option<Self> {
        let doc = Document::parse(xml).ok()?;
        let root = doc
            .descendants()
            .find(|n| n.has_tag_name("chart") && !attr(*n, "class").is_empty())?;
        let class = attr(root, "class").split(':').next_back()?;
        let kind = TYPES.into_iter().chain(["area"]).find(|v| *v == class)?;
        let categories = root.descendants().find(|n| n.has_tag_name("categories"))?;
        let mut ranges = Vec::new();
        let mut add = |raw: &str| {
            let (s, b) = ranges::range(book, sheet, raw)?;
            ranges.push((book.id(s), b));
            Some(ranges.len() - 1)
        };
        add(attr(categories, "cell-range-address"))?;
        let mut axes = root
            .descendants()
            .filter(|n| n.has_tag_name("axis") && attr(*n, "dimension") == "y");
        let primary = axes.next().map(|n| attr(n, "name"));
        let secondary = axes.next().map(|n| attr(n, "name"));
        let mut series = Vec::new();
        for n in root.descendants().filter(|n| n.has_tag_name("series")) {
            let class = attr(n, "class").rsplit(':').next()?;
            let class = if class.is_empty() || class == kind {
                kind
            } else if matches!(kind, "bar" | "line" | "area") {
                match class {
                    "bar" => "bar",
                    "line" => "line",
                    "area" => "area",
                    _ => return None,
                }
            } else {
                return None;
            };
            let axis = attr(n, "attached-axis");
            let second = !axis.is_empty() && Some(axis) != primary && Some(axis) == secondary;
            if series.len() >= 256 {
                return None;
            }
            let values = add(attr(n, "values-cell-range-address"))?;
            let label = attr(n, "label-cell-address");
            series.push(Series {
                values,
                label: if label.is_empty() {
                    None
                } else {
                    Some(add(label)?)
                },
                class,
                secondary: second,
            });
        }
        if series.is_empty() {
            return None;
        }
        let rect =
            ["x", "y", "width", "height"].map(|key| layout::points(attr(frame, key)).unwrap_or(0.));
        if rect[2] == 0. || rect[3] == 0. {
            return None;
        }
        let title = root
            .children()
            .find(|n| n.has_tag_name("title"))
            .map(|n| {
                n.descendants()
                    .filter(Node::is_text)
                    .filter_map(|n| n.text())
                    .collect()
            })
            .unwrap_or_default();
        let legend = root
            .children()
            .find(|n| n.has_tag_name("legend"))
            .map(|n| attr(n, "legend-position"))
            .filter(|p| matches!(*p, "bottom" | "top" | "start" | "end"))
            .map(String::from);
        Some(Self {
            series,
            canvas: [
                layout::points(attr(root, "width")).unwrap_or(rect[2]),
                layout::points(attr(root, "height")).unwrap_or(rect[3]),
            ],
            borderless: frame_style.is_some_and(|style| {
                style.children().any(|p| {
                    p.has_tag_name("graphic-properties")
                        && attr(p, "stroke") == "none"
                        && attr(p, "fill") == "none"
                })
            }),
            appearance: appearance::Appearance::read(&doc, root),
            ranges,
            rect,
            title,
            kind,
            legend,
        })
    }
    pub(super) fn write(
        &self,
        book: &Book,
        objects: &mut Vec<(String, String)>,
        styles: &mut String,
    ) -> Option<String> {
        let refs = self
            .ranges
            .iter()
            .map(|(id, b)| {
                let s = book
                    .get_model()
                    .workbook
                    .worksheets
                    .iter()
                    .position(|w| w.sheet_id == *id)?;
                Some(esc(&ranges::address(book, s as u32, *b)))
            })
            .collect::<Option<Vec<_>>>()?;
        let [x, y, w, h] = self.rect;
        // Calc stores the embedded chart size separately from its sheet frame.
        let [cw, ch] = self.canvas;
        let kind = self.kind;
        let a = &self.appearance;
        let title = if self.title.is_empty() {
            String::new()
        } else {
            format!(
                "<chart:title{}><text:p>{}</text:p></chart:title>",
                a.attrs("title"),
                esc(&self.title)
            )
        };
        let legend = self
            .legend
            .as_ref()
            .map(|pos| {
                format!(
                    r#"<chart:legend chart:legend-position="{pos}"{}/>"#,
                    a.attrs("legend")
                )
            })
            .unwrap_or_default();
        let mut entries = String::new();
        for (
            i,
            &Series {
                values: v,
                label: l,
                class,
                secondary,
            },
        ) in self.series.iter().enumerate()
        {
            let axis = if secondary {
                r#" chart:attached-axis="secondary-y""#
            } else {
                ""
            };
            let range = self.ranges.get(v)?.1;
            let count = (range.right - range.left).max(range.bottom - range.top) + 1;
            let label = if let Some(j) = l {
                format!(r#" chart:label-cell-address="{}""#, refs.get(j)?)
            } else {
                String::new()
            };
            entries += &format!(
                r#"<chart:series chart:class="chart:{class}"{axis} chart:values-cell-range-address="{}"{label}{}><chart:data-point chart:repeated="{count}"/></chart:series>"#,
                refs.get(v)?,
                a.attrs(&format!("s{}", i + 1))
            );
        }
        let mut style = a.definitions().to_owned();
        let mut plot = a.attrs("plot-area");
        if plot.is_empty() {
            let values = self.ranges.get(1)?.1;
            let orientation = if values.left == values.right {
                "columns"
            } else {
                "rows"
            };
            style += &format!(
                r#"<style:style style:name="plot" style:family="chart"><style:chart-properties chart:series-source="{orientation}" chart:auto-size="true" chart:auto-position="true"/></style:style>"#
            );
            plot = r#" chart:style-name="plot""#;
        }
        let data = refs.join(" ");
        let mut axes = String::new();
        for dim in ["x", "y"] {
            let props = a.attrs(&format!("axis{dim}"));
            axes += &format!(
                r#"<chart:axis chart:dimension="{dim}"{props} chart:name="primary-{dim}">"#
            );
            if dim == "x" {
                axes += &format!(
                    r#"<chart:categories table:cell-range-address="{}"/>"#,
                    refs.first()?
                );
            }
            axes += &a.extra(&format!("grid{dim}"), "grid", r#" chart:class="major""#);
            axes += "</chart:axis>";
        }
        if self.series.iter().any(|s| s.secondary) {
            axes += &format!(
                r#"<chart:axis chart:dimension="y" chart:name="secondary-y"{}>{}</chart:axis>"#,
                a.attrs("axis2y"),
                a.extra("grid2y", "grid", r#" chart:class="major""#)
            );
        }
        let chart = format!(
            r#"<chart:chart chart:class="chart:{kind}"{} svg:width="{cw}pt" svg:height="{ch}pt" xlink:type="simple" xlink:href="..">{title}{legend}<chart:plot-area{plot} table:cell-range-address="{data}" chart:data-source-has-labels="both" svg:x="12pt" svg:y="20pt" svg:width="{}pt" svg:height="{}pt">{axes}{entries}{}{}</chart:plot-area></chart:chart>"#,
            a.attrs("chart"),
            (cw - 24.).max(1.),
            (ch - 40.).max(1.),
            a.extra("wall", "wall", ""),
            a.extra("floor", "floor", "")
        );
        let path = format!("Chart{}", objects.len() + 1);
        let frame = if self.borderless {
            *styles += &format!(
                r#"<style:style style:name="Frame{path}" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none"/></style:style>"#
            );
            format!(r#" draw:style-name="Frame{path}""#)
        } else {
            String::new()
        };
        objects.push((
            format!("{path}/content.xml"),
            content("chart", &style, &chart),
        ));
        Some(format!(
            r#"<draw:frame draw:name="{path}"{frame} svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><draw:object draw:notify-on-update-of-ranges="{}" xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
            refs.join(" ")
        ))
    }
}

#[test]
fn sheet_chart_links_follow_edits() {
    check_series("bar", false);
}
#[test]
fn mixed_chart_links_follow_edits() {
    check_series("line", true);
    check_series("area", false);
}
#[cfg(test)]
fn check_series(class: &'static str, secondary: bool) {
    let expected = [
        Series {
            values: 1,
            label: None,
            class: "bar",
            secondary: false,
        },
        Series {
            values: 2,
            label: Some(3),
            class,
            secondary,
        },
    ];
    let mut b = orders().unwrap();
    let sheet = b.id(0);
    let range = |c| {
        (
            sheet,
            Block {
                top: 2,
                bottom: 9,
                left: c,
                right: c,
            },
        )
    };
    b.settings_mut(0).odf_charts.push(SheetChart {
        borderless: true,
        appearance: Default::default(),
        series: expected.to_vec(),
        ranges: vec![range(1), range(6), range(7), range(8)],
        rect: [4., 4., 300., 200.],
        canvas: [301., 201.],
        kind: "bar",
        title: "Sales & costs".into(),
        legend: Some("bottom".into()),
    });
    let mut copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    copy.restructure(&area(0, 3, 1, 1, 1), true, true).unwrap();
    let copy = read(&encode(&copy).unwrap(), &|_| Ok(())).unwrap();
    let chart = &copy.settings(0).unwrap().odf_charts[0];
    assert_eq!(chart.ranges[1].1.bottom, 10);
    assert!(chart.borderless);
    assert_eq!(chart.canvas, [301., 201.]);
    assert_eq!(chart.series, expected);
    assert_eq!(chart.ranges[2].1.bottom, 10);
    assert_eq!(chart.title, "Sales & costs");
    assert_eq!(chart.legend.as_deref(), Some("bottom"));
}
