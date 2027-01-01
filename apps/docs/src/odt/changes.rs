use super::*;
use crate::revisions::{By, Change, Post, Thread};
use std::collections::BTreeMap;

fn who(x: Node) -> By {
    let value = |name: &str| {
        x.children()
            .find(|c| c.has_tag_name(name))
            .and_then(|c| c.text())
            .unwrap_or("")
            .to_owned()
    };
    By {
        author: value("creator"),
        date: value("date"),
    }
}
fn meta(by: &By, required: bool) -> Result<String> {
    let mut xml = format!("<dc:creator>{}</dc:creator>", esc(&by.author));
    if glib::DateTime::from_iso8601(&by.date, Some(&glib::TimeZone::utc())).is_ok() {
        xml += &format!("<dc:date>{}</dc:date>", esc(&by.date));
    } else if required {
        return Err("ODT · invalid revision date".into());
    }
    Ok(xml)
}

#[derive(Default)]
pub(super) struct Reader {
    defs: HashMap<String, (By, String, Vec<(usize, crate::odt::textbox::TextBox)>)>,
    pending: HashMap<String, (usize, Font)>,
    comments: HashMap<String, usize>,
}
impl Reader {
    pub fn new(root: Node, d: &mut Doc, styles: &Styles) -> Result<Self> {
        let mut r = Self::default();
        if let Some(set) = root.children().find(|c| c.has_tag_name("tracked-changes")) {
            d.review.track = attr(set, "track-changes") != "false";
            for node in set.children().filter(|c| c.has_tag_name("changed-region")) {
                let Some(op) = node.first_element_child() else {
                    continue;
                };
                let mut frames = Vec::new();
                let removed = match op.tag_name().name() {
                    "deletion" => removed_text(op, &mut frames, styles)?,
                    "insertion" => String::new(),
                    _ => continue,
                };
                let Some(info) = op.children().find(|c| c.has_tag_name("change-info")) else {
                    continue;
                };
                r.defs
                    .insert(attr(node, "id").into(), (who(info), removed, frames));
            }
        }
        Ok(r)
    }
    pub fn mark(&mut self, x: Node, d: &mut Doc, f: &Font) -> Result<()> {
        let pos = d.text.len();
        let name = attr(x, "name");
        let id = attr(x, "change-id");
        match x.tag_name().name() {
            "annotation" => {
                if !name.is_empty() {
                    self.comments.insert(name.into(), d.review.comments.len());
                }
                d.review.comments.push(Thread {
                    range: pos..pos,
                    posts: vec![Post {
                        by: who(x),
                        text: fields::paragraphs(x)?,
                    }],
                    resolved: false,
                });
            }
            "annotation-end" => {
                if let Some(i) = self.comments.remove(name) {
                    d.review.comments[i].range.end = pos
                }
            }
            "change-start" => {
                self.pending.insert(id.into(), (pos, f.clone()));
            }
            "change" | "change-end" => {
                if let Some((by, removed, frames)) = self.defs.remove(id) {
                    let (start, font) = self.pending.remove(id).unwrap_or((pos, f.clone()));
                    if (start < pos) == removed.is_empty() {
                        d.review.changes.push(Change {
                            odt_frames: frames,
                            source_id: Some(id.into()),
                            range: start..pos,
                            by,
                            removed,
                            font,
                        });
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Marks(BTreeMap<usize, String>);
impl Marks {
    pub fn new(d: &Doc, body: &mut String, styles: &mut String) -> Result<Self> {
        let mut m = Self::default();
        let mut add = |pos, xml: String| m.0.entry(pos).or_default().push_str(&xml);
        if d.review.track || !d.review.changes.is_empty() {
            *body += &format!(
                r#"<text:tracked-changes text:track-changes="{}">"#,
                d.review.track
            );
            for (i, c) in d.review.changes.iter().enumerate() {
                let (kind, old) = if c.removed.is_empty() {
                    add(
                        c.range.start,
                        format!(r#"<text:change-start text:change-id="ct{i}"/>"#),
                    );
                    add(
                        c.range.end,
                        format!(r#"<text:change-end text:change-id="ct{i}"/>"#),
                    );
                    ("insertion", String::new())
                } else {
                    add(
                        c.range.start,
                        format!(r#"<text:change text:change-id="ct{i}"/>"#),
                    );
                    (
                        "deletion",
                        write_removed(
                            c,
                            i,
                            if c.odt_frames.is_empty() {
                                0
                            } else {
                                d.index(c.range.start)
                            },
                            styles,
                        ),
                    )
                };
                *body += &format!(
                    r#"<text:changed-region xml:id="ct{i}" text:id="ct{i}"><text:{kind}><office:change-info>{}</office:change-info>{old}</text:{kind}></text:changed-region>"#,
                    meta(&c.by, true)?
                );
            }
            *body += "</text:tracked-changes>";
        }
        for (i, t) in d.review.comments.iter().enumerate() {
            for (j, p) in t.posts.iter().enumerate() {
                let value = p
                    .text
                    .split('\n')
                    .map(|s| format!("<text:p>{}</text:p>", text(s)))
                    .collect::<String>();
                add(
                    t.range.start,
                    format!(
                        r#"<office:annotation office:name="a{i}_{j}">{}{value}</office:annotation>"#,
                        meta(&p.by, false)?
                    ),
                );
                if !t.range.is_empty() {
                    add(
                        t.range.end,
                        format!(r#"<office:annotation-end office:name="a{i}_{j}"/>"#),
                    );
                }
            }
        }
        Ok(m)
    }
    pub fn emit(&mut self, out: &mut String, end: usize) {
        while self.0.first_key_value().is_some_and(|(&k, _)| k <= end) {
            out.push_str(&self.0.pop_first().unwrap().1);
        }
    }
    pub fn chunk(&mut self, out: &mut String, d: &Doc, mut at: usize, end: usize) {
        while let Some((&k, _)) = self.0.first_key_value() {
            if k >= end {
                break;
            }
            if k > at && d.text.is_char_boundary(k) {
                out.push_str(&text(&d.text[at..k]));
                at = k;
            }
            self.emit(out, k);
        }
        out.push_str(&text(&d.text[at..end]));
    }
}

#[test]
fn review() {
    let mut d = Doc::default();
    d.replace(0..0, "Árbol nuevo\nFinal", &Font::default());
    let by = By {
        author: "Ana & José".into(),
        date: "2026-01-01T00:00:00Z".into(),
    };
    d.review.track = true;
    d.review.comments.push(Thread {
        range: 0..6,
        posts: vec![Post {
            by: by.clone(),
            text: "Revisar\nacentos".into(),
        }],
        resolved: false,
    });
    for (range, removed) in [(7..12, ""), (12..12, " anterior")] {
        d.review.changes.push(Change {
            odt_frames: Vec::new(),
            source_id: None,
            range,
            by: by.clone(),
            removed: removed.into(),
            font: Font::default(),
        });
    }
    let mut copy = exchange(&d, "review.odt");
    assert_eq!(copy.text, d.text);
    assert_eq!(copy.review.comments, d.review.comments);
    assert!(copy.review.track);
    assert_eq!(copy.review.changes.len(), 2);
    assert_eq!(copy.review.changes[0].by, by);
    copy.decide_all(false, false);
    assert_eq!(copy.text, "Árbol  anterior\nFinal");
}

// Anchor empty inline boxes to byte offsets without inserting phantom
// characters into the text restored by rejecting a tracked deletion.
fn removed_text(
    node: Node,
    frames: &mut Vec<(usize, crate::odt::textbox::TextBox)>,
    styles: &Styles,
) -> Result<String> {
    let mut value = String::new();
    for (i, p) in node
        .children()
        .filter(|p| p.has_tag_name("p") || p.has_tag_name("h"))
        .enumerate()
    {
        if i > 0 {
            value.push('\n')
        }
        let base = value.len();
        value += &fields::plain_with_positions(p, |x, offset| {
            if x.has_tag_name("frame")
                && attr(x, "anchor-type") == "as-char"
                && let Some(b) = x.children().find(|n| n.has_tag_name("text-box"))
                && b.children()
                    .filter(Node::is_element)
                    .all(|n| n.has_tag_name("p") && !n.has_children())
                && let Some(frame) = textbox::parse_frame(x, styles)
            {
                frames.push((base + offset, frame));
            }
        })?;
        if value.len() > 1_000_000 {
            return Err("ODT · paragraphs".into());
        }
    }
    Ok(value)
}
fn write_removed(c: &Change, id: usize, para: usize, styles: &mut String) -> String {
    let mut frames = c.odt_frames.iter().peekable();
    let mut body = String::new();
    let mut base = 0;
    for line in c.removed.split('\n') {
        if c.odt_frames.is_empty() {
            body += "<text:p>";
        } else {
            body += &format!(r#"<text:p text:style-name="P{para}">"#);
        }
        let mut pos = 0;
        while let Some(&(offset, frame)) = frames.peek() {
            let offset = *offset;
            if offset > base + line.len() {
                break;
            }
            let index = frames.len();
            frames.next();
            if offset < base + pos || !line.is_char_boundary(offset - base) {
                continue;
            }
            body += &text(&line[pos..offset - base]);
            frame.open(0., 0., &format!("Del{id}_{index}"), &mut body, styles);
            body += "</text:p></draw:text-box></draw:frame>";
            pos = offset - base;
        }
        body += &text(&line[pos..]);
        body += "</text:p>";
        base += line.len() + 1;
    }
    body
}
#[test]
fn deleted_frame_after_unicode() {
    let xml=Document::parse(r#"<deletion><p>á</p><p>字<frame anchor-type="as-char" width="40pt"><text-box min-height="10pt"><p/></text-box></frame>fin</p></deletion>"#).unwrap();
    let mut frames = vec![];
    assert_eq!(
        removed_text(
            xml.root_element(),
            &mut frames,
            &Styles {
                named: HashMap::new(),
                faces: HashMap::new()
            }
        )
        .unwrap(),
        "á\n字fin"
    );
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].0, 6);
}
