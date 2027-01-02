use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Label {
    margin: f64,
    indent: f64,
    bullet: Option<char>,
    font: String,
    tab: Option<f64>,
    number: [String; 3],
    levels: u8,
    follow: &'static str,
}

pub(super) fn read(rule: Node, direct: Option<Node>, p: &mut Para) -> Option<Label> {
    let props = rule
        .descendants()
        .find(|v| v.has_tag_name("list-level-label-alignment"))?;
    let margin = length(attr(props, "margin-left"))?;
    let indent = length(attr(props, "text-indent"))?;
    // Direct paragraph overrides win over the list, then the named style.
    let override_value = |k| {
        direct
            .and_then(|d| {
                d.children()
                    .find(|v| v.has_tag_name("paragraph-properties"))
            })
            .and_then(|v| length(attr(v, k)))
    };
    p.indent = override_value("margin-left").unwrap_or(margin);
    p.first = override_value("text-indent").unwrap_or(indent);
    let font = rule
        .children()
        .find(|v| v.has_tag_name("text-properties"))
        .map(|v| match attr(v, "font-name") {
            "" => attr(v, "font-family"),
            name => name,
        })
        .unwrap_or_default();
    let follow = match attr(props, "label-followed-by") {
        "space" => "space",
        "nothing" => "nothing",
        _ => "listtab",
    };
    Some(Label {
        margin,
        indent,
        bullet: attr(rule, "bullet-char").chars().next(),
        font: font.chars().take(128).collect(),
        tab: length(attr(props, "list-tab-stop-position")),
        number: ["num-format", "num-prefix", "num-suffix"]
            .map(|key| attr(rule, key).chars().take(128).collect()),
        levels: attr(rule, "display-levels")
            .parse::<u8>()
            .unwrap_or(1)
            .clamp(1, 9),
        follow,
    })
}

pub(super) fn styles(doc: &Doc, styles: &mut String) {
    let mut groups = std::collections::BTreeMap::new();
    for p in &doc.paras {
        if let Some(label) = &p.odt_label
            && matches!(p.list, 1 | 2)
        {
            groups.entry((p.list, p.series)).or_insert([None; 9])[p.depth.min(8) as usize] =
                Some(label);
        }
    }
    for ((kind, series), levels) in groups {
        *styles += &format!(r#"<text:list-style style:name="Aligned{kind}_{series}">"#);
        for (i, entry) in levels.into_iter().enumerate() {
            let Some(label) = entry else { continue };
            let level = i + 1;
            let (tag, attrs) = if kind == 1 {
                (
                    "bullet",
                    format!(
                        r#"text:bullet-char="{}""#,
                        esc(&label.bullet.unwrap_or('•').to_string())
                    ),
                )
            } else {
                (
                    "number",
                    format!(
                        r#"style:num-format="{}" style:num-prefix="{}" style:num-suffix="{}" text:display-levels="{}""#,
                        esc(&label.number[0]),
                        esc(&label.number[1]),
                        esc(&label.number[2]),
                        usize::from(label.levels).min(level)
                    ),
                )
            };
            let tab = label
                .tab
                .map(|v| format!(r#" text:list-tab-stop-position="{v}pt""#))
                .unwrap_or_default();
            *styles += &format!(
                r#"<text:list-level-style-{tag} text:level="{level}" {attrs}><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="{}" fo:margin-left="{}pt" fo:text-indent="{}pt"{tab}/></style:list-level-properties>"#,
                label.follow, label.margin, label.indent
            );
            if kind == 1 && !label.font.is_empty() {
                *styles += &format!(
                    r#"<style:text-properties fo:font-family="{}"/>"#,
                    esc(&label.font)
                );
            }
            *styles += &format!("</text:list-level-style-{tag}>");
        }
        *styles += "</text:list-style>";
    }
}

#[test]
fn alignment_and_bullet_survive() {
    let mut doc = Doc::default();
    let p = &mut doc.paras[0];
    p.list = 1;
    p.first = -10.;
    p.indent = 32.;
    p.odt_label = Some(Label {
        levels: 1,
        number: Default::default(),
        margin: 25.,
        indent: -10.,
        bullet: Some('▪'),
        font: "Symbol".into(),
        tab: Some(25.),
        follow: "listtab",
    });
    let copy = exchange(&doc, "list-indent");
    assert_eq!(copy.paras[0].indent, 32.);
    assert_eq!(copy.paras[0].odt_label, doc.paras[0].odt_label);
}
