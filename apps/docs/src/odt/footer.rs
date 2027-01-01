use super::*;

// Only keep an imported table while its plain-text representation is unchanged.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Footer {
    pub text: String,
    pub body: String,
    pub styles: String,
    pub layout: String,
}

pub(super) fn read(shared: &Document, master: Node, n: Node, value: &str) -> Option<Footer> {
    if !n.children().any(|x| x.has_tag_name("table")) || n.descendants().take(4097).count() > 4096 {
        return None;
    }
    let mut out = Footer {
        text: value.into(),
        ..Default::default()
    };
    let mut styles = HashMap::new();
    let default_border = shared
        .descendants()
        .find(|n| n.has_tag_name("default-style") && attr(*n, "family") == "table")
        .and_then(|s| s.children().find(|n| n.has_tag_name("table-properties")))
        .map_or("", |p| attr(p, "border-model"));
    for s in shared.descendants().filter(|n| n.has_tag_name("style")) {
        let family = attr(s, "family");
        if !matches!(
            family,
            "table" | "table-cell" | "table-column" | "table-row"
        ) {
            continue;
        }
        let key = format!("FooterTable{}", styles.len());
        let tag = format!("{family}-properties");
        let p = s.children().find(|x| x.has_tag_name(tag.as_str()))?;
        let mut props = String::new();
        if family == "table" {
            let model = match attr(p, "border-model") {
                "" => default_border,
                v => v,
            };
            if matches!(model, "collapsing" | "separating") {
                props += &format!(r#" table:border-model="{model}""#);
            }
        }
        for a in p.attributes() {
            let k = a.name();
            let prefix = match (family, k) {
                ("table", "width" | "rel-width" | "align")
                | ("table-column", "column-width" | "rel-column-width")
                | ("table-row", "row-height" | "min-row-height")
                | ("table-cell", "vertical-align") => "style",
                (
                    "table-cell",
                    "padding" | "padding-left" | "padding-right" | "padding-top" | "padding-bottom"
                    | "border" | "border-left" | "border-right" | "border-top" | "border-bottom"
                    | "background-color",
                ) => "fo",
                _ => continue,
            };
            let prefix = if k == "align" { "table" } else { prefix };
            props += &format!(r#" {prefix}:{k}="{}""#, esc(a.value()));
        }
        out.styles += &format!(
            r#"<style:style style:name="{key}" style:family="{family}"><style:{tag}{props}/></style:style>"#
        );
        styles.insert((family, attr(s, "name")), key);
    }
    let mut tables = 0;
    let mut todo: Vec<_> = n.children().rev().map(|x| (x, true)).collect();
    while let Some((x, start)) = todo.pop() {
        if start && x.is_element() {
            todo.push((x, false));
            todo.extend(x.children().rev().map(|v| (v, true)));
        }
        if x.is_text() {
            if start && x.parent().is_some_and(|p| p.has_tag_name("p")) {
                out.body += &text(x.text()?);
            }
            continue;
        }
        let tag = x.tag_name().name();
        let prefix = match tag {
            "p" => "text",
            "table" | "table-row" | "table-column" | "table-cell" => "table",
            _ => return None,
        };
        if !start {
            out.body += &format!("</{prefix}:{tag}>");
            continue;
        }
        out.body += &format!("<{prefix}:{tag}");
        if tag == "table" {
            tables += 1;
            out.body += &format!(r#" table:name="FooterGrid{tables}""#);
        }
        if let Some(key) = styles.get(&(tag, attr(x, "style-name"))) {
            out.body += &format!(r#" table:style-name="{key}""#);
        }
        if [
            "number-rows-repeated",
            "number-columns-repeated",
            "number-columns-spanned",
            "number-rows-spanned",
        ]
        .iter()
        .any(|k| !attr(x, k).is_empty())
        {
            return None;
        }
        out.body += ">";
    }
    if let Some(p) = shared
        .descendants()
        .find(|x| {
            x.has_tag_name("page-layout") && attr(*x, "name") == attr(master, "page-layout-name")
        })
        .and_then(|x| x.children().find(|v| v.has_tag_name("footer-style")))
        .and_then(|x| {
            x.children()
                .find(|v| v.has_tag_name("header-footer-properties"))
        })
    {
        let mut props = String::new();
        for k in [
            "min-height",
            "margin-left",
            "margin-right",
            "margin-top",
            "margin-bottom",
        ] {
            if !attr(p, k).is_empty() {
                props += &format!(r#" fo:{k}="{}""#, esc(attr(p, k)));
            }
        }
        out.layout = format!(
            r#"<style:footer-style><style:header-footer-properties{props}/></style:footer-style>"#
        );
    }
    Some(out)
}

#[test]
fn footer_replaced_on_edit() {
    let mut d = Doc::default();
    d.initial.normal.footer = "A".into();
    d.odt_footer=Some(Footer{ text:"A".into(),body:"<table:table><table:table-row><table:table-cell><table:table><table:table-row><table:table-cell><text:p>A</text:p></table:table-cell></table:table-row></table:table><text:p/></table:table-cell></table:table-row></table:table>".into(),..Default::default()});
    let mut copy = exchange(&d, "footer-table");
    assert_eq!(
        copy.odt_footer
            .as_ref()
            .unwrap()
            .body
            .matches("<table:table ")
            .count(),
        2
    );
    copy.initial.normal.footer = "Edited".into();
    let changed = exchange(&copy, "footer-edit");
    assert!(changed.odt_footer.is_none());
    assert_eq!(changed.initial.normal.footer, "Edited");
}
