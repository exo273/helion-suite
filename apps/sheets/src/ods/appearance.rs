use super::*;

// Rebuild known properties. Never embed an imported subtree or external reference.
#[derive(Clone, Default)]
pub(super) struct Appearance {
    defs: String,
    attrs: HashMap<String, String>,
}
impl Appearance {
    pub fn read(doc: &Document, root: Node) -> Self {
        let mut out = Self::default();
        let mut names = HashMap::new();
        for s in doc
            .descendants()
            .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "chart")
            .take(512)
        {
            let key = format!("Ch{}", names.len());
            let mut body = String::new();
            for p in s.children().filter(Node::is_element) {
                let tag = p.tag_name().name();
                let mut props = String::new();
                for a in p.attributes() {
                    let k = a.name();
                    let prefix = match (tag, k) {
                        ("graphic-properties", "stroke" | "fill" | "fill-color" | "opacity") => {
                            "draw"
                        }
                        ("graphic-properties", "stroke-color" | "stroke-width") => "svg",
                        (
                            "text-properties",
                            "font-size" | "color" | "font-weight" | "font-style",
                        ) => "fo",
                        (
                            "chart-properties",
                            "auto-position"
                            | "auto-size"
                            | "include-hidden-cells"
                            | "treat-empty-cells"
                            | "right-angled-axes"
                            | "display-label"
                            | "logarithmic"
                            | "reverse-direction"
                            | "axis-position"
                            | "stacked"
                            | "percentage"
                            | "vertical"
                            | "series-source"
                            | "gap-width"
                            | "overlap"
                            | "minimum"
                            | "maximum"
                            | "interval-major"
                            | "symbol-type",
                        ) => "chart",
                        ("chart-properties", "line-break") => "text",
                        _ => continue,
                    };
                    if a.value().len() <= 64 {
                        props += &format!(r#" {prefix}:{k}="{}""#, esc(a.value()));
                    }
                }
                if !props.is_empty() {
                    body += &format!("<style:{tag}{props}/>");
                }
            }
            out.defs += &format!(
                r#"<style:style style:family="chart" style:name="{key}">{body}</style:style>"#
            );
            names.insert(attr(s, "name"), key);
        }
        let secondary = root
            .descendants()
            .filter(|n| n.has_tag_name("axis") && attr(*n, "dimension") == "y")
            .nth(1);
        let mut series = 0;
        for n in root.descendants().filter(Node::is_element) {
            let role = match n.tag_name().name() {
                "chart" | "legend" | "wall" | "floor" | "plot-area" | "title" => {
                    n.tag_name().name().to_string()
                }
                "axis" if Some(n) == secondary => "axis2y".into(),
                "axis" => format!("axis{}", attr(n, "dimension")),
                "grid" if attr(n, "class") == "major" => {
                    if n.parent() == secondary {
                        "grid2y".into()
                    } else {
                        format!("grid{}", attr(n.parent().unwrap(), "dimension"))
                    }
                }
                "series" => {
                    series += 1;
                    format!("s{series}")
                }
                _ => continue,
            };
            let mut v = names
                .get(attr(n, "style-name"))
                .map(|key| format!(r#" chart:style-name="{key}""#))
                .unwrap_or_default();
            if role == "legend"
                && matches!(attr(n, "legend-expansion"), "wide" | "high" | "balanced")
            {
                v += &format!(
                    r#" style:legend-expansion="{}""#,
                    attr(n, "legend-expansion")
                );
            }
            out.attrs.insert(role, v);
        }
        out
    }
    pub fn attrs(&self, key: &str) -> &str {
        self.attrs.get(key).map_or("", String::as_str)
    }
    pub fn extra(&self, key: &str, tag: &str, props: &str) -> String {
        self.attrs
            .get(key)
            .map(|v| format!("<chart:{tag}{v}{props}/>"))
            .unwrap_or_default()
    }
    pub fn definitions(&self) -> &str {
        &self.defs
    }
}
