#[path = "word_review.rs"]
mod tracked;
use crate::model::*;
use roxmltree::{Document, Node};
use std::{
    collections::HashMap,
    io::{Cursor, Read, Write},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture""#;
fn esc(s: &str) -> String {
    let text:String=s.chars().filter(|&c|matches!(c,'\t'|'\n'|'\r'|' '..='\u{d7ff}'|'\u{e000}'..='\u{fffd}'|'\u{10000}'..='\u{10ffff}')).collect();
    gtk::glib::markup_escape_text(&text).to_string()
}
fn tw(n: f64) -> i32 {
    (n * 20.).round() as i32
}
fn msg(e: impl ToString) -> String {
    e.to_string()
}
fn put(z: &mut ZipWriter<Cursor<Vec<u8>>>, k: &str, b: impl AsRef<[u8]>) -> Result<()> {
    z.start_file(k, SimpleFileOptions::default()).map_err(msg)?;
    z.write_all(b.as_ref()).map_err(msg)
}
fn rel(id: &str, kind: &str, path: &str) -> String {
    format!(
        r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{path}"/>"#
    )
}
fn rels(s: &str) -> String {
    format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{s}</Relationships>"#
    )
}
use crate::styles::{Style, resolve};
fn properties(s: &Style) -> String {
    let mut xml = String::new();
    if let Some(f) = &s.family {
        let name = esc(f);
        xml += &format!(r#"<w:rFonts w:ascii="{name}" w:hAnsi="{name}" w:cs="{name}"/>"#);
    }
    for (k, v) in [("b", s.bold), ("i", s.italic)] {
        if let Some(v) = v {
            xml += &format!(r#"<w:{k} w:val="{v}"/>"#);
        }
    }
    if let Some(c) = s.ink {
        xml += &format!(r#"<w:color w:val="{c:06X}"/>"#);
    }
    if let Some(size) = s.size {
        xml += &format!(r#"<w:sz w:val="{}"/>"#, (size * 2.).round());
    }
    if let Some(v) = s.underline {
        xml += &format!(r#"<w:u w:val="{}"/>"#, if v { "single" } else { "none" });
    }
    xml
}
fn font(f: &Font, base: &Font) -> String {
    let mut xml = String::from("<w:rPr>");
    if !f.character.is_empty() {
        xml += &format!(r#"<w:rStyle w:val="{}"/>"#, esc(&f.character));
    }
    xml += &properties(&Style {
        family: (f.family != base.family).then(|| f.family.clone()),
        size: (f.size != base.size).then_some(f.size),
        ink: (f.ink != base.ink).then_some(f.ink),
        bold: (f.bold != base.bold).then_some(f.bold),
        italic: (f.italic != base.italic).then_some(f.italic),
        underline: (f.underline != base.underline
            && !(f.underline && (f.double_line || f.words_only)))
            .then_some(f.underline),
        ..Default::default()
    });
    if f.underline && f.double_line {
        xml += r#"<w:u w:val="double"/>"#
    } else if f.underline && f.words_only {
        xml += r#"<w:u w:val="words"/>"#
    }
    if f.script > 0 {
        xml += r#"<w:vertAlign w:val="superscript"/>"#
    } else if f.script < 0 {
        xml += r#"<w:vertAlign w:val="subscript"/>"#
    }
    if f.small_caps {
        xml += "<w:smallCaps/>"
    }
    if f.strike {
        xml += "<w:strike/>";
    }
    if let Some(c) = f.mark {
        xml += &format!(r#"<w:shd w:val="clear" w:fill="{c:06X}"/>"#);
    }
    xml + "</w:rPr>"
}
fn drawing(i: usize, im: &Image, flow: crate::objects::Flow, width: f64, height: f64) -> String {
    use crate::objects::Flow;
    let (sw, sh) = im.fit(width, height, flow);
    let alt = esc(&im.alt);
    let [l, t, r, b] = im.crop;
    let meta=im.source.as_ref().map(|s|format!(r#" xmlns:md="urn:helion:docs:object" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="md" md:source="{}""#,esc(&serde_json::to_string(s).unwrap()))).unwrap_or_default();
    let (open, wrap, end) = if flow == Flow::Inline {
        ("<wp:inline>".into(), "", "inline")
    } else {
        let side = match flow {
            Flow::Left => "left",
            Flow::Right => "right",
            _ => "center",
        };
        (
            format!(
                r#"<wp:anchor distT="0" distB="101600" distL="152400" distR="152400" simplePos="0" relativeHeight="{i}" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="0"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:align>{side}</wp:align></wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>0</wp:posOffset></wp:positionV>"#
            ),
            if flow == Flow::Block {
                "<wp:wrapTopAndBottom/>"
            } else {
                r#"<wp:wrapSquare wrapText="bothSides"/>"#
            },
            "anchor",
        )
    };

    let w = (sw * 12700.) as i64;
    let h = (sh * 12700.) as i64;
    format!(
        r#"<w:r><w:drawing{meta}>{open}<wp:extent cx="{w}" cy="{h}"/>{wrap}<wp:docPr descr="{alt}" id="{i}" name="Imagen {i}"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{i}" name="Imagen {i}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="img{i}"/><a:srcRect l="{l}" t="{t}" r="{r}" b="{b}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:{end}></w:drawing></w:r>"#
    )
}
fn paragraph(
    links: &mut String,
    d: &Doc,
    i: usize,
    r: std::ops::Range<usize>,
    ink: Option<u32>,
) -> String {
    let p = &d.paras[i];
    let mut s = format!(r#"<w:p md:role="{}"><w:pPr>"#, esc(&p.role));
    s += &format!(r#"<w:pStyle w:val="{}"/>"#, esc(&p.style_id));
    let inherited = resolve(&d.styles, &p.style_id).font();
    s += &format!(
        r#"<w:keepNext w:val="{}"/><w:keepLines w:val="{}"/>"#,
        p.keep_next, p.together
    );
    if p.page {
        s += "<w:pageBreakBefore/>"
    }
    s += &format!(r#"<w:widowControl w:val="{}"/>"#, p.widow);
    if p.list > 0 {
        s += &format!(
            r#"<w:numPr><w:ilvl w:val="{}"/><w:numId w:val="{}"/></w:numPr>"#,
            p.depth,
            p.num_id()
        )
    }
    if !p.tabs.is_empty() {
        s += "<w:tabs>";
        for &x in &p.tabs {
            s += &format!(r#"<w:tab w:val="left" w:pos="{}"/>"#, tw(x));
        }
        s += "</w:tabs>";
    }
    let indent = if p.list > 0 {
        p.indent + p.list_indent()
    } else {
        p.indent
    };
    let first = if p.list > 0 {
        -p.marker_width()
    } else {
        p.first
    };
    s += &format!(
        r#"<w:spacing w:before="{}" w:after="{}" w:line="{}" w:lineRule="auto"/><w:ind w:left="{}" w:{}="{}"/><w:jc w:val="{}"/>{}</w:pPr>"#,
        tw(p.before),
        if p.table.is_some() { 0 } else { tw(p.after) },
        (p.line * 240.).round(),
        tw(indent),
        if first < 0. { "hanging" } else { "firstLine" },
        tw(first.abs()),
        ["left", "center", "right", "both"][p.align as usize],
        font(&p.font, &inherited)
    );
    let mark = !p.bookmark.is_empty() && d.paragraph(r.start).start == r.start;
    if mark {
        s += &format!(
            r#"<w:bookmarkStart w:id="{i}" w:name="{}"/>"#,
            esc(&p.bookmark)
        )
    }
    let finish = r.end;
    for (a, f) in tracked::cuts(d, r) {
        tracked::events(d, a.start, &mut s);
        if let Some(crate::refs::Field::Note(end, _, _)) = &f.field {
            let tag = if *end { "endnote" } else { "footnote" };
            s += &format!(
                r#"<w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:{tag}Reference w:id="{}"/></w:r>"#,
                a.start + 1
            );
            continue;
        }
        let field = f
            .field
            .as_ref()
            .map(|v| format!(r#" md:field="{}""#, esc(&serde_json::to_string(v).unwrap())))
            .unwrap_or_default();
        let mut start = a.start;
        for (at, im) in d
            .images
            .range(a.clone())
            .map(|(&at, im)| (at, Some(im)))
            .chain(std::iter::once((a.end, None)))
        {
            if at > start {
                let text = esc(&d.text[start..at].replace('\x0b', "\t"))
                    .replace('\t', "</w:t><w:tab/><w:t xml:space=\"preserve\">")
                    .replace('\u{2028}', "</w:t><w:br/><w:t xml:space=\"preserve\">");
                let source = if ink.is_some() {
                    format!(r#" md:originalInk="{:06X}""#, f.ink)
                } else {
                    String::new()
                };
                let run = format!(
                    r#"<w:r{source}{field}>{}<w:t xml:space="preserve">{text}</w:t></w:r>"#,
                    {
                        let mut base = inherited.clone();
                        resolve(&d.styles, &f.character).apply(&mut base);
                        if let Some(ink) = ink {
                            let mut styled = f.clone();
                            styled.ink = ink;
                            font(&styled, &base)
                        } else {
                            font(f, &base)
                        }
                    }
                );
                let run = tracked::insertion(d, start, run);
                match f.link.as_deref() {
                    Some(url) if url.starts_with('#') => {
                        s += &format!(
                            r#"<w:hyperlink w:anchor="{}">{run}</w:hyperlink>"#,
                            esc(&url[1..])
                        )
                    }
                    Some(url) => {
                        let id = format!("link{start}");
                        *links += &rel(&id, "hyperlink", &esc(url))
                            .replace("/>", r#" TargetMode="External"/>"#);
                        s += &format!(r#"<w:hyperlink r:id="{id}">{run}</w:hyperlink>"#);
                    }
                    None => s += &run,
                }
            }
            if let Some(im) = im {
                let section = d.section(i);
                let paper = &section.paper;
                let flow = d.object_flow(at);
                s += &drawing(
                    at + 1,
                    im,
                    flow,
                    section.geometry().0,
                    paper.h - paper.margins[1] - paper.margins[3] - 24.,
                );
                start = at + 3;
            }
        }
    }
    tracked::events(d, finish, &mut s);
    if mark {
        s += &format!(r#"<w:bookmarkEnd w:id="{i}"/>"#)
    }
    s + "</w:p>"
}
pub fn encode(d: &Doc) -> Result<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    put(
        &mut z,
        "_rels/.rels",
        rels(&rel("doc", "officeDocument", "word/document.xml")),
    )?;
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/>"#,
    );
    let mut links = String::new();
    tracked::write(d, &mut z, &mut links, &mut types)?;
    let mut body = format!(
        r#"<w:document {NS} xmlns:md="urn:helion:docs:references" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="md"><w:body>"#
    );
    for (final_note, tag) in [(false, "footnote"), (true, "endnote")] {
        let mut entries = String::new();
        for span in &d.spans {
            if let Some(crate::refs::Field::Note(end, text, _)) = &span.style.field
                && *end == final_note
            {
                entries += &format!(
                    r#"<w:{tag} w:id="{}"><w:p><w:r><w:{tag}Ref/></w:r><w:r><w:t xml:space="preserve"> {}</w:t></w:r></w:p></w:{tag}>"#,
                    span.range.start + 1,
                    esc(text)
                );
            }
        }
        if entries.is_empty() {
            continue;
        }
        let part = format!("{tag}s.xml");
        links += &rel(tag, &format!("{tag}s"), &part);
        types += &format!(
            r#"<Override PartName="/word/{part}" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{tag}s+xml"/>"#
        );
        put(
            &mut z,
            &format!("word/{part}"),
            format!(
                r#"<w:{tag}s {NS}><w:{tag} w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:{tag}><w:{tag} w:type="continuationSeparator" w:id="0"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:{tag}>{entries}</w:{tag}s>"#
            ),
        )?;
    }
    let mut pos = 0;
    for (&i, im) in &d.images {
        let file = format!("media/{}.png", i + 1);
        put(&mut z, &format!("word/{file}"), &*im.png)?;
        links += &rel(&format!("img{}", i + 1), "image", &file);
    }
    let configs = std::iter::once(&d.initial)
        .chain(d.paras.iter().filter_map(|p| p.section.as_deref()))
        .collect::<Vec<_>>();
    let even = configs.iter().any(|s| s.even.is_some());
    let mut sections = vec![];
    let mut section_id = 0;
    let mut register = |name: &str, kind: &str| {
        types += &format!(
            r#"<Override PartName="/word/{name}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        if name != "document" {
            links += &rel(name, kind, &format!("{name}.xml"));
        }
    };
    for (name, kind) in [
        ("document", "document.main"),
        ("styles", "styles"),
        ("numbering", "numbering"),
        ("settings", "settings"),
    ] {
        register(name, kind)
    }
    let tracking = if d.review.track {
        "<w:trackRevisions/>"
    } else {
        ""
    };
    let toggle = if even { "<w:evenAndOddHeaders/>" } else { "" };
    put(
        &mut z,
        "word/settings.xml",
        format!("<w:settings {NS}>{toggle}{tracking}</w:settings>"),
    )?;
    for (i, sec) in configs.iter().enumerate() {
        let mut xml = String::from("<w:sectPr>");
        let paper = &sec.paper;
        let [l, t, r, b] = paper.margins.map(tw);
        for (kind, tag) in [("header", "hdr"), ("footer", "ftr")] {
            for (mode, band) in [
                ("default", Some(&sec.normal)),
                ("first", sec.first.as_ref()),
                (
                    "even",
                    even.then_some(sec.even.as_ref().unwrap_or(&sec.normal)),
                ),
            ] {
                let Some(band) = band else { continue };
                let name = format!("{kind}{i}{mode}");
                let footer = kind == "footer";
                let text = esc(if footer { &band.footer } else { &band.header });
                let num = if footer && band.number {
                    r#"<w:r><w:tab/></w:r><w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple>"#
                } else {
                    ""
                };
                let tab = tw(paper.w) - l - r;
                register(&name, kind);
                put(
                    &mut z,
                    &format!("word/{name}.xml"),
                    format!(
                        r#"<w:{tag} {NS}><w:p><w:pPr><w:tabs><w:tab w:val="right" w:pos="{tab}"/></w:tabs></w:pPr><w:r><w:rPr><w:sz w:val="18"/></w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>{num}</w:p></w:{tag}>"#
                    ),
                )?;
                xml += &format!(r#"<w:{kind}Reference w:type="{mode}" r:id="{name}"/>"#);
            }
        }
        xml += &format!(
            r#"<w:type w:val="{}"/><w:pgSz w:w="{}" w:h="{}" w:orient="{}"/><w:pgMar w:top="{t}" w:right="{r}" w:bottom="{b}" w:left="{l}" w:header="{}" w:footer="{}" w:gutter="0"/>"#,
            if sec.continuous {
                "continuous"
            } else {
                "nextPage"
            },
            tw(paper.w),
            tw(paper.h),
            if paper.w > paper.h {
                "landscape"
            } else {
                "portrait"
            },
            t / 2,
            b / 2
        );
        if let Some(n) = sec.restart {
            xml += &format!(r#"<w:pgNumType w:start="{n}"/>"#);
        }
        xml += &format!(
            r#"<w:cols w:num="{}" w:space="{}"/>"#,
            sec.columns,
            tw(sec.geometry().1)
        );
        if sec.first.is_some() {
            xml += "<w:titlePg/>"
        }
        sections.push(xml + "</w:sectPr>");
    }
    let mut table_first = 0;
    for (i, (p, t)) in d.paras.iter().zip(d.text.split('\n')).enumerate() {
        let ends = d
            .paras
            .get(i + 1)
            .is_some_and(|next| next.section.is_some());
        if let Some(meta) = &p.table {
            let cells: Vec<_> = t.split('\t').collect();
            let row = meta.normalized(cells.len());
            let width = configs[section_id].geometry().0;
            if d.table_start(i) {
                table_first = i;
                let look = esc(&serde_json::to_string(&row.look).map_err(msg)?);
                body += &format!(
                    r#"<w:tbl xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:md="urn:helion:docs:table" mc:Ignorable="md" md:look="{look}"><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders>"#
                );
                for border in ["top", "left", "bottom", "right", "insideH", "insideV"] {
                    let kind = if row.look.border.is_some() {
                        "single"
                    } else {
                        "nil"
                    };
                    body += &format!(
                        r#"<w:{border} w:val="{kind}" w:sz="4" w:color="{:06X}"/>"#,
                        row.look.border.unwrap_or_default()
                    );
                }
                body += r#"</w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar><w:top w:w="0" w:type="dxa"/><w:left w:w="100" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/><w:right w:w="100" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>"#;
                for w in row.sizes(width) {
                    body += &format!(r#"<w:gridCol w:w="{}"/>"#, tw(w))
                }
                body += "</w:tblGrid>"
            }
            body += "<w:tr><w:trPr>";
            if row.keep {
                body += "<w:cantSplit/>"
            }
            if row.height > 0. {
                body += &format!(
                    r#"<w:trHeight w:val="{}" w:hRule="atLeast"/>"#,
                    tw(row.height)
                )
            }
            if row.repeat {
                body += "<w:tblHeader/>"
            }
            body += "</w:trPr>";
            let mut k = pos;
            for (j, (cell, (_, cw))) in cells.into_iter().zip(row.geometry(width)).enumerate() {
                let (fill, ink) = row.look.paint(i - table_first, j, d.table_end(i));
                let meta = &row.cells[j];
                let local = if meta.fill.is_some() {
                    r#" md:local="1""#
                } else {
                    ""
                };
                body += &format!(
                    r#"<w:tc{local}><w:tcPr><w:tcW w:w="{}" w:type="dxa"/>"#,
                    tw(cw)
                );
                if meta.span > 1 {
                    body += &format!(r#"<w:gridSpan w:val="{}"/>"#, meta.span)
                }
                body += &format!(
                    r#"<w:shd w:fill="{:06X}"/></w:tcPr>"#,
                    meta.fill.unwrap_or(fill)
                );
                let mut at = k;
                for part in cell.split(crate::table::PARA) {
                    body += &paragraph(&mut links, d, i, at..at + part.len(), ink);
                    at += part.len() + 3;
                }
                body += "</w:tc>";
                k += cell.len() + 1;
            }
            body += "</w:tr>";
            if d.table_end(i) {
                body += "</w:tbl>";
                if ends {
                    body += &format!(
                        r#"<w:p><w:pPr><w:pStyle w:val="HelionSectionBreak"/>{}</w:pPr></w:p>"#,
                        sections[section_id]
                    );
                }
            }
        } else {
            let mut xml = paragraph(&mut links, d, i, pos..pos + t.len(), None);
            if ends {
                xml.insert_str(xml.find("</w:pPr>").unwrap(), &sections[section_id]);
            }
            body += &xml;
        }
        if ends {
            section_id += 1;
        }
        pos += t.len() + 1;
    }
    body += &sections[section_id];
    body += "</w:body></w:document>";
    put(&mut z, "word/document.xml", body)?;
    let mut styles = format!(
        r#"<w:styles {NS}><w:docDefaults><w:rPrDefault><w:rPr><w:lang w:val="{}"/></w:rPr></w:rPrDefault></w:docDefaults>"#,
        esc(&d.language)
    );
    for (id, s) in &d.styles {
        let kind = if s.character {
            "character"
        } else {
            "paragraph"
        };
        let default = if id == "Normal" {
            r#" w:default="1""#
        } else {
            ""
        };
        styles += &format!(
            r#"<w:style w:type="{kind}" w:styleId="{}"{default}><w:name w:val="{}"/>"#,
            esc(id),
            esc(&s.name)
        );
        if !s.parent.is_empty() {
            styles += &format!(r#"<w:basedOn w:val="{}"/>"#, esc(&s.parent));
        }
        if !s.character {
            if s.level.is_some() {
                styles += r#"<w:next w:val="Normal"/>"#;
            }
            styles += "<w:pPr>";
            if s.level.is_some() {
                styles += "<w:keepNext/>";
            }
            if let Some(after) = s.after {
                styles += &format!(r#"<w:spacing w:after="{}"/>"#, tw(after));
            }
            if let Some(n) = s.level {
                styles += &format!(r#"<w:outlineLvl w:val="{}"/>"#, n.saturating_sub(1));
            }
            styles += "</w:pPr>";
        }
        styles += "<w:rPr>";
        if id == "Normal" {
            let f = s.font();
            styles += &properties(&Style {
                family: Some(f.family),
                size: Some(f.size),
                ink: Some(f.ink),
                ..s.clone()
            });
        } else {
            styles += &properties(s);
        }
        styles += "</w:rPr></w:style>";
    }
    put(&mut z, "word/styles.xml", styles + "</w:styles>")?;
    let mut nums = format!("<w:numbering {NS}>");
    for (id, kind) in [(1, "bullet"), (2, "decimal")] {
        nums += &format!(
            r#"<w:abstractNum w:abstractNumId="{id}"><w:multiLevelType w:val="multilevel"/>"#
        );
        for i in 0..9 {
            let pattern = if id == 1 {
                ["•", "◦", "▪"][i % 3].to_string()
            } else {
                (1..=i + 1)
                    .map(|n| format!("%{n}"))
                    .collect::<Vec<_>>()
                    .join(".")
            };
            nums += &format!(
                r#"<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="{kind}"/><w:suff w:val="tab"/><w:lvlText w:val="{pattern}"/><w:lvlJc w:val="left"/></w:lvl>"#
            );
        }
        nums += "</w:abstractNum>";
    }
    for id in d
        .paras
        .iter()
        .filter(|p| p.list > 0)
        .map(Para::num_id)
        .collect::<std::collections::BTreeSet<_>>()
    {
        nums += &format!(
            r#"<w:num w:numId="{id}"><w:abstractNumId w:val="{}"/></w:num>"#,
            id.min(2)
        );
    }
    put(&mut z, "word/numbering.xml", nums + "</w:numbering>")?;
    put(&mut z, "word/_rels/document.xml.rels", rels(&links))?;
    put(&mut z, "[Content_Types].xml", types + "</Types>")?;
    Ok(z.finish().map_err(msg)?.into_inner())
}
fn child<'a>(n: Node<'a, 'a>, tag: &str) -> Option<Node<'a, 'a>> {
    n.children().find(|v| v.has_tag_name(tag))
}
fn att<'a>(n: Node<'a, 'a>, k: &str) -> &'a str {
    n.attributes()
        .find(|a| a.name() == k)
        .map_or("", |a| a.value())
}
fn val<'a>(n: Node<'a, 'a>, k: &str) -> &'a str {
    child(n, k).map_or("", |v| att(v, "val"))
}
fn on(v: &str) -> bool {
    !matches!(v, "false" | "off" | "none" | "0")
}
fn num(v: &str, default: f64) -> f64 {
    v.parse::<i32>().map_or(default, |n| n as f64 / 20.)
}
fn color(v: &str) -> Option<u32> {
    u32::from_str_radix(v, 16).ok().filter(|n| *n <= 0xffffff)
}
fn readfont(f: &mut Font, n: Node) {
    if let Some(font) = child(n, "rFonts") {
        let family = att(font, "ascii");
        if !family.is_empty() {
            f.family = family.into()
        }
    }
    for (k, v) in [
        ("b", &mut f.bold),
        ("i", &mut f.italic),
        ("u", &mut f.underline),
        ("strike", &mut f.strike),
        ("smallCaps", &mut f.small_caps),
    ] {
        if child(n, k).is_some() {
            *v = on(val(n, k))
        }
    }
    if child(n, "u").is_some() {
        f.double_line = val(n, "u") == "double";
        f.words_only = val(n, "u") == "words";
    }
    if child(n, "vertAlign").is_some() {
        f.script = match val(n, "vertAlign") {
            "superscript" => 1,
            "subscript" => -1,
            _ => 0,
        };
    }
    if let Ok(sz) = val(n, "sz").parse::<u16>() {
        f.size = (sz as f64 / 2.).clamp(4., 180.)
    }
    if let Some(c) = color(val(n, "color")) {
        f.ink = c
    }
    if let Some(sh) = child(n, "shd") {
        f.mark = color(att(sh, "fill"))
    }
    if let Some(c) = match val(n, "highlight") {
        "yellow" => Some(0xffff00),
        "green" => Some(0x00ff00),
        "cyan" => Some(0x00ffff),
        "magenta" => Some(0xff00ff),
        "red" => Some(0xff0000),
        _ => None,
    } {
        f.mark = Some(c)
    }
}
fn props(p: &mut Para, n: Node) {
    for (tag, target) in [
        ("keepLines", &mut p.together),
        ("keepNext", &mut p.keep_next),
        ("widowControl", &mut p.widow),
    ] {
        if child(n, tag).is_some() {
            *target = on(val(n, tag));
        }
    }
    if let Some(tabs) = child(n, "tabs") {
        p.tabs = tabs
            .children()
            .filter(|t| t.has_tag_name("tab") && att(*t, "val") != "clear")
            .map(|t| num(att(t, "pos"), 0.))
            .filter(|v| *v > 0. && *v < 2000.)
            .collect();
        p.tabs.sort_by(f64::total_cmp);
        p.tabs.dedup();
    }
    if child(n, "jc").is_some() {
        p.align = match val(n, "jc") {
            "center" => 1,
            "right" | "end" => 2,
            "both" | "distribute" => 3,
            _ => 0,
        }
    }
    if let Some(s) = child(n, "spacing") {
        p.after = num(att(s, "after"), p.after).clamp(0., 200.);
        p.before = num(att(s, "before"), p.before).clamp(0., 200.);
        if att(s, "lineRule") == "auto" || att(s, "lineRule").is_empty() {
            p.line = (num(att(s, "line"), p.line * 12.) / 12.).clamp(0.8, 4.)
        }
    }
    if let Some(s) = child(n, "ind") {
        p.indent = num(att(s, "left"), 0.);
        p.first = num(att(s, "firstLine"), 0.) - num(att(s, "hanging"), 0.)
    }
    if let Some(s) = child(n, "rPr") {
        readfont(&mut p.font, s)
    }
    if let Ok(k) = val(n, "outlineLvl").parse::<u8>()
        && k < 9
    {
        p.level = k + 1
    }
    p.page |= child(n, "pageBreakBefore").is_some() && on(val(n, "pageBreakBefore"));
}
fn part(z: &mut ZipArchive<impl Read + std::io::Seek>, path: &str) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    z.by_name(path)
        .map_err(msg)?
        .take(32_000_001)
        .read_to_end(&mut bytes)
        .map_err(msg)?;
    if bytes.len() > 32_000_000 {
        return Err("Parte demasiado grande".into());
    }
    Ok(bytes)
}
pub fn image(bytes: &[u8], limit: f64) -> Result<Image> {
    use gtk::gdk_pixbuf::{PixbufLoader, prelude::*};
    let l = PixbufLoader::new();
    l.connect_size_prepared(|l, w, h| {
        if w.max(h) > 2600 {
            let k = 2600. / w.max(h) as f64;
            l.set_size(
                ((w as f64 * k) as i32).max(1),
                ((h as f64 * k) as i32).max(1),
            )
        }
    });
    l.write(bytes).map_err(msg)?;
    l.close().map_err(msg)?;
    let p = l.pixbuf().ok_or("Imagen no válida")?;
    let w = (p.width() as f64 * 0.75).min(limit);
    Ok(Image {
        odt_svg: None,
        alt: String::new(),
        crop: [0; 4],
        flow: Default::default(),
        source: None,
        png: std::sync::Arc::new(p.save_to_bufferv("png", &[]).map_err(msg)?),
        w,
        h: w * p.height() as f64 / p.width() as f64,
    })
}
pub fn open(path: &Path) -> Result<Doc> {
    use std::io::Seek;
    if crate::save_format::extension(path, &["odt", "ott"]).is_some() {
        return crate::odt::open(path);
    }
    let mut file = std::fs::File::open(path).map_err(msg)?;
    let mut signature = [0; 8];
    if file.read_exact(&mut signature).is_err() {
        return Err("El archivo está vacío o incompleto.".into());
    }
    if signature == [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1] {
        return Err("Contenedor de Office binario. Abre el DOC o documento cifrado en su aplicación original y guarda una copia DOCX sin contraseña.".into());
    }
    file.rewind().map_err(msg)?;
    decode(file)
}

// Validate the actual serialized package before the file chooser's destination is touched.
pub fn checked_docx(d: &Doc) -> Result<Vec<u8>> {
    let bytes = encode(d)?;
    let reopened = decode(Cursor::new(&bytes))
        .map_err(|e| format!("{} {}", crate::tr("No se pudo verificar el DOCX generado."), crate::tr(&e)))?;
    verify_content(d, &reopened)?;
    Ok(bytes)
}

fn verify_content(a: &Doc, b: &Doc) -> Result<()> {
    fn content(d: &Doc) -> String {
        let mut out = String::new();
        let mut pos = 0;
        for span in &d.spans {
            if let Some(crate::refs::Field::Note(end, text, _)) = &span.style.field {
                out.push_str(&d.text[pos..span.range.start]);
                out.push(if *end { '⟫' } else { '⟪' });
                out.push_str(text.trim());
                pos = span.range.end;
            }
        }
        out.push_str(&d.text[pos..]);
        out
    }
    fn posts(d: &Doc) -> impl Iterator<Item = (&str, &str, bool)> {
        d.review.comments.iter().flat_map(|t| {
            t.posts
                .iter()
                .map(|p| (p.by.author.as_str(), p.text.as_str(), t.resolved))
        })
    }
    fn changes(d: &Doc, removed: bool) -> String {
        d.review
            .changes
            .iter()
            .filter(|c| removed != c.removed.is_empty())
            .map(|c| {
                if removed {
                    c.removed.as_str()
                } else {
                    &d.text[c.range.clone()]
                }
            })
            .collect()
    }
    let problem = if content(a) != content(b) {
        "el texto o las notas"
    } else if !a
        .images
        .values()
        .map(|i| &i.alt)
        .eq(b.images.values().map(|i| &i.alt))
    {
        "las imágenes"
    } else if !posts(a).eq(posts(b)) {
        "los comentarios"
    } else if changes(a, true) != changes(b, true) || changes(a, false) != changes(b, false) {
        "los cambios pendientes"
    } else {
        return Ok(());
    };
    Err(format!(
        "{} · {}. {}", crate::tr("Diferencias al verificar el DOCX"), crate::tr(problem), crate::tr("Se canceló el guardado para proteger el archivo. Mantén abierta esta ventana y exporta una copia en PDF.")
    ))
}

fn decode(file: impl Read + std::io::Seek) -> Result<Doc> {
    let mut z = ZipArchive::new(file).map_err(
        |_| "Se requiere un DOCX válido. Comprueba el formato y que la descarga esté completa.",
    )?;
    if z.index_for_name("content.xml").is_some() && z.index_for_name("word/document.xml").is_none()
    {
        return Err(
            "Documento OpenDocument. Guarda una copia en formato DOCX desde Writer.".into(),
        );
    }
    let mut d = Doc::default();
    d.paras.clear();
    let xml = String::from_utf8(part(&mut z, "word/document.xml")?).map_err(msg)?;
    let doc = Document::parse(&xml).map_err(msg)?;
    let body = child(doc.root_element(), "body").ok_or("Falta el cuerpo del documento")?;
    d.warnings = limitations(body);
    if z.index_for_name("word/vbaProject.bin").is_some() {
        d.warnings
            .push("Las macros se omiten al guardar como DOCX".into());
    }
    for path in [
        "word/comments.xml",
        "word/commentsExtended.xml",
        "word/styles.xml",
        "word/numbering.xml",
        "word/footnotes.xml",
        "word/endnotes.xml",
        "word/_rels/document.xml.rels",
        "word/settings.xml",
    ] {
        if z.index_for_name(path).is_some() {
            let xml = part(&mut z, path)?;
            if !std::str::from_utf8(&xml).is_ok_and(|v| Document::parse(v).is_ok()) {
                return Err(format!(
                    "{} · {path}. {}", crate::tr("Parte del documento ilegible"), crate::tr("Conserva el original.")
                ));
            }
        }
    }
    // Read block content inside structured document tags, without replaying nested rows.
    let blocks: Vec<_> = body
        .descendants()
        .filter(|n| {
            (n.has_tag_name("p") || n.has_tag_name("tbl") || n.has_tag_name("sectPr"))
                && n.ancestors().skip(1).take_while(|a| *a != body).all(|a| {
                    matches!(
                        a.tag_name().name(),
                        "sdt" | "sdtContent" | "customXml" | "ins" | "moveTo"
                    )
                })
        })
        .collect();
    let optional = |z: &mut ZipArchive<_>, k: &str| {
        part(z, k)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default()
    };
    let relxml = optional(&mut z, "word/_rels/document.xml.rels");
    let mut urls = HashMap::new();
    let mut rel = HashMap::new();
    if let Ok(links) = Document::parse(&relxml) {
        for n in links.root_element().children().filter(Node::is_element) {
            let path = att(n, "Target");
            if att(n, "Type").ends_with("/hyperlink") {
                urls.insert(att(n, "Id").to_owned(), path.to_owned());
                continue;
            }
            if att(n, "TargetMode") == "External" {
                continue;
            }
            let path = if let Some(relative) = path.strip_prefix('/') {
                relative.into()
            } else {
                format!("word/{path}")
            };
            rel.insert(att(n, "Id").to_owned(), path);
        }
    }
    let mut review = tracked::Reader::default();
    d.review.track = Document::parse(&optional(&mut z, "word/settings.xml")).is_ok_and(|doc| {
        doc.descendants()
            .any(|n| n.has_tag_name("trackRevisions") && on(att(n, "val")))
    });
    let even = Document::parse(&optional(&mut z, "word/settings.xml")).is_ok_and(|s| {
        s.descendants()
            .any(|n| n.has_tag_name("evenAndOddHeaders") && on(att(n, "val")))
    });
    let mut sections = Vec::new();
    let mut sec = Section::default();
    let mut modes = [Band::default(), Band::default(), Band::default()];
    for n in blocks.iter().copied().filter_map(|n| {
        if n.has_tag_name("sectPr") {
            Some(n)
        } else {
            child(n, "pPr").and_then(|p| child(p, "sectPr"))
        }
    }) {
        if let Some(sz) = child(n, "pgSz") {
            sec.paper.w = num(att(sz, "w"), sec.paper.w);
            sec.paper.h = num(att(sz, "h"), sec.paper.h);
        }
        if let Some(m) = child(n, "pgMar") {
            sec.paper.margins = ["left", "top", "right", "bottom"].map(|k| num(att(m, k), 72.));
        }
        if !sec.paper.valid() {
            return Err("Dimensiones o márgenes incompatibles".into());
        }
        sec.continuous = val(n, "type") == "continuous";
        sec.restart = child(n, "pgNumType").and_then(|p| att(p, "start").parse().ok());
        sec.columns = 1;
        sec.gap = 24.;
        if let Some(cols) = child(n, "cols") {
            let num_cols = att(cols, "num").parse::<usize>().unwrap_or(1);
            if num_cols > 12 || att(cols, "equalWidth") == "0" {
                d.warnings
                    .push("Columnas de ancho desigual o más de 12 columnas".into());
            }
            sec.columns = num_cols.clamp(1, 12);
            sec.gap = num(att(cols, "space"), 24.).clamp(0., 500.);
        }
        for reference in n
            .children()
            .filter(|v| v.has_tag_name("headerReference") || v.has_tag_name("footerReference"))
        {
            let mode = match att(reference, "type") {
                "first" => 1,
                "even" => 2,
                _ => 0,
            };
            let band = &mut modes[mode];
            let footer = reference.has_tag_name("footerReference");
            let target = if footer {
                band.number = false;
                &mut band.footer
            } else {
                &mut band.header
            };
            target.clear();
            let Some(path) = rel.get(att(reference, "id")) else {
                continue;
            };
            let raw = optional(&mut z, path);
            let Ok(part) = Document::parse(&raw) else {
                continue;
            };
            let mut field = false;
            for t in part.descendants().filter(Node::is_element) {
                match t.tag_name().name() {
                    "fldChar" => field = att(t, "fldCharType") != "end",
                    "fldSimple" | "instrText" => {
                        let code = t
                            .attribute((
                                "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
                                "instr",
                            ))
                            .unwrap_or(t.text().unwrap_or(""));
                        if code
                            .split_whitespace()
                            .next()
                            .is_some_and(|s| s.eq_ignore_ascii_case("PAGE"))
                        {
                            band.number = true;
                        } else {
                            d.warnings.push("Campos de encabezado o pie".into());
                        }
                    }
                    "t" if !field && !t.ancestors().any(|a| a.has_tag_name("fldSimple")) => {
                        target.push_str(t.text().unwrap_or(""))
                    }
                    "drawing" | "pict" => d.warnings.push("Imagen en encabezado o pie".into()),
                    _ => {}
                }
            }
        }
        sec.normal = modes[0].clone();
        sec.first =
            (child(n, "titlePg").is_some() && on(val(n, "titlePg"))).then(|| modes[1].clone());
        sec.even = even.then(|| modes[2].clone());
        sections.push(sec.clone());
    }
    let mut sections = sections.into_iter();
    d.initial = sections.next().unwrap_or_default();
    let mut new_section = false;
    let stylesxml = optional(&mut z, "word/styles.xml");
    let mut styles = HashMap::new();
    let mut base = Para::default();
    if let Ok(st) = Document::parse(&stylesxml) {
        if let Some(l) = st.descendants().find(|n| n.has_tag_name("lang")) {
            d.language = att(l, "val").to_owned();
        }
        if let Some(v) = st
            .descendants()
            .find(|v| v.has_tag_name("rPrDefault"))
            .and_then(|v| child(v, "rPr"))
        {
            readfont(&mut base.font, v)
        }
        for s in st.descendants().filter(|s| {
            s.has_tag_name("style") && matches!(att(*s, "type"), "paragraph" | "character")
        }) {
            let id = att(s, "styleId");
            if id.is_empty() {
                continue;
            }
            let mut def = Style {
                name: val(s, "name").to_owned(),
                character: att(s, "type") == "character",
                parent: val(s, "basedOn").to_owned(),
                ..Default::default()
            };
            if def.name.is_empty() {
                def.name = id.into();
            }
            if let Some(pr) = child(s, "pPr") {
                def.level = val(pr, "outlineLvl")
                    .parse::<u8>()
                    .ok()
                    .filter(|&x| x < 9)
                    .map(|x| x + 1);
                if let Some(sp) = child(pr, "spacing")
                    && !att(sp, "after").is_empty()
                {
                    def.after = Some(num(att(sp, "after"), 6.).clamp(0., 200.));
                }
            }
            if let Some(pr) = child(s, "rPr") {
                let mut f = Font::default();
                readfont(&mut f, pr);
                if child(pr, "rFonts").is_some() {
                    def.family = Some(f.family);
                }
                if child(pr, "sz").is_some() {
                    def.size = Some(f.size);
                }
                if child(pr, "color").is_some() {
                    def.ink = Some(f.ink);
                }
                if child(pr, "b").is_some() {
                    def.bold = Some(f.bold);
                }
                if child(pr, "i").is_some() {
                    def.italic = Some(f.italic);
                }
                if child(pr, "u").is_some() {
                    def.underline = Some(f.underline);
                }
            }
            d.styles.insert(id.into(), def);
        }
        for s in st
            .descendants()
            .filter(|s| s.has_tag_name("style") && att(*s, "type") == "paragraph")
        {
            let mut p = styles
                .get(val(s, "basedOn"))
                .cloned()
                .unwrap_or_else(|| base.clone());
            if let Some(x) = child(s, "pPr") {
                props(&mut p, x)
            }
            if let Some(x) = child(s, "rPr") {
                readfont(&mut p.font, x)
            }
            p.style_id = att(s, "styleId").to_string();
            let def = resolve(&d.styles, &p.style_id);
            def.apply(&mut p.font);
            if let Some(level) = def.level {
                p.level = level;
            }
            if let Some(after) = def.after {
                p.after = after;
            }
            if att(s, "default") == "1" {
                base = p.clone()
            }
            styles.insert(att(s, "styleId").to_string(), p);
        }
    }
    let mut numbers = HashMap::new();
    if let Ok(n) = Document::parse(&optional(&mut z, "word/numbering.xml")) {
        let mut kinds = HashMap::new();
        for a in n.descendants().filter(|a| a.has_tag_name("abstractNum")) {
            if let Some(l) = child(a, "lvl") {
                kinds.insert(
                    att(a, "abstractNumId"),
                    if val(l, "numFmt") == "bullet" { 1 } else { 2 },
                );
            }
        }
        for a in n.descendants().filter(|a| a.has_tag_name("num")) {
            numbers.insert(
                att(a, "numId").to_owned(),
                *kinds.get(val(a, "abstractNumId")).unwrap_or(&1),
            );
        }
    }
    let mut series_ids = HashMap::new();
    let mut notes = HashMap::new();
    let mut counters = [0; 2];
    for (end, tag) in [(false, "footnote"), (true, "endnote")] {
        let xml = optional(&mut z, &format!("word/{tag}s.xml"));
        if let Ok(doc) = Document::parse(&xml) {
            for n in doc.descendants().filter(|n| n.has_tag_name(tag)) {
                let text = n
                    .descendants()
                    .filter(|t| t.has_tag_name("t"))
                    .filter_map(|t| t.text())
                    .collect::<String>();
                notes.insert(
                    (end, att(n, "id").to_string()),
                    text.trim().replace(['\r', '\n'], " "),
                );
            }
        }
    }
    let mut images = HashMap::new();
    for node in blocks.iter().copied().flat_map(|n| {
        n.descendants().filter(move |x| {
            x.has_tag_name("tr")
                && n.has_tag_name("tbl")
                && x.ancestors().find(|p| p.has_tag_name("tbl")) == Some(n)
                || x == &n && n.has_tag_name("p")
        })
    }) {
        let table = node.has_tag_name("tr");
        let pr = child(node, "pPr");
        if pr.is_some_and(|v| {
            matches!(
                val(v, "pStyle"),
                "HelionSectionBreak" | "MeridianSectionBreak"
            ) && child(v, "sectPr").is_some()
        }) && !node.descendants().any(|v| v.has_tag_name("r"))
        {
            new_section = true;
            continue;
        }
        let mut p = pr
            .and_then(|v| styles.get(val(v, "pStyle")))
            .cloned()
            .unwrap_or_else(|| base.clone());
        p.role = att(node, "role").into();
        if let Some(mark) = node
            .descendants()
            .find(|v| v.has_tag_name("bookmarkStart") && att(*v, "name") != "_GoBack")
        {
            p.bookmark = att(mark, "name").into()
        }
        if table {
            let tbl = node.parent().unwrap();
            let tr = child(node, "trPr").unwrap_or(node);
            let flag = |tag| child(tr, tag).is_some_and(|v| on(att(v, "val")));
            let style = serde_json::from_str::<crate::table_style::Look>(att(tbl, "look")).ok();
            let widths = child(tbl, "tblGrid")
                .into_iter()
                .flat_map(|v| v.children())
                .filter(|v| v.has_tag_name("gridCol"))
                .map(|v| num(att(v, "w"), 1.).max(0.1))
                .collect();
            let cells = node
                .children()
                .filter(|v| v.has_tag_name("tc"))
                .map(|tc| {
                    let pr = child(tc, "tcPr").unwrap_or(tc);
                    crate::table::GridCell {
                        numeric: None,
                        odt_box: None,
                        span: val(pr, "gridSpan")
                            .parse::<usize>()
                            .unwrap_or(1)
                            .clamp(1, 256),
                        fill: if style.is_some() && att(tc, "local") != "1" {
                            None
                        } else {
                            child(pr, "shd").and_then(|v| color(att(v, "fill")))
                        },
                    }
                })
                .collect();
            let look = style.unwrap_or_else(|| {
                let mut look = crate::table_style::Look::default();
                if let Some(border) = child(tbl, "tblPr")
                    .and_then(|v| child(v, "tblBorders"))
                    .and_then(|v| child(v, "top"))
                {
                    look.border = if matches!(att(border, "val"), "nil" | "none") {
                        None
                    } else {
                        color(att(border, "color")).or(look.border)
                    };
                }
                look
            });
            p.table = Some(crate::table::GridRow {
                odt_left: None,
                cells,
                widths,
                height: num(val(tr, "trHeight"), 0.).max(0.),
                keep: flag("cantSplit"),
                repeat: flag("tblHeader"),
                start: !node.prev_siblings().skip(1).any(|v| v.has_tag_name("tr")),
                look,
            });
        }
        if let Some(s) = pr {
            props(&mut p, s);
            if let Some(n) = child(s, "numPr") {
                let id = val(n, "numId");
                if id != "0" {
                    p.list = *numbers.get(id).unwrap_or(&1);
                    p.depth = val(n, "ilvl").parse::<u8>().unwrap_or(0).min(8);
                    let fresh = series_ids.len() as u32;
                    p.series = *series_ids.entry(id.to_string()).or_insert(fresh);
                    p.indent = (p.indent - p.list_indent()).max(0.);
                    p.first = 0.
                }
            }
        }
        if !d.paras.is_empty() {
            d.append("\n", &p.font)
        }
        let mut current = p.clone();
        if new_section {
            current.section = Some(Box::new(sections.next().unwrap_or_default()));
        }
        new_section = pr.is_some_and(|v| child(v, "sectPr").is_some());
        d.paras.push(current);
        let mut nc = 0;
        let mut has_p = false;
        for run in node.descendants().filter(|n| {
            n.has_tag_name("r")
                || n.has_tag_name("commentRangeStart")
                || n.has_tag_name("commentRangeEnd")
                || n.has_tag_name("tc") && n.parent() == Some(node)
                || table && n.has_tag_name("p")
        }) {
            if review.marker(run, d.text.len()) {
                continue;
            }
            if run.has_tag_name("p") {
                if has_p {
                    d.append("\u{2029}", &p.font)
                }
                has_p = true;
                continue;
            }
            if run.has_tag_name("tc") {
                has_p = false;
                if nc > 0 {
                    d.append("\t", &p.font)
                }
                nc += 1;
                continue;
            }
            let mut f = p.font.clone();
            if let Some(v) = child(run, "rPr") {
                f.character = val(v, "rStyle").to_string();
                resolve(&d.styles, &f.character).apply(&mut f);
                readfont(&mut f, v)
            }
            if table && let Some(n) = color(att(run, "originalInk")) {
                f.ink = n
            }
            if let Some(h) = run.ancestors().find(|n| n.has_tag_name("hyperlink")) {
                f.link = urls.get(att(h, "id")).cloned().or_else(|| {
                    (!att(h, "anchor").is_empty()).then(|| format!("#{}", att(h, "anchor")))
                });
            }
            f.field = serde_json::from_str(att(run, "field")).ok();
            if tracked::deletion(&mut d, run, &f) {
                continue;
            }
            let start = d.text.len();
            for x in run.children().filter(Node::is_element) {
                if review.marker(x, d.text.len()) {
                    continue;
                }
                match x.tag_name().name() {
                    "t" => d.append(&x.text().unwrap_or("").replace(['\r', '\n', '\0'], " "), &f),
                    "footnoteReference" | "endnoteReference" => {
                        let end = x.has_tag_name("endnoteReference");
                        let count = &mut counters[usize::from(end)];
                        *count += 1;
                        let mut nf = f.clone();
                        if let Some(t) = notes.get(&(end, att(x, "id").to_string())) {
                            nf.field =
                                Some(crate::refs::Field::Note(end, t.clone(), crate::refs::uid()));
                            nf.ink = 0x235585;
                        } else {
                            d.warnings.push("Nota sin contenido".into())
                        }
                        d.append(&format!("[{count}]"), &nf)
                    }
                    "noBreakHyphen" => d.append("\u{2011}", &f),
                    "softHyphen" => d.append("\u{ad}", &f),
                    "tab" => d.append(if table { "\x0b" } else { "\t" }, &f),
                    "br" if att(x, "type") == "page" => {
                        d.append("\n", &f);
                        let mut next = p.clone();
                        next.page = true;

                        d.paras.push(next)
                    }
                    "br" | "cr" => d.append("\u{2028}", &f),
                    "drawing" => {
                        if let Some(blip) = x.descendants().find(|n| n.has_tag_name("blip"))
                            && let Some(path) = rel.get(att(blip, "embed"))
                        {
                            if !images.contains_key(path) {
                                let raw = part(&mut z, path)?;
                                images.insert(path, image(&raw, d.initial.paper.w - 100.)?);
                            }
                            let mut im = images[path].clone();
                            if let Some(ex) = x.descendants().find(|n| n.has_tag_name("extent")) {
                                im.w = (num(att(ex, "cx"), im.w * 635.) / 635.).clamp(1., 4000.);
                                im.h = (num(att(ex, "cy"), im.h * 635.) / 635.).clamp(1., 4000.);
                            }
                            use crate::objects::Flow;
                            im.source = serde_json::from_str(att(x, "source")).ok();
                            if let Some(pr) = x.descendants().find(|n| n.has_tag_name("docPr")) {
                                im.alt = att(pr, "descr").to_string()
                            }
                            if let Some(rect) = x.descendants().find(|n| n.has_tag_name("srcRect"))
                            {
                                let crop = ["l", "t", "r", "b"]
                                    .map(|k| att(rect, k).parse::<u32>().unwrap_or(0).min(99000));
                                if crop[0] + crop[2] < 100000 && crop[1] + crop[3] < 100000 {
                                    im.crop = crop
                                }
                            }
                            if let Some(a) = child(x, "anchor") {
                                im.flow = if child(a, "wrapTopAndBottom").is_some() {
                                    Flow::Block
                                } else if child(a, "positionH")
                                    .and_then(|v| child(v, "align"))
                                    .and_then(|v| v.text())
                                    == Some("right")
                                {
                                    Flow::Right
                                } else {
                                    Flow::Left
                                };
                            }
                            d.images.insert(d.text.len(), im);
                            d.append("\u{fffc}", &f)
                        } else {
                            d.warnings
                                .push("Objeto gráfico sin imagen disponible".into())
                        }
                    }
                    _ => {}
                }
            }
            tracked::inserted(&mut d, run, start, &f);
        }
    }
    review.finish(
        &mut d,
        &optional(&mut z, "word/comments.xml"),
        &optional(&mut z, "word/commentsExtended.xml"),
    );
    d.review.normalize();
    d.warnings.sort();
    d.warnings.dedup();
    if d.paras.is_empty() {
        d.paras.push(Para::default())
    }
    if d.paras.len() > 50000 || d.text.len() > 4_000_000 {
        return Err("Documento demasiado grande para esta versión".into());
    }
    Ok(d)
}

fn limitations(body: Node) -> Vec<String> {
    let mut items = std::collections::BTreeSet::new();

    for n in body.descendants().filter(Node::is_element) {
        let item = match n.tag_name().name() {
            "type" if matches!(att(n, "val"), "evenPage" | "oddPage" | "nextColumn") => {
                "Saltos especiales de sección"
            }
            "anchor"
                if child(n, "wrapTopAndBottom").is_none() && child(n, "wrapSquare").is_none() =>
            {
                "Objetos flotantes complejos"
            }
            "fldSimple" | "fldChar" | "instrText" => "Campos automáticos",
            "moveFrom" | "moveTo" | "rPrChange" | "pPrChange" => "Control de cambios",

            "sdt" | "altChunk" | "object" | "pict" | "txbxContent" | "oMath" | "chart"
            | "AlternateContent" => "Contenido incrustado, fórmulas o cuadros de texto",
            "tbl" if n.ancestors().skip(1).any(|p| p.has_tag_name("tbl")) => {
                "Tabla anidada convertida en texto dentro de su celda"
            }
            "sym" | "ptab" | "ruby" | "subDoc" | "contentPart" => {
                "Símbolos u otros elementos especiales sin representación equivalente"
            }
            "br" if att(n, "type") == "column" => "Salto de columna convertido en salto de línea",
            "vMerge" | "hMerge" => "Celdas combinadas",

            "blip" if !att(n, "link").is_empty() => "Imágenes externas",
            "drawing" if !n.descendants().any(|x| x.has_tag_name("blip")) => "Dibujos sin imagen",
            _ => continue,
        };
        items.insert(item.to_owned());
    }
    items.into_iter().collect()
}

#[test]
fn warn_about_loss() {
    let xml = Document::parse(
        "<body><p><sectPr/><commentReference/><anchor/><ins/><fldSimple/></p><sectPr/></body>",
    )
    .unwrap();
    assert_eq!(limitations(xml.root_element()).len(), 2);
}

#[cfg(test)]
fn sample_part(parts: &[(&str, &str)]) -> Result<Doc> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    for (name, xml) in parts {
        put(&mut z, name, xml)?;
    }
    let file = std::env::temp_dir().join(format!("{}.docx", gtk::glib::uuid_string_random()));
    std::fs::write(&file, z.finish().unwrap().into_inner()).unwrap();
    let out = open(&file);
    std::fs::remove_file(file).unwrap();
    out
}
#[test]
fn import_visible_controls() {
    let xml = "<document><body><sdt><sdtContent><p><r><t>ab</t><noBreakHyphen/><t>cd</t><softHyphen/><t>ef</t><drawing><blip embed='missing'/></drawing></r></p></sdtContent></sdt></body></document>";
    let d = sample_part(&[("word/document.xml", xml), ("word/vbaProject.bin", "")]).unwrap();
    assert_eq!(d.text, "ab‑cd\u{ad}ef");
    assert!(d.warnings.iter().any(|w| w.contains("sin imagen")));
    assert!(d.warnings.iter().any(|w| w.contains("macros")));
    assert!(
        sample_part(&[("word/document.xml", xml), ("word/comments.xml", "<bad")])
            .unwrap_err()
            .contains("comments.xml")
    );
}
#[test]
fn unsupported_formats() {
    assert!(
        sample_part(&[("content.xml", "<body/>")])
            .unwrap_err()
            .contains("OpenDocument")
    );
    let file = std::env::temp_dir().join(format!("{}.docx", gtk::glib::uuid_string_random()));
    for (sig, expected) in [
        (
            &[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1][..],
            "cifrado",
        ),
        (&[][..], "incompleto"),
    ] {
        std::fs::write(&file, sig).unwrap();
        assert!(open(&file).unwrap_err().contains(expected));
    }
    std::fs::remove_file(file).unwrap();
}

#[test]
fn stop_loss_before_save() {
    let mut d = Doc::default();
    d.replace(0..0, "Contenido\u{1}no válido", &Font::default());
    let error = checked_docx(&d).unwrap_err();
    assert!(error.contains(crate::tr("Diferencias al verificar el DOCX")));
    assert!(error.contains(crate::tr("el texto o las notas")));
}

#[test]
fn keyboard_formats_docx() {
    for script in [-1, 1] {
        let mut doc = Doc::default();
        let f = Font {
            script,
            small_caps: true,
            underline: true,
            double_line: script > 0,
            words_only: script < 0,
            ..Default::default()
        };
        doc.append("Hidrógeno dos", &f);
        let back = decode(std::io::Cursor::new(checked_docx(&doc).unwrap())).unwrap();
        let got = back.font(1);
        assert_eq!(got.script, script);
        assert!(got.small_caps && got.underline);
        assert_eq!(got.double_line, f.double_line);
        assert_eq!(got.words_only, f.words_only);
    }
}

#[test]
fn tab_inside_cell() {
    let mut s = crate::State::default();
    s.insert_table("A\x0bB\tC\nD\tE");
    let d = decode(std::io::Cursor::new(checked_docx(&s.doc).unwrap())).unwrap();
    assert!(d.text.starts_with("A\x0bB\tC"));
    s.move_paragraphs(true);
    assert_eq!(crate::table::Grid::at(&s.doc, 0).unwrap().rows.len(), 2);
    assert!(s.doc.text.starts_with("D\tE\nA\x0bB"));
}
