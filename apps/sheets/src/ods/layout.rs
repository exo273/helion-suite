use super::*;
use ironcalc::base::types::{Comment, MergedCell};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn columns(doc: &Document) -> HashMap<String, f64> {
    let mut widths = HashMap::new();
    for style in doc.descendants().filter(|n| {
        (n.has_tag_name("style") || n.has_tag_name("default-style"))
            && attr(*n, "family") == "table-column"
    }) {
        if let Some(prop) = style
            .children()
            .find(|n| n.has_tag_name("table-column-properties"))
        {
            let raw = attr(prop, "column-width");
            for (suffix, k) in [
                ("cm", 96. / 2.54),
                ("mm", 96. / 25.4),
                ("pt", 96. / 72.),
                ("in", 96.),
                ("px", 1.),
            ] {
                if let Some(w) = raw
                    .strip_suffix(suffix)
                    .and_then(|v| v.parse::<f64>().ok())
                    .map(|w| w * k)
                    .filter(|w| (0.1..=8192.).contains(w))
                {
                    widths.insert(attr(style, "name").into(), w);
                }
            }
        }
    }
    widths
}
pub(super) fn widths<'a>(
    model: &mut Model,
    s: u32,
    sheet: Node<'a, 'a>,
    defs: &HashMap<String, f64>,
) -> Res<Vec<&'a str>> {
    let mut defaults = vec![""];
    let mut col = 1;
    for n in sheet.descendants().filter(|n| {
        n.has_tag_name("table-column")
            && n.ancestors().find(|a| a.has_tag_name("table")) == Some(sheet)
    }) {
        let end = col + repeats(n, "number-columns-repeated", COLS)?;
        if end > COLS + 1 {
            return Err("ODS · columns".into());
        }
        let name = attr(n, "default-cell-style-name");
        defaults.resize(end as usize, name);
        // Calc uses 64 pt for columns with no assigned width.
        if let Some(w) = defs
            .get(attr(n, "style-name"))
            .or_else(|| defs.get(""))
            .copied()
            .or_else(|| attr(n, "style-name").is_empty().then_some(64. / 0.75))
        {
            for c in col..end {
                model.set_column_width(s, c, w)?;
            }
        }
        col = end;
    }
    Ok(defaults)
}

pub(super) fn cell(model: &mut Model, s: u32, n: Node, r: i32, c: i32, h: i32, w: i32) -> Res<()> {
    let ws = &mut model.workbook.worksheets[s as usize];
    let width = repeats(n, "number-columns-spanned", COLS)?;
    let height = repeats(n, "number-rows-spanned", ROWS)?;
    if width > 1 || height > 1 {
        if h != 1 || w != 1 || c + width - 1 > COLS || r + height - 1 > ROWS {
            return Err("ODS · merge".into());
        }
        ws.merged_cells.push(MergedCell {
            row: r,
            column: c,
            width,
            height,
        });
    }
    if let Some(a) = n.children().find(|x| x.has_tag_name("annotation")) {
        if h != 1 || w != 1 {
            return Err("ODS · repeated annotation".into());
        }
        let author_name = a
            .children()
            .find(|x| x.has_tag_name("creator"))
            .and_then(|x| x.text())
            .unwrap_or("")
            .into();
        ws.comments.push(Comment {
            text: string(a)?,
            author_name,
            author_id: None,
            cell_ref: addr(r, c),
        });
    }
    Ok(())
}

pub(super) struct Layout<'a> {
    pub notes: BTreeMap<(i32, i32), String>,
    events: BTreeMap<i32, Vec<(&'a MergedCell, bool)>>,
    active: BTreeMap<i32, &'a MergedCell>,
    pub last: i32,
}
impl<'a> Layout<'a> {
    pub fn new(merges: &'a [MergedCell], comments: &[Comment]) -> Res<Self> {
        let mut out = Self {
            notes: BTreeMap::new(),
            events: BTreeMap::new(),
            active: BTreeMap::new(),
            last: 1,
        };
        for m in merges {
            out.last = out.last.max(m.last_column());
            out.events.entry(m.row).or_default().push((m, true));
            out.events.entry(m.row + 1).or_default();
            out.events
                .entry(m.last_row() + 1)
                .or_default()
                .push((m, false));
        }
        for note in comments {
            let (r, c) = parse(&note.cell_ref.replace('$', "")).ok_or("ODS · comment")?;
            out.last = out.last.max(c);
            let paragraphs = note
                .text
                .split('\n')
                .map(|s| format!("<text:p>{}</text:p>", text(s)))
                .collect::<String>();
            let author = esc(&note.author_name);
            out.notes.insert((r,c),format!(r#"<office:annotation><dc:creator xmlns:dc="http://purl.org/dc/elements/1.1/">{author}</dc:creator>{paragraphs}</office:annotation>"#));
        }
        Ok(out)
    }
    pub fn rows(&self, rows: &mut BTreeSet<i32>) {
        rows.extend(self.events.keys().copied());
        for &(r, _) in self.notes.keys() {
            rows.extend([r, r + 1]);
        }
    }
    pub fn advance(&mut self, r: i32) -> Res<()> {
        if let Some(events) = self.events.get(&r) {
            for (m, _) in events.iter().filter(|(_, enter)| !*enter) {
                self.active.remove(&m.column);
            }
            for &(m, _) in events.iter().filter(|(_, enter)| *enter) {
                if self
                    .active
                    .range(..=m.last_column())
                    .next_back()
                    .is_some_and(|(_, a)| a.last_column() >= m.column)
                {
                    return Err("ODS · overlapping merges".into());
                }
                self.active.insert(m.column, m);
            }
        }
        Ok(())
    }
    pub fn validate(&mut self) -> Res<()> {
        for r in self.events.keys().copied().collect::<Vec<_>>() {
            self.advance(r)?;
        }
        Ok(())
    }
    pub fn cuts(&mut self, r: i32, cuts: &mut BTreeSet<i32>) -> Res<()> {
        self.advance(r)?;
        for m in self.active.values() {
            cuts.extend([m.column, m.column + 1, m.last_column() + 1]);
        }
        for (&(_, c), _) in self.notes.range((r, 1)..=(r, COLS)) {
            cuts.extend([c, c + 1]);
        }
        Ok(())
    }
    pub fn at(&self, r: i32, c: i32) -> Option<&MergedCell> {
        self.active
            .range(..=c)
            .next_back()
            .map(|(_, m)| *m)
            .filter(|m| m.contains(r, c))
    }
}

#[test]
fn merged_notes() {
    let mut m = Model::new_empty("Libro", "en", "UTC", "en").unwrap();
    m.set_column_width(0, 2, 140.).unwrap();
    m.update_cell_with_text(0, 2, 2, "Title").unwrap();
    m.merge_cells(&area(0, 2, 2, 3, 4)).unwrap();
    m.workbook.worksheets[0].comments.push(Comment {
        cell_ref: "B2".into(),
        text: "Una & otra\nlínea".into(),
        author_name: "José".into(),
        author_id: None,
    });
    let mut b = Book::new(UserModel::from_model(m));
    for _ in 0..2 {
        let bytes = encode(&b).unwrap();
        b = read(&bytes, &|_| Ok(())).unwrap();
        let ws = &b.get_model().workbook.worksheets[0];
        assert_eq!(ws.comments[0].text, "Una & otra\nlínea");
        assert_eq!(ws.comments[0].author_name, "José");
        assert_eq!(ws.comments[0].cell_ref, "B2");
        assert_eq!(ws.merged_cells.len(), 1);
        assert!(ws.merged_cells[0].contains(4, 5));
        assert!((ws.get_column_width(2).unwrap() - 140.).abs() < 1.);
    }
}

pub(super) fn points(raw: &str) -> Option<f64> {
    offset(raw).filter(|n| (0.1..=4096.).contains(n))
}
pub(super) fn offset(raw: &str) -> Option<f64> {
    [
        ("pt", 1.),
        ("in", 72.),
        ("cm", 72. / 2.54),
        ("mm", 72. / 25.4),
        ("px", 0.75),
        ("pc", 12.),
    ]
    .into_iter()
    .find_map(|(suffix, k)| {
        raw.strip_suffix(suffix)?
            .parse::<f64>()
            .ok()
            .map(|n| n * k)
            .filter(|n| (-4096.0..=4096.).contains(n))
    })
}

pub(super) fn heights(doc: &Document) -> HashMap<String, (f64, bool)> {
    doc.descendants()
        .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "table-row")
        .filter_map(|n| {
            let p = n
                .children()
                .find(|v| v.has_tag_name("table-row-properties"))?;
            Some((
                attr(n, "name").into(),
                (
                    points(attr(p, "row-height"))?,
                    attr(p, "use-optimal-row-height") == "true",
                ),
            ))
        })
        .collect()
}
