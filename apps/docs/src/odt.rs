mod bands;
mod edges;
pub(crate) use edges::Edges;
pub(crate) mod calc;
mod cells;
mod changes;
mod fields;
pub(crate) mod floating;
pub(crate) mod footer;
mod freeform;
pub(crate) mod geometry;
mod hybrid;
pub(crate) mod labels;
pub(crate) mod masters;
mod structure;
pub(crate) mod textbox;
mod tile;
use super::*;
use crate::odf::*;
use roxmltree::{Document, Node};
use std::collections::HashMap;
pub const WARNING: &str = "ODT conserva texto, formato básico, tablas e imágenes. Revisa listas, secciones, objetos y revisiones. Conserva una copia DOCX.";

#[cfg(test)]
fn paper_styles(section: &Section, language: &str) -> String {
    document_styles(
        section,
        language,
        None,
        None,
        &[],
        &Doc::default(),
        &mut Vec::new(),
    )
}
fn document_styles<'a>(
    section: &Section,
    language: &str,
    tabs: Option<f64>,
    kerning: Option<bool>,
    levels: &[OutlineLevel],
    doc: &'a Doc,
    pics: &mut Vec<(String, &'a [u8])>,
) -> String {
    let table_defaults = if doc.writer_collapsed_borders {
        r#"<style:default-style style:family="table"><style:table-properties table:border-model="collapsing"/></style:default-style>"#
    } else {
        ""
    };
    let mut outline = String::new();
    if doc
        .paras
        .iter()
        .any(|p| p.odt_box_frame.is_some() || !p.odt_decorations.is_empty())
    {
        // Writer applies the frame border and writing direction through this parent.
        outline += r#"<style:style style:name="Frame" style:family="graphic"/>"#;
    }
    if !doc.page_images.is_empty() {
        // Writer otherwise applies its implicit graphic style and frame spacing.
        outline += r#"<style:style style:name="Graphics" style:family="graphic"><style:graphic-properties text:anchor-type="paragraph" style:wrap="dynamic" style:number-wrapped-paragraphs="no-limit" style:wrap-contour="false" style:vertical-pos="top" style:vertical-rel="paragraph" style:horizontal-pos="center" style:horizontal-rel="paragraph"/></style:style>"#;
    }
    if !levels.is_empty() {
        outline.push_str(r#"<text:outline-style style:name="Outline">"#);
        for l in levels {
            let properties = if l.newline {
                r#"<style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="nothing"/></style:list-level-properties>"#
            } else {
                r#"<style:list-level-properties text:min-label-width="18pt"/>"#
            };
            outline += &format!(
                r#"<text:outline-level-style text:level="{}" style:num-format="{}" style:num-prefix="{}" style:num-suffix="{}" text:start-value="{}" text:display-levels="{}">{properties}</text:outline-level-style>"#,
                l.level,
                l.kind,
                esc(&l.prefix),
                // A character reference survives XML attribute normalization.
                esc(&l.suffix) + if l.newline { "&#10;" } else { "" },
                l.start,
                l.display
            );
        }
        outline.push_str("</text:outline-style>");
    }
    let tabs = tabs
        .map(|v| format!(r#"<style:paragraph-properties style:tab-stop-distance="{v}pt"/>"#))
        .unwrap_or_default();
    let kern = kerning
        .map(|v| format!(r#" style:letter-kerning="{v}""#))
        .unwrap_or_default();
    let (lang, region) = language.split_once('-').unwrap_or((language, "none"));
    let lang = esc(lang);
    let region = esc(region);
    let p = &section.paper;
    let mut bands = String::new();
    let footer = doc.odt_footer.as_ref().filter(|f| {
        f.text == section.normal.footer && !section.normal.number && doc.odt_backgrounds.is_empty()
    });
    let footer_styles = footer.map_or("", |f| f.styles.as_str());
    let footer_layout = footer.map_or("", |f| f.layout.as_str());
    for (name, value) in [
        ("header", &section.normal.header),
        ("footer", &section.normal.footer),
    ] {
        let numbered = name == "footer" && section.normal.number;
        if name == "footer"
            && let Some(f) = footer
        {
            bands += &format!("<style:footer>{}</style:footer>", f.body);
            continue;
        }
        if value.is_empty() && !numbered {
            continue;
        }
        bands += &format!("<style:{name}><text:p>{}", text(value));
        if numbered {
            if !value.is_empty() {
                bands += "<text:tab/>";
            }
            bands += r#"<text:page-number text:select-page="current">1</text:page-number>"#;
        }
        bands += &format!("</text:p></style:{name}>");
    }
    let [l, t, r, b] = p.margins;
    let (w, h) = (p.w, p.h);
    let layout_xml = if doc.odt_backgrounds.is_empty() {
        format!(
            r#"<style:page-layout style:name="Layout"><style:page-layout-properties fo:page-width="{w}pt" fo:page-height="{h}pt" fo:margin-left="{l}pt" fo:margin-right="{r}pt" fo:margin-top="{t}pt" fo:margin-bottom="{b}pt"/>{footer_layout}</style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Standard" style:page-layout-name="Layout">{bands}</style:master-page>"#
        )
    } else {
        let page = format!(
            r#"fo:page-width="{w}pt" fo:page-height="{h}pt" fo:margin-left="{l}pt" fo:margin-right="{r}pt" fo:margin-top="{t}pt" fo:margin-bottom="{b}pt""#
        );
        let (layouts, masters, defs) = masters::write(doc, pics, &page, &bands);
        outline += &defs;
        format!(r#"{layouts}</office:automatic-styles><office:master-styles>{masters}"#)
    };
    textbox::write_paints(doc, &mut outline, pics);
    format!(
        r#"<office:document-styles xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"><office:styles>{table_defaults}<style:default-style style:family="paragraph">{tabs}<style:text-properties{kern} fo:language="{lang}" fo:country="{region}"/></style:default-style><style:style style:name="Standard" style:family="paragraph"/>{outline}</office:styles><office:automatic-styles>{footer_styles}{layout_xml}</office:master-styles></office:document-styles>"#
    )
}
fn font_style(f: &Font, inherited: bool) -> String {
    let mut s = format!(
        r##"<style:text-properties fo:font-family="{}" fo:font-size="{}pt" fo:color="#{}""##,
        esc(&f.family),
        f.size,
        format_args!("{:06x}", f.ink)
    );
    if let Some((angle, fixed)) = f.odt_rotation {
        let scale = if fixed { "fixed" } else { "line-height" };
        s +=
            &format!(r#" style:text-rotation-angle="{angle}" style:text-rotation-scale="{scale}""#);
    }
    let edges = f.odt_edges.xml();
    if !edges.is_empty() && (inherited || !f.odt_edges.neutral()) {
        s += r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;
        s += &edges;
    }
    if f.bold {
        s += r#" fo:font-weight="bold""#
    }
    if f.italic {
        s += r#" fo:font-style="italic""#
    }
    if f.underline {
        s += r#" style:text-underline-style="solid""#
    }
    if f.strike {
        s += r#" style:text-line-through-style="solid""#
    }
    if let Some(color) = f.mark {
        s += &format!(" fo:background-color=\"#{color:06x}\"")
    }
    s + "/>"
}
// Each open list has a current item. A nested list belongs inside that item.
#[derive(Default)]
struct Lists {
    open: Vec<(u8, u32)>,
    last: HashMap<u32, usize>,
}
impl Lists {
    fn advance(&mut self, body: &mut String, para: Option<&Para>, index: usize) {
        let item = para.filter(|p| p.table.is_none() && matches!(p.list, 1 | 2));
        let level = item.map_or(0, |p| usize::from(p.depth.min(8)) + 1);
        while self.open.len() > level {
            body.push_str("</text:list-item></text:list>");
            self.open.pop();
        }
        let Some(p) = item else {
            return;
        };
        let key = (p.list, p.series);
        if self.open.len() == level {
            if self.open.last() == Some(&key) {
                body.push_str("</text:list-item><text:list-item>");
                return;
            }
            body.push_str("</text:list-item></text:list>");
            self.open.pop();
        }
        while self.open.len() < level {
            let name = if p.odt_label.is_some() {
                format!("Aligned{}_{}", p.list, p.series)
            } else {
                format!("L{}", p.list)
            };
            body.push_str(&format!(r#"<text:list text:style-name="{name}""#));
            if self.open.is_empty() && p.list == 2 {
                body.push_str(&format!(r#" xml:id="list{index}""#));
                if let Some(previous) = self.last.insert(p.series, index) {
                    body.push_str(&format!(r#" text:continue-list="list{previous}""#));
                }
            }
            body.push_str("><text:list-item>");
            self.open.push(key);
        }
    }
}
pub fn encode(doc: &Doc) -> Result<Vec<u8>> {
    encode_mode(doc, helion_core::styles::strict_odf())
}
pub(crate) fn hybrid(doc: &Doc) -> Result<Vec<u8>> {
    encode_mode(doc, true)
}
fn encode_mode(doc: &Doc, strict: bool) -> Result<Vec<u8>> {
    let refreshed = textbox::refresh_formulas(doc);
    let doc = refreshed.as_ref();
    let mut styles = String::new();
    let mut body = String::new();
    let mut marks = changes::Marks::new(doc, &mut body, &mut styles)?;
    let mut lists = Lists::default();
    labels::styles(doc, &mut styles);
    for kind in [1, 2] {
        if !doc.paras.iter().any(|p| p.list == kind) {
            continue;
        }
        styles += &format!(r#"<text:list-style style:name="L{kind}">"#);
        for level in 1..=9 {
            if kind == 1 {
                let bullet = ["•", "◦", "▪"][(level - 1) % 3];
                styles += &format!(
                    r#"<text:list-level-style-bullet text:level="{level}" text:bullet-char="{bullet}"/>"#
                );
            } else {
                styles += &format!(
                    r#"<text:list-level-style-number text:level="{level}" style:num-format="1" text:display-levels="{level}" style:num-suffix="."/>"#
                );
            }
        }
        styles += "</text:list-style>";
    }
    let mut pics = vec![];
    floating::write_pages(
        &doc.page_images,
        &doc.initial.paper,
        &mut body,
        &mut styles,
        &mut pics,
    );
    let settings;
    if doc.writer_legacy_spacing || doc.writer_hide_changes {
        let mut items = String::new();
        if doc.writer_legacy_spacing {
            items += &format!(
                r#"<config:config-item config:type="boolean" config:name="UseFormerLineSpacing">true</config:config-item><config:config-item config:type="boolean" config:name="AddExternalLeading">false</config:config-item><config:config-item config:type="boolean" config:name="AddParaSpacingToTableCells">{}</config:config-item>"#,
                doc.writer_cell_spacing
            );
        }
        let view = if doc.writer_hide_changes {
            r#"<config:config-item-set config:name="ooo:view-settings"><config:config-item config:type="boolean" config:name="ShowRedlineChanges">false</config:config-item></config:config-item-set>"#
        } else {
            ""
        };
        let config = if items.is_empty() {
            String::new()
        } else {
            format!(
                r#"<config:config-item-set config:name="ooo:configuration-settings">{items}</config:config-item-set>"#
            )
        };
        settings = SETTINGS.replace("{items}", &config).replace("{view}", view);
        pics.push(("settings.xml".to_owned(), settings.as_bytes()));
    }
    let mut fonts = HashMap::new();
    let mut paper = &doc.initial.paper;
    let mut section_open = false;
    let mut toc_open = false;
    let mut start = 0;
    let mut wrapper = None;
    for (i, line) in doc.text.split('\n').enumerate() {
        let p = doc.paras.get(i).ok_or("ODT · paragraph")?;
        let section = p
            .section
            .as_deref()
            .or_else(|| (i == 0 && doc.initial.columns > 1).then_some(&doc.initial))
            .filter(|_| p.table.is_none() || doc.table_start(i));
        if toc_open && (p.role != "tocrow" || section.is_some() || p.table.is_some()) {
            lists.advance(&mut body, None, i);
            body += "</text:index-body></text:table-of-content>";
            toc_open = false;
        }
        if let Some(sec) = section {
            paper = &sec.paper;
            lists.advance(&mut body, None, i);
            if section_open {
                body += "</text:section>";
            }
            structure::section(sec, i, &mut styles, &mut body);
            section_open = true;
        }
        if wrapper.is_none()
            && let Some(group) = &p.odt_container
            && (i == 0
                || doc.paras[i - 1]
                    .odt_container
                    .as_ref()
                    .is_none_or(|c| c.id != group.id))
        {
            let end = i + doc.paras[i..]
                .iter()
                .take_while(|v| v.odt_container.as_ref().is_some_and(|c| c.id == group.id))
                .count()
                - 1;
            // After edits, fall back to regular blocks rather than cutting through a table or section.
            if !toc_open
                && (p.table.is_none() || doc.table_start(i))
                && (doc.paras[end].table.is_none() || doc.table_end(end))
                && doc.paras[i..=end]
                    .iter()
                    .all(|v| v.section.is_none() && v.list == 0 && v.role != "toc")
            {
                lists.advance(&mut body, None, i);
                wrapper = Some((body.len(), end));
            }
        }
        let title = p.role == "toc" && p.table.is_none() && p.list == 0;
        if title {
            lists.advance(&mut body, None, i);
            structure::toc(i, line, &mut body);
            toc_open = true;
        }
        lists.advance(&mut body, Some(p), i);
        let align = ["start", "center", "end", "justify"]
            .get(p.align as usize)
            .unwrap_or(&"start");
        let master = p
            .odt_master
            .filter(|&id| id < doc.odt_backgrounds.len())
            .map(|id| format!(r#" style:master-page-name="{}""#, masters::name(id)))
            .unwrap_or_default();
        let br = if p.page || (i > 0 && section.is_some_and(|s| !s.continuous)) {
            r#" fo:break-before="page""#
        } else {
            ""
        };
        styles += &format!(
            r#"<style:style style:name="P{i}"{master} style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:text-align="{align}" fo:margin-left="{}pt" fo:margin-top="{}pt" fo:margin-bottom="{}pt" fo:text-indent="{}pt"{br}{}{}</style:style>"#,
            p.indent,
            p.before,
            p.after,
            p.first,
            structure::properties(p),
            // Empty paragraphs have no text run to carry their line metrics.
            if line.is_empty()
                || p.odt_label.is_some()
                || p.odt_decorations.iter().any(|b| b.inline)
            {
                font_style(&p.font, false)
            } else {
                String::new()
            }
        );
        let table = p.table.is_some();
        if table {
            if doc.table_start(i) {
                let row = p
                    .table
                    .as_ref()
                    .unwrap()
                    .normalized(line.split('\t').count());
                if let Some(xml) = cells::table_open(&row, i, br, &mut styles) {
                    body += &xml;
                } else {
                    let table_style = if !br.is_empty() {
                        styles += &format!(
                            r#"<style:style style:name="TableBreak{i}" style:family="table"><style:table-properties fo:break-before="page"/></style:style>"#
                        );
                        format!(r#" table:style-name="TableBreak{i}""#)
                    } else {
                        String::new()
                    };
                    body += &format!(
                        r#"<table:table table:name="Table{i}"{table_style}><table:table-column table:number-columns-repeated="{}"/>"#,
                        p.table
                            .as_ref()
                            .unwrap()
                            .normalized(line.split('\t').count())
                            .cells
                            .iter()
                            .map(|c| c.span)
                            .sum::<usize>()
                    )
                }
            }
            if doc.table_start(i) && p.table.as_ref().is_some_and(|r| r.repeat) {
                body += "<table:table-header-rows>";
            }
            if let Some(row) = p
                .table
                .as_ref()
                .filter(|r| r.height > 0. && r.height.is_finite())
            {
                styles += &format!(
                    r#"<style:style style:name="Row{i}" style:family="table-row"><style:table-row-properties style:min-row-height="{}pt"/></style:style>"#,
                    row.height
                );
                body += &format!(r#"<table:table-row table:style-name="Row{i}">"#);
            } else {
                body += "<table:table-row>"
            }
        }
        let mut pos = start;
        for (j, cell) in line.split(if table { '\t' } else { '\0' }).enumerate() {
            let span = p
                .table
                .as_ref()
                .and_then(|r| r.cells.get(j))
                .map_or(1, |c| c.span);
            if table {
                let style = p
                    .table
                    .as_ref()
                    .and_then(|r| r.cells.get(j))
                    .and_then(|c| c.odt_box.as_ref())
                    .map(|v| cells::write(v, &mut styles, i, j))
                    .unwrap_or_default();
                let merge = if span > 1 {
                    format!(r#" table:number-columns-spanned="{span}""#)
                } else {
                    String::new()
                };
                let values = p
                    .table
                    .as_ref()
                    .and_then(|row| row.cells.get(j))
                    .and_then(|v| v.numeric.as_ref())
                    .map(|v| v.xml(cell))
                    .unwrap_or_else(|| r#" office:value-type="string""#.into());
                body += &format!("<table:table-cell{style}{merge}{values}>");
                if let Some(n) = p
                    .table
                    .as_ref()
                    .and_then(|r| r.cells.get(j))
                    .and_then(|c| c.numeric.as_ref())
                {
                    body += &n.hint();
                }
            }
            let tag = if p.level > 0 { "h" } else { "p" };
            let level = if tag == "h" {
                format!(" text:outline-level=\"{}\"", p.level)
            } else {
                String::new()
            };
            let mut key = format!("P{i}");
            if let Some(indent) = p
                .table
                .as_ref()
                .and_then(|r| r.cells.get(j))
                .and_then(|c| c.odt_box.as_ref())
                .and_then(|b| b.indent)
            {
                let parent = key;
                key = format!("CP{i}_{j}");
                styles += &format!(
                    r#"<style:style style:name="{key}" style:family="paragraph" style:parent-style-name="{parent}"><style:paragraph-properties fo:margin-left="{indent}pt"/></style:style>"#
                );
            }
            if let Some(cell) = p
                .table
                .as_ref()
                .and_then(|r| r.cells.get(j))
                .and_then(|c| c.odt_box.as_ref())
                && cell.writing_mode == Some("bt-lr")
            {
                // Move the inline indent onto the bottom edge, in Writer twips.
                // The rotated baseline also shifts by two twips.
                let bottom = (cell.indent.unwrap_or(p.indent).max(0.) * 20.).round() / 20. + 0.1;
                let parent = key;
                key = format!("BottomUp{i}_{j}");
                styles += &format!(
                    r#"<style:style style:name="{key}" style:display-name="Helion rotated {key}" style:family="paragraph" style:parent-style-name="{parent}"><style:paragraph-properties fo:margin-left="-0.1pt" fo:margin-bottom="{bottom}pt"/></style:style>"#
                );
            }
            body += &format!("<text:{tag} text:style-name=\"{key}\"{level}>");
            if j == 0 {
                for (k, frame) in p.odt_decorations.iter().enumerate() {
                    frame.open(
                        paper.w,
                        paper.h,
                        &format!("{i}_{k}"),
                        &mut body,
                        &mut styles,
                    );
                    body += "</text:p></draw:text-box></draw:frame>";
                }
                for (k, shape) in p.odt_shapes.iter().enumerate() {
                    geometry::write(
                        shape,
                        paper,
                        &format!("Shape{i}_{k}"),
                        &mut body,
                        &mut styles,
                    );
                }
                for pic in &p.floating {
                    floating::write(pic, &mut body, &mut styles, &mut pics);
                }
            }
            let frame = p
                .odt_box_frame
                .as_ref()
                .filter(|b| !table && (!b.leading || b.boundary(cell).is_some()))
                .map(|b| b.with_edits(cell));
            let frame = frame.as_deref();
            let boundary = frame
                .filter(|b| b.leading)
                .and_then(|b| b.boundary(cell))
                .map(|n| pos + n);
            if let Some(frame) = frame {
                frame.open(paper.w, paper.h, &i.to_string(), &mut body, &mut styles);
            }
            let marked = pos == start && !p.bookmark.is_empty();
            if marked {
                body += &format!(r#"<text:bookmark-start text:name="{}"/>"#, esc(&p.bookmark));
            }
            let end = pos + cell.len();
            let mut last_block = 0;
            let inner_end = boundary.unwrap_or(end);
            let mut sections = vec![];
            let mut from = pos;
            if frame.is_some_and(|b| !b.blocks.is_empty()) {
                for (at, _) in doc.text[pos..inner_end].match_indices('\u{2029}') {
                    sections.push(from..pos + at);
                    from = pos + at + 3;
                }
            }
            sections.push(from..inner_end);
            if let Some(at) = boundary {
                sections.push(at + 3..end);
            }
            for (k, section) in sections.into_iter().enumerate() {
                if k > 0
                    && let Some(b) = frame
                {
                    marks.emit(&mut body, section.start - 3);
                    body += &b.end_tag(k - 1, boundary.is_some_and(|at| section.start > at));
                    if boundary.is_some_and(|at| section.start > at) {
                        body += "</draw:text-box></draw:frame>";
                    } else {
                        body += &b.start_tag(&i.to_string(), k, &mut styles);
                        last_block = k;
                    }
                }
                for (range, f) in doc.runs(section) {
                    marks.emit(&mut body, range.start);
                    if let Some(field) = fields::write(f, &doc.text[range.clone()], range.start) {
                        body += &field;
                        continue;
                    }
                    let style = font_style(f, !p.font.odt_edges.neutral());
                    let next = fonts.len();
                    let num = fonts.entry(style).or_insert(next);
                    if let Some(url) = &f.link {
                        body +=
                            &format!(r#"<text:a xlink:type="simple" xlink:href="{}">"#, esc(url));
                    }
                    body += &format!("<text:span text:style-name=\"T{num}\">");
                    let mut at = range.start;
                    for (offset, pic) in doc.images.range(range.clone()) {
                        marks.chunk(&mut body, doc, at, *offset);
                        marks.emit(&mut body, *offset);
                        let mut vector = String::new();
                        if let Some(svg) = &pic.odt_svg
                            && pic.crop == [0; 4]
                        {
                            let path = format!("Pictures/image{}.svg", pics.len());
                            vector = format!(
                                r#"<draw:image xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
                            );
                            pics.push((path, svg.as_ref()));
                        }
                        let file = format!("Pictures/image{}.png", pics.len());
                        body += &format!(
                            r#"<draw:frame text:anchor-type="as-char" svg:width="{}pt" svg:height="{}pt">{vector}<draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
                            pic.w, pic.h
                        );
                        pics.push((file, pic.png.as_slice()));
                        at = offset + '\u{fffc}'.len_utf8();
                    }
                    marks.chunk(&mut body, doc, at, range.end);
                    body += "</text:span>";
                    if f.link.is_some() {
                        body += "</text:a>";
                    }
                }
            }
            marks.emit(&mut body, pos + cell.len());
            if marked {
                body += &format!(r#"<text:bookmark-end text:name="{}"/>"#, esc(&p.bookmark));
            }
            if let Some(b) = frame
                && boundary.is_none()
            {
                body += &b.end_tag(last_block, true);
                body += "</draw:text-box></draw:frame>";
            }
            body += &format!("</text:{tag}>");
            if table {
                body += "</table:table-cell>";
                for _ in 1..span {
                    body += "<table:covered-table-cell/>";
                }
            }
            pos += cell.len() + 1;
        }
        if table {
            body += "</table:table-row>";
            if doc.table_start(i) && p.table.as_ref().is_some_and(|r| r.repeat) {
                body += "</table:table-header-rows>";
            }
            if doc.table_end(i) {
                body += "</table:table>"
            }
        }
        if title {
            body += "</text:index-title>";
        }
        if let Some((offset, end)) = wrapper
            && i == end
        {
            if let Some(group) = &p.odt_container {
                group.wrap(&mut body, offset, paper, i, &mut styles);
            }
            wrapper = None;
        }
        start += line.len() + 1;
    }
    lists.advance(&mut body, None, 0);
    if toc_open {
        body += "</text:index-body></text:table-of-content>";
    }
    if section_open {
        body += "</text:section>";
    }
    for (style, n) in fonts {
        styles +=
            &format!(r#"<style:style style:name="T{n}" style:family="text">{style}</style:style>"#)
    }
    let xml = content("text", &styles, &body);
    package(
        "text",
        if strict {
            hybrid::convert(&xml)?
        } else {
            hybrid::convert_mode(&xml, false)?
        },
        &document_styles(
            &doc.initial,
            &doc.language,
            doc.writer_tabs,
            doc.writer_kerning,
            &doc.outline,
            doc,
            &mut pics,
        ),
        &pics,
    )
}
fn writing_mode(n: Node) -> Option<&'static str> {
    if let Some(style) = n.parent_element()
        && matches!(
            n.tag_name().name(),
            "graphic-properties" | "table-cell-properties"
        )
        && attr(style, "display-name").strip_prefix("Helion bottom-up ")
            == Some(attr(style, "name"))
        && attr(n, "writing-mode").is_empty()
    {
        return Some("bt-lr");
    }
    let extended = n.attribute((
        "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0",
        "writing-mode",
    ));
    let standard = n.attribute((
        "urn:oasis:names:tc:opendocument:xmlns:style:1.0",
        "writing-mode",
    ));
    ["bt-lr", "tb-rl90"]
        .into_iter()
        .find(|m| Some(*m) == extended)
        .or_else(|| {
            [
                "lr-tb", "rl-tb", "tb-rl", "tb-lr", "lr", "rl", "tb", "page", "bt-lr", "tb-rl90",
            ]
            .into_iter()
            .find(|m| *m == standard.unwrap_or_else(|| attr(n, "writing-mode")))
        })
}
fn length(s: &str) -> Option<f64> {
    for (unit, factor) in [
        ("pt", 1.),
        ("in", 72.),
        ("cm", pt(10.)),
        ("mm", pt(1.)),
        ("pc", 12.),
        ("px", 0.75),
    ] {
        if let Some(n) = s.strip_suffix(unit) {
            return n
                .parse::<f64>()
                .ok()
                .map(|v| v * factor)
                .filter(|v| v.is_finite() && v.abs() < 10000.);
        }
    }
    None
}
struct Styles<'a> {
    named: HashMap<&'a str, Node<'a, 'a>>,
    faces: HashMap<&'a str, &'a str>,
}
impl<'a> Styles<'a> {
    fn get(&self, name: &str) -> Option<&Node<'a, 'a>> {
        self.named.get(name)
    }
}
fn apply(styles: &Styles, name: &str, p: &mut Para, depth: usize) -> bool {
    if depth > 12 {
        return false;
    }
    let Some(n) = styles.get(name) else {
        return false;
    };
    let after = apply(styles, attr(*n, "parent-style-name"), p, depth + 1);
    // Only the generated layout adapter changes axes. Its parent retains the editable indent.
    if name.starts_with("BottomUp")
        && attr(*n, "display-name").strip_prefix("Helion rotated ") == Some(name)
    {
        return after;
    }
    properties(styles, *n, p, after)
}
fn properties(styles: &Styles, n: Node, p: &mut Para, mut after: bool) -> bool {
    for prop in n.children().filter(Node::is_element) {
        if let Some(stops) = prop.children().find(|x| x.has_tag_name("tab-stops")) {
            p.tabs = stops
                .children()
                .filter_map(|x| length(attr(x, "position")))
                .take(128)
                .collect();
        }
        if prop.has_tag_name("paragraph-properties") {
            if let Some(mode) = writing_mode(prop)
                && !matches!(mode, "bt-lr" | "tb-rl90")
            {
                p.odt_direction = Some(mode);
            }
            p.odt_edges.merge(prop);
        } else if prop.has_tag_name("text-properties") {
            // The container already owns this rotation in Helion's layout.
            if attr(n, "name") == "HelionBottomUp90"
                && attr(prop, "text-rotation-angle") == "90"
                && attr(prop, "text-rotation-scale") == "line-height"
            {
                continue;
            }
            let raw = attr(prop, "text-rotation-angle").trim();
            let (value, factor) = [
                ("deg", 1.),
                ("grad", 0.9),
                ("rad", 180. / std::f64::consts::PI),
            ]
            .into_iter()
            .find_map(|(suffix, factor)| raw.strip_suffix(suffix).map(|v| (v, factor)))
            .unwrap_or((raw, 1.));
            if let Ok(angle) = value.parse::<f64>()
                && (angle * factor).is_finite()
            {
                p.font.odt_rotation = Some((
                    (angle * factor).rem_euclid(360.),
                    p.font.odt_rotation.is_some_and(|v| v.1),
                ));
            }
            if let Some(rotation) = &mut p.font.odt_rotation
                && let scale @ ("fixed" | "line-height") = attr(prop, "text-rotation-scale")
            {
                rotation.1 = scale == "fixed";
            }
            p.font.odt_edges.merge(prop);
        }
        let f = &mut p.font;
        for a in prop.attributes() {
            let v = a.value();
            match a.name() {
                "font-weight" => f.bold = v == "bold",
                "font-style" => f.italic = v == "italic",
                "text-underline-style" => f.underline = v != "none",
                "text-line-through-style" => f.strike = v != "none",
                "font-family" | "font-name" => {
                    let face = if a.name() == "font-name" {
                        styles.faces.get(v).copied().unwrap_or(v)
                    } else {
                        v
                    };
                    f.family = face.trim_matches(['\'', '"']).to_owned()
                }
                "font-size" => {
                    if let Some(s) = length(v).or_else(|| {
                        v.strip_suffix('%')?
                            .parse::<f64>()
                            .ok()
                            .filter(|n| n.is_finite() && *n > 0.)
                            .map(|n| f.size * n / 100.)
                    }) {
                        f.size = s.clamp(4., 300.)
                    }
                }
                "color" => {
                    if let Ok(c) = u32::from_str_radix(v.trim_start_matches('#'), 16) {
                        f.ink = c
                    }
                }
                "background-color" => {
                    f.mark = u32::from_str_radix(v.trim_start_matches('#'), 16).ok()
                }
                "text-align" => {
                    p.align = match v {
                        "center" => 1,
                        "end" | "right" => 2,
                        "justify" => 3,
                        _ => 0,
                    }
                }
                "line-height" => {
                    if v == "normal" {
                        p.line = 1.;
                    } else if let Some(n) = v
                        .strip_suffix('%')
                        .and_then(|x| x.parse::<f64>().ok())
                        .filter(|n| n.is_finite())
                    {
                        p.line = (n / 100.).clamp(0.5, 10.);
                    }
                }
                "keep-with-next" => p.keep_next = v == "always",
                "keep-together" => p.together = v == "always",
                "widows" => p.widow = v != "1",
                "break-after" => after = v == "page",
                "break-before" => p.page = v == "page",
                "margin-left" => p.indent = length(v).unwrap_or_default(),
                "text-indent" => p.first = length(v).unwrap_or_default(),
                "margin-top" => p.before = length(v).unwrap_or_default(),
                "margin-bottom" => p.after = length(v).unwrap_or_default(),
                _ => (),
            }
        }
    }
    after
}
fn inline(
    n: Node,
    d: &mut Doc,
    p: &Para,
    z: &mut Archive,
    styles: &Styles,
    reader: &mut changes::Reader,
    depth: usize,
) -> Result<()> {
    if depth > 64 {
        return Err("ODT · nesting".into());
    }
    let has_frame = n.children().any(|v| v.has_tag_name("frame"));
    for x in n.children() {
        if d.text.len() > 4_000_000 {
            return Err("ODT · 4 MB".into());
        }
        let f = &p.font;
        if x.is_text() {
            if x.text()
                .is_some_and(|t| t.contains('\n') && t.trim().is_empty())
                && has_frame
            {
                if x.prev_sibling()
                    .is_some_and(|v| v.has_tag_name("frame") && attr(v, "anchor-type") == "as-char")
                    && x.next_sibling().is_some_and(|v| v.has_tag_name("change"))
                {
                    d.append(" ", f);
                }
                continue;
            }
            d.append(&x.text().unwrap_or("").replace(['\n', '\r', '\t'], " "), f);
            continue;
        }
        match x.tag_name().name() {
            "s" => {
                let count = attr(x, "c").parse::<usize>().unwrap_or(1);
                if count > 100000 {
                    return Err("ODT · text:c".into());
                }
                d.append(&" ".repeat(count), f)
            }
            "tab" => d.append(if p.table.is_some() { "\x0b" } else { "\t" }, f),
            "line-break" => d.append("\u{2028}", f),
            "custom-shape" if geometry::read(x, styles, &d.initial.paper, "").is_some() => (),
            "frame" => {
                if let Some(pic) = x.children().find(|c| c.has_tag_name("image")) {
                    let path = attr(pic, "href").trim_start_matches("./");
                    if z.index_for_name(path).is_some() {
                        let data = part(z, path)?;
                        let mut im = word::image(&data, 500.)?;
                        if path.to_ascii_lowercase().ends_with(".svg") {
                            im.odt_svg = floating::basic_svg(&data);
                        }
                        im.w = length(attr(x, "width")).unwrap_or(im.w).clamp(1., 2000.);
                        im.h = length(attr(x, "height")).unwrap_or(im.h).clamp(1., 2000.);
                        d.images.insert(d.text.len(), im);
                        d.append("\u{fffc}", f)
                    } else {
                        d.append("[Image]", f)
                    }
                } else if let Some(box_node) = x.children().find(|c| c.has_tag_name("text-box"))
                    && (p.odt_box_frame.is_some()
                        || !box_node.descendants().any(|v| v.has_tag_name("frame")))
                {
                    // Keep the contents editable, with standalone frame layout on the paragraph.
                    let start = d.text.len();
                    if !d.text.is_empty() && !d.text.ends_with(['\n', '\t', '\u{2028}']) {
                        d.append("\u{2028}", f);
                    }
                    let multi = p
                        .odt_box_frame
                        .as_ref()
                        .is_some_and(|b| !b.blocks.is_empty());
                    let sep = if multi { "\u{2029}" } else { "\u{2028}" };
                    let paragraphs: Vec<_> = if multi {
                        textbox::lines(box_node, styles)
                            .ok_or("ODT · frame structure")?
                            .into_iter()
                            .map(|(line, _)| line)
                            .collect()
                    } else {
                        box_node
                            .children()
                            .filter(|v| v.has_tag_name("p") || v.has_tag_name("h"))
                            .collect()
                    };
                    for (i, line) in paragraphs.into_iter().enumerate() {
                        if i > 0 {
                            d.append(sep, f);
                        }
                        let mut inner = p.clone();
                        if p.odt_box_frame
                            .as_ref()
                            .is_some_and(|b| b.leading || !b.blocks.is_empty())
                        {
                            apply(styles, attr(line, "style-name"), &mut inner, 0);
                        }
                        inline(line, d, &inner, z, styles, reader, depth + 1)?;
                    }
                    if p.odt_box_frame.as_ref().is_none_or(|b| b.leading)
                        && (multi || d.text.len() > start)
                        && x.next_siblings()
                            .skip(1)
                            .any(|n| n.is_element() || n.is_text())
                    {
                        d.append(sep, f);
                    }
                }
            }
            "note" | "bookmark-ref" | "reference-ref" => fields::read(x, d, f)?,
            "annotation" | "annotation-end" | "change-start" | "change-end" | "change" => {
                reader.mark(x, d, f)?
            }
            "bookmark" | "soft-page-break" => (),
            _ => {
                let mut span = p.clone();
                apply(styles, attr(x, "style-name"), &mut span, 0);
                if x.has_tag_name("a") && !attr(x, "href").is_empty() {
                    span.font.link = Some(attr(x, "href").to_string());
                }
                inline(x, d, &span, z, styles, reader, depth + 1)?
            }
        }
    }
    Ok(())
}
fn risks(source: &Document) -> Vec<&'static str> {
    let mut found = std::collections::BTreeSet::new();
    for node in source.descendants().filter(Node::is_element) {
        match node.tag_name().name() {
            "note" => found.insert("Notas al pie y finales"),
            "bookmark" | "bookmark-start" => found.insert("Marcadores"),
            "annotation" => found.insert("Comentarios"),
            "changed-region" | "change-start" => found.insert("Control de cambios"),
            _ => continue,
        };
    }
    found.into_iter().map(tr).collect()
}
#[test]
fn import_risks_are_specific_and_unique() {
    let doc =
        Document::parse("<doc><note/><bookmark/><annotation/><annotation/><change-start/></doc>")
            .unwrap();
    assert_eq!(risks(&doc).len(), 4);
    assert!(risks(&Document::parse("<doc><p/></doc>").unwrap()).is_empty());
}
// Serialize only Writer line and table spacing settings. Other settings can contain
// user-specific paths and printer data and must not be copied wholesale.
const SETTINGS: &str = r#"<office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" xmlns:ooo="http://openoffice.org/2004/office" office:version="1.3"><office:settings>{view}{items}</office:settings></office:document-settings>"#;

fn legacy_spacing(bytes: &[u8]) -> bool {
    let Some(settings) = std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| Document::parse(s).ok())
    else {
        return false;
    };
    let enabled = |key: &str, value: &str| {
        settings.descendants().any(|n| {
            n.has_tag_name("config-item") && attr(n, "name") == key && n.text() == Some(value)
        })
    };
    enabled("UseFormerLineSpacing", "true") && enabled("AddExternalLeading", "false")
}
#[test]
fn writer_metrics_only_when_requested() {
    let settings=SETTINGS.replace("{view}","").replace("{items}",r#"<config:config-item config:type="boolean" config:name="UseFormerLineSpacing">true</config:config-item><config:config-item config:type="boolean" config:name="AddExternalLeading">false</config:config-item>"#);
    assert!(legacy_spacing(settings.as_bytes()));
    assert!(!legacy_spacing(
        settings.replace(">false<", ">true<").as_bytes()
    ));
}

pub fn open(path: &Path) -> Result<Doc> {
    let bytes = fs::read(path).map_err(err)?;
    let (mut z, xml) = unpack(&bytes, "text")?;
    let xml = hybrid::unbox(xml)?;
    let source = Document::parse(&xml).map_err(err)?;
    let defs = if z.index_for_name("styles.xml").is_some() {
        String::from_utf8(part(&mut z, "styles.xml")?).map_err(err)?
    } else {
        "<styles/>".into()
    };
    let shared = Document::parse(&defs).map_err(err)?;
    let mut floating_budget = 32 * 1024 * 1024;
    let mut d = Doc::default();
    d.writer_collapsed_borders = shared.descendants().any(|n| {
        n.has_tag_name("default-style")
            && attr(n, "family") == "table"
            && n.children().any(|v| {
                v.has_tag_name("table-properties") && attr(v, "border-model") == "collapsing"
            })
    });
    let backgrounds = masters::read(&shared, &mut z, &mut floating_budget)?;
    let master_ids: HashMap<_, _> = backgrounds
        .iter()
        .enumerate()
        .map(|(i, (name, _))| (name.clone(), i))
        .collect();
    d.odt_backgrounds = backgrounds.into_iter().map(|(_, v)| v).collect();
    if z.index_for_name("settings.xml").is_some() {
        let raw = part(&mut z, "settings.xml")?;
        d.writer_legacy_spacing = legacy_spacing(&raw);
        d.writer_hide_changes = std::str::from_utf8(&raw)
            .ok()
            .and_then(|xml| Document::parse(xml).ok())
            .is_some_and(|settings| {
                settings.descendants().any(|n| {
                    n.has_tag_name("config-item")
                        && attr(n, "name") == "ShowRedlineChanges"
                        && n.text() == Some("false")
                })
            });
        if d.writer_legacy_spacing {
            d.writer_cell_spacing = std::str::from_utf8(&raw)
                .ok()
                .and_then(|s| Document::parse(s).ok())
                .is_some_and(|settings| {
                    settings.descendants().any(|n| {
                        n.has_tag_name("config-item")
                            && attr(n, "name") == "AddParaSpacingToTableCells"
                            && n.text() == Some("true")
                    })
                });
        }
    }
    d.paras.clear();
    if let Some(props) = shared
        .descendants()
        .find(|n| n.has_tag_name("default-style") && attr(*n, "family") == "paragraph")
        .and_then(|n| n.children().find(|n| n.has_tag_name("text-properties")))
    {
        let lang = attr(props, "language");
        let region = attr(props, "country");
        if (2..=3).contains(&lang.len()) && lang.bytes().all(|b| b.is_ascii_alphabetic()) {
            d.language = if region.len() == 2 && region.bytes().all(|b| b.is_ascii_alphabetic()) {
                format!("{lang}-{region}")
            } else {
                lang.to_owned()
            };
        }
    }
    if let Some(n) = shared
        .descendants()
        .filter(|x| x.has_tag_name("page-layout-properties"))
        .find(|x| {
            length(attr(*x, "page-width")).is_some()
                || length(attr(*x, "page-height")).is_some()
                || x.attributes().any(|a| a.name().starts_with("margin"))
        })
    {
        let mut p = Paper::default();
        p.w = length(attr(n, "page-width")).unwrap_or(p.w);
        p.h = length(attr(n, "page-height")).unwrap_or(p.h);
        for (j, key) in ["margin-left", "margin-top", "margin-right", "margin-bottom"]
            .iter()
            .enumerate()
        {
            p.margins[j] = length(attr(n, key))
                .or_else(|| length(attr(n, "margin")))
                .unwrap_or(72.);
        }
        if p.valid() {
            d.initial.paper = p
        }
    }
    if let Some(master) = shared.descendants().find(|x| x.has_tag_name("master-page")) {
        for node in master.children().filter(Node::is_element) {
            let target = match node.tag_name().name() {
                "header" => &mut d.initial.normal.header,
                "footer" => &mut d.initial.normal.footer,
                _ => continue,
            };
            for x in node.descendants() {
                if x.has_tag_name("page-number") {
                    d.initial.normal.number = true;
                } else if x.has_tag_name("s") {
                    target.push_str(
                        &" ".repeat(attr(x, "c").parse::<usize>().unwrap_or(1).min(1024)),
                    );
                } else if (x.has_tag_name("line-break") || x.has_tag_name("p"))
                    && !target.is_empty()
                {
                    target.push(' ');
                } else if x.is_text()
                    && x.ancestors().any(|a| a.has_tag_name("p"))
                    && !x.ancestors().any(|a| a.has_tag_name("page-number"))
                {
                    target.push_str(x.text().unwrap_or(""));
                }
                if target.len() > 65536 {
                    return Err("ODT · header/footer".into());
                }
            }
            if node.has_tag_name("footer") {
                d.odt_footer = footer::read(&shared, master, node, target);
            }
        }
    }
    d.outline = OutlineLevel::read(&shared);
    let nodes = || shared.descendants().chain(source.descendants());
    let named = nodes()
        .filter(|n| n.has_tag_name("list-style"))
        .chain(nodes().filter(|n| n.has_tag_name("style")))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let faces = shared
        .descendants()
        .chain(source.descendants())
        .filter(|n| n.has_tag_name("font-face") && !attr(*n, "font-family").is_empty())
        .map(|n| (attr(n, "name"), attr(n, "font-family")))
        .collect();
    let styles = Styles { named, faces };
    let paints = textbox::definitions(&shared, &source);
    let mut base = Para {
        line: 1.,
        after: 0.,
        font: Font {
            ink: 0,
            ..Default::default()
        },
        ..Default::default()
    };
    // Apply the document default once, before named styles and inline spans.
    for n in shared
        .descendants()
        .chain(source.descendants())
        .filter(|n| n.has_tag_name("default-style") && attr(*n, "family") == "paragraph")
    {
        for prop in n.children().filter(Node::is_element) {
            if let Some(distance) = length(attr(prop, "tab-stop-distance")).filter(|v| *v > 0.) {
                d.writer_tabs = Some(distance);
            }
            if let Ok(kern) = attr(prop, "letter-kerning").parse::<bool>() {
                d.writer_kerning = Some(kern);
            }
        }
        properties(&styles, n, &mut base, false);
    }
    let list_styles: HashMap<_, _> = shared
        .descendants()
        .chain(source.descendants())
        .filter(|n| n.has_tag_name("list-style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut series = HashMap::new();
    let mut previous = HashMap::new();
    let mut list_ids = HashMap::new();
    for list in source.descendants().filter(|n| {
        n.has_tag_name("list") && !n.ancestors().skip(1).any(|x| x.has_tag_name("list"))
    }) {
        let style = attr(list, "style-name");
        let id = series
            .get(attr(list, "continue-list"))
            .copied()
            .or_else(|| {
                if attr(list, "continue-numbering") == "true" {
                    previous.get(style).copied()
                } else {
                    None
                }
            })
            .unwrap_or(list.range().start as u32);
        previous.insert(style, id);
        list_ids.insert(list.id(), id);
        if !attr(list, "id").is_empty() {
            series.insert(attr(list, "id"), id);
        }
    }
    let root = source
        .descendants()
        .find(|n| n.has_tag_name("body"))
        .and_then(|n| n.children().find(|x| x.has_tag_name("text")))
        .ok_or("ODT · office:text")?;
    d.page_images = floating::page_images(root, &mut z, &styles, &mut floating_budget)?;
    let mut reader = changes::Reader::new(root, &mut d, &styles)?;
    let mut structure = structure::Structure::default();
    let default_fill = shared
        .descendants()
        .find(|n| n.has_tag_name("default-style") && attr(*n, "family") == "graphic")
        .and_then(|n| n.children().find(|p| p.has_tag_name("graphic-properties")))
        .map_or("", |p| attr(p, "fill-color"));
    let mut containers = std::collections::HashMap::new();
    let mut pending_break = false;
    for n in root
        .descendants()
        .filter(|n| n.has_tag_name("p") || n.has_tag_name("h") || n.has_tag_name("table-row"))
    {
        // A standalone text shape containing a table cannot be represented
        // as an inline run. Import its blocks once, in document order.
        if n.has_tag_name("p") && n.children().any(block_shape) {
            continue;
        }
        if n.ancestors().skip(1).any(|a| {
            if block_shape(a) {
                return false;
            }
            matches!(
                a.tag_name().name(),
                "table-row"
                    | "annotation"
                    | "note"
                    | "tracked-changes"
                    | "frame"
                    | "custom-shape"
                    | "rect"
                    | "ellipse"
            )
        }) {
            continue;
        }
        let repeat = if n.has_tag_name("table-row") {
            attr(n, "number-rows-repeated")
                .parse::<usize>()
                .unwrap_or(1)
        } else {
            1
        };
        if repeat == 0 || repeat > 50000 - d.paras.len() {
            return Err("ODT · 50000".into());
        }
        // These objects carry payloads outside the visible text budget.
        let embedded = |x: Node| {
            matches!(
                x.tag_name().name(),
                "image" | "annotation" | "note" | "bookmark-ref" | "reference-ref" | "custom-shape"
            )
        };
        if repeat > 1 && n.descendants().any(embedded) {
            return Err("ODT · repeated objects".into());
        }
        for copy in 0..repeat {
            let mut p = base.clone();
            if let Some(mark) = n.descendants().find(|x| {
                matches!(
                    x.tag_name().name(),
                    "bookmark" | "bookmark-start" | "reference-mark" | "reference-mark-start"
                )
            }) {
                p.bookmark = attr(mark, "name").to_owned();
            }
            let after = apply(&styles, attr(n, "style-name"), &mut p, 0);
            // Writer applies a master-page break on direct use of the named
            // style, but not on every child inheriting its formatting.
            let direct_master = styles
                .get(attr(n, "style-name"))
                .is_some_and(|style| !attr(*style, "master-page-name").is_empty());
            if direct_master && copy == 0 {
                p.odt_master = styles
                    .get(attr(n, "style-name"))
                    .and_then(|s| master_ids.get(attr(*s, "master-page-name")))
                    .copied();
            }
            let table_master = n.has_tag_name("table-row")
                && n.prev_sibling_element().is_none_or(|v| {
                    v.has_tag_name("table-column") || v.has_tag_name("table-columns")
                })
                && n.parent_element()
                    .filter(|t| t.has_tag_name("table"))
                    .and_then(|t| styles.get(attr(t, "style-name")))
                    .is_some_and(|s| !attr(*s, "master-page-name").is_empty());
            p.page |= pending_break
                || (copy == 0 && !d.paras.is_empty() && (direct_master || table_master));
            pending_break = after;
            if let Some(item) = n.parent_element().filter(|x| x.has_tag_name("list-item"))
                && n.prev_sibling_element().is_none()
                && let Some(list) = item.parent_element().filter(|x| x.has_tag_name("list"))
            {
                let ancestors: Vec<_> = list
                    .ancestors()
                    .filter(|x| x.has_tag_name("list"))
                    .collect();
                p.depth = (ancestors.len() - 1).min(8) as u8;
                let outer = *ancestors.last().unwrap();
                p.series = list_ids.get(&outer.id()).copied().unwrap_or_default();
                let style = ancestors
                    .iter()
                    .find_map(|x| list_styles.get(attr(*x, "style-name")));
                let rule = style.and_then(|s| {
                    s.children()
                        .find(|x| attr(*x, "level").parse::<u8>() == Ok(p.depth + 1))
                        .or_else(|| s.first_element_child())
                });
                p.list = if rule.is_some_and(|x| x.has_tag_name("list-level-style-number")) {
                    2
                } else {
                    1
                };
                if let Some(rule) = rule {
                    p.odt_label =
                        labels::read(rule, styles.get(attr(n, "style-name")).copied(), &mut p);
                }
            }
            p.level = attr(n, "outline-level").parse::<u8>().unwrap_or(0).min(9);
            structure.read(n, &mut p, &d, &styles);
            if !d.paras.is_empty() {
                d.append("\n", &p.font)
            }
            if n.has_tag_name("table-row") {
                let mut count = 0;
                let mut cells = vec![];
                p.table = Some(Default::default());
                if let Some(first) = n
                    .children()
                    .find(|c| c.has_tag_name("table-cell"))
                    .and_then(|c| c.children().find(|v| v.has_tag_name("p")))
                {
                    apply(&styles, attr(first, "style-name"), &mut p, 0);
                }
                // Empty table rows use their text span to set the line metrics.
                // With no glyphs the tab separators carry the font on re-export.
                if !n
                    .descendants()
                    .any(|v| v.is_text() && !v.text().unwrap_or_default().trim().is_empty())
                    && let Some(span) = n
                        .descendants()
                        .find(|v| v.has_tag_name("span") && !v.has_children())
                {
                    let mut metrics = p.clone();
                    apply(&styles, attr(span, "style-name"), &mut metrics, 0);
                    p.font = metrics.font;
                }
                let mut covered = 0;
                let mut physical = 0;
                for cell in n.children().filter(|v| {
                    v.has_tag_name("table-cell") || v.has_tag_name("covered-table-cell")
                }) {
                    let copies = attr(cell, "number-columns-repeated")
                        .parse::<usize>()
                        .unwrap_or(1);
                    if copies > 1 && cell.descendants().any(embedded) {
                        return Err("ODT · repeated objects".into());
                    }
                    if copies == 0 || copies > 512 - count {
                        return Err("ODT · table".into());
                    }
                    let span = attr(cell, "number-columns-spanned")
                        .parse::<usize>()
                        .unwrap_or(1);
                    if !(1..=512).contains(&span) {
                        return Err("ODT · column span".into());
                    }
                    let odt_box = cells::read(cell, &styles);
                    let numeric = calc::Numeric::read(cell).map(std::sync::Arc::new);
                    for _ in 0..copies {
                        if covered > 0
                            && cell.has_tag_name("covered-table-cell")
                            && !cell.children().any(|v| v.is_element())
                        {
                            covered -= 1;
                            continue;
                        }
                        physical += span;
                        if physical > 512 {
                            return Err("ODT · table width".into());
                        }
                        covered = span - 1;
                        cells.push(table::GridCell {
                            span,
                            odt_box: odt_box.clone(),
                            numeric: numeric.clone(),
                            ..Default::default()
                        });
                        if count > 0 {
                            d.append("\t", &p.font)
                        }
                        for (j, para) in cell
                            .children()
                            .filter(|v| v.has_tag_name("p") || v.has_tag_name("h"))
                            .enumerate()
                        {
                            if j > 0 {
                                d.append("\u{2029}", &p.font)
                            }
                            let mut cell_para = base.clone();
                            apply(&styles, attr(para, "style-name"), &mut cell_para, 0);
                            if j == 0
                                && (cell_para.indent - p.indent).abs() > 0.001
                                && let Some(b) = cells.last_mut().and_then(|c| c.odt_box.as_mut())
                            {
                                b.indent = Some(cell_para.indent);
                            }
                            inline(para, &mut d, &cell_para, &mut z, &styles, &mut reader, 0)?;
                        }
                        count += 1;
                    }
                }
                let (odt_left, widths) = cells::columns(n, &styles, physical)
                    .map(|(l, w)| (Some(l), w))
                    .unwrap_or_default();
                p.table = Some(
                    table::GridRow {
                        odt_left,
                        widths,
                        cells,
                        height: styles
                            .get(attr(n, "style-name"))
                            .and_then(|s| {
                                s.children()
                                    .find(|c| c.has_tag_name("table-row-properties"))
                            })
                            .and_then(|pr| length(attr(pr, "min-row-height")))
                            .filter(|h| h.is_finite() && *h > 0. && *h <= 10000.)
                            .unwrap_or_default(),
                        repeat: n
                            .parent_element()
                            .is_some_and(|v| v.has_tag_name("table-header-rows")),
                        start: copy == 0
                            && n.prev_sibling_element().is_none_or(|x| {
                                !x.has_tag_name("table-row") && !x.has_tag_name("table-header-rows")
                            }),
                        ..Default::default()
                    }
                    .normalized(count.max(1)),
                )
            } else {
                textbox::collect(n, &mut p, &styles, &paints, &mut z, &mut floating_budget)?;
                p.odt_shapes.clear();
                // Writer puts the bitmap origin on loext:graphic-properties.
                // A single empty line has a stable area for an ODF background rectangle.
                if n.has_tag_name("p")
                    && !n
                        .descendants()
                        .any(|x| x.is_text() && !x.text().unwrap_or_default().trim().is_empty())
                    && let Some(prop) = styles.get(attr(n, "style-name")).and_then(|node| {
                        node.children()
                            .find(|v| v.has_tag_name("graphic-properties"))
                    })
                    && let Some(tile) =
                        tile::Tile::read(prop, &paints, &mut z, &mut floating_budget)?
                {
                    let paper = &d.initial.paper;
                    let w = paper.w - paper.margins[0] - paper.margins[2];
                    if w > 0. && p.font.size > 0. {
                        p.odt_shapes
                            .push(geometry::Shape::background(w, p.font.size * 1.2, tile));
                    }
                }
                for v in n.children().filter(|v| {
                    matches!(
                        v.tag_name().name(),
                        "custom-shape" | "rect" | "ellipse" | "polygon" | "polyline" | "path"
                    )
                }) {
                    if let Some(mut shape) =
                        geometry::read(v, &styles, &d.initial.paper, default_fill)
                    {
                        if let Some(prop) = styles.get(attr(v, "style-name")).and_then(|x| {
                            x.children().find(|x| x.has_tag_name("graphic-properties"))
                        }) {
                            shape.tile =
                                tile::Tile::read(prop, &paints, &mut z, &mut floating_budget)?;
                        }
                        p.odt_shapes.push(shape);
                    }
                }
                p.floating = floating::read(n, &mut z, &styles, &mut floating_budget)?;
                if p.floating.is_empty()
                    && p.odt_box_frame.is_none()
                    && p.odt_decorations.is_empty()
                {
                    let paper = p.section.as_ref().map_or(&d.initial.paper, |s| &s.paper);
                    geometry::Shape::resolve_group(&mut p.odt_shapes, paper);
                }
                inline(n, &mut d, &p, &mut z, &styles, &mut reader, 0)?
            }
            if d.text.len() > 4_000_000 {
                return Err("ODT · 4 MB".into());
            }
            if let Some(x) = n.ancestors().find(|v| block_shape(*v)) {
                p.odt_container = containers
                    .entry(x.id())
                    .or_insert_with(|| {
                        geometry::Container::read(x, &styles, &d.initial.paper, default_fill)
                            .map(std::sync::Arc::new)
                    })
                    .clone();
            }
            d.paras.push(p);
        }
    }
    if d.paras.is_empty() {
        d.paras.push(Para::default())
    }
    d.review.normalize();
    d.warnings.push(tr(WARNING).to_string());
    let items = risks(&source);
    if !items.is_empty() {
        d.warnings.push(format!(
            "{}\n• {}",
            tr("Puede perderse al guardar"),
            items.join("\n• ")
        ));
    }
    Ok(d)
}

#[test]
fn format_exchange() {
    let mut doc = Doc::default();
    doc.replace(0..0, "Área  & datos\nPágina 2", &Font::default());
    doc.format(0..5, |f| {
        f.bold = true;
        f.link = Some("https://gethelion.app/?a=1&b=2".into());
    });
    doc.language = "it-IT".into();
    doc.initial.normal.header = "A & B".into();
    doc.initial.normal.footer = "Helion".into();
    doc.initial.normal.number = true;
    doc.paras[1].page = true;
    let bytes = encode(&doc).unwrap();
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    std::fs::write(&path, &bytes).unwrap();
    let imported = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(imported.text, doc.text);
    assert!(imported.spans[0].style.bold);
    assert_eq!(imported.spans[0].style.link, doc.spans[0].style.link);
    assert!(imported.paras[1].page);
    assert_eq!(imported.initial.normal, doc.initial.normal);
    assert_eq!(imported.language, doc.language);
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("test.odt"), bytes).unwrap();
        for name in ["external/test.odt", "external/test.ott"] {
            let external = dir.join(name);
            if external.exists() {
                let got = word::open(&external).unwrap();
                assert_eq!(got.text, doc.text);
                if name.ends_with(".odt") {
                    assert_eq!(got.initial.normal, doc.initial.normal);
                }
                assert_eq!(got.spans[0].style.link, doc.spans[0].style.link);
            }
        }
    }
}

#[test]
fn repeated_rows_and_covered_cells() {
    let xml = r#"<table:table table:name="Data"><table:table-row table:number-rows-repeated="2"><table:table-cell table:number-columns-spanned="2"><text:p>A</text:p></table:table-cell><table:covered-table-cell/><table:table-cell><text:p>B</text:p></table:table-cell></table:table-row></table:table>"#;
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    for count in [2, 50001] {
        let bytes = package(
            "text",
            content(
                "text",
                "",
                &xml.replace("repeated=\"2", &format!("repeated=\"{count}")),
            ),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap();
        fs::write(&path, bytes).unwrap();
        let doc = open(&path);
        if count == 2 {
            let doc = doc.unwrap();
            assert_eq!(doc.text, "A\tB\nA\tB");
            let copy = exchange(&doc, "horizontal-merge");
            assert_eq!(copy.text, doc.text);
            for row in &copy.paras[..2] {
                let grid = row.table.as_ref().unwrap();
                assert_eq!(grid.cells.len(), 2);
                assert_eq!(grid.cells[0].span, 2);
                assert_eq!(grid.widths.len(), 3);
            }
            assert!(doc.table_start(0));
            assert!(!doc.table_start(1));
        } else {
            assert!(doc.is_err());
        }
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn list_roundtrip() {
    let mut doc = Doc::default();
    doc.replace(
        0..0,
        "One\nNested\nTwo\nBody\nThree\nBullet",
        &Font::default(),
    );
    for i in [0, 1, 2, 4] {
        doc.paras[i].list = 2;
    }
    doc.paras[1].depth = 1;
    doc.paras[5].list = 1;
    let bytes = encode(&doc).unwrap();
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    fs::write(&path, &bytes).unwrap();
    let copy = open(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(copy.text, doc.text);
    assert_eq!(copy.markers(), doc.markers());
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        let dir = PathBuf::from(dir);
        fs::write(dir.join("list.odt"), bytes).unwrap();
        let external = dir.join("external/list.odt");
        if external.exists() {
            let copy = open(&external).unwrap();
            assert_eq!(copy.text, doc.text);
            assert_eq!(copy.markers(), doc.markers());
        }
    }
}

#[test]
fn inherited_page_break_after() {
    // Selecting a master on the shared paragraph style forces every paragraph onto a new page in Writer.
    assert!(!paper_styles(&Section::default(), "en-US").contains("style:master-page-name="));
    let styles = r#"<style:style style:name="Base" style:family="paragraph"><style:paragraph-properties fo:break-after="page"/></style:style>
    <style:style style:name="End" style:family="paragraph" style:parent-style-name="Base"/>
    <style:style style:name="Keep" style:family="paragraph" style:parent-style-name="Base"><style:paragraph-properties fo:break-after="auto"/></style:style>"#;
    let body = r#"<text:p text:style-name="End">Alpha</text:p><text:h text:outline-level="1" text:style-name="Keep">Beta</text:h><text:p>Gamma</text:p>"#;
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let data = package(
        "text",
        content("text", styles, body),
        &paper_styles(&Section::default(), "en-US"),
        &[],
    )
    .unwrap();
    fs::write(&path, data).unwrap();
    for _ in 0..2 {
        let doc = open(&path).unwrap();
        assert_eq!(
            doc.paras.iter().map(|p| p.page).collect::<Vec<_>>(),
            [false, true, false]
        );
        fs::write(&path, encode(&doc).unwrap()).unwrap();
    }
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        fs::copy(&path, Path::new(&dir).join("pagination.odt")).unwrap();
    }
    fs::remove_file(path).unwrap();
}

#[cfg(test)]
fn exchange(doc: &Doc, name: &str) -> Doc {
    let bytes = encode(doc).unwrap();
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    std::fs::write(&path, &bytes).unwrap();
    let imported = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    if let Some(dir) = std::env::var_os("HELION_INTEROP") {
        std::fs::write(std::path::PathBuf::from(dir).join(name), bytes).unwrap();
    }
    imported
}
#[test]
fn references() {
    use crate::refs::Field;
    let mut d = Doc::default();
    d.replace(0..0, "Método\nVer Método [1] [1]", &Font::default());
    d.paras[0].bookmark = "metodo".into();
    d.paras[0].level = 1;
    let a = d.text.rfind("Método").unwrap();
    d.format(a..a + 7, |f| {
        f.field = Some(Field::Cross("metodo".into(), false))
    });
    for (i, end) in [false, true].into_iter().enumerate() {
        let pos = a + 8 + 4 * i;
        d.format(pos..pos + 3, |f| {
            f.field = Some(Field::Note(
                end,
                "A & B\nOtra línea".into(),
                crate::refs::uid(),
            ))
        });
    }
    let b = exchange(&d, "references.odt");
    assert_eq!(b.text, d.text);
    assert_eq!(b.paras[0].bookmark, "metodo");
    assert!(matches!(b.font(a + 1).field, Some(Field::Cross(_, false))));
    assert!(matches!(b.font(a+9).field,Some(Field::Note(false,v,_)) if v=="A & B\nOtra línea"));
    assert!(matches!(b.font(a + 13).field, Some(Field::Note(true, ..))));
}

#[test]
#[ignore = "requires LibreOffice Writer round trip"]
fn writer_roundtrip() {
    use crate::refs::Field;
    let dir =
        std::path::PathBuf::from(std::env::var_os("HELION_INTEROP").unwrap()).join("external");
    let read = |file: &str| open(&dir.join(file)).unwrap();
    let mut review = read("review.odt");
    assert_eq!(review.review.comments[0].range, 0..6);
    assert_eq!(review.review.comments[0].posts[0].text, "Revisar\nacentos");
    assert_eq!(review.review.changes.len(), 2);
    assert_eq!(review.review.changes[0].by.author, "Ana & José");
    let mut accepted = review.clone();
    accepted.decide_all(true, false);
    assert_eq!(accepted.text, "Árbol nuevo\nFinal");
    review.decide_all(false, false);
    assert_eq!(review.text, "Árbol  anterior\nFinal");
    let refs = read("references.odt");
    assert_eq!(refs.paras[0].bookmark, "metodo");
    assert!(
        refs.spans
            .iter()
            .any(|s| matches!(&s.style.field,Some(Field::Cross(n,false)) if n=="metodo"))
    );
    for end in [false, true] {
        assert!(refs.spans.iter().any(|s|matches!(&s.style.field,Some(Field::Note(e,t,_)) if *e==end && t=="A & B\nOtra línea")));
    }
    let mut doc = read("structure.odt");
    assert_eq!(doc.section(3).columns, 2);
    assert_eq!(doc.section(4).columns, 1);
    assert!(doc.paras[3].keep_next && doc.paras[3].together);
    assert_eq!(doc.paras[3].line, 1.5);
    assert_eq!(doc.paras[3].tabs.len(), 2);
    assert_eq!(doc.paras[1].role, "tocrow");
    let pos = doc.text.rfind("Método").unwrap();
    doc.replace(pos..pos + 7, "Resultados", &Font::default());
    let mut state = State {
        doc: Rc::new(doc),
        ..Default::default()
    };
    state.refresh_fields();
    assert!(state.doc.text.starts_with("Índice\nResultados\t"));
    assert_eq!(state.doc.paras.len(), 5);
}

#[test]
fn point_annotation() {
    let body = r#"<text:p>AUDIT<text:bookmark text:name="sample"/><text:note text:note-class="footnote" text:id="ftn1"><text:note-citation>1</text:note-citation><text:note-body><text:p>Footnote</text:p></text:note-body></text:note><office:annotation><text:p>Comment</text:p></office:annotation></text:p>"#;
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let data = package(
        "text",
        content("text", "", body),
        &paper_styles(&Section::default(), "en-US"),
        &[],
    )
    .unwrap();
    fs::write(&path, data).unwrap();
    for _ in 0..2 {
        let d = open(&path).unwrap();
        assert_eq!(d.text, "AUDIT[1]");
        assert_eq!(d.paras[0].bookmark, "sample");
        assert_eq!(d.review.comments[0].range, 8..8);
        let post = &d.review.comments[0].posts[0];
        assert_eq!(post.text, "Comment");
        assert!(post.by.date.is_empty());
        assert!(
            matches!(d.font(6).field,Some(crate::refs::Field::Note(false,t,_)) if t=="Footnote")
        );
        fs::write(&path, encode(&d).unwrap()).unwrap();
    }
    fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a local OpenDocument corpus"]
fn audit_odf_corpus() {
    let input = std::path::PathBuf::from(std::env::var_os("HELION_CORPUS").unwrap());
    let out = std::path::PathBuf::from(std::env::var_os("HELION_RESULTS").unwrap());
    assert_ne!(input.canonicalize().unwrap(), out.canonicalize().unwrap());
    let mut count = 0;
    for entry in std::fs::read_dir(input).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|v| v.to_str()) != Some("odt") {
            continue;
        }
        if let Some(dir) = std::env::var_os("HELION_NATIVE_PDF") {
            let d = open(&path).unwrap();
            let pdf = crate::layout::Book::new(&d).pdf(&d).unwrap();
            let dest = Path::new(&dir)
                .join(path.file_name().unwrap())
                .with_extension("pdf");
            std::fs::File::create_new(dest)
                .unwrap()
                .write_all(&pdf)
                .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_HYBRID") {
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                hybrid(&open(&path).unwrap()).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_VISUAL") {
            let d = open(&path).unwrap();
            let bytes = crate::files::visual(&crate::layout::Book::new(&d), &d).unwrap();
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                bytes,
            )
            .unwrap();
        }
        let result = (|| -> std::result::Result<Vec<u8>, String> { encode(&open(&path)?) })();
        let data = result.unwrap_or_else(|e| panic!("{} {e}", path.display()));
        use std::io::Write as _;
        std::fs::File::create_new(out.join(path.file_name().unwrap()))
            .unwrap()
            .write_all(&data)
            .unwrap();
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn direct_master_break() {
    let styles = r#"<style:style style:name="Page" style:family="paragraph" style:master-page-name="Standard"/><style:style style:name="Child" style:family="paragraph" style:parent-style-name="Page"/>"#;
    let body = r#"<text:p text:style-name="Page">One</text:p><text:p text:style-name="Child">Two</text:p><text:p text:style-name="Page">Three</text:p>"#;
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let doc = open(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(
        doc.paras.iter().map(|p| p.page).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn writer_defaults_and_normal_line_reset() {
    let styles = r##"<style:style style:name="Double" style:family="paragraph"><style:paragraph-properties fo:line-height="200%"/><style:text-properties fo:color="#abcdef"/></style:style><style:style style:name="Single" style:family="paragraph" style:parent-style-name="Double"><style:paragraph-properties fo:line-height="normal"/></style:style>"##;
    let body = r#"<text:p>A</text:p><text:p text:style-name="Double">B</text:p><text:p text:style-name="Single">C</text:p>"#;
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let doc = open(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(
        doc.paras.iter().map(|p| p.line).collect::<Vec<_>>(),
        [1., 2., 1.]
    );
    assert_eq!(doc.paras[0].font.ink, 0);
    assert_eq!(doc.paras[0].after, 0.);
    assert_eq!(doc.paras[2].font.ink, 0xabcdef);
}

#[test]
fn relative_size_and_face_alias() {
    let xml=Document::parse(r#"<doc><style name="Base"><text-properties font-name="Sans1" font-size="14pt"/></style><style name="Child" parent-style-name="Base"><text-properties font-size="115%"/></style></doc>"#).unwrap();
    let styles = Styles {
        named: xml
            .descendants()
            .filter(|n| n.has_tag_name("style"))
            .map(|n| (attr(n, "name"), n))
            .collect(),
        faces: HashMap::from([("Sans1", "'Liberation Sans'")]),
    };
    let mut p = Para::default();
    apply(&styles, "Child", &mut p, 0);
    assert_eq!(p.font.family, "Liberation Sans");
    assert!((p.font.size - 16.1).abs() < 1e-6);
}

#[test]
fn empty_line_metrics() {
    let mut doc = Doc::default();
    doc.paras[0].font.family = "Liberation Sans".into();
    doc.paras[0].font.size = 17.;
    let copy = exchange(&doc, "empty-line-metrics");
    assert_eq!(copy.paras[0].font.family, "Liberation Sans");
    assert_eq!(copy.paras[0].font.size, 17.);
}

#[test]
fn default_metrics_roundtrip() {
    let mut doc = Doc::default();
    doc.writer_tabs = Some(36.);
    doc.writer_kerning = Some(false);
    let result = exchange(&doc, "default-metrics");
    assert_eq!(result.writer_tabs, Some(36.));
    assert_eq!(result.writer_kerning, Some(false));
}

#[test]
fn hidden_redlines_do_not_enable_legacy_spacing() {
    let doc = Doc {
        writer_hide_changes: true,
        ..Default::default()
    };
    let copy = exchange(&doc, "hidden.odt");
    assert!(copy.writer_hide_changes);
    assert!(!copy.writer_legacy_spacing);
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OutlineLevel {
    level: u8,
    kind: char,
    prefix: String,
    suffix: String,
    start: u32,
    display: u8,
    newline: bool,
}
impl OutlineLevel {
    fn read(xml: &Document) -> Vec<Self> {
        let Some(outline) = xml.descendants().find(|n| n.has_tag_name("outline-style")) else {
            return vec![];
        };
        let mut levels = vec![];
        for n in outline
            .children()
            .filter(|n| n.has_tag_name("outline-level-style"))
        {
            let Ok(level @ 1..=10) = attr(n, "level").parse::<u8>() else {
                continue;
            };
            let fmt = attr(n, "num-format");
            if !matches!(fmt, "1" | "i" | "I" | "a" | "A")
                || levels.iter().any(|x: &Self| x.level == level)
            {
                continue;
            }
            let suffix = attr(n, "num-suffix");
            let split = suffix.strip_suffix('\n').filter(|_| {
                n.descendants().any(|child| {
                    child.has_tag_name("list-level-label-alignment")
                        && attr(child, "label-followed-by") == "nothing"
                })
            });
            levels.push(Self {
                newline: split.is_some()
                    || n.descendants().any(|child| {
                        child.has_tag_name("list-level-label-alignment")
                        && child.attribute((
                            "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0",
                            "label-followed-by",
                        )) == Some("newline")
                    }),
                level,
                kind: fmt.chars().next().unwrap(),
                prefix: attr(n, "num-prefix").into(),
                suffix: split.unwrap_or(suffix).into(),
                start: attr(n, "start-value").parse().unwrap_or(1),
                display: attr(n, "display-levels")
                    .parse()
                    .unwrap_or(1u8)
                    .clamp(1, level),
            });
        }
        levels
    }
}
#[test]
fn outline_roundtrip() {
    let mut doc = Doc::default();
    doc.paras[0].level = 1;
    doc.outline.push(OutlineLevel {
        level: 1,
        kind: 'I',
        prefix: "A & B".into(),
        suffix: ")".into(),
        start: 3,
        display: 1,
        newline: false,
    });
    assert_eq!(exchange(&doc, "outline").outline, doc.outline);
    doc.outline[0].newline = true;
    let xml = document_styles(
        &doc.initial,
        &doc.language,
        None,
        None,
        &doc.outline,
        &doc,
        &mut vec![],
    );
    assert!(xml.contains(r#"style:num-suffix=")&#10;""#) && !xml.contains("loext:"));
    let copy = exchange(&doc, "outline-newline");
    assert_eq!(copy.outline, doc.outline);
    assert_eq!(exchange(&copy, "outline-again").outline, doc.outline);
}

fn block_shape(n: Node) -> bool {
    (n.has_tag_name("custom-shape")
        || (n.has_tag_name("frame")
            && n.first_child()
                .and_then(|c| c.pi())
                .is_some_and(|p| p.target == "helion-container")))
        && n.parent().is_some_and(|p| {
            p.has_tag_name("p")
                && p.children().all(|x| {
                    x == n
                        || (x.is_text() && x.text().unwrap_or("").trim().is_empty())
                        || geometry::backing(n) == Some(x)
                })
        })
        && n.children().any(|x| {
            x.has_tag_name("table")
                || (x.has_tag_name("text-box") && x.children().any(|c| c.has_tag_name("table")))
        })
}
#[test]
fn table_shape_must_be_standalone() {
    for (text, expected) in [("", true), ("intro", false)] {
        let xml = format!("<p>{text}<custom-shape><table/></custom-shape></p>");
        assert_eq!(
            Document::parse(&xml)
                .unwrap()
                .root_element()
                .children()
                .any(block_shape),
            expected
        );
    }
}

#[test]
fn preserve_default_border_model() {
    let mut doc = Doc::default();
    assert!(!exchange(&doc, "separate-borders").writer_collapsed_borders);
    doc.writer_collapsed_borders = true;
    assert!(exchange(&doc, "shared-borders").writer_collapsed_borders);
}

#[test]
fn inline_svg_keeps_vector_and_fallback() {
    let svg=br#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" viewBox="0 0 20 20"><path d="M1 1h10v10Z"/></svg>"#;
    let body = r#"<text:p><draw:frame text:anchor-type="as-char" svg:width="50pt" svg:height="50pt"><draw:image xlink:href="Pictures/art.svg"/></draw:frame></text:p>"#;
    let archive = package(
        "text",
        content("text", "", body),
        &paper_styles(&Section::default(), "en-US"),
        &[("Pictures/art.svg".into(), svg)],
    )
    .unwrap();
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    fs::write(&path, archive).unwrap();
    let d = open(&path).unwrap();
    fs::remove_file(path).unwrap();
    let copy = exchange(&d, "art.odt");
    assert!(copy.images.values().next().unwrap().odt_svg.is_some());
    let (_, xml) = unpack(&encode(&copy).unwrap(), "text").unwrap();
    assert!(xml.contains(".svg") && xml.contains(".png"));
}

#[test]
fn vertical_text_roundtrip() {
    let mut d = Doc::default();
    d.paras[0].odt_direction = Some("tb-lr");
    let f = Font {
        odt_rotation: Some((270., true)),
        ..Default::default()
    };
    d.append("Vertical", &f);
    let b = exchange(&exchange(&d, "rotation.odt"), "rotation2.odt");
    assert_eq!(b.paras[0].odt_direction, Some("tb-lr"));
    assert_eq!(b.spans[0].style.odt_rotation, f.odt_rotation);
}

#[test]
fn interleaved_picture_and_rotations_survive_two_saves() {
    let mut doc = Doc::default();
    doc.append("Inicio ", &Font::default());
    let at = doc.text.len() + "Árbol ".len();
    doc.append(
        "Árbol \u{fffc} Norte",
        &Font {
            odt_rotation: Some((90., true)),
            ..Font::default()
        },
    );
    doc.append(" Final", &Font::default());
    let surface = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 80, 40).unwrap();
    let c = gtk::cairo::Context::new(&surface).unwrap();
    c.set_source_rgb(0.12, 0.35, 0.9);
    c.paint().unwrap();
    c.set_source_rgb(1., 1., 1.);
    c.move_to(10., 20.);
    c.line_to(65., 20.);
    c.move_to(51., 8.);
    c.line_to(65., 20.);
    c.line_to(51., 32.);
    c.set_line_width(4.);
    c.stroke().unwrap();
    let mut png = vec![];
    surface.write_to_png(&mut png).unwrap();
    doc.images.insert(at, word::image(&png, 200.).unwrap());
    let copy = exchange(&exchange(&doc, "mixed-first.odt"), "mixed.odt");
    assert_eq!(copy.text, doc.text);
    assert!(copy.images.contains_key(&at));
    let b = crate::layout::Book::new(&copy);
    let frame = b.frames(0).next().unwrap();
    assert_eq!(frame.at, at);
    assert!(frame.x > b.lines[0].cx(7));
    assert!(b.lines[0].cx(copy.text.len()) > frame.x + frame.w);
    assert!(b.pdf(&copy).is_ok());
    doc.paras[0].odt_direction = Some("tb-lr");
    for span in &mut doc.spans {
        span.style.odt_rotation = None;
    }
    let vertical = exchange(&doc, "upright.odt");
    let b = crate::layout::Book::new(&vertical);
    let frame = b.frames(0).next().unwrap();
    assert!((frame.w - 2. * frame.h).abs() < 0.1);
    assert!((frame.y - b.lines[0].caret(at).1).abs() < 0.1);
}
