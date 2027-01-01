use super::*;

pub(super) fn properties(p: &Para) -> String {
    let keep = |flag| if flag { "always" } else { "auto" };
    let widow = if p.widow { 2 } else { 1 };
    let mut out = p.odt_edges.xml();
    if let Some(mode) = p.odt_direction {
        out += &format!(r#" style:writing-mode="{mode}""#);
    }
    out += &format!(
        r#" fo:line-height="{}%" fo:keep-with-next="{}" fo:keep-together="{}" fo:widows="{widow}" fo:orphans="{widow}">"#,
        p.line * 100.,
        keep(p.keep_next),
        keep(p.together)
    );
    if !p.tabs.is_empty() {
        out += "<style:tab-stops>";
        for pos in &p.tabs {
            out += &format!(r#"<style:tab-stop style:position="{pos}pt"/>"#);
        }
        out += "</style:tab-stops>";
    }
    out += "</style:paragraph-properties>";
    out
}

pub(super) fn section(s: &Section, i: usize, styles: &mut String, body: &mut String) {
    *styles += &format!(
        r#"<style:style style:name="S{i}" style:family="section"><style:section-properties><style:columns fo:column-count="{}" fo:column-gap="{}pt"/></style:section-properties></style:style>"#,
        s.columns, s.gap
    );
    *body += &format!(r#"<text:section text:name="Section{i}" text:style-name="S{i}">"#);
}

pub(super) fn toc(i: usize, title: &str, body: &mut String) {
    *body += &format!(
        r#"<text:table-of-content text:name="Contents{i}" text:protected="false"><text:table-of-content-source text:outline-level="9"><text:index-title-template>{}</text:index-title-template>"#,
        esc(title)
    );
    for level in 1..=9 {
        *body += &format!(
            r#"<text:table-of-content-entry-template text:outline-level="{level}" text:style-name="Standard"><text:index-entry-link-start/><text:index-entry-text/><text:index-entry-tab-stop style:type="right" style:leader-char="."/><text:index-entry-page-number/><text:index-entry-link-end/></text:table-of-content-entry-template>"#
        );
    }
    *body += &format!(
        r#"</text:table-of-content-source><text:index-body><text:index-title text:name="Title{i}">"#
    );
}

#[derive(Default)]
pub(super) struct Structure {
    previous: Option<roxmltree::NodeId>,
    toc: Option<roxmltree::NodeId>,
}
impl Structure {
    pub fn read(&mut self, n: Node, p: &mut Para, d: &Doc, styles: &Styles) {
        let index = n.ancestors().find(|a| a.has_tag_name("table-of-content"));
        if let Some(t) = index {
            p.role = if self.toc != Some(t.id())
                && n.ancestors().any(|a| a.has_tag_name("index-title"))
            {
                "toc".into()
            } else if self.toc == Some(t.id()) {
                "tocrow".into()
            } else {
                String::new()
            };
            if p.role == "toc" {
                self.toc = Some(t.id());
            }
            p.level = 0;
        }
        let section = n.ancestors().find(|a| a.has_tag_name("section"));
        let id = section.map(|x| x.id());
        if self.previous != id {
            self.previous = id;
            let mut s = d.initial.clone();
            s.continuous = !p.page;
            if let Some(cols) = section
                .and_then(|node| styles.get(attr(node, "style-name")))
                .and_then(|def| def.descendants().find(|v| v.has_tag_name("columns")))
            {
                s.columns = attr(cols, "column-count")
                    .parse::<usize>()
                    .unwrap_or(1)
                    .clamp(1, 12);
                s.gap = length(attr(cols, "column-gap"))
                    .unwrap_or(24.)
                    .clamp(0., 300.);
            }
            p.section = Some(Box::new(s));
        }
    }
}

#[test]
fn structure() {
    let mut d = Doc::default();
    d.replace(
        0..0,
        "Índice\nMétodo\t1\nMétodo\nPrimera columna\nConclusión",
        &Font::default(),
    );
    d.paras[0].role = "toc".into();
    d.paras[1].role = "tocrow".into();
    d.paras[2].level = 1;
    let p = &mut d.paras[3];
    p.section = Some(Box::new(Section {
        columns: 2,
        gap: 18.,
        continuous: true,
        ..Default::default()
    }));
    p.tabs = vec![36., 72.];
    p.line = 1.5;
    p.keep_next = true;
    p.together = true;
    p.widow = false;
    d.paras[4].section = Some(Box::default());
    let copy = exchange(&d, "structure.odt");
    assert_eq!(copy.text, d.text);
    assert_eq!(copy.paras[0].role, "toc");
    assert_eq!(copy.paras[1].role, "tocrow");
    assert_eq!(copy.section(3).columns, 2);
    assert_eq!(copy.section(4).columns, 1);
    assert!(copy.paras[4].page);
    let p = &copy.paras[3];
    assert_eq!(p.tabs, [36., 72.]);
    assert_eq!(p.line, 1.5);
    assert!(p.keep_next && p.together && !p.widow);
}
