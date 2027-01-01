use super::*;
use crate::revisions::{By, Change, Post, Thread};
use std::ops::Range;
const W15: &str = "http://schemas.microsoft.com/office/word/2012/wordml";
fn who(n: Node) -> By {
    By {
        author: att(n, "author").into(),
        date: att(n, "date").into(),
    }
}
fn attrs(by: &By) -> String {
    format!(
        r#"w:author="{}" w:date="{}""#,
        esc(&by.author),
        esc(&by.date)
    )
}
pub(super) fn write(
    d: &Doc,
    z: &mut ZipWriter<Cursor<Vec<u8>>>,
    links: &mut String,
    types: &mut String,
) -> Result<()> {
    if d.review.comments.is_empty() {
        return Ok(());
    }
    let mut body = format!(
        r#"<w:comments {NS} xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml">"#
    );
    let mut extra = format!(r#"<w15:commentsEx xmlns:w15="{W15}">"#);
    let mut id = 0;
    for thread in &d.review.comments {
        let root = id + 1;
        for (i, post) in thread.posts.iter().enumerate() {
            let para = id + 1;
            body += &format!(
                r#"<w:comment w:id="{id}" {}><w:p w14:paraId="{para:08X}"><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:comment>"#,
                attrs(&post.by),
                esc(&post.text).replace('\n', r#"</w:t><w:br/><w:t xml:space="preserve">"#)
            );
            let parent = if i == 0 {
                String::new()
            } else {
                format!(r#" w15:paraIdParent="{root:08X}""#)
            };
            extra += &format!(
                r#"<w15:commentEx w15:paraId="{para:08X}"{parent} w15:done="{}"/>"#,
                u8::from(thread.resolved)
            );
            id += 1
        }
    }
    put(z, "word/comments.xml", body + "</w:comments>")?;
    put(z, "word/commentsExtended.xml", extra + "</w15:commentsEx>")?;
    *links += &rel("comments", "comments", "comments.xml");
    *links += r#"<Relationship Id="commentsEx" Type="http://schemas.microsoft.com/office/2011/relationships/commentsExtended" Target="commentsExtended.xml"/>"#;
    *types += r#"<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/><Override PartName="/word/commentsExtended.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.commentsExtended+xml"/>"#;
    Ok(())
}
pub(super) fn cuts(d: &Doc, r: Range<usize>) -> Vec<(Range<usize>, &Font)> {
    let mut pts = vec![];
    for a in d
        .review
        .comments
        .iter()
        .map(|t| &t.range)
        .chain(d.review.changes.iter().map(|c| &c.range))
    {
        pts.extend([a.start, a.end].into_iter().filter(|x| r.contains(x)))
    }
    pts.sort_unstable();
    pts.dedup();
    let mut runs = vec![];
    for (a, f) in d.runs(r) {
        let mut from = a.start;
        for &x in &pts[pts.partition_point(|&x| x <= from)..] {
            if x >= a.end {
                break;
            }
            runs.push((from..x, f));
            from = x
        }
        runs.push((from..a.end, f));
    }
    runs
}
pub(super) fn events(d: &Doc, at: usize, out: &mut String) {
    let mut id = 0;
    for t in &d.review.comments {
        let next = id + t.posts.len();
        if t.range.start == at {
            for k in id..next {
                *out += &format!(r#"<w:commentRangeStart w:id="{k}"/>"#)
            }
        }
        if t.range.end == at {
            for k in (id..next).rev() {
                *out += &format!(
                    r#"<w:commentRangeEnd w:id="{k}"/><w:r><w:commentReference w:id="{k}"/></w:r>"#
                )
            }
        }
        id = next
    }
    for (i, c) in d.review.changes.iter().enumerate() {
        if !c.removed.is_empty() && c.range.start == at {
            *out += &format!(
                r#"<w:del w:id="{i}" {}><w:r>{}<w:delText xml:space="preserve">{}</w:delText></w:r></w:del>"#,
                attrs(&c.by),
                font(&c.font, &Font::default()),
                esc(&c.removed)
            );
        }
    }
}
pub(super) fn insertion(d: &Doc, at: usize, run: String) -> String {
    if let Some(c) = d.review.changes.iter().find(|c| c.range.contains(&at)) {
        format!(
            r#"<w:ins w:id="{}" {}>{run}</w:ins>"#,
            d.review.changes.len() + at,
            attrs(&c.by)
        )
    } else {
        run
    }
}
#[derive(Default)]
pub(super) struct Reader {
    starts: HashMap<String, usize>,
    ends: HashMap<String, usize>,
}
impl Reader {
    pub fn marker(&mut self, n: Node, pos: usize) -> bool {
        let id = att(n, "id").to_owned();
        match n.tag_name().name() {
            "commentRangeStart" => {
                self.starts.insert(id, pos);
            }
            "commentRangeEnd" => {
                self.ends.insert(id, pos);
            }
            "commentReference" => {
                self.ends.entry(id).or_insert(pos);
            }
            _ => return false,
        }
        true
    }
    pub fn finish(self, d: &mut Doc, xml: &str, ex: &str) {
        let mut parents = HashMap::new();
        if let Ok(extended) = Document::parse(ex) {
            for n in extended
                .descendants()
                .filter(|n| n.has_tag_name("commentEx"))
            {
                parents.insert(
                    att(n, "paraId").to_owned(),
                    (
                        att(n, "paraIdParent").to_owned(),
                        matches!(att(n, "done"), "1" | "true"),
                    ),
                );
            }
        }
        let Ok(doc) = Document::parse(xml) else {
            if !self.ends.is_empty() {
                d.warnings.push("Comentarios sin contenido".into())
            }
            return;
        };
        let mut posts = vec![];
        let mut roots = HashMap::new();
        for n in doc.descendants().filter(|n| n.has_tag_name("comment")) {
            let id = att(n, "id");
            let paras: Vec<_> = n.descendants().filter(|v| v.has_tag_name("p")).collect();
            let pid = paras.last().map_or("", |p| att(*p, "paraId"));
            let text = paras
                .iter()
                .map(|p| {
                    p.descendants()
                        .filter_map(|v| {
                            if v.has_tag_name("t") {
                                v.text()
                            } else if v.has_tag_name("br") {
                                Some("\n")
                            } else {
                                None
                            }
                        })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            let (parent, resolved) = parents.get(pid).cloned().unwrap_or_default();
            let end = self
                .ends
                .get(id)
                .or_else(|| self.starts.get(id))
                .copied()
                .unwrap_or(0);
            let start = self.starts.get(id).copied().unwrap_or(end).min(end);
            let post = Post { by: who(n), text };
            if parent.is_empty() {
                roots.insert(pid.to_owned(), d.review.comments.len());
                d.review.comments.push(Thread {
                    range: start..end,
                    posts: vec![post],
                    resolved,
                });
            } else {
                posts.push((parent, post, start..end, resolved))
            }
        }
        for (mut parent, post, range, resolved) in posts {
            for _ in 0..64 {
                let Some((next, _)) = parents.get(&parent) else {
                    break;
                };
                if next.is_empty() {
                    break;
                }
                parent.clone_from(next)
            }
            if let Some(&i) = roots.get(&parent) {
                d.review.comments[i].posts.push(post)
            } else {
                d.review.comments.push(Thread {
                    range,
                    posts: vec![post],
                    resolved,
                })
            }
        }
    }
}
pub(super) fn deletion(d: &mut Doc, n: Node, f: &Font) -> bool {
    let Some(del) = n.ancestors().find(|v| v.has_tag_name("del")) else {
        return false;
    };
    let removed = n
        .children()
        .filter(|v| v.has_tag_name("delText") || v.has_tag_name("t"))
        .filter_map(|v| v.text())
        .collect::<String>();
    let at = d.text.len();
    if !removed.is_empty() {
        d.review.changes.push(Change {
            odt_frames: Vec::new(),
            source_id: None,
            by: who(del),
            range: at..at,
            removed,
            font: f.clone(),
        })
    }
    true
}
pub(super) fn inserted(d: &mut Doc, n: Node, start: usize, f: &Font) {
    if let Some(ins) = n.ancestors().find(|v| v.has_tag_name("ins"))
        && start < d.text.len()
    {
        d.review.changes.push(Change {
            odt_frames: Vec::new(),
            source_id: Some(att(ins, "id").into()),
            by: who(ins),
            range: start..d.text.len(),
            removed: String::new(),
            font: f.clone(),
        })
    }
}
