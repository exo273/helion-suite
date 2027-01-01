use super::*;
use helion_core::cli::plan::{Build, color, matrix};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Default, Deserialize, serde::Serialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct Style {
    font: Option<String>,
    size: Option<f64>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
    color: Option<String>,
    highlight: Option<String>,
    link: Option<String>,
}
impl Style {
    fn apply(&self, mut f: Font) -> Result<Font> {
        if let Some(v) = &self.font {
            f.family = v.clone()
        }
        if let Some(v) = self.size {
            if !(1.0..=400.).contains(&v) {
                return Err("Invalid font size".into());
            }
            f.size = v
        }
        if let Some(v) = &self.color {
            f.ink = color(v)?
        }
        if let Some(v) = &self.highlight {
            f.mark = Some(color(v)?)
        }
        if let Some(v) = &self.link {
            if !v.starts_with("https://") && !v.starts_with("http://") {
                return Err("Expected HTTP(S) link".into());
            }
            f.link = Some(v.clone())
        }
        f.bold = self.bold.unwrap_or(f.bold);
        f.italic = self.italic.unwrap_or(f.italic);
        f.underline = self.underline.unwrap_or(f.underline);
        f.strike = self.strike.unwrap_or(f.strike);
        Ok(f)
    }
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Run {
    text: String,
    #[serde(default)]
    style: Style,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
enum Op {
    /// Expand {{name}} placeholders once in existing text.
    Render {
        variables: serde_json::Map<String, Value>,
    },
    /// List the current structure and one-based indexes.
    Inspect,
    /// Locate literal matches. Offsets count Unicode characters from zero, end exclusive.
    Find {
        #[schemars(length(min = 1))]
        query: String,
        #[serde(default)]
        case_sensitive: bool,
        #[serde(default)]
        whole_word: bool,
        #[schemars(range(min = 1))]
        paragraph: Option<usize>,
    },
    /// Replace all literal matches in scope, ignoring case by default.
    Replace {
        #[schemars(length(min = 1))]
        query: String,
        with: String,
        #[serde(default)]
        case_sensitive: bool,
        #[serde(default)]
        whole_word: bool,
        #[schemars(range(min = 1))]
        paragraph: Option<usize>,
    },
    /// Edit or style a paragraph. Optional zero-based [start, end) character offsets.
    Edit {
        #[schemars(range(min = 1))]
        paragraph: usize,
        start: Option<usize>,
        end: Option<usize>,
        text: Option<String>,
        style: Option<Style>,
        align: Option<String>,
    },
    /// Edit a table cell by paragraph number and one-based column.
    SetCell {
        #[schemars(range(min = 1))]
        paragraph: usize,
        #[schemars(range(min = 1))]
        column: usize,
        text: String,
    },
    /// Insert a new paragraph before the given one-based index.
    InsertParagraph {
        #[schemars(range(min = 1))]
        before: usize,
        text: String,
        #[serde(default)]
        style: Style,
    },
    /// Remove one ordinary paragraph.
    DeleteParagraph {
        #[schemars(range(min = 1))]
        paragraph: usize,
    },

    Page {
        paper: Option<String>,
        landscape: Option<bool>,
        margins_mm: Option<[f64; 4]>,
        header: Option<String>,
        footer: Option<String>,
        numbers: Option<bool>,
    },
    Heading {
        text: String,
        #[schemars(range(min = 1, max = 3))]
        level: Option<u8>,
        align: Option<String>,
        #[serde(default)]
        style: Style,
    },
    Paragraph {
        #[serde(default)]
        text: String,
        #[serde(default)]
        runs: Vec<Run>,
        align: Option<String>,
        #[serde(default)]
        style: Style,
    },
    List {
        items: Vec<String>,
        #[serde(default)]
        numbered: bool,
        #[serde(default)]
        style: Style,
    },
    Table {
        rows: Vec<Vec<Value>>,
        #[serde(default)]
        header: bool,
        fill: Option<String>,
        #[serde(default)]
        style: Style,
    },
    Image {
        base64: String,
        alt: Option<String>,
        width_mm: Option<f64>,
    },
    Chart {
        kind: String,
        values: Vec<f64>,
        color: Option<String>,
        material: Option<String>,
        #[schemars(range(max = 100))]
        depth: Option<u8>,
        width_mm: Option<f64>,
        alt: Option<String>,
    },
    PageBreak,
}
fn text(s: &str) -> Result<()> {
    if s.contains(['\n', '\r', '\u{fffc}', '\u{2029}'])
        || s.chars().any(|c| c.is_control() && c != '\t')
    {
        return Err("Use a separate paragraph for each line".into());
    }
    Ok(())
}
fn align(s: Option<String>) -> Result<u8> {
    match s.as_deref().unwrap_or("left") {
        "left" => Ok(0),
        "center" => Ok(1),
        "right" => Ok(2),
        "justify" => Ok(3),
        _ => Err("Invalid alignment".into()),
    }
}
fn paragraph(d: &Doc, n: usize) -> Result<std::ops::Range<usize>> {
    if n == 0 || n > d.paras.len() {
        return Err("Paragraph index out of range".into());
    }
    let start = if n == 1 {
        0
    } else {
        d.text
            .match_indices('\n')
            .nth(n - 2)
            .ok_or("Missing paragraph")?
            .0
            + 1
    };
    Ok(d.paragraph(start))
}

fn change(
    d: &mut Doc,
    range: std::ops::Range<usize>,
    value: &str,
    style: Option<&Style>,
) -> Result<()> {
    text(value)?;
    if value.contains('\t')
        || d.text[range.clone()].contains(['\t', '\u{fffc}', '\u{2029}'])
        || d.runs(range.clone()).any(|(_, f)| f.field.is_some())
        || range.is_empty() && d.field_at(range.start).is_some()
    {
        return Err("Cannot overwrite fields, images or cell boundaries".into());
    }
    let mut font = d
        .runs(range.clone())
        .next()
        .map(|(_, f)| f.clone())
        .unwrap_or_else(|| d.font(range.start));
    font.field = None;
    if let Some(style) = style {
        font = style.apply(font)?
    }
    d.revised_replace(range, value, &font);
    Ok(())
}

impl Writer {
    fn search(
        &mut self,
        q: String,
        replacement: Option<String>,
        case: bool,
        whole: bool,
        number: Option<usize>,
    ) -> Result<()> {
        text(&q)?;
        if q.is_empty() || q.contains('\t') {
            return Err("Expected nonempty query in one cell".into());
        }
        let d = &mut self.doc;
        let scope = if let Some(n) = number {
            paragraph(d, n)?
        } else {
            0..d.text.len()
        };
        let hits = review::matches(&d.text, scope, &q, case, whole);
        let mut matches = vec![];
        let (mut at, mut line, mut offset) = (0, 1, 0);
        for r in &hits {
            for ch in d.text[at..r.start].chars() {
                if ch == '\n' {
                    line += 1;
                    offset = 0
                } else {
                    offset += 1
                }
            }
            at = r.start;
            matches.push(json!({"paragraph":line,"start":offset,"end":offset+d.text[r.clone()].chars().count()}));
        }
        if let Some(v) = replacement.as_ref() {
            for r in hits.iter().rev() {
                change(d, r.clone(), v, None)?
            }
        }
        self.results.push(json!({"op":if replacement.is_some(){"replace"}else{"find"},"count":hits.len(),"matches":matches}));
        Ok(())
    }
}
struct Writer {
    results: Vec<Value>,
    doc: Doc,
    new_page: bool,
    series: u32,
}
impl Writer {
    fn picture(&mut self, img: Image) -> Result<()> {
        self.line(Para::default(), "")?;
        self.doc.images.insert(self.doc.text.len(), img);
        self.doc.append("\u{fffc}", &Font::default());
        Ok(())
    }
    fn line(&mut self, mut p: Para, s: &str) -> Result<()> {
        text(s)?;
        let d = &mut self.doc;
        if !d.paras.is_empty() {
            d.append("\n", &Font::default())
        }
        p.page = std::mem::take(&mut self.new_page);
        d.append(s, &p.font);
        d.paras.push(p);
        Ok(())
    }
    fn apply(&mut self, op: Op) -> Result<()> {
        match op {
            Op::Render { variables } => {
                let count = render(&mut self.doc, &variables)?;
                self.results.push(json!({"op":"render","count":count}));
            }
            Op::Inspect => {
                let items=self.doc.text.split('\n').zip(&self.doc.paras).enumerate().map(|(i,(s,p))|json!({"paragraph":i+1,"text":s,"level":p.level,"table":p.table.is_some()})).collect::<Vec<_>>();
                self.results.push(json!({"op":"inspect","items":items}));
            }
            Op::Find {
                query,
                case_sensitive,
                whole_word,
                paragraph,
            } => self.search(query, None, case_sensitive, whole_word, paragraph)?,
            Op::Replace {
                query,
                with,
                case_sensitive,
                whole_word,
                paragraph,
            } => self.search(query, Some(with), case_sensitive, whole_word, paragraph)?,
            Op::Edit {
                paragraph: n,
                start,
                end,
                text: value,
                style,
                align: a,
            } => {
                let d = &mut self.doc;
                let row = paragraph(d, n)?;
                let s = &d.text[row.clone()];
                let len = s.chars().count();
                let (from, to) = (start.unwrap_or(0), end.unwrap_or(len));
                if from > to || to > len {
                    return Err("Invalid character range".into());
                }
                let byte = |i| row.start + s.char_indices().nth(i).map_or(s.len(), |(j, _)| j);
                let range = byte(from)..byte(to);
                if let Some(v) = value {
                    change(d, range, &v, style.as_ref())?
                } else if let Some(style) = style {
                    style.apply(Font::default())?;
                    if range == row {
                        d.paras[n - 1].font = style.apply(d.paras[n - 1].font.clone())?
                    }
                    d.format(range, |f| {
                        *f = style.apply(f.clone()).expect("validated style")
                    });
                } else if a.is_none() {
                    return Err("Missing text, style or alignment".into());
                }
                if a.is_some() {
                    d.paras[n - 1].align = align(a)?
                }
            }
            Op::SetCell {
                paragraph: n,
                column,
                text: value,
            } => {
                let d = &mut self.doc;
                let row = paragraph(d, n)?;
                if d.paras[n - 1].table.is_none() || column == 0 {
                    return Err("Expected table row and one-based column".into());
                }
                let mut start = row.start;
                let mut cells = d.text[row].split('\t');
                for _ in 1..column {
                    start += cells.next().ok_or("Column out of range")?.len() + 1
                }
                let end = start + cells.next().ok_or("Column out of range")?.len();
                change(d, start..end, &value, None)?
            }
            Op::InsertParagraph {
                before,
                text: v,
                style,
            } => {
                text(&v)?;
                let d = &mut self.doc;
                let at = paragraph(d, before)?.start;
                if d.paras[before - 1].table.is_some() || d.paras[before - 1].section.is_some() {
                    return Err("Cannot split table or section".into());
                }
                let old = d.paras[before - 1].clone();
                let font = style.apply(Font::default())?;
                d.replace(at..at, &format!("{v}\n"), &font);
                d.paras[before - 1] = Para {
                    font,
                    ..Default::default()
                };
                d.paras[before] = old;
            }
            Op::DeleteParagraph { paragraph: n } => {
                let d = &mut self.doc;
                let row = paragraph(d, n)?;
                if d.paras.len() == 1
                    || d.paras[n - 1].table.is_some()
                    || d.paras[n - 1].section.is_some()
                {
                    return Err("Cannot delete last paragraph, table row or section".into());
                }
                let range = if n == d.paras.len() {
                    row.start - 1..row.end
                } else {
                    row.start..row.end + 1
                };
                d.replace(range, "", &Font::default());
            }

            Op::Page {
                paper,
                landscape,
                margins_mm,
                header,
                footer,
                numbers,
            } => {
                let sec = &mut self.doc.initial;
                let p = &mut sec.paper;
                if let Some(v) = paper {
                    let (_, w, h) = PAPERS
                        .iter()
                        .find(|(n, _, _)| n.split(" · ").any(|name| name.eq_ignore_ascii_case(&v)))
                        .ok_or("Unknown paper size")?;
                    p.w = pt(*w);
                    p.h = pt(*h)
                }
                if landscape.is_some_and(|v| v != (p.w > p.h)) {
                    std::mem::swap(&mut p.w, &mut p.h)
                }
                if let Some(v) = margins_mm {
                    p.margins = v.map(pt)
                }
                if !p.valid() {
                    return Err("Invalid page margins".into());
                }
                if let Some(v) = header {
                    text(&v)?;
                    sec.normal.header = v
                }
                if let Some(v) = footer {
                    text(&v)?;
                    sec.normal.footer = v
                }
                if let Some(v) = numbers {
                    sec.normal.number = v
                }
            }
            Op::Heading {
                text,
                level,
                style,
                align: a,
            } => {
                let level = level.unwrap_or(1);
                if !(1..=3).contains(&level) {
                    return Err("Heading level must be 1–3".into());
                }
                let id = format!("Heading{level}");
                let font = style.apply(styles::resolve(&self.doc.styles, &id).font())?;
                self.line(
                    Para {
                        level,
                        style_id: id,
                        font,
                        align: align(a)?,
                        keep_next: true,
                        ..Default::default()
                    },
                    &text,
                )?
            }
            Op::Paragraph {
                text: s,
                runs,
                style,
                align: a,
            } => {
                let font = style.apply(Font::default())?;
                self.line(
                    Para {
                        font: font.clone(),
                        align: align(a)?,
                        ..Default::default()
                    },
                    &s,
                )?;
                for r in runs {
                    text(&r.text)?;
                    self.doc.append(&r.text, &r.style.apply(font.clone())?)
                }
            }
            Op::List {
                items,
                numbered,
                style,
            } => {
                if items.is_empty() {
                    return Err("Empty list".into());
                }
                self.series = self
                    .series
                    .checked_add(1)
                    .filter(|x| *x < 1000000000)
                    .ok_or("Invalid list series")?;
                let font = style.apply(Font::default())?;
                for item in items {
                    self.line(
                        Para {
                            font: font.clone(),
                            list: if numbered { 2 } else { 1 },
                            series: self.series,
                            ..Default::default()
                        },
                        &item,
                    )?
                }
            }
            Op::Table {
                rows,
                header,
                fill,
                style,
            } => {
                let fill = fill.as_deref().map(color).transpose()?;
                for (i, row) in matrix(rows, 10000)?.into_iter().enumerate() {
                    let mut grid = table::GridRow::default().normalized(row.split('\t').count());
                    grid.start = i == 0;
                    grid.repeat = header && i == 0;
                    let mut font = Font::default();
                    if i == 0 {
                        font.bold = header;
                        for c in &mut grid.cells {
                            c.fill = fill
                        }
                    }
                    self.line(
                        Para {
                            table: Some(grid),
                            font: style.apply(font)?,
                            ..Default::default()
                        },
                        &row,
                    )?
                }
            }
            Op::Image {
                base64,
                alt,
                width_mm,
            } => {
                let limit = self.doc.initial.geometry().0;
                let width = width_mm.map(pt).unwrap_or(limit);
                if width <= 0. || width > limit {
                    return Err("Image wider than text column or invalid width".into());
                }
                let mut img = word::image(&gtk::glib::base64_decode(&base64), width)?;
                img.alt = alt.unwrap_or_default();
                self.picture(img)?
            }
            Op::Chart {
                kind,
                values,
                color: c,
                material,
                depth,
                width_mm,
                alt,
            } => {
                let k = match kind.as_str() {
                    "column" => "bars",
                    "bar" => "horizontalBars",
                    "plot" => "lineChart",
                    "pie" => "pie",
                    "ring" => "ring",
                    _ => return Err("Invalid chart kind".into()),
                };
                let mut src = objects::Source::sample(k);
                src.text = values
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ");
                if let Some(c) = c {
                    src.color = color(&c)?
                }
                if let Some(name) = material {
                    src.material = Some(
                        [
                            "Flat", "Matte", "Glass", "Frosted", "Metal", "Pearl", "Gloss",
                        ]
                        .iter()
                        .position(|&v| v == name)
                        .ok_or("Invalid material")?,
                    )
                }
                if let Some(depth) = depth {
                    if depth > 100 {
                        return Err("Invalid chart depth".into());
                    }
                    src.projection.depth = depth;
                    src.material.get_or_insert(3);
                }
                let mut img = src.render()?;
                let limit = self.doc.initial.geometry().0;
                let width = width_mm.map(pt).unwrap_or(img.w.min(limit));
                if width <= 0. || width > limit {
                    return Err("Invalid chart width".into());
                }
                img.resize(width);
                if let Some(alt) = alt {
                    img.alt = alt
                }
                self.picture(img)?
            }
            Op::PageBreak => {
                if self.doc.paras.is_empty() || self.new_page {
                    return Err("Page break needs preceding content".into());
                }
                self.new_page = true
            }
        }
        Ok(())
    }
}
fn render(d: &mut Doc, vars: &serde_json::Map<String, Value>) -> Result<usize> {
    use helion_core::cli::plan::{native, slots};
    // Preserve tracked edits and comment anchors on simple replacements.
    if !d
        .text
        .split("{{")
        .skip(1)
        .any(|s| s.trim_start().starts_with(['#', '/']) || s.trim_start().starts_with("else}}"))
    {
        let hits = slots(&d.text, vars, &mut (32 * 1024 * 1024))?;
        let n = hits.len();
        for (r, v) in hits.into_iter().rev() {
            change(d, r, &v, None)?
        }
        return Ok(n);
    }
    if d.review.track || !d.review.empty() {
        return Err("Resolve reviews and turn off tracking before expanding blocks".into());
    }
    let mut out = d.clone();
    out.text.clear();
    out.spans.clear();
    out.paras.clear();
    out.images.clear();
    let mut starts = vec![0];
    starts.extend(d.text.match_indices('\n').map(|(i, _)| i + 1));
    let lines = d.text.split('\n').collect::<Vec<_>>();
    if lines.len() != d.paras.len() {
        return Err("Invalid paragraph count".into());
    }
    let mut budget = native::Budget::default();
    native::blocks(&lines, &native::scope(vars), &mut budget, |i, scope, b| {
        let para = &d.paras[i];
        b.charge(1)?;
        if !out.paras.is_empty() {
            out.append("\n", &Font::default())
        }
        out.paras.push(para.clone());
        let start = out.text.len();
        native::inline(lines[i], scope, b, |r, v| {
            let src = starts[i] + r.start..starts[i] + r.end;
            if let Some(s) = v {
                if d.runs(src.clone()).any(|(_, f)| f.field.is_some()) {
                    return Err("Cannot overwrite a field".into());
                }
                let f = d.runs(src).next().map(|(_, f)| f).unwrap_or(&para.font);
                out.append(s, f)
            } else {
                let base = out.text.len();
                for (pos, img) in d.images.range(src.clone()) {
                    out.images.insert(base + (*pos - src.start), img.clone());
                }
                for (range, f) in d.runs(src) {
                    out.append(&d.text[range], f)
                }
            }
            Ok(())
        })?;
        if para.table.is_some()
            && lines[i].matches('\t').count() != out.text[start..].matches('\t').count()
        {
            return Err("Block crosses table cells".into());
        }
        Ok(())
    })?;
    if out.paras.is_empty() {
        out.paras.push(Para::default())
    }
    *d = out;
    Ok(budget.count)
}

pub(super) fn build(input: Option<&Path>, ext: &str, data: &[u8]) -> Build {
    let ops: Vec<Op> = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    if ops.is_empty() {
        return Err("Empty plan".into());
    }
    let doc = if let Some(p) = input {
        word::open(p)?
    } else {
        Doc {
            paras: vec![],
            ..Doc::default()
        }
    };
    let series = doc.paras.iter().map(|p| p.series).max().unwrap_or(0);
    let mut w = Writer {
        results: vec![],
        doc,
        new_page: false,
        series,
    };
    for (i, op) in ops.into_iter().enumerate() {
        w.apply(op)
            .map_err(|e| format!("Operation {}: {e}", i + 1))?
    }
    let d = w.doc;
    if w.new_page || d.paras.is_empty() {
        return Err("Expected document content".into());
    }
    let pages = layout::Book::new(&d);
    let bytes = match ext {
        "" => vec![],
        "docx" => word::encode(&d)?,
        "odt" => odt::encode(&d)?,
        "pdf" => pages.pdf_with_options(&d, None)?,
        "txt" => d.text.as_bytes().to_vec(),
        _ => return Err("Expected DOCX, ODT, PDF or TXT".into()),
    };
    Ok((
        bytes,
        json!({"results":w.results,"pages":pages.len(),"paragraphs":d.paras.len(),"words":d.words(),"images":d.images.len(),"warnings":d.warnings}),
    ))
}

pub(super) fn schema() -> Value {
    serde_json::to_value(schemars::schema_for!(Vec<Op>)).unwrap()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_incomplete_or_invalid_blocks() {
        for plan in [
            r#"[{"op":"page-break"}]"#,
            r#"[{"op":"paragraph","text":"ok"},{"op":"page-break"}]"#,
            r#"[{"op":"page","paper":"A4","margins_mm":[150,0,150,0]},{"op":"paragraph","text":"x"}]"#,
            r#"[{"op":"table","rows":[[1,2],[3]]}]"#,
            r#"[{"op":"paragraph","runs":[{"text":"x","style":{"size":0}}]}]"#,
            r#"[{"op":"heading","typo":"x"}]"#,
        ] {
            assert!(build(None, "docx", plan.as_bytes()).is_err(), "{plan}");
        }
    }
    #[test]
    fn unicode_spans_and_page_break() {
        let mut w = Writer {
            results: vec![],
            doc: Doc {
                paras: vec![],
                ..Default::default()
            },
            new_page: false,
            series: 0,
        };
        for op in serde_json::from_str::<Vec<Op>>(r#"[{"op":"paragraph","text":"Mañana ","runs":[{"text":"東京","style":{"bold":true}}]},{"op":"page-break"},{"op":"heading","text":"Fin"}]"#).unwrap(){w.apply(op).unwrap()}
        assert_eq!(w.doc.text, "Mañana 東京\nFin");
        assert!(w.doc.font("Mañana ".len() + 3).bold);
        assert!(w.doc.paras[1].page);
    }
}
