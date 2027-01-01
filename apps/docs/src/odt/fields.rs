use super::*;
use crate::refs::Field;

pub(super) fn plain(node: Node) -> Result<String> {
    plain_with_positions(node, |_, _| {})
}
pub(super) fn plain_with_positions(
    node: Node,
    mut visit: impl FnMut(Node, usize),
) -> Result<String> {
    let mut out = String::new();
    for x in node.descendants() {
        visit(x, out.len());
        if x.is_text() {
            out.push_str(x.text().unwrap_or(""))
        } else {
            match x.tag_name().name() {
                "s" => {
                    out.push_str(&" ".repeat(attr(x, "c").parse::<usize>().unwrap_or(1).min(10000)))
                }
                "tab" => out.push('\t'),
                "line-break" => out.push('\n'),
                _ => (),
            }
        }
        if out.len() > 1_000_000 {
            return Err("ODT · field".into());
        }
    }
    Ok(out)
}
pub(super) fn paragraphs(node: Node) -> Result<String> {
    let mut out = String::new();
    for (i, p) in node
        .children()
        .filter(|p| p.has_tag_name("p") || p.has_tag_name("h"))
        .enumerate()
    {
        if i > 0 {
            out.push('\n')
        }
        out += &plain(p)?;
        if out.len() > 1_000_000 {
            return Err("ODT · paragraphs".into());
        }
    }
    Ok(out)
}
pub(super) fn read(x: Node, d: &mut Doc, f: &Font) -> Result<()> {
    let mut font = f.clone();
    let label = if x.has_tag_name("note") {
        let body = x
            .children()
            .find(|v| v.has_tag_name("note-body"))
            .map(paragraphs)
            .transpose()?
            .unwrap_or_default();
        font.field = Some(Field::Note(
            attr(x, "note-class") == "endnote",
            body,
            crate::refs::uid(),
        ));
        let label = x
            .children()
            .find(|v| v.has_tag_name("note-citation"))
            .map(plain)
            .transpose()?
            .unwrap_or_default();
        format!("[{label}]")
    } else {
        let name = attr(x, "ref-name");
        if matches!(attr(x, "reference-format"), "page" | "text" | "") {
            font.link = Some(format!("#{name}"));
            font.field = Some(Field::Cross(
                name.into(),
                attr(x, "reference-format") != "text",
            ));
        }
        plain(x)?
    };
    d.append(&label.replace('\n', "\u{2028}"), &font);
    Ok(())
}
pub(super) fn write(f: &Font, s: &str, at: usize) -> Option<String> {
    match f.field.as_ref()? {
        Field::Note(end, value, _) => {
            let kind = if *end { "endnote" } else { "footnote" };
            let label = esc(s.trim_matches(['[', ']']));
            let body = value
                .split('\n')
                .map(|v| format!("<text:p>{}</text:p>", text(v)))
                .collect::<String>();
            Some(format!(
                r#"<text:note text:id="note{at}" text:note-class="{kind}"><text:note-citation>{label}</text:note-citation><text:note-body>{body}</text:note-body></text:note>"#
            ))
        }
        Field::Cross(name, page) => {
            let mode = if *page { "page" } else { "text" };
            Some(format!(
                r#"<text:bookmark-ref text:ref-name="{}" text:reference-format="{mode}">{}</text:bookmark-ref>"#,
                esc(name),
                esc(s)
            ))
        }
        _ => None,
    }
}
