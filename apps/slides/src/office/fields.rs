use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Field {
    label: String,
    tag: String,
    display: String,
    #[serde(default)]
    fixed: bool,
    auto: bool,
    parts: Vec<(String, bool, bool, String)>,
}

fn part(name: &str) -> bool {
    matches!(
        name,
        "day"
            | "day-of-week"
            | "year"
            | "month"
            | "hours"
            | "minutes"
            | "seconds"
            | "am-pm"
            | "text"
    )
}

// Retain only standalone fields. Mixed runs stay editable as literal text.
pub(super) fn read(frame: N, formats: &HashMap<&str, N>, o: &mut Obj) {
    for (index, p) in frame
        .descendants()
        .filter(|n| n.has_tag_name("p") || n.has_tag_name("h"))
        .enumerate()
    {
        let Some(n) = p.first_element_child() else {
            continue;
        };
        let n = if n.has_tag_name("span") && n.next_sibling_element().is_none() {
            let Some(child) = n.first_element_child() else {
                continue;
            };
            child
        } else {
            n
        };
        let fixed = matches!(attr(n, "fixed"), "true" | "1");
        if n.next_sibling_element().is_some()
            || n.first_element_child().is_some()
            || (fixed && !n.has_tag_name("author-name"))
        {
            continue;
        }
        let tag = n.tag_name().name();
        if !matches!(tag, "date" | "time" | "author-name" | "file-name") {
            continue;
        }
        let mut field = Field {
            fixed,
            label: n.text().unwrap_or_default().into(),
            tag: tag.into(),
            display: attr(n, "display").into(),
            auto: false,
            parts: vec![],
        };
        if matches!(tag, "date" | "time") {
            let Some(style) = formats.get(attr(n, "data-style-name")) else {
                continue;
            };
            field.auto = attr(*style, "automatic-order") == "true";
            for c in style.children().filter(|v| v.is_element()) {
                let name = c.tag_name().name();
                if !part(name) || field.parts.len() >= 32 {
                    field.parts.clear();
                    break;
                }
                field.parts.push((
                    name.into(),
                    attr(c, "style") == "long",
                    attr(c, "textual") == "true",
                    c.text().unwrap_or_default().into(),
                ));
            }
            if field.parts.is_empty() {
                continue;
            }
        }
        o.odp_fields.insert(index, field);
    }
}

impl Field {
    pub(super) fn write(&self, line: &str, key: &str, styles: &mut String) -> Option<String> {
        if line != self.label {
            return None;
        }
        let text = esc(line);
        let tag = self.tag.as_str();
        match tag {
            "author-name" => Some(format!(
                r#"<text:author-name text:fixed="{}">{text}</text:author-name>"#,
                self.fixed
            )),
            "file-name"
                if matches!(
                    self.display.as_str(),
                    "full" | "path" | "name" | "name-and-extension"
                ) =>
            {
                Some(format!(
                    r#"<text:file-name text:display="{}">{text}</text:file-name>"#,
                    self.display
                ))
            }
            "date" | "time" => {
                let mut body = String::new();
                for (name, long, textual, value) in &self.parts {
                    if !part(name) {
                        return None;
                    }
                    if name == "text" {
                        body += &format!("<number:text>{}</number:text>", esc(value));
                        continue;
                    }
                    let width = if *long { r#" number:style="long""# } else { "" };
                    let words = if *textual && name == "month" {
                        r#" number:textual="true""#
                    } else {
                        ""
                    };
                    body += &format!("<number:{name}{width}{words}/>");
                }
                let order = if tag == "date" && self.auto {
                    r#" number:automatic-order="true""#
                } else {
                    ""
                };
                *styles += &format!(
                    r#"<number:{tag}-style style:name="{key}"{order}>{body}</number:{tag}-style>"#,
                );
                Some(format!(
                    r#"<text:{tag} style:data-style-name="{key}">{text}</text:{tag}>"#
                ))
            }
            _ => None,
        }
    }
}
#[test]
fn edited_field_is_literal() {
    let xml=Document::parse(r#"<box><p><file-name display="path">path</file-name></p><p><author-name fixed="true">a</author-name></p></box>"#).unwrap();
    let mut o = Obj::default();
    read(xml.root(), &HashMap::new(), &mut o);
    assert_eq!(o.odp_fields.len(), 2);
    assert!(
        o.odp_fields[&1]
            .write("a", "K", &mut String::new())
            .unwrap()
            .contains(r#"fixed="true""#)
    );
    let f = &o.odp_fields[&0];
    assert!(
        f.write("path", "K", &mut String::new())
            .unwrap()
            .contains("text:file-name")
    );
    assert!(f.write("changed", "K", &mut String::new()).is_none());
}
