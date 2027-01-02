use super::*;

#[derive(Clone, Default)]
pub(crate) struct Page {
    master_name: String,
    fonts: [Option<(String, String)>; 2],
    lengths: Vec<(&'static str, String)>,
    landscape: bool,
    hide_header: bool,
    hide_footer: bool,
    bands: [Vec<(&'static str, String)>; 2],
    header: Option<String>,
    footer: Option<String>,
}

#[derive(Default)]
pub(super) struct Pages {
    masters: HashMap<String, Page>,
    tables: HashMap<String, String>,
}

fn length(raw: &str) -> bool {
    ["cm", "mm", "in", "pt", "pc"].iter().any(|u| {
        raw.strip_suffix(u).is_some_and(|n| {
            n.len() <= 24
                && n.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && n.parse::<f64>().is_ok_and(|f| f <= 10000.)
        })
    })
}
// Keep only plain text and live page fields, never raw input markup.
fn running_text(master: Node, tag: &str) -> Option<String> {
    let area = master.children().find(|n| n.has_tag_name(tag))?;
    let mut children = area.children().filter(Node::is_element);
    let para = children.next()?;
    if !para.has_tag_name("p") || children.next().is_some() {
        return None;
    }
    let mut result = String::new();
    for node in para.descendants().skip(1) {
        if node.is_text() {
            if node
                .parent()
                .is_some_and(|p| p.has_tag_name("span") || p.has_tag_name("p"))
            {
                result += &esc(node.text()?);
            }
        } else if node.is_element() {
            match node.tag_name().name() {
                "span" => (),
                "sheet-name" => result += "<text:sheet-name/>",
                "page-number" => result += "<text:page-number/>",
                "page-count" => result += "<text:page-count/>",
                _ => return None,
            }
        }
        if result.len() > 4096 {
            return None;
        }
    }
    Some(result)
}
impl Pages {
    pub(super) fn collect(&mut self, doc: &Document) {
        let fonts: HashMap<_, _> = doc
            .descendants()
            .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "text")
            .filter_map(|n| {
                let t = n.children().find(|c| c.has_tag_name("text-properties"))?;
                let name = match attr(t, "font-name") {
                    "" => attr(t, "font-family"),
                    name => name,
                };
                let size = attr(t, "font-size");
                (!name.is_empty() && name.len() <= 128 && length(size))
                    .then_some((attr(n, "name"), (name.to_owned(), size.to_owned())))
            })
            .collect();
        let layouts: HashMap<_, _> = doc
            .descendants()
            .filter(|n| n.has_tag_name("page-layout"))
            .filter_map(|n| {
                let prop = n
                    .children()
                    .find(|c| c.has_tag_name("page-layout-properties"))?;
                let lengths = [
                    "margin",
                    "margin-left",
                    "margin-right",
                    "margin-top",
                    "margin-bottom",
                    "page-width",
                    "page-height",
                ]
                .into_iter()
                .filter_map(|key| {
                    let v = attr(prop, key);
                    length(v).then(|| (key, v.to_owned()))
                })
                .collect();
                Some((
                    attr(n, "name"),
                    Page {
                        lengths,
                        bands: ["header-style", "footer-style"].map(|tag| {
                            let Some(props) =
                                n.children().find(|c| c.has_tag_name(tag)).and_then(|c| {
                                    c.children()
                                        .find(|p| p.has_tag_name("header-footer-properties"))
                                })
                            else {
                                return Vec::new();
                            };
                            [
                                "min-height",
                                "margin-top",
                                "margin-bottom",
                                "margin-left",
                                "margin-right",
                            ]
                            .into_iter()
                            .filter_map(|key| {
                                let raw = attr(props, key);
                                length(raw).then(|| (key, raw.to_owned()))
                            })
                            .collect()
                        }),
                        landscape: attr(prop, "print-orientation") == "landscape",
                        ..Default::default()
                    },
                ))
            })
            .collect();
        for n in doc.descendants().filter(Node::is_element) {
            if n.has_tag_name("master-page") {
                let mut page = layouts
                    .get(attr(n, "page-layout-name"))
                    .cloned()
                    .unwrap_or_default();
                let hidden = |kind: &str| {
                    n.children()
                        .any(|v| v.has_tag_name(kind) && attr(v, "display") == "false")
                };
                page.hide_header = hidden("header");
                page.hide_footer = hidden("footer");
                page.master_name = attr(n, "name").to_owned();
                page.fonts = ["header", "footer"].map(|tag| {
                    let area = n.children().find(|c| c.has_tag_name(tag))?;
                    let p = area.children().find(|c| c.has_tag_name("p"))?;
                    let first = p.first_element_child()?;
                    let name = attr(first, "style-name");
                    if !p
                        .children()
                        .all(|v| v.has_tag_name("span") && attr(v, "style-name") == name)
                    {
                        return None;
                    }
                    fonts.get(name).cloned()
                });
                page.header = running_text(n, "header");
                page.footer = running_text(n, "footer");
                if page.header.is_some()
                    || page.footer.is_some()
                    || page.hide_header
                    || page.hide_footer
                    || page.landscape
                    || !page.lengths.is_empty()
                {
                    self.masters.insert(attr(n, "name").into(), page);
                }
            } else if n.has_tag_name("style") && attr(n, "family") == "table" {
                self.tables
                    .insert(attr(n, "name").into(), attr(n, "master-page-name").into());
            }
        }
    }
    pub(super) fn page(&self, n: Node) -> Option<Page> {
        self.masters
            .get(self.tables.get(attr(n, "style-name"))?)
            .cloned()
    }
}
#[derive(Default)]
pub(super) struct Output {
    shared: HashMap<String, u32>,
    layouts: String,
    masters: String,
}
impl Output {
    pub(super) fn table(&mut self, s: u32, page: Option<&Page>, styles: &mut String) -> String {
        let Some(page) = page else {
            return String::new();
        };
        // Changing master page between sheets restarts numbering in Calc.
        if !page.master_name.is_empty() {
            if let Some(id) = self.shared.get(&page.master_name) {
                return format!(r#" table:style-name="Sheet{id}""#);
            }
            self.shared.insert(page.master_name.clone(), s);
        }
        let orientation = if page.landscape {
            "landscape"
        } else {
            "portrait"
        };
        self.layouts += &format!(
            r#"<style:page-layout style:name="Layout{s}"><style:page-layout-properties style:print-orientation="{orientation}""#
        );
        for (key, v) in &page.lengths {
            self.layouts += &format!(r#" fo:{key}="{v}""#);
        }
        self.layouts += "/>";
        for (tag, sizes) in ["header-style", "footer-style"].iter().zip(&page.bands) {
            if sizes.is_empty() {
                continue;
            }
            self.layouts += &format!("<style:{tag}><style:header-footer-properties");
            for (key, v) in sizes {
                self.layouts += &format!(r#" fo:{key}="{v}""#);
            }
            self.layouts += &format!("/></style:{tag}>");
        }
        self.layouts += "</style:page-layout>";
        self.masters += &format!(
            r#"<style:master-page style:name="Print{s}" style:page-layout-name="Layout{s}">"#
        );
        for (i, (tag, hidden, field, value)) in [
            ("header", page.hide_header, "sheet-name", &page.header),
            ("footer", page.hide_footer, "page-number", &page.footer),
        ]
        .into_iter()
        .enumerate()
        {
            self.masters += &if hidden {
                format!(r#"<style:{tag} style:display="false"/>"#)
            } else if let Some(value) = value {
                if let Some((name, size)) = &page.fonts[i] {
                    self.layouts += &format!(
                        r#"<style:style style:name="Band{s}_{i}" style:family="text"><style:text-properties fo:font-family="{}" fo:font-size="{size}"/></style:style>"#,
                        esc(name)
                    );
                    format!(
                        r#"<style:{tag}><text:p><text:span text:style-name="Band{s}_{i}">{value}</text:span></text:p></style:{tag}>"#
                    )
                } else {
                    format!("<style:{tag}><text:p>{value}</text:p></style:{tag}>")
                }
            } else {
                format!("<style:{tag}><text:p><text:{field}/></text:p></style:{tag}>")
            };
        }
        self.masters += "</style:master-page>";
        *styles += &format!(
            r#"<style:style style:name="Sheet{s}" style:family="table" style:master-page-name="Print{s}"/>"#
        );
        format!(r#" table:style-name="Sheet{s}""#)
    }
    pub(super) fn xml(self) -> String {
        if self.masters.is_empty() {
            return String::new();
        }
        format!(
            "<office:automatic-styles>{}</office:automatic-styles><office:master-styles>{}</office:master-styles>",
            self.layouts, self.masters
        )
    }
}

#[test]
fn separate_print_styles() {
    let mut pages = Pages::default();
    let xml=Document::parse(r#"<doc><page-layout name="L"><page-layout-properties margin-top="1in" print-orientation="landscape"/></page-layout><master-page name="M" page-layout-name="L"><header display="false"/></master-page><style family="table" name="T" master-page-name="M"/><table style-name="T"/><table/></doc>"#).unwrap();
    pages.collect(&xml);
    let mut sheets = xml.descendants().filter(|n| n.has_tag_name("table"));
    let p = pages.page(sheets.next().unwrap()).unwrap();
    assert!(p.hide_header && !p.hide_footer && p.landscape);
    assert_eq!(p.lengths, [("margin-top", "1in".to_owned())]);
    assert!(pages.page(sheets.next().unwrap()).is_none());
    assert!(!length("1in invalid"));
}

#[test]
fn localized_footer_keeps_live_page_numbers() {
    let doc=Document::parse("<master><footer><p><span>Страница &amp; </span><page-number>1</page-number> / <page-count>4</page-count></p></footer></master>").unwrap();
    assert_eq!(
        running_text(doc.root_element(), "footer").as_deref(),
        Some("Страница &amp; <text:page-number/> / <text:page-count/>")
    );
}

#[test]
fn sheets_share_print_style_for_continuous_numbering() {
    let mut output = Output::default();
    let mut styles = String::new();
    let page = Page {
        master_name: "Report".into(),
        ..Default::default()
    };
    let first = output.table(0, Some(&page), &mut styles);
    assert_eq!(output.table(1, Some(&page), &mut styles), first);
    assert_eq!(styles.matches("<style:style ").count(), 1);
    assert_eq!(output.xml().matches("<style:master-page ").count(), 1);
}

#[test]
fn generated_band_font_survives_reopen() {
    let doc = Document::parse(r#"<doc><style family="text" name="Band0_1"><text-properties font-family="Liberation Serif" font-size="12pt"/></style><master-page name="Print0"><footer><p><span style-name="Band0_1">Page <page-number/></span></p></footer></master-page><style family="table" name="Sheet0" master-page-name="Print0"/><table style-name="Sheet0"/></doc>"#).unwrap();
    let mut pages = Pages::default();
    pages.collect(&doc);
    let page = pages
        .page(doc.descendants().find(|n| n.has_tag_name("table")).unwrap())
        .unwrap();
    assert_eq!(
        page.fonts[1],
        Some(("Liberation Serif".into(), "12pt".into()))
    );
}
