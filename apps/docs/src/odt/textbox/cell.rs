use super::*;

// Retain typed data independently of the displayed paragraphs. Expressions
// are data for the receiving application and are never executed on import.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cell {
    pub covered: bool,
    pub columns: usize,
    pub last_row: usize,
    pub fill: Option<u32>,
    pub stroke: Option<(f64, u32)>,
    pub padding: f64,
    formula: String,
    props: String,
    attrs: String,
    number: Option<(String, String)>,
}
fn attribute(out: &mut String, key: &str, value: &str) {
    if !value.is_empty() {
        *out += &format!(r#" {key}="{}""#, esc(value));
    }
}
impl Cell {
    pub(super) fn numeric(&self) -> bool {
        self.number.is_some()
    }
    pub(super) fn read(n: Node, styles: &Styles, col: usize, count: usize) -> Option<Self> {
        let covered = n.has_tag_name("covered-table-cell");
        let span = |key| match attr(n, key) {
            "" => Some(1),
            s => s.parse::<usize>().ok().filter(|v| (1..=4096).contains(v)),
        };
        let columns = span("number-columns-spanned")?;
        let rows = span("number-rows-spanned")?;
        if col + columns > count {
            return None;
        }
        let row = n.parent_element()?;
        let last_row = row
            .next_siblings()
            .filter(|v| v.has_tag_name("table-row"))
            .nth(rows - 1)?
            .range()
            .start;
        let mut attrs = String::new();
        if !covered {
            if columns > 1 {
                attribute(
                    &mut attrs,
                    "table:number-columns-spanned",
                    &columns.to_string(),
                );
            }
            if rows > 1 {
                attribute(&mut attrs, "table:number-rows-spanned", &rows.to_string());
            }
        }
        let source = calc::read_formula(n);
        let original = source.as_str();
        let converted = calc::writer_formula(original);
        let formula = converted.as_deref().unwrap_or(original);
        if formula.starts_with("ooow:") {
            attrs += r#" xmlns:ooow="http://openoffice.org/2004/writer""#;
        }
        attribute(&mut attrs, "table:formula", formula);
        let kind = attr(n, "value-type");
        let mut number = None;
        if !kind.is_empty() {
            attribute(&mut attrs, "office:value-type", kind);
            for key in [
                "value",
                "boolean-value",
                "date-value",
                "time-value",
                "currency",
            ] {
                let v = attr(n, key);
                if key == "value" && !v.is_empty() && kind == "float" {
                    let text = n
                        .descendants()
                        .filter(Node::is_text)
                        .filter_map(|t| t.text())
                        .collect::<String>();
                    number = Some((v.into(), text));
                } else {
                    attribute(&mut attrs, &format!("office:{key}"), v);
                }
            }
        }
        let mut values = std::collections::BTreeMap::new();
        let mut name = attr(n, "style-name");
        for _ in 0..16 {
            let Some(&style) = styles.get(name) else {
                break;
            };
            if let Some(prop) = style
                .children()
                .find(|v| v.has_tag_name("table-cell-properties"))
            {
                for a in prop.attributes() {
                    let key = a.name();
                    let prefix = match key {
                        "background-color" | "padding" | "padding-left" | "padding-right"
                        | "padding-top" | "padding-bottom" | "border" | "border-left"
                        | "border-right" | "border-top" | "border-bottom" => "fo",
                        "border-line-width"
                        | "border-line-width-left"
                        | "border-line-width-right"
                        | "border-line-width-top"
                        | "border-line-width-bottom"
                        | "vertical-align"
                        | "shadow"
                        | "diagonal-bl-tr"
                        | "diagonal-tl-br" => "style",
                        "writing-mode"
                            if matches!(a.value(), "lr-tb" | "rl-tb" | "tb-rl" | "tb-lr") =>
                        {
                            "style"
                        }
                        _ => continue,
                    };
                    if a.value().len() <= 128 {
                        values.entry(key).or_insert((prefix, a.value()));
                    }
                }
            }
            name = attr(style, "parent-style-name");
            if name.is_empty() {
                break;
            }
        }
        let mut props = String::new();
        for (k, (prefix, v)) in &values {
            attribute(&mut props, &format!("{prefix}:{k}"), v);
        }
        let fill = values
            .get("background-color")
            .and_then(|v| v.1.strip_prefix('#'))
            .filter(|v| v.len() == 6)
            .and_then(|s| u32::from_str_radix(s, 16).ok());
        let edges = cells::read(n, styles);
        let padding = edges
            .as_ref()
            .and_then(|v| v.padding)
            .unwrap_or(3.)
            .clamp(0., 72.);
        let stroke = edges
            .and_then(|v| v.borders.into_iter().flatten().next())
            .map(|(w, c, _)| (w, c))
            .or_else(|| (!values.contains_key("border")).then_some((0.5, 0x999999)));
        Some(Self {
            covered,
            columns,
            last_row,
            formula: original.into(),
            attrs,
            props,
            number,
            fill,
            stroke,
            padding,
        })
    }
    pub(super) fn open(&self, name: &str, styles: &mut String, edit: Option<&str>) -> String {
        let tag = if self.covered {
            "covered-table-cell"
        } else {
            "table-cell"
        };
        let mut out = format!("<table:{tag}{}", self.attrs);
        if let Some((raw, old)) = &self.number {
            let value = edit
                .filter(|s| s != old && s.parse::<f64>().is_ok_and(f64::is_finite))
                .unwrap_or(raw);
            attribute(&mut out, "office:value", value);
        }
        if !self.props.is_empty() {
            *styles += &format!(
                r#"<style:style style:name="{name}" style:family="table-cell"><style:table-cell-properties{}/></style:style>"#,
                self.props
            );
            attribute(&mut out, "table:style-name", name);
        }
        out.push('>');
        out += &calc::source_hint(&self.formula);
        out
    }
}

pub(in crate::odt) fn refresh_formulas(doc: &Doc) -> std::borrow::Cow<'_, Doc> {
    let changes = formula_changes(doc, None);
    let mut result = std::borrow::Cow::Borrowed(doc);
    for (r, v) in changes.into_iter().rev() {
        result.to_mut().replace(r.clone(), &v, &doc.font(r.start));
    }
    result
}

fn formula_changes(doc: &Doc, previous: Option<&Doc>) -> Vec<(std::ops::Range<usize>, String)> {
    let mut changes = vec![];
    let mut prior = previous.into_iter().flat_map(|d| d.text.split('\n'));
    let mut budget = 262144;
    let mut base = 0;
    let mut grid = calc::Grid::default();
    let mut row = 0;
    let mut dirty = false;
    for (i, (para, text)) in doc.paras.iter().zip(doc.text.split('\n')).enumerate() {
        let old = prior.next();
        let mut at = base;
        base += text.len() + 1;
        if let Some(data) = &para.table {
            dirty |= old != Some(text);
            let mut prior_cells = old.into_iter().flat_map(|s| s.split('\t'));
            let mut col = 0;
            for (c, current) in data.cells.iter().zip(text.split('\t')) {
                let prev = prior_cells.next();
                if let Some(n) = &c.numeric {
                    grid.number((row, col), at..at + current.len(), current, n);
                    grid.observe((row, col), prev, current);
                }
                at += current.len() + 1;
                col += c.span;
            }
            row += 1;
            if doc.table_end(i) {
                if dirty {
                    grid.collect(&mut changes, &mut budget);
                }
                dirty = false;
                grid = calc::Grid::default();
                row = 0;
            }
            continue;
        }
        let Some(frame) = &para.odt_box_frame else {
            continue;
        };
        if old == Some(text) {
            continue;
        }
        let mut grids = std::collections::BTreeMap::new();
        let mut rows = HashMap::new();
        let mut prior_cells = old.into_iter().flat_map(|s| s.split('\u{2029}'));
        for (block, value) in frame.blocks.iter().zip(text.split('\u{2029}')) {
            let prev = prior_cells.next();
            let range = at..at + value.len();
            at = range.end + 3;
            let path = &block.path;
            let (Some(table), Some((row, col, _)), Some(cell)) =
                (path.table_id(), path.cell, path.data.as_ref())
            else {
                continue;
            };
            let indices = rows.entry(table).or_insert_with(HashMap::new);
            let index = indices.len();
            let index = *indices.entry(row).or_insert(index);
            if let Some((raw, display)) = &cell.number {
                let grid = grids.entry(table).or_insert_with(calc::Grid::default);
                grid.add((index, col), range, value, display, raw, &cell.formula);
                grid.observe((index, col), prev, value);
            }
        }
        for grid in grids.values_mut() {
            grid.collect(&mut changes, &mut budget);
        }
    }
    changes.sort_by_key(|(r, _)| r.start);
    changes.retain(|(r, v)| &doc.text[r.clone()] != v);
    changes
}

// Commit calculated values in the same undo snapshot as the input edit.
pub(crate) fn recalculate(state: &mut crate::editor::State, old: &Doc) {
    if !state
        .doc
        .paras
        .iter()
        .any(|p| p.table.is_some() || p.odt_box_frame.is_some())
        || state.doc.text == old.text
    {
        return;
    }
    let changes = formula_changes(&state.doc, Some(old));
    for (r, v) in changes.into_iter().rev() {
        for cursor in [&mut state.pos, &mut state.anchor] {
            if *cursor >= r.end {
                *cursor = *cursor - r.len() + v.len()
            } else if *cursor > r.start {
                *cursor = (*cursor).min(r.start + v.len())
            }
        }
        let d = state.doc();
        let i = d.index(r.start);
        let line = &d.text[d.paragraph(r.start).start..r.start];
        let p = &mut d.paras[i];
        // Move the baseline only for computed results. A typed override
        // remains distinguishable from a result written by the evaluator.
        if let Some(t) = &mut p.table {
            let j = line.matches('\t').count();
            let n = std::sync::Arc::make_mut(t.cells[j].numeric.as_mut().unwrap());
            n.set_result(&v);
        } else if let Some(frame) = &mut p.odt_box_frame {
            let j = line.matches('\u{2029}').count();
            let block = &mut std::sync::Arc::make_mut(&mut frame.blocks)[j];
            let cell = std::sync::Arc::make_mut(block.path.data.as_mut().unwrap());
            cell.number = Some((v.clone(), v.clone()));
        }
        d.replace(r.clone(), &v, &d.font(r.start));
    }
}

#[test]
fn edited_frame_totals_and_spans() {
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let styles = r##"<style:style style:name="Accent" style:family="table-cell"><style:table-cell-properties fo:background-color="#BFE0FA" fo:border="1pt solid #113377" fo:padding="4pt"/></style:style>"##;
    let body = r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="10cm"><draw:text-box><table:table table:name="Data"><table:table-column table:number-columns-repeated="2"/>
    <table:table-row><table:table-cell office:value-type="float" office:value="12"><text:p>12</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="30"><text:p>30</text:p></table:table-cell></table:table-row>
    <table:table-row><table:table-cell table:style-name="Accent" table:number-columns-spanned="2" xmlns:ooow="http://openoffice.org/2004/writer" table:formula="ooow:sum &lt;A1:B1&gt;" office:value-type="float" office:value="42"><text:p>42</text:p></table:table-cell><table:covered-table-cell/></table:table-row>
    </table:table></draw:text-box></draw:frame></text:p>"#;
    std::fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let mut d = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    d.replace(0..2, "105", &d.font(0));
    let copy = exchange(&exchange(&d, "edited.odt"), "edited-again.odt");
    let blocks = &copy.paras[0].odt_box_frame.as_ref().unwrap().blocks;
    let sum = blocks[2].path.data.as_ref().unwrap();
    assert_eq!(sum.number.as_ref().unwrap(), &("135".into(), "135".into()));
    assert_eq!(sum.formula, "ooow:sum <A1:B1>");
    assert_eq!(sum.columns, 2);
    assert_eq!(sum.fill, Some(0xbfe0fa));
    assert_eq!(sum.padding, 4.);
    assert!(blocks[3].path.data.as_ref().unwrap().covered);
}
