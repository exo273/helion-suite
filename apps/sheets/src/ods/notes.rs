use super::*;

#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Note {
    geometry: [String; 6],
    horizontal: String,
    vertical: String,
    fill: String,
    padding: [String; 4],
}
const FRAME: [&str; 6] = [
    "svg:x",
    "svg:y",
    "svg:width",
    "svg:height",
    "draw:caption-point-x",
    "draw:caption-point-y",
];
const INNER: [&str; 4] = [
    "fo:padding-top",
    "fo:padding-right",
    "fo:padding-bottom",
    "fo:padding-left",
];

fn lengths<const N: usize>(n: Node, keys: [&str; N]) -> [String; N] {
    keys.map(|k| {
        let raw = attr(n, k.split_once(':').unwrap().1);
        let signed = k.ends_with('x') || k.ends_with('y');
        let val = if signed {
            raw.trim_start_matches('-')
        } else {
            raw
        };
        if raw.len() <= 24
            && !raw.starts_with("--")
            && (layout::points(val).is_some() || matches!(val, "0pt" | "0cm" | "0mm" | "0in"))
        {
            raw.into()
        } else {
            String::new()
        }
    })
}
impl Note {
    pub(super) fn read(a: Node, styles: &HashMap<&str, Node>) -> Self {
        let mut result = Self {
            geometry: lengths(a, FRAME),
            ..Self::default()
        };
        if let Some(g) = styles
            .get(attr(a, "style-name"))
            .and_then(|s| s.children().find(|n| n.has_tag_name("graphic-properties")))
        {
            result.padding = lengths(g, INNER);
            let v = attr(g, "textarea-vertical-align");
            if matches!(v, "middle" | "top" | "bottom") {
                result.vertical = v.into()
            }
            let c = attr(g, "fill-color");
            if attr(g, "fill") == "solid"
                && c.len() == 7
                && c.starts_with('#')
                && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                result.fill = c.into()
            }
        }
        let paragraph = a
            .children()
            .find(|n| n.has_tag_name("p"))
            .map_or("", |p| attr(p, "style-name"));
        for key in [paragraph, attr(a, "text-style-name")] {
            if let Some(p) = styles.get(key).and_then(|s| {
                s.children()
                    .find(|n| n.has_tag_name("paragraph-properties"))
            }) {
                let h = attr(p, "text-align");
                if matches!(h, "center" | "start" | "end" | "left" | "right" | "justify") {
                    result.horizontal = h.into();
                    break;
                }
            }
        }
        result
    }
    pub(super) fn write(&self, xml: &mut String, styles: &mut String, id: &str) {
        let mut frame = String::new();
        let mut props = String::new();
        for (out, keys) in [
            (&mut frame, FRAME.iter().zip(&self.geometry)),
            (&mut props, INNER.iter().zip(&self.padding)),
        ] {
            for (key, val) in keys {
                if !val.is_empty() {
                    *out += &format!(r#" {key}="{}""#, esc(val));
                }
            }
        }
        if !self.fill.is_empty() {
            props += &format!(r#" draw:fill="solid" draw:fill-color="{}""#, self.fill);
        }
        if !self.vertical.is_empty() {
            props += &format!(r#" draw:textarea-vertical-align="{}""#, self.vertical);
        }
        if !props.is_empty() {
            *styles += &format!(
                r#"<style:style style:name="G{id}" style:family="graphic"><style:graphic-properties{props}/></style:style>"#
            );
            frame += &format!(r#" draw:style-name="G{id}""#);
        }
        if !self.horizontal.is_empty() {
            *styles += &format!(
                r#"<style:style style:name="P{id}" style:family="paragraph"><style:paragraph-properties fo:text-align="{}"/></style:style>"#,
                self.horizontal
            );
            *xml = xml.replace("<text:p>", &format!(r#"<text:p text:style-name="P{id}">"#));
        }
        *xml = xml.replacen(
            "<office:annotation",
            &format!("<office:annotation{frame}"),
            1,
        );
    }
}
