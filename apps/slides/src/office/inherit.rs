use super::*;

// Master styles are family-scoped. Only inspect direct properties: a list
// nested inside graphic-properties may have its own font and size.
pub(super) type Named<'a> = HashMap<(&'a str, &'a str), N<'a>>;
pub(super) fn apply(n: N, styles: &Named, o: &mut Obj) {
    let family = if matches!(attr(n, "class"), "title" | "subtitle" | "outline") {
        "presentation"
    } else {
        "graphic"
    };
    let Some(&local) = styles.get(&(family, attr(n, "style-name"))) else {
        return;
    };
    let mut chain = vec![local];
    while let Some(&parent) =
        styles.get(&(family, attr(*chain.last().unwrap(), "parent-style-name")))
    {
        if chain.len() >= 32 || chain.contains(&parent) {
            break;
        }
        chain.push(parent);
    }
    if chain.len() == 1 && family != "presentation" {
        return;
    }
    if family == "presentation" {
        o.text_insets = Some([0.; 4]);
    }
    for style in chain.into_iter().rev() {
        for p in style.children().filter(Node::is_element) {
            match p.tag_name().name() {
                "text-properties" => {
                    let font = attr(p, "font-family").trim_matches(['\'', '"']);
                    if !font.is_empty() {
                        o.font = font.into()
                    }
                    let size = unit(attr(p, "font-size"));
                    if (1.0..=1500.).contains(&size) {
                        o.size = size
                    }
                    if !attr(p, "font-weight").is_empty() {
                        o.bold = attr(p, "font-weight") == "bold"
                    }
                    if !attr(p, "font-style").is_empty() {
                        o.italic = attr(p, "font-style") == "italic"
                    }
                    if attr(p, "use-window-font-color") == "true" {
                        o.ink = "#000000".into()
                    }
                    if !attr(p, "color").is_empty() {
                        o.ink = attr(p, "color").into()
                    }
                }
                "paragraph-properties" => {
                    o.align = match attr(p, "text-align") {
                        "center" => 1,
                        "right" | "end" => 2,
                        "left" | "start" => 0,
                        _ => o.align,
                    };
                }
                "graphic-properties" => {
                    o.text_vertical = match attr(p, "textarea-vertical-align") {
                        "middle" => 1,
                        "bottom" => 2,
                        "top" => 0,
                        _ => o.text_vertical,
                    };
                    if matches!(
                        attr(p, "textarea-horizontal-align"),
                        "center" | "right" | "left"
                    ) {
                        o.odp_frame_align = true;
                    }
                    o.align = match attr(p, "textarea-horizontal-align") {
                        "center" => 1,
                        "right" => 2,
                        "left" => 0,
                        _ => o.align,
                    };
                }
                _ => (),
            }
        }
    }
}

#[test]
fn family_and_local_overrides() {
    let doc=parse(r#"<root><style family="presentation" name="base"><graphic-properties textarea-vertical-align="middle"><text-properties font-size="9pt"/></graphic-properties><text-properties font-size="32pt" font-family="Liberation Sans"/></style><style family="graphic" name="base"/><style family="presentation" name="child" parent-style-name="base"><graphic-properties textarea-horizontal-align="right"/></style><frame class="title" style-name="child"/></root>"#).unwrap();
    let styles = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| ((attr(n, "family"), attr(n, "name")), n))
        .collect();
    let mut o = Obj::default();
    apply(find(doc.root(), "frame").unwrap(), &styles, &mut o);
    assert!(lists::graphic(&o).contains(r#"draw:textarea-horizontal-align="right""#));
    assert_eq!((o.align, o.text_vertical), (2, 1));
    assert_eq!(o.size, unit("32pt"));
    assert_eq!(o.font, "Liberation Sans");
}
