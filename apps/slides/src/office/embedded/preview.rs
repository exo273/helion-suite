// Render only Helion's regenerated presentation MathML. In packaged ODP,
// Impress paints the first frame alternative and skips inline MathML.
use super::*;

#[derive(Default)]
struct Layout {
    w: f64,
    h: f64,
    body: String,
}
impl Layout {
    fn add(&mut self, item: &Self, x: f64, y: f64) {
        self.body += &format!(r#"<g transform="translate({x} {y})">{}</g>"#, item.body);
        self.w = self.w.max(x + item.w);
        self.h = self.h.max(y + item.h);
    }
    fn center(&mut self, item: &Self, w: f64, y: f64) {
        self.add(item, (w - item.w) / 2., y)
    }
}

fn layout(n: N, size: f64) -> Option<Layout> {
    let tag = n.tag_name().name();
    let mut out = Layout::default();
    let mut children = n.children().filter(Node::is_element);
    match tag {
        "mi" | "mn" | "mo" => {
            let value = n.text()?;
            let style = if attr(n, "mathvariant") == "italic" {
                "italic"
            } else {
                "normal"
            };
            out.w = size
                * value
                    .chars()
                    .map(|c| {
                        if c.is_ascii_digit() {
                            0.55
                        } else if c.is_ascii_lowercase() {
                            0.6
                        } else {
                            0.93
                        }
                    })
                    .sum::<f64>();
            out.h = size * 1.25;
            out.body = format!(
                r#"<text x="{}" y="{size}" text-anchor="middle" font-size="{size}" font-style="{style}">{}</text>"#,
                out.w / 2.,
                esc(value)
            );
        }
        "mrow" => {
            let terms = children
                .map(|c| layout(c, size))
                .collect::<Option<Vec<_>>>()?;
            let h = terms.iter().map(|c| c.h).fold(0., f64::max);
            for c in terms {
                out.add(&c, out.w, (h - c.h) / 2.);
            }
        }
        "mtable" => {
            let mut grid = MatrixGrid::default();
            let mut cells = vec![];
            let (mut dx, mut dy) = (size, size);
            for row in children {
                for cell in row.children().filter(Node::is_element) {
                    let h = span(cell.attribute("rowspan").unwrap_or("1"))?;
                    let w = span(cell.attribute("columnspan").unwrap_or("1"))?;
                    let x = grid.place(h, w)?;
                    let term = layout(cell.first_element_child()?, size)?;
                    dx = dx.max(term.w / w as f64 + size * 0.6);
                    dy = dy.max(term.h / h as f64 + size * 0.3);
                    cells.push((
                        term,
                        x as f64 + w as f64 / 2.,
                        grid.row as f64 + h as f64 / 2.,
                    ));
                }
                grid.next_row()?;
            }
            out.w = dx * grid.until.len() as f64;
            out.h = dy * grid.row as f64;
            for (term, x, y) in cells {
                out.add(&term, x * dx - term.w / 2., y * dy - term.h / 2.);
            }
        }
        "mfrac" => {
            let a = layout(children.next()?, size)?;
            let b = layout(children.next()?, size)?;
            let w = a.w.max(b.w) + size * 0.3;
            out.center(&a, w, 0.);
            out.center(&b, w, a.h + size * 0.12);
            out.w = w;
            out.body += &format!(
                r#"<path d="M0 {} h{w}" stroke="black" stroke-width="{}"/>"#,
                a.h + size * 0.06,
                size * 0.045
            );
        }
        "msqrt" | "mroot" => {
            let a = layout(children.next()?, size)?;
            if let Some(index) = children.next() {
                out.add(&layout(index, size * 0.65)?, 0., 0.);
            }
            let x = out.w.max(size * 0.72);
            out.add(&a, x, size * 0.14);
            out.body += &format!(
                r#"<path d="M{} {} l{} {} L{x} {} h{}" fill="none" stroke="black" stroke-width="{}"/>"#,
                x - size * 0.7,
                a.h * 0.62,
                size * 0.31,
                a.h * 0.43,
                size * 0.06,
                a.w,
                size * 0.05
            );
        }
        "msub" | "msup" | "msubsup" | "munder" | "mover" | "munderover" => {
            let base = layout(children.next()?, size)?;
            let scale = (size * 0.7).max(5.);
            let mut next = || layout(children.next()?, scale);
            let below = if matches!(tag, "msup" | "mover") {
                Layout::default()
            } else {
                next()?
            };
            let above = if matches!(tag, "msub" | "munder") {
                Layout::default()
            } else {
                next()?
            };
            if tag.starts_with("ms") {
                let y = (above.h - base.h * 0.35).max(0.);
                out.add(&base, 0., y);
                out.add(&above, base.w, 0.);
                out.add(&below, base.w, y + base.h * 0.7);
            } else {
                let w = base.w.max(above.w).max(below.w);
                out.center(&above, w, 0.);
                out.center(&base, w, above.h);
                out.center(&below, w, above.h + base.h);
            }
        }
        _ => return None,
    }
    Some(out)
}
// Native equation editors lay out rectangular matrices by the largest
// term in each track. Empty half-tracks carry spacing, not a full glyph.
fn editable_grid(matrix: N, size: f64) -> Option<Layout> {
    let mut rows = Vec::new();
    let mut widths = Vec::<f64>::new();
    for row in matrix.children().filter(Node::is_element) {
        let mut terms = Vec::new();
        let mut height = size * 1.25;
        for (col, cell) in row.children().filter(Node::is_element).enumerate() {
            let term = layout(cell.first_element_child()?, size)?;
            if col == widths.len() {
                widths.push(0.);
            }
            widths[col] = widths[col].max(term.w);
            height = height.max(term.h);
            terms.push(term);
        }
        rows.push((terms, height));
    }
    let mut result = Layout::default();
    let mut y = 0.;
    for (terms, height) in rows {
        let mut x = 0.;
        for (term, width) in terms.iter().zip(&widths) {
            result.add(term, x + (width - term.w) / 2., y + (height - term.h) / 2.);
            x += width + 0.78 * size;
        }
        y += height;
    }
    result.h = y;
    Some(result)
}

pub(super) fn svg(xml: &str, width: f64, height: f64) -> Option<String> {
    render(xml, width, height, false)
}

pub(super) fn render(xml: &str, width: f64, height: f64, editable: bool) -> Option<String> {
    let doc = Document::parse(xml).ok()?;
    let root = doc
        .root_element()
        .first_element_child()?
        .first_element_child()?;
    let l = if editable && let Some(m) = single_matrix(root) {
        editable_grid(m, 32.)?
    } else {
        layout(root, 32.)?
    };
    // Impress stretches images to the frame bounds. Centre the ink
    // inside an SVG canvas with the same aspect ratio as the frame.
    let ratio = width / height;
    let (mut w, mut h) = (l.w + 6., l.h + 6.);
    if ratio.is_finite() && ratio > 0. {
        w = w.max(h * ratio.clamp(0.01, 100.));
        h = h.max(w / ratio.clamp(0.01, 100.));
    }
    let (x, y) = ((l.w - w) / 2., (l.h - h) / 2.);
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><g font-family="Liberation Serif" fill="black">{}</g></svg>"#,
        l.body
    ))
}

// After an edit Impress replaces the SVG and stretches the native formula
// to its frame. Estimate the grid's natural aspect in em, including blank
// half-tracks. Only trim unused horizontal padding around a single matrix.
pub(super) fn matrix_aspect(xml: &str) -> Option<f64> {
    let doc = Document::parse(xml).ok()?;
    let row = doc
        .root_element()
        .first_element_child()?
        .first_element_child()?;
    let matrix = single_matrix(row)?;
    let grid = editable_grid(matrix, 32.)?;
    Some((grid.w + 6.) / (grid.h + 6.))
}

fn single_matrix(row: N) -> Option<N> {
    if !row.has_tag_name((MATH, "mrow")) {
        return None;
    }
    let mut terms = row.children().filter(Node::is_element);
    let matrix = terms.next()?;
    if terms.next().is_some() || !matrix.has_tag_name((MATH, "mtable")) {
        return None;
    }
    Some(matrix)
}

#[test]
fn empty_tracks_only_add_spacing() {
    let tokens = presentation(
        r"\matrix{\span{2}{1}{x},\span{1}{2}{\frac{a}{b}};c,d}",
        false,
        0,
    )
    .unwrap();
    let xml = expanded_math(&tokens).unwrap();
    let doc = Document::parse(&xml).unwrap();
    let table = doc
        .descendants()
        .find(|n| n.has_tag_name("mtable"))
        .unwrap();
    let grid = editable_grid(table, 32.).unwrap();
    assert!((grid.w / 32. - 5.82).abs() < 1e-6);
    assert!((grid.h / 32. - 5.12).abs() < 1e-6);
}
