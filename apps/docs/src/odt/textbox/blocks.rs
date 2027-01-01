use super::*;
use std::sync::Arc;

// Only reconstruct structural elements. Never replay foreign XML, events or URLs.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    Frame(String),
    List(Option<bool>),
    Item,
    Table(usize),
    Headers,
    Row,
    Cell(bool),
}
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Group {
    id: usize,
    kind: Kind,
}
#[derive(Default, Debug, Clone, PartialEq)]
pub(crate) struct Path {
    groups: Vec<Arc<Group>>,
    pub data: Option<Arc<cell::Cell>>,
    pub edit: Option<String>,
    pub marker: Option<String>,
    pub cell: Option<(usize, usize, usize)>,
    pub inset: f64,
    pub width: Option<f64>,
}
impl Path {
    pub(super) fn table_id(&self) -> Option<usize> {
        self.groups
            .iter()
            .find(|g| matches!(g.kind, Kind::Table(_)))
            .map(|g| g.id)
    }
    fn common(&self, other: Option<&Path>) -> usize {
        other.map_or(0, |p| {
            self.groups
                .iter()
                .zip(&p.groups)
                .take_while(|(a, b)| a.id == b.id)
                .count()
        })
    }
    pub(super) fn open(&self, prev: Option<&Path>, i: &str, styles: &mut String) -> String {
        let mut out = String::new();
        for g in &self.groups[self.common(prev)..] {
            let name = format!("Group{i}_{}", g.id);
            match &g.kind {
                Kind::Frame(attrs) => out += &format!("<text:p><draw:frame{attrs}><draw:text-box>"),
                Kind::Table(cols) => {
                    out += &format!(
                        r#"<table:table table:name="{name}"><table:table-column table:number-columns-repeated="{cols}"/>"#
                    )
                }
                Kind::Row => out += "<table:table-row>",
                Kind::Headers => out += "<table:table-header-rows>",
                Kind::Cell(_) => {
                    out += &self
                        .data
                        .as_ref()
                        .unwrap()
                        .open(&name, styles, self.edit.as_deref())
                }
                Kind::List(None) => out += "<text:list>",
                Kind::List(Some(numbered)) => {
                    *styles += &format!(r#"<text:list-style style:name="{name}">"#);
                    for level in 1..=10 {
                        if *numbered {
                            *styles += &format!(
                                r#"<text:list-level-style-number text:level="{level}" style:num-format="1" style:num-suffix="."/>"#
                            );
                        } else {
                            *styles += &format!(
                                r#"<text:list-level-style-bullet text:level="{level}" text:bullet-char="•"/>"#
                            );
                        }
                    }
                    *styles += "</text:list-style>";
                    out += &format!(r#"<text:list text:style-name="{name}">"#)
                }
                Kind::Item => out += "<text:list-item>",
            }
        }
        out
    }
    pub(super) fn close(&self, next: Option<&Path>) -> String {
        let mut out = String::new();
        for g in self.groups[self.common(next)..].iter().rev() {
            out += match g.kind {
                Kind::Frame(_) => "</draw:text-box></draw:frame></text:p>",
                Kind::List(_) => "</text:list>",
                Kind::Item => "</text:list-item>",
                Kind::Table(_) => "</table:table>",
                Kind::Headers => "</table:table-header-rows>",
                Kind::Row => "</table:table-row>",
                Kind::Cell(false) => "</table:table-cell>",
                Kind::Cell(true) => "</table:covered-table-cell>",
            }
        }
        out
    }
}

pub(in crate::odt) fn lines<'a>(
    container: Node<'a, 'a>,
    styles: &Styles,
) -> Option<Vec<(Node<'a, 'a>, Path)>> {
    let mut out = Vec::new();
    visit(container, styles, &Path::default(), &mut out)?;
    Some(out)
}

fn visit<'a>(
    parent: Node<'a, 'a>,
    styles: &Styles,
    path: &Path,
    out: &mut Vec<(Node<'a, 'a>, Path)>,
) -> Option<()> {
    if path.groups.len() > 24 {
        return None;
    }
    let cells = parent.has_tag_name("table-row").then(|| {
        parent
            .children()
            .filter(|n| matches!(n.tag_name().name(), "table-cell" | "covered-table-cell"))
            .count()
    });
    for (index, node) in parent.children().filter(Node::is_element).enumerate() {
        if out.len() >= 4096 {
            return None;
        }
        let mut p = path.clone();
        if index != 0 && parent.has_tag_name("list-item") {
            p.marker = None;
        }
        let mut child = node;
        let kind = match node.tag_name().name() {
            "p" | "h" if !node.descendants().any(|n| n.has_tag_name("frame")) => {
                out.push((node, p));
                continue;
            }
            "p" => {
                let frame = node.children().find(|n| n.has_tag_name("frame"))?;
                if node.children().any(|n| {
                    n != frame && (n.is_element() || !n.text().unwrap_or("").trim().is_empty())
                }) || !attr(frame, "transform").is_empty()
                {
                    return None;
                }
                child = frame.children().find(|n| n.has_tag_name("text-box"))?;
                let anchor = match attr(frame, "anchor-type") {
                    "paragraph" => "paragraph",
                    "as-char" => "as-char",
                    _ => return None,
                };
                let mut attrs = format!(r#" text:anchor-type="{anchor}""#);
                for k in ["width", "height", "x", "y"] {
                    let val = attr(frame, k);
                    if length(val).is_some() {
                        attrs += &format!(r#" svg:{k}="{}""#, esc(val));
                    }
                }
                if let Some(w) = length(attr(frame, "width")).filter(|w| *w > 0.) {
                    p.width = Some(p.width.map_or(w, |outer| outer.min(w)));
                }
                Kind::Frame(attrs)
            }
            "list" => {
                let numbered = styles.get(attr(node, "style-name")).map_or_else(
                    || {
                        p.groups
                            .iter()
                            .rev()
                            .find_map(|g| {
                                if let Kind::List(Some(num)) = g.kind {
                                    Some(num)
                                } else {
                                    None
                                }
                            })
                            .unwrap_or(false)
                    },
                    |s| {
                        s.children()
                            .any(|x| x.has_tag_name("list-level-style-number"))
                    },
                );
                p.inset += if attr(node, "style-name").is_empty() {
                    36.
                } else {
                    18.
                };
                Kind::List((!attr(node, "style-name").is_empty()).then_some(numbered))
            }
            "list-item" => {
                p.marker = Some(if matches!(p.groups.last()?.kind, Kind::List(Some(true))) {
                    format!("{}.", index + 1)
                } else {
                    "•".into()
                });
                Kind::Item
            }
            "table" => {
                let row = node.descendants().find(|n| n.has_tag_name("table-row"))?;
                let cols = row
                    .children()
                    .filter(|n| matches!(n.tag_name().name(), "table-cell" | "covered-table-cell"))
                    .count();
                if !(1..=256).contains(&cols) || p.cell.is_some() {
                    return None;
                }
                Kind::Table(cols)
            }
            "table-column" | "table-columns" => continue,
            "table-header-rows" => Kind::Headers,
            "table-row" if matches!(attr(node, "number-rows-repeated"), "" | "1") => Kind::Row,
            "table-cell" | "covered-table-cell"
                if matches!(attr(node, "number-columns-repeated"), "" | "1") =>
            {
                let count = cells?;
                if !p.groups.iter().any(|g| g.kind == Kind::Table(count)) {
                    return None;
                }
                p.cell = Some((parent.range().start, index, count));
                let data = cell::Cell::read(node, styles, index, count)?;
                let covered = data.covered;
                p.data = Some(Arc::new(data));
                Kind::Cell(covered)
            }
            _ => return None,
        };
        let start = out.len();
        p.groups.push(Arc::new(Group {
            id: node.range().start,
            kind,
        }));
        visit(child, styles, &p, out)?;
        if start == out.len() {
            if node.has_tag_name("table-cell") || node.has_tag_name("covered-table-cell") {
                out.push((node, p));
            } else {
                return None;
            }
        }
    }
    Some(())
}
