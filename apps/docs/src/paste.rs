use super::*;
use ego_tree::iter::Edge;
use scraper::{Html, Node};

pub async fn rich(cb: &gdk::Clipboard) -> Option<State> {
    let (stream, _) = cb
        .read_future(&["text/html"], glib::Priority::DEFAULT)
        .await
        .ok()?;
    let mut bytes = vec![];
    loop {
        let chunk = stream
            .read_bytes_future(65536, glib::Priority::DEFAULT)
            .await
            .ok()?;
        if chunk.is_empty() {
            break;
        }
        if bytes.len() + chunk.len() > 2_000_000 {
            return None;
        }
        bytes.extend_from_slice(chunk.as_ref())
    }
    let html = std::str::from_utf8(&bytes).ok()?.trim_matches('\0');
    let html = html
        .split_once("<!--StartFragment-->")
        .map_or(html, |(_, s)| {
            s.split("<!--EndFragment-->").next().unwrap_or(s)
        });
    parse(html)
}

fn parse(html: &str) -> Option<State> {
    let tree = Html::parse_fragment(html);
    let mut doc = Doc::default();
    let mut stack = vec![(Font::default(), false)];
    let mut pending = false;
    for event in tree.tree.root().traverse() {
        match event {
            Edge::Open(n) => {
                let (mut font, mut hidden) = stack.last()?.clone();
                if let Node::Element(el) = n.value() {
                    let name = el.name();
                    hidden |= matches!(name, "script" | "style" | "head" | "template");
                    if !hidden {
                        match name {
                            "strong" | "b" => font.bold = true,
                            "em" | "i" => font.italic = true,
                            "u" => font.underline = true,
                            "s" | "del" | "strike" => font.strike = true,
                            "a" => {
                                if let Some(h) = el.attr("href") {
                                    font.link = Some(h.into());
                                    font.underline = true;
                                    font.ink = 0x215abd
                                }
                            }
                            "br" => {
                                doc.append("\n", &font);
                                pending = false;
                            }
                            "p" | "li" | "div" | "h1" | "h2" | "h3" => {
                                pending = !doc.text.is_empty() && !doc.text.ends_with('\n')
                            }
                            _ => {}
                        }
                        for rule in el.attr("style").unwrap_or("").split(';') {
                            let Some((key, v)) = rule.split_once(':') else {
                                continue;
                            };
                            let v = v.trim();
                            match key.trim() {
                                "font-weight" => {
                                    font.bold = v == "bold" || v.parse::<u16>().unwrap_or(0) >= 600
                                }
                                "font-style" => font.italic = v == "italic",
                                "text-decoration" | "text-decoration-line" => {
                                    font.underline = v.contains("underline");
                                    font.strike = v.contains("line-through")
                                }
                                "color" if v.len() == 7 && v.starts_with('#') => {
                                    font.ink = u32::from_str_radix(&v[1..], 16).unwrap_or(font.ink)
                                }
                                _ => {}
                            }
                        }
                    }
                } else if let Node::Text(t) = n.value()
                    && !hidden
                    && !(t.trim().is_empty() && (pending || t.contains('\n')))
                {
                    if pending {
                        doc.append("\n", &font);
                        pending = false
                    }
                    doc.append(&t.replace(['\r', '\n'], " "), &font)
                }
                stack.push((font, hidden))
            }
            Edge::Close(n) => {
                if let Node::Element(el) = n.value()
                    && matches!(el.name(), "p" | "li" | "div" | "h1" | "h2" | "h3")
                {
                    pending = !doc.text.ends_with('\n') && !doc.text.is_empty()
                }
                stack.pop();
            }
        }
    }
    doc.paras
        .resize(doc.text.matches('\n').count() + 1, Para::default());
    (!doc.text.is_empty()).then(|| State {
        pos: doc.text.len(),
        doc: Rc::new(doc),
        ..Default::default()
    })
}

#[test]
fn fragment() {
    let s =
        parse("<p><strong>Día</strong> <a href='https://example.org'>uno</a></p><div>Dos</div>")
            .unwrap();
    assert_eq!(s.doc.text, "Día uno\nDos");
    assert!(s.doc.font(1).bold);
    assert_eq!(s.doc.font(6).link.as_deref(), Some("https://example.org"));
}
