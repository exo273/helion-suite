pub(crate) mod dash;
pub(crate) mod embedded;
pub(crate) mod fields;
mod fills;
mod inherit;
mod lists;
mod master;
pub(crate) mod master_svg;
mod motion;
mod od;
mod report;
mod shapes;
mod vector;
pub use report::Report;
mod charts;
mod text;
use super::*;
use files::msg;
use roxmltree::{Document, Node};
use std::collections::HashMap;
use std::io::{Cursor, Read, Seek, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
type Archive = ZipWriter<Cursor<Vec<u8>>>;
fn put(z: &mut Archive, key: &str, v: impl AsRef<[u8]>) -> Res<()> {
    z.start_file(key, SimpleFileOptions::default())
        .map_err(msg)?;
    z.write_all(v.as_ref()).map_err(msg)
}
fn bytes<R: Read + Seek>(z: &mut ZipArchive<R>, key: &str) -> Res<Vec<u8>> {
    let f = z.by_name(key).map_err(msg)?;
    if f.size() > 256_000_000 {
        return Err(tr("Archivo no válido").into());
    }
    let mut b = vec![];
    f.take(256_000_001).read_to_end(&mut b).map_err(msg)?;
    Ok(b)
}
fn xml<R: Read + Seek>(z: &mut ZipArchive<R>, key: &str) -> Res<String> {
    String::from_utf8(bytes(z, key)?).map_err(msg)
}
fn esc(s: &str) -> String {
    glib::markup_escape_text(s).to_string()
}
fn hex(d: &Deck, s: &str) -> String {
    let v = d.color(s).trim_start_matches('#');
    if v.len() == 6 && v.bytes().all(|c| c.is_ascii_hexdigit()) {
        v.into()
    } else {
        "000000".into()
    }
}
fn fill(d: &Deck, s: &str) -> String {
    if s.is_empty() {
        return "<a:noFill/>".into();
    }
    format!(
        r#"<a:solidFill><a:srgbClr val="{}"/></a:solidFill>"#,
        hex(d, s)
    )
}
fn geom(k: &str) -> &str {
    crate::shapes::lookup(k).map_or("rect", |it| it.2)
}
// Avoid a second antialiasing pass when an unedited image fits the ODP frame.
fn original_png(o: &Obj) -> Option<Vec<u8>> {
    if o.kind != "image"
        || o.crop != 1.
        || o.framed
        || o.oval
        || o.shadow
        || o.stroke > 0. && !o.border.is_empty()
    {
        return None;
    }
    let bytes = glib::base64_decode(o.data.as_str());
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?) as f64;
    let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?) as f64;
    let ratio = o.w * h / (o.h * w);
    (o.odp_stretch || (ratio - 1.).abs() < 0.001).then_some(bytes)
}
fn raster(d: &Deck, o: &Obj, _i: usize) -> Res<Vec<u8>> {
    let mut tmp = d.style_only();
    tmp.w = o.w.clamp(1., 4096.);
    tmp.h = o.h.clamp(1., 4096.);
    let mut a = o.clone();
    a.x = 0.;
    a.y = 0.;
    a.angle = 0.;
    tmp.slides = vec![Slide {
        objects: vec![a],
        ..Default::default()
    }];
    tmp.numbers = false;
    tmp.logo = Arc::default();
    tmp.footer.clear();
    render::bitmap(&tmp, 0)
        .save_to_bufferv("png", &[])
        .map_err(msg)
}
fn objects(s: &Slide, i: usize) -> Vec<Obj> {
    let mut v: Vec<_> = s.objects.iter().filter(|o| s.visible(o)).cloned().collect();

    for o in &mut v {
        if o.kind == "media" {
            o.text = media::caption(o)
        }
        if o.kind == "number" {
            o.text = (i + 1).to_string()
        }
        if let Some((a, b)) = o.connector
            && let (Some(a), Some(b)) = (s.objects.get(a), s.objects.get(b))
        {
            let (x, y) = a.center();
            let (u, v) = b.center();
            o.w = (v - y).hypot(u - x).max(1.);
            o.h = 2.;
            o.x = (x + u - o.w) / 2.;
            o.y = (y + v) / 2.;
            o.border = o.ink.clone();
            o.angle = (v - y).atan2(u - x).to_degrees();
            o.connector = None;
        }
    }
    v
}
fn is_image(o: &Obj) -> bool {
    !o.data.is_empty() || matches!(o.kind.as_str(), "plot" | "pie" | "bar" | "column")
}
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
fn relation(id: usize, k: &str, path: &str) -> String {
    format!(r#"<Relationship Id="rId{id}" Type="{REL}/{k}" Target="{path}"/>"#)
}
fn rels(s: String) -> String {
    format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{s}</Relationships>"#
    )
}
fn em(v: f64) -> i64 {
    (v * 9525.).round() as i64
}
fn ppt(d: &Deck, z: &mut Archive) -> Res<()> {
    let mut base = ZipArchive::new(Cursor::new(
        include_bytes!("../assets/base.pptx").as_slice(),
    ))
    .map_err(msg)?;
    let names: Vec<_> = base
        .file_names()
        .filter(|s| {
            s.starts_with("ppt/")
                && !s.starts_with("ppt/slides/")
                && !s.starts_with("ppt/notesSlides/")
        })
        .map(str::to_owned)
        .collect();
    let mut master = xml(&mut base, "ppt/slideMasters/slideMaster1.xml")?;
    let mut master_rel = xml(&mut base, "ppt/slideMasters/_rels/slideMaster1.xml.rels")?;
    let mut master_done = false;
    for k in names {
        if k == "ppt/slideMasters/slideMaster1.xml"
            || k == "ppt/slideMasters/_rels/slideMaster1.xml.rels"
        {
            continue;
        }
        if let Some(n) = k
            .strip_prefix("ppt/slideLayouts/slideLayout")
            .and_then(|v| v.strip_suffix(".xml"))
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| (1..=8).contains(v))
        {
            put(z, &k, shapes::layout(d, n - 1))?;
            continue;
        }
        put(z, &k, bytes(&mut base, &k)?)?
    }
    let mut types = xml(&mut base, "[Content_Types].xml")?.replace("</Types>", "");
    put(
        z,
        "_rels/.rels",
        rels(relation(1, "officeDocument", "ppt/presentation.xml")),
    )?;
    let mut links = relation(1, "slideMaster", "slideMasters/slideMaster1.xml")
        + &relation(2, "notesMaster", "notesMasters/notesMaster1.xml");
    let mut ids = String::new();
    for (i, s) in d.slides.iter().enumerate() {
        export::step(i)?;
        let scoped = d.local_style(i);
        let d = scoped.as_ref().unwrap_or(d);
        let n = i + 1;
        links += &relation(n + 2, "slide", &format!("slides/slide{n}.xml"));
        ids += &format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, i + 256, n + 2);
        for k in ["slide", "notesSlide"] {
            types += &format!(
                r#"<Override PartName="/ppt/{k}s/{k}{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.{k}+xml"/>"#
            )
        }
        let mut rel = relation(
            1,
            "slideLayout",
            &format!(
                "../slideLayouts/slideLayout{}.xml",
                s.layout_id.map_or(6, |n| n + 1)
            ),
        ) + &relation(
            2,
            "notesSlide",
            &format!("../notesSlides/notesSlide{n}.xml"),
        );
        let mut parts = vec![];
        let count = s.objects.iter().filter(|o| s.visible(o)).count();
        for (j, o) in objects(s, i)
            .into_iter()
            .chain(d.decorations(i, false))
            .enumerate()
        {
            let shared = j >= count && o.slot != "number" && scoped.is_none();
            if shared && master_done {
                continue;
            }
            let id = if shared { 1000000 + j } else { j + 3 };
            let mut items = String::new();
            let o = &o;
            let ph = if s.layout_id.is_some() {
                shapes::placeholder(&o.slot)
            } else {
                String::new()
            };
            let pos = format!(
                r#"<a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/>"#,
                em(o.x),
                em(if o.kind == "line" {
                    o.y + o.h / 2.
                } else {
                    o.y
                }),
                em(o.w),
                if o.kind == "line" { 0 } else { em(o.h) }
            );
            let xfrm = format!(
                r#"<a:xfrm rot="{}">{pos}</a:xfrm>"#,
                (o.angle * 60000.) as i32
            );
            let name = if j >= count {
                format!("Helion.{}", o.slot)
            } else if !o.data.is_empty() && o.kind != "image" {
                format!("Helion.png.{}", esc(&o.kind))
            } else if o.kind == "media" {
                "Helion.media".into()
            } else if o.name.is_empty() || o.name.starts_with("Helion.") {
                format!("Object {id}")
            } else {
                esc(&o.name)
            };
            let nv = format!(r#"<p:cNvPr id="{id}" name="{name}"/>"#);
            if let Some(series) = sheet::chart(o) {
                let key = format!("chart{n}_{id}");
                charts::write_chart(z, d, o, &key, &series)?;
                types += &format!(
                    r#"<Override PartName="/ppt/charts/{key}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.chart+xml"/><Override PartName="/ppt/embeddings/{key}.xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>"#
                );
                rel += &relation(id, "chart", &format!("../charts/{key}.xml"));
                items += &format!(
                    r#"<p:graphicFrame><p:nvGraphicFramePr>{nv}<p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{pos}</p:xfrm><a:graphic><a:graphicData uri="{0}"><c:chart xmlns:c="{0}" r:id="rId{id}"/></a:graphicData></a:graphic></p:graphicFrame>"#,
                    charts::NS
                );
            } else if is_image(o) || o.outline.is_some() {
                let path = format!("media/s{n}-{id}.png");
                let (bytes, crop) = match shapes::picture(o) {
                    Some(v) => v,
                    None => (raster(d, o, i)?, String::new()),
                };
                put(z, &format!("ppt/{path}"), bytes)?;
                let link = relation(id, "image", &format!("../{path}"));
                if shared {
                    master_rel =
                        master_rel.replace("</Relationships>", &(link + "</Relationships>"))
                } else {
                    rel += &link
                }
                let kind = if o.oval { "ellipse" } else { "rect" };
                let shadow = shapes::shadow(o);
                let alpha = (o.opacity * 100000.) as usize;
                items += &format!(
                    r#"<p:pic><p:nvPicPr>{nv}<p:cNvPicPr/><p:nvPr>{ph}</p:nvPr></p:nvPicPr><p:blipFill><a:blip r:embed="rId{id}"><a:alphaModFix amt="{alpha}"/></a:blip>{crop}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{xfrm}<a:prstGeom prst="{kind}"><a:avLst/></a:prstGeom>{shadow}</p:spPr></p:pic>"#
                )
            } else if o.kind == "table" {
                let rows = o.rows();
                let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
                let grid = sheet::lengths(&o.sheet.widths, cols, o.w)
                    .into_iter()
                    .map(|w| format!(r#"<a:gridCol w="{}"/>"#, em(w)))
                    .collect::<String>();
                let heights = sheet::lengths(&o.sheet.heights, rows.len(), o.h);
                let boxes = sheet::boxes(o, &rows);
                let mut body = String::new();
                for (r, height) in heights.into_iter().enumerate() {
                    body += &format!(r#"<a:tr h="{}">"#, em(height));
                    for k in 0..cols {
                        let cell = boxes
                            .iter()
                            .find(|v| v.contains(r, k))
                            .ok_or_else(|| tr("Datos no válidos").to_owned())?;
                        let mut merge = String::new();
                        if cell.k < k {
                            merge += r#" hMerge="1""#
                        } else if cell.w > 1 {
                            merge += &format!(r#" gridSpan="{}""#, cell.w)
                        }
                        if cell.r < r {
                            merge += r#" vMerge="1""#
                        } else if cell.h > 1 {
                            merge += &format!(r#" rowSpan="{}""#, cell.h)
                        }
                        let value = if cell.r == r && cell.k == k {
                            cell.content(&rows)
                        } else {
                            String::new()
                        };
                        let paint = o.sheet.look.paint(d, cell.r, cell.k, rows.len(), &cell.bg);
                        let mut props = String::new();
                        if cell.edges.is_some() || !o.sheet.look.original() {
                            for (name, n) in [("lnL", 3), ("lnR", 1), ("lnT", 0), ("lnB", 2)] {
                                props += &format!(
                                    r#"<a:{name} w="{}">{}</a:{name}>"#,
                                    em(o.stroke * 0.85),
                                    fill(
                                        d,
                                        cell.edges
                                            .as_ref()
                                            .map_or(o.sheet.look.line(&o.border, n), |e| e[n]
                                                .as_str())
                                    )
                                )
                            }
                        }
                        props += &fill(d, &paint.bg);
                        let mut t = o.clone();
                        t.bold = paint.bold;
                        t.ink = paint.ink;
                        body += &format!(
                            "<a:tc{merge}><a:txBody><a:bodyPr/><a:lstStyle/>{}</a:txBody><a:tcPr>{}</a:tcPr></a:tc>",
                            {
                                t.text = value;
                                t.runs.clear();
                                t.paras.clear();
                                text::write_text(d, &t, id, &mut rel)
                            },
                            props
                        );
                    }
                    body += "</a:tr>"
                }
                items += &format!(
                    r#"<p:graphicFrame><p:nvGraphicFramePr>{nv}<p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{pos}</p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr/><a:tblGrid>{grid}</a:tblGrid>{body}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#
                )
            } else {
                items += &format!(
                    r#"<p:sp><p:nvSpPr>{nv}<p:cNvSpPr txBox="{}"/><p:nvPr>{ph}</p:nvPr></p:nvSpPr><p:spPr>{xfrm}<a:prstGeom prst="{}">{}</a:prstGeom>{}<a:ln w="{}">{}{}</a:ln>{}</p:spPr><p:txBody><a:bodyPr lIns="38100" tIns="0" rIns="38100" bIns="0" anchor="t" numCol="{}">{}</a:bodyPr><a:lstStyle/>{}</p:txBody></p:sp>"#,
                    (o.kind == "text") as u8,
                    if o.kind == "rect" && o.surface.round() > 0. {
                        "roundRect"
                    } else {
                        geom(&o.kind)
                    },
                    match o.kind.as_str() {
                        "rect" | "roundRect" if o.surface.rounding.is_some() => format!(
                            r#"<a:avLst><a:gd name="adj" fmla="val {:.0}"/></a:avLst>"#,
                            o.surface.round() * 100000.
                        ),
                        "leftRightArrow" | "upDownArrow" =>
                            r#"<a:avLst><a:gd name="adj1" fmla="val 36000"/><a:gd name="adj2" fmla="val 28000"/></a:avLst>"#.to_owned(),
                        "arrow" | "upArrow" | "leftArrow" | "downArrow" =>
                            r#"<a:avLst><a:gd name="adj1" fmla="val 30000"/><a:gd name="adj2" fmla="val 35000"/></a:avLst>"#.to_owned(),
                        _ => "<a:avLst/>".to_owned(),
                    },
                    shapes::paint(d, o),
                    em(o.stroke),
                    fill(d, &o.border),
                    if o.dashed {
                        r#"<a:prstDash val="dash"/>"#
                    } else {
                        ""
                    },
                    shapes::shadow(o),
                    o.columns,
                    if o.fit {
                        "<a:normAutofit/>"
                    } else {
                        "<a:noAutofit/>"
                    },
                    text::write_text(d, o, id, &mut rel)
                )
            }
            if shared {
                master = master.replace("</p:spTree>", &(items + "</p:spTree>"))
            } else {
                parts.push((o.clone(), items))
            }
        }
        if scoped.is_none() {
            master_done = true
        }
        let items = shapes::assemble(parts);
        let bg = fill(d, if s.bg.is_empty() { "paper" } else { &s.bg });
        let effect = match s.transition {
            1 => "<p:fade/>",
            2 => r#"<p:cover dir="l"/>"#,
            3 => r#"<p:push dir="l"/>"#,
            _ => "",
        };
        let speed = if s.duration < 0.75 {
            "fast"
        } else if s.duration < 1.5 {
            "med"
        } else {
            "slow"
        };
        let transition = if effect.is_empty() {
            String::new()
        } else {
            format!(
                r#"<p:transition xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="p14" spd="{speed}" p14:dur="{}">{effect}</p:transition>"#,
                (s.duration * 1000.).round() as u32
            )
        };
        let page = xml(&mut base, "ppt/slides/slide1.xml")?
            .replace(
                "<p:cSld>",
                &format!("<p:cSld><p:bg><p:bgPr>{bg}<a:effectLst/></p:bgPr></p:bg>"),
            )
            .replace("</p:sld>", &format!("{transition}</p:sld>"))
            .replace("</p:spTree>", &(items + "</p:spTree>"))
            .replace(
                "<p:sld ",
                if s.hidden {
                    "<p:sld show=\"0\" "
                } else {
                    "<p:sld "
                },
            );
        let page = if scoped.is_some() {
            page.replace("<p:sld ", "<p:sld showMasterSp=\"0\" ")
        } else {
            page
        };
        put(z, &format!("ppt/slides/slide{n}.xml"), page)?;
        put(z, &format!("ppt/slides/_rels/slide{n}.xml.rels"), rels(rel))?;
        let notes =
            xml(&mut base, "ppt/notesSlides/notesSlide1.xml")?.replace("Hello", &esc(&s.notes));
        put(z, &format!("ppt/notesSlides/notesSlide{n}.xml"), notes)?;
        put(
            z,
            &format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"),
            rels(
                relation(1, "notesMaster", "../notesMasters/notesMaster1.xml")
                    + &relation(2, "slide", &format!("../slides/slide{n}.xml")),
            ),
        )?;
    }
    put(z, "ppt/slideMasters/slideMaster1.xml", master)?;
    put(
        z,
        "ppt/slideMasters/_rels/slideMaster1.xml.rels",
        master_rel,
    )?;
    put(z, "[Content_Types].xml", types + "</Types>")?;
    put(z, "ppt/_rels/presentation.xml.rels", rels(links))?;
    put(
        z,
        "ppt/presentation.xml",
        format!(
            r#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="{REL}"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:notesMasterIdLst><p:notesMasterId r:id="rId2"/></p:notesMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="{}" cy="{}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#,
            em(d.w),
            em(d.h)
        ),
    )
}
type N<'a> = Node<'a, 'a>;
fn find<'a>(n: N<'a>, k: &str) -> Option<N<'a>> {
    n.descendants().find(|t| t.has_tag_name(k))
}
fn attr<'a>(n: N<'a>, k: &str) -> &'a str {
    n.attributes()
        .find(|v| v.name() == k)
        .map_or("", |a| a.value())
}
fn num(n: N, k: &str) -> f64 {
    attr(n, k).parse::<f64>().unwrap_or_default()
}
fn content(n: N) -> String {
    n.descendants()
        .filter(|p| p.has_tag_name("p"))
        .map(|p| {
            p.descendants()
                .filter(|n| n.is_text())
                .filter_map(|n| n.text())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn parse(s: &str) -> Res<Document<'_>> {
    Document::parse(s).map_err(msg)
}
type Z = ZipArchive<fs::File>;
fn links(z: &mut Z, path: &str) -> HashMap<String, String> {
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let mut out = HashMap::new();
    if let Ok(src) = xml(z, &format!("{dir}/_rels/{name}.rels"))
        && let Ok(doc) = parse(&src)
    {
        for r in doc.root_element().children().filter(Node::is_element) {
            if attr(r, "TargetMode") == "External" {
                if attr(r, "Type").ends_with("/hyperlink") && rich::url(attr(r, "Target")) {
                    out.insert(format!("url/{}", attr(r, "Id")), attr(r, "Target").into());
                }
                continue;
            }
            let mut p = PathBuf::from(dir);
            p.push(attr(r, "Target"));
            let mut norm = PathBuf::new();
            for c in p.components() {
                match c {
                    std::path::Component::ParentDir => {
                        norm.pop();
                    }
                    std::path::Component::Normal(v) => norm.push(v),
                    _ => {}
                }
            }
            let v = norm.to_string_lossy().to_string();
            out.insert(attr(r, "Id").into(), v.clone());
            out.insert(attr(r, "Type").rsplit('/').next().unwrap_or("").into(), v);
        }
    }
    out
}
fn pptcolor(n: N, k: &str) -> String {
    let Some(parent) = find(n, k) else {
        return String::new();
    };
    let Some(fill) = find(parent, "solidFill") else {
        return String::new();
    };
    if let Some(color) = find(fill, "srgbClr") {
        return format!("#{}", attr(color, "val"));
    }
    if let Some(c) = find(fill, "schemeClr") {
        return match attr(c, "val") {
            "lt1" | "bg1" => "#ffffff",
            "accent1" => "accent",
            "accent2" => "gold",
            _ => "ink",
        }
        .into();
    }
    String::new()
}
fn read_ppt(z: &mut Z, report: &mut Report) -> Res<Deck> {
    let mut d = Deck::default();
    d.slides.clear();
    let p = xml(z, "ppt/presentation.xml")?;
    let doc = parse(&p)?;
    let r = links(z, "ppt/presentation.xml");
    if let Some(sz) = find(doc.root(), "sldSz") {
        d.w = num(sz, "cx") / 9525.;
        d.h = num(sz, "cy") / 9525.
    }
    for id in doc.descendants().filter(|t| t.has_tag_name("sldId")) {
        let Some(path) = id.attribute((REL, "id")).and_then(|k| r.get(k)) else {
            continue;
        };
        let i = d.slides.len();
        let v = xml(z, path)?;
        let page = parse(&v)?;
        let rel = links(z, path);
        let mut s = Slide {
            hidden: matches!(attr(page.root_element(), "show"), "0" | "false"),
            bg: pptcolor(page.root(), "bg"),
            ..Default::default()
        };
        if let Some(t) = find(page.root(), "transition") {
            s.transition = if find(t, "fade").is_some() {
                1
            } else if find(t, "cover").is_some() {
                2
            } else if find(t, "push").is_some() {
                3
            } else {
                0
            };
            s.duration = attr(t, "dur")
                .parse::<u32>()
                .map(|ms| (ms as f64 / 1000.).min(60.))
                .unwrap_or(match attr(t, "spd") {
                    "slow" => 2.,
                    "med" => 1.,
                    _ => 0.5,
                });
        }
        if let Some(notes) = rel.get("notesSlide")
            && let Ok(b) = xml(z, notes)
            && let Ok(nd) = parse(&b)
        {
            // Impress may export notes as ordinary text boxes without p:ph.
            let mut body = vec![];
            let mut boxes = vec![];
            for p in nd.descendants().filter(|n| n.has_tag_name("sp")) {
                let text = content(p);
                if text.trim().is_empty() {
                    continue;
                }
                match find(p, "ph").map(|h| attr(h, "type")) {
                    Some("body") => body.push(text),
                    None => boxes.push(text),
                    _ => {}
                }
            }
            s.notes = if body.is_empty() { boxes } else { body }.join("\n")
        }
        let layout = rel
            .get("slideLayout")
            .and_then(|k| xml(z, k).ok())
            .unwrap_or_default();
        let layout = parse(&layout).ok();
        let layout_rel = rel
            .get("slideLayout")
            .map(|k| links(z, k))
            .unwrap_or_default();
        let master_src = layout_rel
            .get("slideMaster")
            .and_then(|k| xml(z, k).ok())
            .unwrap_or_default();
        let master = parse(&master_src).ok();
        let master_rel = layout_rel
            .get("slideMaster")
            .map(|k| links(z, k))
            .unwrap_or_default();
        let local = matches!(attr(page.root_element(), "showMasterSp"), "0" | "false");
        let mut style = d.style_only();
        if local {
            style.logo = Arc::default();
            style.numbers = false;
            style.footer.clear()
        }
        if let Some(l) = layout.as_ref() {
            let name = find(l.root(), "cSld").map_or("", |v| attr(v, "name"));
            s.layout_id = name
                .strip_prefix("Helion ")
                .or_else(|| name.strip_prefix("Meridian "))
                .and_then(|v| v.split_whitespace().next()?.parse::<usize>().ok())
                .filter(|v| *v < 8);
            if s.layout_id.is_none() {
                s.layout_id = match attr(l.root_element(), "type") {
                    "title" => Some(0),
                    "obj" | "tx" => Some(1),
                    "twoObj" | "twoColTx" => Some(2),
                    "titleOnly" => Some(4),
                    "blank" => Some(5),
                    _ => None,
                }
            }
        }
        if find(page.root(), "timing").is_some() {
            report.unsupported(i, tr("Animaciones"))
        }
        if find(page.root(), "transition").is_some() && s.transition == 0 {
            report.unsupported(i, tr("Transiciones"))
        }
        if s.bg.is_empty() {
            for src in [layout.as_ref(), master.as_ref()].into_iter().flatten() {
                s.bg = pptcolor(src.root(), "bg");
                if !s.bg.is_empty() {
                    break;
                }
            }
        }
        for (source, rel, level) in [
            (master.as_ref(), &master_rel, 0),
            (layout.as_ref(), &layout_rel, 1),
            (Some(&page), &rel, 2),
        ] {
            let Some(source) = source else { continue };
            if level == 0
                && (local
                    || layout
                        .as_ref()
                        .is_some_and(|l| attr(l.root_element(), "showMasterSp") == "0"))
            {
                continue;
            }

            for n in source.descendants().filter(|n| {
                matches!(
                    n.tag_name().name(),
                    "sp" | "pic" | "graphicFrame" | "cxnSp" | "contentPart"
                )
            }) {
                let ph = find(n, "ph");
                let name = find(n, "cNvPr").map_or("", |v| attr(v, "name"));
                let normalized = name
                    .strip_prefix("Meridian.")
                    .map(|suffix| format!("Helion.{suffix}"));
                let name = normalized.as_deref().unwrap_or(name);
                if level < 2
                    && ph
                        .is_some_and(|p| matches!(attr(p, "type"), "ftr" | "dt" | "sldNum" | "hdr"))
                {
                    continue;
                }
                if level == 0 && ph.is_some() {
                    continue;
                }
                if n.has_tag_name("contentPart")
                    || n.has_tag_name("graphicFrame")
                        && find(n, "chart").is_none()
                        && find(n, "tbl").is_none()
                {
                    report.unsupported(i, name);
                    continue;
                }
                if let Some(tag) = name.strip_prefix("Helion.png.") {
                    report.image(i, tag)
                }
                if name == "Helion.media"
                    || find(n, "videoFile").is_some()
                    || find(n, "audioFile").is_some()
                {
                    report.unsupported(i, tr("Audio y vídeo"))
                }
                if find(n, "custGeom").is_some() {
                    report.unsupported(i, "custGeom")
                }
                let title = ph.is_some_and(|p| matches!(attr(p, "type"), "title" | "ctrTitle"));
                let mut o = Obj::text(
                    &content(n),
                    65.,
                    if title { 48. } else { 190. },
                    d.w - 130.,
                    if title { 120. } else { d.h * 0.56 },
                    if title { 56. } else { 31. },
                    title,
                );
                let transform = find(n, "xfrm").or_else(|| {
                    let p = ph?;
                    let node = layout
                        .as_ref()?
                        .descendants()
                        .find(|v| v.has_tag_name("ph") && attr(*v, "idx") == attr(p, "idx"))?;
                    find(node.ancestors().find(|v| v.has_tag_name("sp"))?, "xfrm")
                });
                if let Some(x) = transform {
                    if let Some(off) = find(x, "off") {
                        o.x = num(off, "x") / 9525.;
                        o.y = num(off, "y") / 9525.
                    }
                    if let Some(ext) = find(x, "ext") {
                        o.w = (num(ext, "cx") / 9525.).max(1.);
                        o.h = (num(ext, "cy") / 9525.).max(1.)
                    }
                    o.angle = num(x, "rot") / 60000.
                }
                if let Some(chart) = find(n, "chart") {
                    let result = rel
                        .get(attr(chart, "id"))
                        .ok_or_else(|| tr("Datos no válidos").to_string())
                        .and_then(|k| xml(z, k))
                        .and_then(|src| charts::read_chart(&src, &mut o));
                    if let Err(reason) = result {
                        report.unsupported(i, &reason);
                        o.kind = "text".into();
                        o.text = format!("{} · {reason}", tr("Gráfico"));
                    }
                } else if let Some(img) = find(n, "blip") {
                    let Some(k) = rel.get(attr(img, "embed")) else {
                        report.unsupported(i, tr("Imagen"));
                        continue;
                    };
                    o.kind = "image".into();
                    let Ok(b) = bytes(z, k) else {
                        report.unsupported(i, k);
                        continue;
                    };
                    o.data = Arc::new(glib::base64_encode(&b).to_string());
                } else if let Some(tbl) = find(n, "tbl") {
                    o.kind = "table".into();
                    let widths = tbl
                        .descendants()
                        .filter(|n| n.has_tag_name("gridCol"))
                        .map(|n| num(n, "w"))
                        .collect::<Vec<_>>();
                    let heights = tbl
                        .children()
                        .filter(|n| n.has_tag_name("tr"))
                        .map(|n| num(n, "h"))
                        .collect::<Vec<_>>();
                    if widths.len() > 32 || heights.len() > 80 {
                        report.unsupported(i, tr(sheet::LIMIT));
                        continue;
                    }
                    let relative = |vals: Vec<f64>| {
                        let avg = vals.iter().sum::<f64>() / vals.len().max(1) as f64;
                        if avg > 0. && avg.is_finite() {
                            vals.iter().map(|v| (v / avg).clamp(0.1, 100.)).collect()
                        } else {
                            vec![]
                        }
                    };
                    o.sheet.widths = relative(widths);
                    o.sheet.heights = relative(heights);
                    for (r, row) in tbl
                        .children()
                        .filter(|v| v.has_tag_name("tr"))
                        .take(80)
                        .enumerate()
                    {
                        for (k, cell) in row
                            .children()
                            .filter(|v| v.has_tag_name("tc"))
                            .take(32)
                            .enumerate()
                        {
                            if matches!(attr(cell, "hMerge"), "1" | "true")
                                || matches!(attr(cell, "vMerge"), "1" | "true")
                            {
                                continue;
                            }
                            let vertical = (num(cell, "rowSpan") as usize).clamp(1, 80);
                            if vertical > 1 {
                                o.sheet.vertical.push((r, k, vertical))
                            }
                            if let Some(props) = find(cell, "tcPr")
                                && ["lnT", "lnR", "lnB", "lnL"]
                                    .iter()
                                    .any(|name| find(props, name).is_some())
                            {
                                o.sheet.edges.push((
                                    r,
                                    k,
                                    ["lnT", "lnR", "lnB", "lnL"].map(|name| pptcolor(props, name)),
                                ))
                            }
                            let span = (num(cell, "gridSpan") as usize).clamp(1, 32);
                            let bg = find(cell, "tcPr")
                                .and_then(|p| p.children().find(|v| v.has_tag_name("solidFill")))
                                .map(|v| pptcolor(v, "solidFill"))
                                .unwrap_or_default();
                            if span > 1 || !bg.is_empty() {
                                o.cells.push((r, k, span, bg))
                            }
                        }
                    }
                    o.text = tbl
                        .children()
                        .filter(|v| v.has_tag_name("tr"))
                        .map(|r| {
                            r.children()
                                .filter(|c| c.has_tag_name("tc"))
                                .map(|v| content(v).replace('\n', " "))
                                .collect::<Vec<_>>()
                                .join("\t")
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    o.size = find(tbl, "rPr")
                        .map(|p| num(p, "sz") / 75.)
                        .filter(|x| *x > 0.)
                        .unwrap_or(21.);
                } else {
                    if let Some(props) = find(n, "spPr") {
                        if props.children().any(|v| v.has_tag_name("solidFill")) {
                            o.fill = pptcolor(n, "spPr")
                        }
                        o.border = pptcolor(props, "ln");
                        if let Some(l) = find(props, "ln") {
                            o.stroke = (num(l, "w") / 9525.).max(1.)
                        }
                        if let Some(geom) = find(props, "prstGeom") {
                            let preset = attr(geom, "prst");
                            if preset == "roundRect"
                                && let Some(v) = find(geom, "gd")
                                    .and_then(|g| attr(g, "fmla").strip_prefix("val "))
                                    .and_then(|s| s.parse::<f64>().ok())
                            {
                                o.surface.rounding = Some((v / 500.).round().clamp(0., 100.) as u8);
                            }
                            o.kind = match preset {
                                "straightConnector1" => "line",
                                "rect"
                                    if !o.text.is_empty()
                                        && find(n, "cNvSpPr").is_some_and(|v| {
                                            matches!(attr(v, "txBox"), "1" | "true")
                                        }) =>
                                {
                                    "text"
                                }
                                _ => crate::shapes::ITEMS
                                    .iter()
                                    .find(|it| it.2 == preset)
                                    .map_or(
                                        if o.text.is_empty() { "rect" } else { "text" },
                                        |it| it.0,
                                    ),
                            }
                            .into();
                            if o.kind == "line"
                                && transform
                                    .and_then(|x| find(x, "ext"))
                                    .is_some_and(|e| num(e, "cy") == 0.)
                            {
                                o.h = 24.;
                                o.y -= o.h / 2.;
                            }
                        }
                    }
                    if let Some(r) = find(n, "rPr").or_else(|| find(n, "defRPr")) {
                        let sz = num(r, "sz");
                        if sz > 0. {
                            o.size = sz / 75.
                        }
                        o.bold = matches!(attr(r, "b"), "1" | "true");
                        o.italic = matches!(attr(r, "i"), "1" | "true");
                        o.underline = attr(r, "u") == "sng";
                        o.script = match num(r, "baseline") {
                            x if x > 0. => 1,
                            x if x < 0. => 2,
                            _ => 0,
                        };
                        o.strike = attr(r, "strike") == "sngStrike";
                        if let Some(f) = find(r, "latin") {
                            o.font = attr(f, "typeface").into()
                        }
                        let ink = pptcolor(r, r.tag_name().name());
                        if !ink.is_empty() {
                            o.ink = ink
                        }
                    }
                    if let Some(body) = find(n, "bodyPr") {
                        o.columns = (num(body, "numCol") as usize).clamp(1, 10);
                        o.fit = find(body, "noAutofit").is_none();
                    }
                    if let Some(a) = find(n, "pPr") {
                        if let Some(v) = find(a, "lnSpc").and_then(|l| find(l, "spcPct")) {
                            o.spacing = (num(v, "val") / 100000.).clamp(0.1, 10.);
                        }
                        if let Some(v) = find(a, "spcAft").and_then(|l| find(l, "spcPts")) {
                            o.gap = (num(v, "val") / 75.).clamp(0., 1000.);
                        }
                        o.list = if find(a, "buAutoNum").is_some() {
                            2
                        } else if find(a, "buChar").is_some() {
                            1
                        } else {
                            0
                        };
                        o.align = match attr(a, "algn") {
                            "ctr" => 1,
                            "r" => 2,
                            _ => 0,
                        }
                    }
                }
                if find(n, "txBody").is_some()
                    && !matches!(
                        o.kind.as_str(),
                        "table" | "image" | "bar" | "pie" | "plot" | "column"
                    )
                {
                    text::read_text(n, &mut o, &rel)
                }
                shapes::read(n, &mut o, report, i);
                if !name.starts_with("Helion.") {
                    o.name = name.into()
                }
                if let Some(p) = ph {
                    o.slot = if title {
                        "title"
                    } else {
                        match attr(p, "idx") {
                            "2" => "body2",
                            "3" => "head",
                            "4" => "head2",
                            "5" => "image",
                            _ => "body",
                        }
                    }
                    .into();
                    if level == 1 {
                        if let Some(l) = s.layout_id
                            && transform.is_some()
                        {
                            let size = find(n, "defRPr")
                                .map(|v| num(v, "sz") / 75.)
                                .filter(|v| *v > 0.)
                                .unwrap_or(o.size);
                            let key = format!("{l}:{}", o.slot);
                            let f = [
                                o.x / d.w,
                                o.y / d.h,
                                o.w / d.w,
                                o.h / d.h,
                                size / d.w.min(d.h),
                            ];
                            if design::valid(&[(key.clone(), f)].into()) {
                                d.frames.insert(key, f);
                            }
                        }
                        continue;
                    }
                }
                if matches!(name, "Helion.logo" | "Helion.footer" | "Helion.number") {
                    let key = &name["Helion.".len()..];
                    let target = if local { &mut style } else { &mut d };
                    let f = [
                        o.x / target.w,
                        o.y / target.h,
                        o.w / target.w,
                        o.h / target.h,
                        o.size / target.w.min(target.h),
                    ];
                    if design::valid(&[(key.to_string(), f)].into()) {
                        target.frames.insert(key.into(), f);
                    }
                    match key {
                        "logo" => target.logo = o.data,
                        "number" => target.numbers = true,
                        _ => target.footer = o.text,
                    }
                    continue;
                }
                if level < 2 {
                    report.add(i, "Elemento del patrón desvinculado", name);
                    o.locked = true
                }
                s.objects.push(o)
            }
        }
        if local {
            s.local = Some(style.brand())
        }
        d.slides.push(s)
    }
    d.validate()
}
const NS: &str = r#"xmlns:anim="urn:oasis:names:tc:opendocument:xmlns:animation:1.0" xmlns:smil="urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:chart="urn:oasis:names:tc:opendocument:xmlns:chart:1.0" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3""#;
fn od_inline(v: &str) -> String {
    esc(v)
        .replace(' ', "<text:s/>")
        .replace('\t', "<text:tab/>")
        .replace('\u{2028}', "<text:line-break/>")
}
fn od_content(n: N) -> Res<String> {
    od_paragraphs(n, &HashMap::new(), &mut Vec::new())
}
fn od_paragraphs(n: N, lists: &HashMap<&str, N>, paras: &mut Vec<Para>) -> Res<String> {
    let mut result = String::new();
    for (i, p) in n
        .descendants()
        .filter(|p| p.has_tag_name("p") || p.has_tag_name("h"))
        .enumerate()
    {
        if i > 0 {
            result.push('\n');
        }
        paras.push(lists::paragraph(p, lists));
        for el in p.descendants() {
            if el.is_text() {
                result.push_str(el.text().unwrap_or_default());
            }
            match el.tag_name().name() {
                "s" => {
                    let count = match attr(el, "c") {
                        "" => 1,
                        value => value
                            .parse::<usize>()
                            .ok()
                            .filter(|v| (1..=100_000).contains(v))
                            .ok_or("ODP · text:c")?,
                    };
                    result.extend(std::iter::repeat_n(' ', count));
                }
                "tab" => result.push('\t'),
                "line-break" => result.push('\n'),
                _ => {}
            }
            if result.len() > 4_000_000 {
                return Err("ODP · text".into());
            }
        }
    }
    Ok(result)
}
#[test]
fn od_spacing() {
    let doc = parse(
        r#"<p xmlns:text="urn:test">A<text:s text:c="3"/>B<text:tab/>C<text:line-break/>D</p>"#,
    )
    .unwrap();
    assert_eq!(od_content(doc.root()).unwrap(), "A   B\tC\nD");
}
fn odtext(v: &str) -> String {
    v.split('\n')
        .map(|s| format!("<text:p>{}</text:p>", od_inline(s)))
        .collect()
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum FormulaMode {
    Native,
    Inline,
    InlineEditable,
    Editable,
    Print,
}
fn odp(d: &Deck, z: &mut Archive, mode: FormulaMode) -> Res<()> {
    let portable = mode != FormulaMode::Native;
    let mime = "application/vnd.oasis.opendocument.presentation";
    z.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )
    .map_err(msg)?;
    z.write_all(mime.as_bytes()).map_err(msg)?;
    let mut manifest = format!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:media-type="{mime}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/>"#
    );
    let mut dashes = String::new();
    for (i, s) in d.slides.iter().enumerate() {
        for (j, o) in objects(s, i).iter().enumerate() {
            fills::definitions(o, &format!("s{i}_{j}"), z, &mut manifest, &mut dashes)?;
            if o.dashed && o.kind == "line" && o.outline.is_none() {
                let id = format!("s{i}_{j}");
                if let Some(pattern) = &o.odp_dash {
                    dashes += &pattern.definition(&id);
                } else {
                    dashes += &format!(
                        r#"<draw:stroke-dash draw:name="Dash{id}" draw:style="rect" draw:dots1="1" draw:dots1-length="6.75pt" draw:distance="4.5pt"/>"#
                    );
                }
            } else if o.dashed
                && let Some(p) = &o.outline
            {
                dashes += &format!(
                    r#"<draw:stroke-dash draw:name="Dashs{i}_{j}" draw:style="rect" draw:dots1="1" draw:dots1-length="{}%" draw:distance="{}%"/>"#,
                    p.dash[0], p.dash[1]
                );
            }
        }
    }
    let (shared, masters, names) = master::write(d, z, &mut manifest)?;
    let [top, bottom, left, right] = d.odp_margins.map(|v| v.clamp(0., 10000.) * 2.54 / 96.);
    put(
        z,
        "styles.xml",
        format!(
            r#"<office:document-styles {NS}><office:styles>{dashes}</office:styles><office:automatic-styles>{shared}<style:page-layout style:name="size"><style:page-layout-properties fo:margin-top="{top:.4}cm" fo:margin-bottom="{bottom:.4}cm" fo:margin-left="{left:.4}cm" fo:margin-right="{right:.4}cm" fo:page-width="{:.4}cm" fo:page-height="{:.4}cm" style:print-orientation="{}"/></style:page-layout></office:automatic-styles><office:master-styles>{masters}</office:master-styles></office:document-styles>"#,
            d.w * 2.54 / 96.,
            d.h * 2.54 / 96.,
            if d.w >= d.h { "landscape" } else { "portrait" }
        ),
    )?;
    let mut page_names = std::collections::HashSet::new();
    let (mut styles, mut slides) = (String::new(), String::new());
    for (i, s) in d.slides.iter().enumerate() {
        export::step(i)?;
        let scoped = d.local_style(i);
        let d = scoped.as_ref().unwrap_or(d);
        let transition = motion::transition(s);
        let opacity = s
            .bg_opacity
            .filter(|n| *n <= 100)
            .map(|n| format!(r#" draw:opacity="{n}%""#))
            .unwrap_or_default();
        styles += &format!(
            r##"<style:style style:name="bg{i}" style:family="drawing-page"><style:drawing-page-properties draw:background-size="border"{opacity} {transition} presentation:visibility="{}" draw:fill="solid" draw:fill-color="#{}"/></style:style>"##,
            if s.hidden { "hidden" } else { "visible" },
            hex(d, if s.bg.is_empty() { "paper" } else { &s.bg })
        );
        let base = if s.page_name.is_empty() {
            format!("Slide {}", i + 1)
        } else {
            s.page_name.clone()
        };
        let mut name = base.clone();
        let mut suffix = 1;
        while !page_names.insert(name.clone()) {
            suffix += 1;
            name = format!("{base} ({suffix})");
        }
        slides += &format!(
            r#"<draw:page xml:id="page{i}" draw:name="{}" draw:master-page-name="{}" draw:style-name="bg{i}">"#,
            esc(&name),
            names[i]
        );
        let mut active_group = 0;
        for (j, o) in objects(s, i).iter().enumerate() {
            let fitted = if matches!(mode, FormulaMode::Print | FormulaMode::Editable) {
                embedded::fit_print_matrix(o)
            } else if mode == FormulaMode::InlineEditable {
                embedded::fit_equality(o)
            } else {
                None
            };
            let o = fitted.as_ref().unwrap_or(o);
            // Keep neighboring group members together without changing stacking order.
            if active_group != o.group {
                if active_group != 0 {
                    slides += "</draw:g>";
                }
                if o.group != 0 {
                    slides += "<draw:g>";
                }
                active_group = o.group;
            }
            let id = if fitted.is_some() && mode == FormulaMode::InlineEditable {
                format!("{}s{i}_{j}", embedded::EQUALITY_STYLE)
            } else {
                format!("s{i}_{j}")
            };
            let marker = if o.kind == "media" {
                r#"draw:name="Helion.media""#.into()
            } else if !o.data.is_empty() && o.kind != "image" {
                format!(r#"draw:name="Helion.png.{}""#, esc(&o.kind))
            } else {
                String::new()
            };
            let target = motion::target(o, i, j);
            let location = if o.angle != 0.
                && matches!(o.kind.as_str(), "rect" | "ellipse" | "text" | "image")
            {
                vector::transform(o)
            } else {
                format!(
                    r#"svg:x="{}pt" svg:y="{}pt""#,
                    o.x * 0.75,
                    (o.y + crate::shapes::path_offset(o)) * 0.75
                )
            };
            let pos = format!(
                r#"xml:id="{target}" {location} svg:width="{}pt" svg:height="{}pt" draw:style-name="{id}""#,
                o.w * 0.75,
                o.h * 0.75
            );
            let mut stroke = if o.border.is_empty() {
                r#"draw:stroke="none""#.to_string()
            } else {
                format!(
                    r##"draw:stroke="solid" svg:stroke-color="#{}" svg:stroke-width="{}pt""##,
                    hex(d, &o.border),
                    o.stroke * 0.75
                )
            };
            if let Some(p) = &o.outline {
                let cap = ["butt", "round", "square"][p.cap.min(2) as usize];
                let join = ["miter", "round", "bevel"][p.join.min(2) as usize];
                stroke += &format!(r#" svg:stroke-linecap="{cap}" draw:stroke-linejoin="{join}""#);
            }
            if o.dashed && (o.outline.is_some() || o.kind == "line") {
                stroke = stroke.replace(
                    r#"draw:stroke="solid""#,
                    &format!(r#"draw:stroke="dash" draw:stroke-dash="Dash{id}""#),
                );
            }
            let source = original_png(o);
            let mut insets = lists::graphic(o);
            let icon = embedded::icon_source(o);
            if icon.is_some() {
                insets += r#" draw:ole-draw-aspect="4""#;
            }
            if source.is_some() && o.opacity < 1. {
                insets += &format!(r#" draw:image-opacity="{}%""#, o.opacity * 100.);
            }
            let family = esc(if o.font.is_empty() { &d.font } else { &o.font });
            styles += &format!(
                r##"<style:style style:family="graphic" style:name="{id}"><style:graphic-properties draw:fill="{}" draw:fill-color="#{}" draw:opacity="{:.0}%" {stroke}{insets}/><style:text-properties fo:font-family="{family}" fo:font-size="{}pt" fo:font-weight="{}" fo:color="#{}"/></style:style>"##,
                if o.fill.is_empty() { "none" } else { "solid" },
                hex(d, &o.fill),
                if o.kind == "image" {
                    100.
                } else {
                    100. * o.surface.alpha() * o.opacity
                },
                o.size * 0.75,
                if o.bold { "bold" } else { "normal" },
                hex(d, &o.ink)
            );
            styles += &format!(
                r##"<style:style style:name="t{id}" style:family="text"><style:text-properties fo:font-family="{family}" fo:font-size="{}pt" fo:font-weight="{}" fo:color="#{}" fo:font-style="{}"/></style:style>"##,
                o.size * 0.75,
                if o.bold { "bold" } else { "normal" },
                hex(d, &o.ink),
                if o.italic { "italic" } else { "normal" }
            );
            if let Some(p) = &o.outline {
                slides += &vector::element(o, p, &id, &target);
            } else if o.kind == "line" {
                let (sin, cos) = o.angle.to_radians().sin_cos();
                let (x, y) = o.center();
                let dx = cos * o.w / 2.;
                let dy = sin * o.w / 2.;
                slides += &format!(
                    r#"<draw:line xml:id="{target}" draw:style-name="{id}" svg:x1="{}pt" svg:y1="{}pt" svg:x2="{}pt" svg:y2="{}pt">{}</draw:line>"#,
                    (x - dx) * 0.75,
                    (y - dy) * 0.75,
                    (x + dx) * 0.75,
                    (y + dy) * 0.75,
                    odtext(&o.text)
                );
            } else if o.kind == "table" {
                let (paint, front) = if portable {
                    fills::backdrops(o, &id, &mut styles)
                } else {
                    Default::default()
                };
                if !paint.is_empty() || !front.is_empty() {
                    slides += &format!(r#"<draw:g draw:name="Helion.table.{id}">{paint}"#);
                }
                slides += &format!(
                    "<draw:frame {pos}>{}</draw:frame>",
                    od::table(d, o, &id, &mut styles, portable)
                );
                if !paint.is_empty() || !front.is_empty() {
                    slides += &front;
                    slides += "</draw:g>"
                }
            } else if let Some(data) = sheet::chart(o) {
                slides += &format!(
                    "<draw:frame {pos}>{}</draw:frame>",
                    od::chart(z, &mut manifest, &id, o, d, data)?
                )
            } else if let Some(link) = embedded::write_link(z, &mut manifest, &id, o)? {
                slides += &format!("<draw:frame {pos}>{link}</draw:frame>");
            } else if let Some(source) = icon
                && let Some(object) =
                    embedded::write(z, &mut manifest, FormulaMode::Native, &id, &source)?
            {
                slides += &format!("<draw:frame {pos}>{object}</draw:frame>");
            } else if is_image(o) {
                let k = format!("Pictures/{id}.png");
                let mut vector = String::new();
                if source.is_none()
                    && o.kind == "image"
                    && o.crop == 1.
                    && !o.oval
                    && !o.framed
                    && !o.shadow
                    && o.opacity == 1.
                    && (o.stroke == 0. || o.border.is_empty())
                    && o.data.len() < 1_400_000
                    && let Some(svg) = vector::basic_svg(&glib::base64_decode(o.data.as_str()))
                {
                    let path = format!("Pictures/{id}.svg");
                    put(z, &path, svg)?;
                    manifest += &format!(
                        r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="image/svg+xml"/>"#
                    );
                    vector = format!(
                        r#"<draw:image xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
                    );
                }
                let encoded = match source {
                    Some(bytes) => bytes,
                    None => raster(d, o, i)?,
                };
                put(z, &k, encoded)?;
                manifest += &format!(
                    r#"<manifest:file-entry manifest:full-path="{k}" manifest:media-type="image/png"/>"#
                );
                slides += &format!(
                    r#"<draw:frame {pos} {marker}>{vector}<draw:image xlink:href="{k}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
                )
            } else if o.kind == "rect" && (o.odp_radius.is_some() || o.angle != 0.) {
                let round = o.surface.rounding.unwrap_or(0).min(100);
                let radius = o
                    .odp_radius
                    .filter(|r| radius_percent(*r) == round)
                    .unwrap_or(u16::from(round) * 108);
                let geo = if radius > 0 {
                    format!(r#"draw:type="round-rectangle" draw:modifiers="{radius}""#)
                } else {
                    r#"draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N""#.into()
                };
                slides += &format!(
                    r#"<draw:custom-shape {pos}>{}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {geo}/></draw:custom-shape>"#,
                    odtext(&o.text)
                );
            } else if crate::shapes::lookup(&o.kind).is_some()
                && (!matches!(o.kind.as_str(), "rect" | "ellipse")
                    || o.kind == "rect" && o.surface.round() > 0.)
            {
                let path = crate::shapes::odf_path(o)?;
                slides += &format!(
                    r#"<draw:path {pos} draw:name="Helion.shape.{}" svg:viewBox="0 0 10000 10000" svg:d="{path}">{}</draw:path>"#,
                    o.kind,
                    odtext(&o.text)
                );
            } else if let Some(object) = embedded::write(z, &mut manifest, mode, &id, o)? {
                // Impress skips href-less OLE frames unless it can instantiate
                // a placeholder. Do not set presentation:class (would hide it).
                let hint = if matches!(mode, FormulaMode::Inline | FormulaMode::InlineEditable)
                    && object.starts_with("<draw:object")
                    && o.odp_embedded.as_deref() == Some("formula")
                {
                    r#" presentation:placeholder="true""#
                } else {
                    ""
                };
                slides += &format!("<draw:frame {pos}{hint}>{object}</draw:frame>");
            } else if o.kind == "text" {
                if let Some((png, _, _, _)) = &o.odp_marker {
                    let k = format!("Pictures/{id}_marker.png");
                    put(z, &k, png)?;
                    manifest += &format!(
                        r#"<manifest:file-entry manifest:full-path="{k}" manifest:media-type="image/png"/>"#
                    );
                }
                let text_style = if o.font_independent_spacing {
                    styles += &format!(
                        r#"<style:style style:name="F{id}" style:family="paragraph"><style:paragraph-properties style:font-independent-line-spacing="true"/></style:style>"#
                    );
                    format!(r#" draw:text-style-name="F{id}""#)
                } else {
                    String::new()
                };
                slides += &format!(
                    "<draw:frame {pos}{text_style}><draw:text-box>{}</draw:text-box></draw:frame>",
                    lists::write(o, &id, &mut styles, d)
                )
            } else {
                let tag = if o.kind == "ellipse" {
                    "ellipse"
                } else {
                    "rect"
                };
                slides += &format!(
                    "<draw:{tag} {pos} {marker}>{}</draw:{tag}>",
                    odtext(&o.text)
                        .replace(
                            "<text:p>",
                            &format!(r#"<text:p><text:span text:style-name="t{id}">"#)
                        )
                        .replace("</text:p>", "</text:span></text:p>")
                )
            }
        }
        if active_group != 0 {
            slides += "</draw:g>";
        }
        motion::write(s, i, &mut slides);
        slides += &format!(
            r#"<presentation:notes><draw:frame presentation:class="notes" svg:width="15cm" svg:height="10cm" svg:x="1cm" svg:y="12cm"><draw:text-box>{}</draw:text-box></draw:frame></presentation:notes></draw:page>"#,
            odtext(&s.notes)
        );
    }
    put(
        z,
        "META-INF/manifest.xml",
        manifest + "</manifest:manifest>",
    )?;
    put(
        z,
        "content.xml",
        format!(
            "<office:document-content {NS}><office:automatic-styles>{styles}</office:automatic-styles><office:body><office:presentation>{slides}</office:presentation></office:body></office:document-content>"
        ),
    )
}
fn unit(s: &str) -> f64 {
    for (suffix, f) in [
        ("cm", 96. / 2.54),
        ("mm", 96. / 25.4),
        ("pt", 96. / 72.),
        ("in", 96.),
        ("px", 1.),
    ] {
        if let Some(n) = s.strip_suffix(suffix) {
            return n.parse::<f64>().unwrap_or_default() * f;
        }
    }
    0.
}
fn line_properties<'a>(o: &mut Obj, styles: &HashMap<&str, N<'a>>, mut key: &'a str) -> &'a str {
    let mut chain = Vec::new();
    for _ in 0..32 {
        let Some(&style) = styles.get(key) else { break };
        if let Some(prop) = find(style, "graphic-properties") {
            chain.push(prop);
        }
        key = attr(style, "parent-style-name");
        if key.is_empty() {
            break;
        }
    }
    let mut visible = true;
    let mut dash_name = "";
    for prop in chain.into_iter().rev() {
        if !attr(prop, "stroke-dash").is_empty() {
            dash_name = attr(prop, "stroke-dash");
        }
        let color = attr(prop, "stroke-color");
        if !color.is_empty() {
            o.border = color.into();
        }
        let width = attr(prop, "stroke-width");
        if !width.is_empty() {
            o.stroke = unit(width).max(0.);
        }
        match attr(prop, "stroke") {
            "none" => visible = false,
            "solid" | "dash" => {
                visible = true;
                o.dashed = attr(prop, "stroke") == "dash";
            }
            _ => {}
        }
    }
    if !visible {
        o.border.clear();
    }
    dash_name
}

fn radius_percent(value: u16) -> u8 {
    ((value.min(10800) + 54) / 108) as u8
}
// A deck has one canvas. Prefer the first page's master over unused layouts.
fn page_layout<'a>(styles: N<'a>, master: &str) -> Option<N<'a>> {
    let layout = styles
        .descendants()
        .find(|n| n.has_tag_name("master-page") && !master.is_empty() && attr(*n, "name") == master)
        .map(|n| attr(n, "page-layout-name"))
        .unwrap_or("");
    styles
        .descendants()
        .find(|n| n.has_tag_name("page-layout") && !layout.is_empty() && attr(*n, "name") == layout)
        .and_then(|n| find(n, "page-layout-properties"))
        .or_else(|| {
            styles.descendants().find(|n| {
                n.has_tag_name("page-layout-properties")
                    && attr(*n, "print-orientation") == "landscape"
            })
        })
        .or_else(|| find(styles, "page-layout-properties"))
}

#[test]
fn first_page_master_overrides_unused_landscape() {
    let xml = parse(r#"<styles><page-layout name="old"><page-layout-properties print-orientation="landscape"/></page-layout><page-layout name="square"><page-layout-properties page-width="500cm"/></page-layout><master-page name="M" page-layout-name="square"/></styles>"#).unwrap();
    assert_eq!(
        attr(page_layout(xml.root(), "M").unwrap(), "page-width"),
        "500cm"
    );
    assert_eq!(
        attr(
            page_layout(xml.root(), "missing").unwrap(),
            "print-orientation"
        ),
        "landscape"
    );
}

fn read_odp(z: &mut Z, report: &mut Report) -> Res<Deck> {
    let mut d = Deck::default();
    d.slides.clear();
    let defs = xml(z, "styles.xml").unwrap_or_default();
    let shared = parse(&defs).ok();
    let s = xml(z, "content.xml")?;
    let doc = parse(&s)?;
    let first_master = find(doc.root(), "page")
        .map(|p| attr(p, "master-page-name"))
        .unwrap_or("");
    if let Some(p) = shared
        .as_ref()
        .and_then(|styles| page_layout(styles.root(), first_master))
    {
        d.odp_margins = ["margin-top", "margin-bottom", "margin-left", "margin-right"].map(|key| {
            let v = unit(attr(p, key));
            if v.is_finite() {
                v.clamp(0., 10000.)
            } else {
                0.
            }
        });
        let (w, h) = (unit(attr(p, "page-width")), unit(attr(p, "page-height")));
        if (10.0..=8192.).contains(&w) && (10.0..=8192.).contains(&h) {
            d.w = w;
            d.h = h
        }
    }
    let masters = shared
        .as_ref()
        .map(|doc| master::read(doc, z, &d))
        .transpose()?
        .unwrap_or_default();
    let mut fills = fills::Library::new(shared.as_ref(), &doc);
    let styles: HashMap<_, _> = shared
        .iter()
        .flat_map(|d| d.descendants())
        .filter(|v| attr(*v, "family") == "table-cell")
        .chain(doc.descendants())
        .filter(|v| v.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let named: inherit::Named = shared
        .iter()
        .flat_map(|d| d.descendants())
        .chain(doc.descendants())
        .filter(|n| n.has_tag_name("style"))
        .map(|n| ((attr(n, "family"), attr(n, "name")), n))
        .collect();
    let formats: HashMap<_, _> = shared
        .iter()
        .flat_map(|d| d.descendants())
        .chain(doc.descendants())
        .filter(|n| matches!(n.tag_name().name(), "date-style" | "time-style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let lists: HashMap<_, _> = shared
        .iter()
        .flat_map(|d| d.descendants())
        .chain(doc.descendants())
        .filter(|n| n.has_tag_name("list-style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let dash_styles: HashMap<_, _> = shared
        .iter()
        .flat_map(|d| d.descendants())
        .chain(doc.descendants())
        .filter(|n| n.has_tag_name("stroke-dash"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let line_styles: HashMap<_, _> = shared
        .iter()
        .flat_map(|d| d.descendants())
        .chain(doc.descendants())
        .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "graphic")
        .map(|n| (attr(n, "name"), n))
        .collect();
    let footers: HashMap<_, _> = doc
        .descendants()
        .filter(|n| n.has_tag_name("footer-decl"))
        .map(|n| (attr(n, "name"), n.text().unwrap_or("")))
        .collect();
    let pages = doc.descendants().filter(|v| v.has_tag_name("page"));
    let backgrounds = shared.as_ref().map(master::backgrounds).unwrap_or_default();
    let primary = if masters.contains_key("Helion0") {
        "Helion0"
    } else {
        pages
            .clone()
            .next()
            .map(|p| attr(p, "master-page-name"))
            .unwrap_or("")
    };
    if let Some(base) = masters.get(primary) {
        d = base.style_only();
    }
    // Skip only our fallback shapes with a matching native cell background.
    let cell_images: std::collections::HashSet<_> = doc
        .descendants()
        .filter(|v| v.has_tag_name("background-image"))
        .map(|v| attr(v, "href"))
        .collect();
    for p in pages {
        let i = d.slides.len();
        let name = attr(p, "name");
        let mut slide = Slide::default();
        if name != format!("Slide {}", i + 1) {
            slide.page_name = name.into();
        }
        let master_name = attr(p, "master-page-name");
        // Preserve mixed and oversized print layouts independently of the bounded GTK canvas.
        if let Some(layout) = shared
            .as_ref()
            .and_then(|styles| page_layout(styles.root(), master_name))
        {
            let size = ["page-width", "page-height"].map(|key| unit(attr(layout, key)));
            if size != [d.w, d.h] && size.iter().all(|v| (10.0..=18900.).contains(v)) {
                slide.odp_paper = Some(size);
            }
        }
        slide.bg = backgrounds
            .get(master_name)
            .copied()
            .unwrap_or_default()
            .into();
        let base = masters.get(master_name).unwrap_or(&d);
        let mut local = base.style_only();
        if let Some(value) = footers.get(attr(p, "use-footer-name")) {
            local.footer = (*value).to_owned();
        }
        if let Some(style) = styles.get(attr(p, "style-name"))
            && let Some(bg) = find(*style, "drawing-page-properties")
        {
            slide.hidden = attr(bg, "visibility") == "hidden";
            if attr(bg, "fill") == "none"
                || attr(bg, "background-visible") == "false" && attr(bg, "fill").is_empty()
            {
                slide.bg = "#ffffff".into();
            } else if !attr(bg, "fill-color").is_empty() {
                slide.bg = attr(bg, "fill-color").into();
                if attr(bg, "fill") == "solid" {
                    slide.bg_opacity = attr(bg, "opacity")
                        .strip_suffix('%')
                        .and_then(|v| v.parse::<u8>().ok())
                        .filter(|v| *v <= 100);
                }
            }
            motion::page_style(bg, &mut slide, i, report);
            if attr(bg, "display-footer") == "false" && !attr(p, "use-footer-name").is_empty() {
                local.footer.clear();
            }
            if attr(bg, "display-page-number") == "true" {
                local.numbers = true;
            }
            if attr(bg, "background-objects-visible") == "false" {
                local.master_svg = Arc::default();
                local.logo = Arc::default();
            }
        }
        if master_name != primary
            || local.numbers != d.numbers
            || local.footer != d.footer
            || local.master_svg != d.master_svg
            || local.logo != d.logo
        {
            slide.local = Some(local.brand());
        }
        let mut recovered = std::collections::HashSet::new();
        let mut overlays = HashMap::new();
        let mut ids = HashMap::new();
        for n in p.descendants().filter(|n| {
            n.is_element()
                && n.id() != p.id()
                && n.ancestors()
                    .skip(1)
                    .take_while(|v| *v != p)
                    .all(|v| v.has_tag_name("g"))
        }) {
            if n.has_tag_name("rect")
                && let Some(key) = attr(n, "name").strip_prefix("Helion.cell.")
                && ((attr(n, "style-name") == format!("Paint{key}")
                    && cell_images.contains(format!("Pictures/{key}.png").as_str()))
                    || recovered.contains(&n.id()))
            {
                continue;
            }
            if n.has_tag_name("g") {
                // Impress renames styles and strips the standard background
                // from the cell on save. Recover it from its grouped rectangle.
                if let Some(id) = attr(n, "name").strip_prefix("Helion.table.")
                    && let Some(frame) = n
                        .children()
                        .find(|f| f.has_tag_name("frame") && find(*f, "table").is_some())
                {
                    let prefix = format!("Helion.cell.Fill{id}x");
                    for rect in n.children().filter(|v| v.has_tag_name("rect")) {
                        let Some((r, c)) = attr(rect, "name")
                            .strip_prefix(&prefix)
                            .and_then(|k| k.split_once('_'))
                        else {
                            continue;
                        };
                        let (Ok(row), Ok(col)) = (r.parse::<usize>(), c.parse::<usize>()) else {
                            continue;
                        };
                        let style = attr(rect, "style-name");
                        if let Some(props) = line_styles
                            .get(style)
                            .and_then(|v| find(*v, "graphic-properties"))
                            && let Some(tile) = fills.resolve(z, |key| attr(props, key))
                        {
                            recovered.insert(rect.id());
                            overlays
                                .entry(frame.id())
                                .or_insert_with(Vec::new)
                                .push((row, col, tile));
                        }
                    }
                }
                if vector::placement(n).is_none() {
                    report.unsupported(i, "draw:transform")
                }
                continue;
            }
            let k = match n.tag_name().name() {
                "par" if attr(n, "node-type") == "timing-root" => continue,
                "notes" => {
                    slide.notes = od_content(
                        n.descendants()
                            .find(|v| attr(*v, "class") == "notes")
                            .unwrap_or(n),
                    )?;
                    continue;
                }
                "line" => "line",
                "ellipse" | "circle" => "ellipse",
                "path"
                    if let Some(item) = attr(n, "name")
                        .strip_prefix("Helion.shape.")
                        .or_else(|| attr(n, "name").strip_prefix("Meridian.shape."))
                        .and_then(crate::shapes::lookup) =>
                {
                    item.0
                }
                "rect" | "custom-shape" | "polygon" | "polyline" | "path" => "rect",
                "frame" => "text",
                _ => {
                    report.unsupported(i, n.tag_name().name());
                    continue;
                }
            };
            if matches!(attr(n, "name"), "Helion.media" | "Meridian.media") {
                report.unsupported(i, tr("Audio y vídeo"))
            }
            if let Some(plugin) = find(n, "plugin") {
                report.unsupported(i, attr(plugin, "mime-type"))
            }
            let mut o = Obj::new(
                k,
                unit(attr(n, "x")),
                unit(attr(n, "y")),
                unit(attr(n, "width")).max(1.),
                unit(attr(n, "height")).max(1.),
            );
            if n.has_tag_name("custom-shape")
                && let Some(geo) = find(n, "enhanced-geometry")
                && attr(geo, "type") == "round-rectangle"
            {
                let radius = attr(geo, "modifiers")
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse::<u16>().ok())
                    .unwrap_or(3600)
                    .min(10800);
                o.odp_radius = Some(radius);
                o.surface.rounding = Some(radius_percent(radius));
            }
            if n.has_tag_name("path")
                && (attr(n, "name").starts_with("Helion.shape.")
                    || attr(n, "name").starts_with("Meridian.shape."))
            {
                o.surface.rounding = n
                    .attributes()
                    .map(|a| a.value())
                    .find(|a| a.starts_with("radius-"))
                    .unwrap_or("")
                    .strip_prefix("radius-")
                    .and_then(|s| s.split('-').next()?.parse().ok());
            }
            if n.has_tag_name("line") {
                let [x, y, u, v] = ["x1", "y1", "x2", "y2"].map(|a| unit(attr(n, a)));
                o.w = (u - x).hypot(v - y).max(0.01);
                o.h = 2.;
                o.x = (x + u - o.w) / 2.;
                o.y = (y + v - o.h) / 2.;
                o.angle = (v - y).atan2(u - x).to_degrees();
                o.border = o.ink.clone();
            } else {
                o.y -= crate::shapes::path_offset(&o);
            }
            o.group = n
                .ancestors()
                .filter(|v| v.has_tag_name("g") && !attr(*v, "name").starts_with("Helion.table."))
                .last()
                .map_or(0, |v| v.range().start + 1);
            if !matches!(n.tag_name().name(), "polygon" | "polyline" | "path")
                && !attr(n, "transform").is_empty()
                && (n.has_tag_name("line") || vector::read_transform(n, &mut o).is_none())
            {
                report.unsupported(i, "draw:transform")
            }
            o.text = od_paragraphs(n, &lists, &mut o.paras)?;
            o.odp_bullets = lists::bullets(n, &lists);
            fields::read(n, &formats, &mut o);
            lists::decorations(n, &lists, z, &mut o);
            if o.paras.iter().all(|p| *p == Para::default()) {
                o.paras.clear();
            }
            if let Some(style) = styles.get(attr(n, "style-name")) {
                if let Some(t) = find(*style, "text-properties") {
                    o.font = attr(t, "font-family").to_owned();
                    o.size = unit(attr(t, "font-size")).max(12.);
                    o.bold = attr(t, "font-weight") == "bold";
                    o.ink = attr(t, "color").into()
                }
                if let Some(g) = find(*style, "graphic-properties") {
                    if let Some(percent) = attr(g, "opacity")
                        .strip_suffix('%')
                        .and_then(|s| s.parse::<u8>().ok())
                    {
                        o.surface.transparency = Some(100 - percent.min(100));
                    }
                    if attr(g, "fill") == "solid" {
                        o.fill = attr(g, "fill-color").into()
                    }
                    if attr(g, "stroke") == "solid" {
                        o.border = attr(g, "stroke-color").into();
                        o.stroke = unit(attr(g, "stroke-width")).max(0.1)
                    }
                }
            }
            if matches!(n.tag_name().name(), "polygon" | "polyline" | "path") {
                let prop = line_styles
                    .get(attr(n, "style-name"))
                    .and_then(|s| find(*s, "graphic-properties"));
                let dash = prop.and_then(|p| dash_styles.get(attr(p, "stroke-dash")).copied());
                if vector::polygon(n, &mut o, prop, dash).is_none() {
                    report.unsupported(i, n.tag_name().name());
                    continue;
                }
            }
            if matches!(
                n.tag_name().name(),
                "rect" | "ellipse" | "circle" | "custom-shape"
            ) {
                let mut key = attr(n, "style-name");
                let mut fill = None;
                let mut color = None;
                for _ in 0..32 {
                    let Some(&style) = line_styles.get(key) else {
                        break;
                    };
                    if let Some(g) = find(style, "graphic-properties") {
                        fill = fill.or_else(|| Some(attr(g, "fill")).filter(|v| !v.is_empty()));
                        color =
                            color.or_else(|| Some(attr(g, "fill-color")).filter(|v| !v.is_empty()));
                    }
                    key = attr(style, "parent-style-name");
                    if key.is_empty() {
                        break;
                    }
                }
                if fill == Some("solid")
                    && let Some(value) = color
                {
                    o.fill = value.into();
                }
                line_properties(&mut o, &line_styles, attr(n, "style-name"));
            }
            if n.has_tag_name("line") || o.outline.is_some() {
                let pattern = line_properties(&mut o, &line_styles, attr(n, "style-name"));
                if n.has_tag_name("line") && o.dashed {
                    o.odp_dash = dash_styles.get(pattern).copied().map(dash::Dash::read);
                }
            }
            if k == "text" {
                inherit::apply(n, &named, &mut o);
            }
            if let Some(span) =
                find(n, "span").or_else(|| find(n, "text-box").and_then(|b| find(b, "p")))
                && let Some(style) = styles.get(attr(span, "style-name"))
                && let Some(t) = find(*style, "text-properties")
            {
                let mut f = attr(t, "font-family");
                if f.is_empty() && k == "text" && find(n, "text-box").is_some() {
                    f = attr(t, "font-name");
                }
                if !f.is_empty() {
                    o.font = f.trim_matches(['\'', '"']).into()
                }
                let size = unit(attr(t, "font-size"));
                if size > 0. {
                    o.size = size
                }
                if attr(t, "use-window-font-color") == "true" {
                    o.ink = "#000000".into();
                }
                if !attr(t, "color").is_empty() {
                    o.ink = attr(t, "color").into()
                }
                if !attr(t, "font-weight").is_empty() {
                    o.bold = attr(t, "font-weight") == "bold"
                }
                o.italic = attr(t, "font-style") == "italic";
            }
            if let Some(frame) = find(n, "text-box") {
                lists::read_position(n, frame, &styles, &named, &mut o);
                lists::read_fonts(frame, &styles, &mut o);
            }
            let mut insert = |mut o: Obj| {
                vector::apply_groups(n, &mut o);
                for a in n.attributes().filter(|a| a.name() == "id") {
                    ids.insert(a.value(), slide.objects.len());
                }
                slide.objects.push(o)
            };
            if let Some(t) = find(n, "table") {
                o.kind = "table".into();
                match od::read_table(t, &mut o, &styles, false, Some((&mut fills, z)))
                    .and_then(|rows| sheet::set(&mut o, rows))
                {
                    Ok(()) => {
                        if let Some(paints) = overlays.remove(&n.id()) {
                            let rows = o.rows();
                            for (row, col, tile) in paints {
                                if rows.get(row).and_then(|r| r.get(col)).is_none() {
                                    continue;
                                }
                                if let Some(m) = o
                                    .sheet
                                    .metrics
                                    .iter_mut()
                                    .find(|m| m.row == row && m.col == col)
                                {
                                    if matches!(
                                        m.fill,
                                        None | Some(
                                            sheet::CellFill::Clear | sheet::CellFill::Tile { .. }
                                        )
                                    ) {
                                        m.fill = Some(tile);
                                    }
                                } else {
                                    o.sheet.metrics.push(sheet::CellMetrics {
                                        row,
                                        col,
                                        fill: Some(tile),
                                        padding: [None; 4],
                                        widths: [None; 4],
                                    });
                                }
                            }
                        }
                        insert(o);
                        continue;
                    }
                    Err(e) => {
                        report.unsupported(i, &e);
                        continue;
                    }
                }
            }
            let object = find(n, "object").or_else(|| find(n, "object-ole"));
            if let Some(obj) = object {
                if embedded::linked(z, n, obj, &mut o) {
                    insert(o);
                    continue;
                }
                let path = attr(obj, "href")
                    .trim_start_matches("./")
                    .trim_end_matches('/');
                let mut chart = o.clone();
                let part = xml(z, &format!("{path}/content.xml"));
                let icon = styles
                    .get(attr(n, "style-name"))
                    .and_then(|s| find(*s, "graphic-properties"))
                    .is_some_and(|g| attr(g, "ole-draw-aspect") == "4");
                let inline_math = obj
                    .children()
                    .find(|v| v.has_tag_name(("http://www.w3.org/1998/Math/MathML", "math")));
                if inline_math
                    .and_then(|root| embedded::read_node(root, &mut o))
                    .is_some()
                    || part
                        .as_ref()
                        .ok()
                        .and_then(|xml| embedded::read(xml, &mut o))
                        .is_some()
                {
                    o.odp_preview = embedded::preview(z, n, &o);
                    if inline_math.is_some()
                        && attr(n, "style-name").starts_with(embedded::EQUALITY_STYLE)
                        && o.odp_preview.as_ref().is_some()
                    {
                        embedded::adjust_equality(&mut o, -1.);
                    }
                    if !icon || embedded::as_icon(&mut o) {
                        insert(o);
                        continue;
                    }
                    o = chart.clone();
                }
                match part.and_then(|s| od::read_chart(&s, &mut chart)) {
                    Ok(()) => {
                        insert(chart);
                        continue;
                    }
                    Err(_) => report.unsupported(i, path),
                }
            }
            if let Some(img) = find(n, "image")
                && let Ok(b) = bytes(z, attr(img, "href").trim_start_matches("./"))
            {
                o.kind = "image".into();
                if let Some(alpha) = styles
                    .get(attr(n, "style-name"))
                    .and_then(|s| find(*s, "graphic-properties"))
                    .and_then(|g| attr(g, "image-opacity").strip_suffix('%'))
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| (0.0..=100.).contains(v))
                {
                    o.opacity = alpha / 100.;
                }
                if let Some(source) = attr(n, "name")
                    .strip_prefix("Helion.png.")
                    .or_else(|| attr(n, "name").strip_prefix("Meridian.png."))
                {
                    report.image(i, source)
                }
                if object.is_some() {
                    report.image(i, attr(img, "href"))
                }
                o.odp_stretch =
                    object.is_none() && o.kind == "image" && b.starts_with(b"\x89PNG\r\n\x1a\n");
                o.data = Arc::new(glib::base64_encode(&b).into())
            } else if let Some(img) = find(n, "image") {
                report.unsupported(i, attr(img, "href"));
                continue;
            } else if object.is_some() {
                continue;
            }
            insert(o)
        }
        motion::read(p, &mut slide, &ids, i, report);
        d.slides.push(slide)
    }
    d.validate()
}
pub fn read(p: &Path) -> Res<Deck> {
    import(p, &mut Report::default())
}
pub fn import(p: &Path, report: &mut Report) -> Res<Deck> {
    let mut z = ZipArchive::new(fs::File::open(p).map_err(msg)?).map_err(msg)?;
    if z.index_for_name("ppt/presentation.xml").is_some() {
        read_ppt(&mut z, report)
    } else if z.index_for_name("content.xml").is_some() {
        read_odp(&mut z, report)
    } else {
        let mut d = serde_json::from_slice::<Deck>(&bytes(&mut z, "presentation.json")?)
            .map_err(msg)?
            .validate()?;
        for (i, s) in d.slides.iter_mut().enumerate() {
            for (j, o) in s.objects.iter_mut().enumerate() {
                if o.kind == "media" && o.embedded {
                    o.payload = Arc::new(bytes(&mut z, &format!("media/{i}-{j}"))?);
                }
            }
        }
        d.recognize_layouts();
        Ok(d)
    }
}
pub fn write(d: &Deck, p: &Path, od: bool) -> Res<()> {
    atomic(p, &encode(d, od)?).map_err(msg)
}
pub(crate) fn hybrid(d: &Deck) -> Res<Vec<u8>> {
    hybrid_profile(d, true)
}
// Keep the portable PNG on each cell. Impress can bind the same image
// directly through its graphic properties instead of grouped rectangles.
pub(crate) fn hybrid_profile(d: &Deck, portable: bool) -> Res<Vec<u8>> {
    let mut copy = d.clone();
    let mut budget = 32 * 1024 * 1024;
    for slide in &mut copy.slides {
        for o in &mut slide.objects {
            fills::flatten_gradients(d, o, &mut budget)?;
        }
    }
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    odp(
        &copy,
        &mut z,
        if portable {
            FormulaMode::Inline
        } else {
            FormulaMode::Native
        },
    )?;
    Ok(z.finish().map_err(msg)?.into_inner())
}
pub(crate) fn print_odp(d: &Deck) -> Res<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    odp(d, &mut z, FormulaMode::Print)?;
    Ok(z.finish().map_err(msg)?.into_inner())
}
pub fn encode(d: &Deck, od: bool) -> Res<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    if od {
        let mode = if helion_core::styles::strict_odf() {
            FormulaMode::InlineEditable
        } else {
            FormulaMode::Editable
        };
        odp(d, &mut z, mode)?
    } else {
        ppt(d, &mut z)?
    }
    Ok(z.finish().map_err(msg)?.into_inner())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let dir = std::env::var_os("SLIDES_TEST")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join(glib::uuid_string_random().as_str()));
        fs::create_dir_all(&dir).unwrap();
        let mut d = Deck::default();
        d.slides[0].notes = "Anotación & ejemplo".into();
        let mut s = d.layout(4);
        s.objects.push(Obj {
            text: "Item\tAño\nA\t2026".into(),
            size: 24.,
            ..Obj::new("table", 80., 200., 480., 210.)
        });
        s.objects.push(Obj {
            text: "A\t2\nB\t5".into(),
            size: 22.,
            ..Obj::new("column", 630., 200., 420., 300.)
        });
        s.hidden = true;
        s.transition = 3;
        s.duration = 0.85;
        d.slides.push(s);
        d.numbers = true;
        let p = dir.join("Helion.mslide");
        fs::write(&p, files::native(&d).unwrap()).unwrap();
        assert_eq!(read(&p).unwrap(), d);
        files::pdf(&d, &dir.join("native.pdf"), 0).unwrap();
        for od in [false, true] {
            let path = dir.join(if od { "Basic.odp" } else { "Slides.pptx" });
            write(&d, &path, od).unwrap();
            let a = read(&path).unwrap();
            assert_eq!(a.slides.len(), 2);
            assert!(!a.slides[0].hidden && a.slides[1].hidden);
            let external = dir.join("external/Basic.odp");
            if od && external.exists() {
                let copy = read(&external).unwrap();
                assert!(!copy.slides[0].hidden && copy.slides[1].hidden);
            }
            assert_eq!(a.slides[0].notes, d.slides[0].notes);
            assert_eq!(a.slides[0].objects[0].text, d.slides[0].objects[0].text);
            assert_eq!(a.slides[1].objects[2].kind, "column");
            if !od {
                assert_eq!(a.slides[1].objects[2].text, "A\t2\nB\t5");
                assert_eq!(a.slides[1].transition, 3);
                assert_eq!(a.slides[1].duration, 0.85);
            }
            if !od {
                assert_eq!(a.slides[1].objects[1].text, d.slides[1].objects[1].text)
            }
        }
    }
}

#[test]
fn pptx_editable_elements() {
    let mut d = Deck::default();
    d.slides.clear();
    for (n, kind) in ["column", "bar", "plot", "pie"].iter().enumerate() {
        let mut s = d.layout(5);
        s.duration = 1.23;
        s.transition = n;
        s.objects.push(Obj {
            text: "R&D\t2.5\nPlan <B>\t7".into(),
            size: 20.,
            ..Obj::new(kind, 50., 80., 560., 440.)
        });
        s.objects.push(Obj {
            text: "A\tB\n1\t2".into(),
            cells: vec![(0, 0, 2, "#403566".into())],
            ..Obj::new("table", 658., 80., 550., 200.)
        });
        s.objects.push(Obj {
            text: "Uno\nDos".into(),
            list: 2,
            spacing: 1.2,
            gap: 4.,
            script: 1,
            columns: 2,
            fit: false,
            ..Obj::new("text", 658., 320., 550., 220.)
        });
        d.slides.push(s);
    }
    let dir = std::env::var_os("SLIDES_TEST")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("charts-{}.pptx", glib::uuid_string_random()));
    write(&d, &p, false).unwrap();
    let loaded = read(&p).unwrap();
    if std::env::var_os("SLIDES_TEST").is_none() {
        fs::remove_file(&p).unwrap()
    }
    assert_eq!(loaded.slides.len(), 4);
    for (s, t) in d.slides.iter().zip(loaded.slides) {
        assert_eq!(s.transition, t.transition);
        assert_eq!(s.objects[0].kind, t.objects[0].kind);
        assert_eq!(s.objects[0].text, t.objects[0].text);
        assert_eq!(s.objects[1].cells[0], t.objects[1].cells[0]);
        let a = &t.objects[2];
        assert_eq!(
            (a.list, a.spacing, a.gap, a.script, a.columns, a.fit),
            (2, 1.2, 4., 1, 2, false)
        );
    }
}

#[test]
fn rich_text_roundtrip() {
    let dir = std::env::var_os("SLIDES_TEST")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(glib::uuid_string_random().as_str()));
    fs::create_dir_all(&dir).unwrap();
    let mut deck = Deck::default();
    let mut o = Obj::text(
        "Helion Slides\nDiseña tu presentación\nConsulta la guía",
        104.,
        106.,
        1040.,
        510.,
        58.,
        false,
    );
    o.format_range(9, 15, |s| {
        s.bold = Some(true);
        s.italic = Some(true);
        s.underline = Some(true);
        s.ink = Some("#442276".into());
        s.size = Some(68.);
        s.highlight = "#ffd268".into()
    });
    let end = o.text.chars().count();
    o.format_range(end - 4, end, |s| {
        s.link = "https://example.org/?a=1&b=2".into()
    });
    o.paras = vec![
        Para::default(),
        Para { list: 2, level: 0 },
        Para { list: 1, level: 1 },
    ];
    deck.slides[0].objects = vec![o.clone()];
    let p = dir.join("Rich.mslide");
    fs::write(&p, files::native(&deck).unwrap()).unwrap();
    assert_eq!(read(&p).unwrap(), deck);
    let p = dir.join("Rich.pptx");
    write(&deck, &p, false).unwrap();
    let imported = read(&p).unwrap();
    let loaded = &imported.slides[0].objects[0];
    assert_eq!(o.text, loaded.text);
    assert_eq!(o.paras, loaded.paras);
    assert_eq!(o.style_at(9), loaded.style_at(9));
    assert_eq!(o.style_at(end - 1).link, loaded.style_at(end - 1).link);
    let pdf = dir.join("Rich.pdf");
    files::pdf(&deck, &pdf, 0).unwrap();
    let bytes = fs::read(pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF"));
    if let Ok(info) = std::process::Command::new("pdfinfo")
        .arg("-url")
        .arg(dir.join("Rich.pdf"))
        .output()
    {
        assert!(info.status.success());
        assert!(String::from_utf8_lossy(&info.stdout).contains("https://example.org/?a=1&b=2"));
    }
    if std::env::var_os("SLIDES_TEST").is_none() {
        fs::remove_dir_all(dir).unwrap()
    }
}

#[test]
fn hidden_layers_and_connectors_are_native_only() {
    let mut d = Deck::default();
    d.slides[0].objects = vec![
        Obj {
            name: "Notas".into(),
            hidden: true,
            ..Obj::text("Reservado", 90., 100., 250., 100., 24., false)
        },
        Obj::text("Visible", 350., 120., 240., 100., 24., false),
        Obj {
            connector: Some((0, 1)),
            ..Obj::new("line", 0., 0., 1., 1.)
        },
    ];
    let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("hidden.mslide");
    fs::write(&p, files::native(&d).unwrap()).unwrap();
    assert_eq!(read(&p).unwrap(), d);
    for od in [true, false] {
        let path = dir.join(if od { "hidden.odp" } else { "hidden.pptx" });
        write(&d, &path, od).unwrap();
        let check = read(&path).unwrap();
        assert_eq!(check.slides[0].objects.len(), 1);
        assert_eq!(check.slides[0].objects[0].text, "Visible");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
mod exchange {
    use super::*;
    pub(super) fn dir() -> PathBuf {
        let path = std::env::var_os("SLIDES_TEST")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join(glib::uuid_string_random().as_str()));
        fs::create_dir_all(&path).unwrap();
        path
    }
    #[test]
    fn oversized_master_keeps_separate_paper_on_resave() {
        let path = dir().join("Mixed.odp");
        let mut d = Deck::default();
        d.slides.push(Slide::default());
        d.slides[0].odp_paper = Some([18000., 18000.]);
        for _ in 0..2 {
            write(&d, &path, true).unwrap();
            d = read(&path).unwrap();
            let [w, h] = d.slides[0].odp_paper.unwrap();
            assert!((w - 18000.).abs() < 0.01 && w == h);
            assert!(d.w <= 8192. && d.h <= 8192.);
            assert_ne!(d.slides[0].odp_paper, d.slides[1].odp_paper);
        }
    }

    #[test]
    fn editable_odp() {
        let path = dir().join("Datos.odp");
        let mut d = read(Path::new("assets/Datos.mslide")).unwrap();
        d.slides.truncate(3);
        d.slides[0].notes = "Compara el gráfico y la tabla. Los datos son ficticios.".into();
        for o in &mut d.slides[0].objects {
            o.text = o.text.replace("0.7", "0.8")
        }
        d.slides[1].notes = "Compara la producción de enero en las dos plantas.".into();
        d.slides[2].notes = "Edita los valores directamente en la tabla.".into();
        write(&d, &path.with_extension("pptx"), false).unwrap();
        write(&d, &path, true).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(std::fs::read(&path).unwrap())).unwrap();
        let content = xml(&mut archive, "content.xml").unwrap();
        let tree = parse(&content).unwrap();
        let mut cells = tree
            .descendants()
            .filter(|n| n.has_tag_name("table-cell-properties"))
            .peekable();
        assert!(cells.peek().is_some());
        for cell in cells {
            assert_eq!(attr(cell, "vertical-align"), "middle");
            assert_eq!(attr(cell, "textarea-vertical-align"), "");
        }
        let mut imported = read(&path).unwrap();
        for i in [1, 2] {
            let orig = &d.slides[i].objects[1];
            let obj = &mut imported.slides[i].objects[1];
            assert_eq!(obj.kind, orig.kind);
            assert_eq!(obj.sheet.series, orig.sheet.series);
            assert_eq!(obj.sheet.stacked, orig.sheet.stacked);
            assert_eq!(obj.sheet.unit, orig.sheet.unit);
            assert_eq!(obj.sheet.vertical, orig.sheet.vertical);
            assert_eq!(obj.sheet.edges, orig.sheet.edges);
            assert_eq!(obj.text, orig.text);
            obj.text = obj.text.replace("24", "29");
        }
        let changed = path.with_file_name("Editado.odp");
        write(&imported, &changed, true).unwrap();
        let again = read(&changed).unwrap();
        assert!(again.slides[1].objects[1].text.contains("29"));
        assert_eq!(
            again.slides[2].objects[1].text,
            imported.slides[2].objects[1].text
        );
    }
    #[test]
    fn shapes_and_report() {
        let path = dir().join("Formas.pptx");
        let mut d = Deck::default();
        d.slides[0].objects = vec![
            Obj {
                fill: "#ff5500".into(),
                gradient: "#1256ef".into(),
                shadow: true,
                dashed: true,
                border: "#ffffff".into(),
                group: 8,
                opacity: 0.8,
                ..Obj::new("rect", 135., 100., 540., 142.)
            },
            Obj {
                oval: true,
                group: 8,
                crop: 1.4,
                crop_origin: [0.25, 0.72],
                data: Arc::new(glib::base64_encode(include_bytes!("../helion-slides.svg")).into()),
                ..Obj::new("image", 720., 92., 320., 245.)
            },
        ];
        write(&d, &path, false).unwrap();
        let a = read(&path).unwrap();
        let [p, q] = a.slides[0].objects.as_slice() else {
            panic!()
        };
        assert_eq!(p.gradient, "#1256ef");
        assert!(p.shadow && p.dashed && q.oval);
        assert_eq!(p.group, q.group);
        assert_ne!(p.group, 0);
        assert_eq!(p.opacity, 0.8);
        assert!((q.crop - 1.4).abs() < 0.001 && (q.crop_origin[0] - 0.25).abs() < 0.001);
        assert!((p.x - 135.).abs() < 0.01);
        d.slides[0].objects[1].kind = "TeX".into();
        write(&d, &path.with_file_name("Informe.pptx"), false).unwrap();
        let mut report = Report::default();
        import(&path.with_file_name("Informe.pptx"), &mut report).unwrap();
        assert!(report.0[&0].iter().any(|v| v.contains("TeX")));
    }
    #[test]
    #[ignore = "Requires external PowerPoint and Impress fixtures in SLIDES_TEST"]
    fn interoperability() {
        let dir = dir();
        for name in [
            "SampleShow.pptx",
            "lo/SampleShow.odp",
            "lo/Basic.odp",
            "lo/Datos.odp",
            "lo/Datos.pptx",
        ] {
            let mut warnings = Report::default();
            let mut d = import(&dir.join(name), &mut warnings).unwrap();
            if name.contains("Datos") {
                assert!(d.slides[1].notes.contains("Compara la producción"));
            }
            eprintln!(
                "{name}: {} slides, {} reports",
                d.slides.len(),
                warnings.0.len()
            );
            if name.contains("Datos") {
                let graph = d.slides[1]
                    .objects
                    .iter_mut()
                    .find(|v| sheet::chart(v).is_some())
                    .expect("chart");
                eprintln!("{:?} {}", graph.sheet.series, graph.text);
                assert_eq!(graph.sheet.series.len(), 2);
                graph.text = graph.text.replace("24", "31");
                let table = d.slides[2]
                    .objects
                    .iter_mut()
                    .find(|v| v.kind == "table")
                    .unwrap();
                table.text = table.text.replace("24", "31");
            }
            if name.contains("SampleShow") {
                assert!(
                    d.slides[0]
                        .notes
                        .contains("I am the notes of the first slide")
                )
            }
            let o = d.slides[0]
                .objects
                .iter_mut()
                .find(|o| !o.text.trim().is_empty() && o.kind == "text")
                .unwrap();
            if name.contains("SampleShow") {
                assert!(o.text.contains("Title of the first slide"))
            }
            o.text += " · 08";
            let title = o.clone();
            let od = name.ends_with(".odp");
            let path = dir.join(format!("return-{}", name.replace('/', "-")));
            write(&d, &path, od).unwrap();
            let a = read(&path).unwrap();
            assert_eq!(a.slides.len(), d.slides.len());
            let v = a.slides[0]
                .objects
                .iter()
                .find(|v| v.text == title.text)
                .unwrap();
            for delta in [v.x - title.x, v.y - title.y, v.w - title.w, v.h - title.h] {
                assert!(delta.abs() < 0.1)
            }
            for (s, t) in d.slides.iter().zip(&a.slides) {
                assert_eq!(s.notes, t.notes);
                assert_eq!(s.transition, t.transition)
            }
            if name.contains("Datos") {
                for i in [1, 2] {
                    assert!(
                        a.slides[i]
                            .objects
                            .iter()
                            .any(|v| sheet::supported(v) && v.text.contains("31"))
                    )
                }
            }
        }
    }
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
        if path.extension().and_then(|v| v.to_str()) != Some("odp") {
            continue;
        }
        if let Some(dir) = std::env::var_os("HELION_LIBREOFFICE") {
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                hybrid_profile(&read(&path).unwrap(), false).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_HYBRID") {
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                hybrid(&read(&path).unwrap()).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_VISUAL") {
            let bytes = crate::files::visual(&read(&path).unwrap()).unwrap();
            std::fs::write(
                std::path::Path::new(&dir).join(path.file_name().unwrap()),
                bytes,
            )
            .unwrap();
        }
        let result = (|| -> std::result::Result<Vec<u8>, String> { encode(&read(&path)?, true) })();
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
fn named_diagonals() {
    let mut d = Deck::default();
    let mut line = Obj::new("line", 110., 180., 325., 2.);
    line.angle = -57.;
    line.border = "#443377".into();
    d.slides = vec![
        Slide {
            page_name: "A & B".into(),
            objects: vec![line],
            ..Default::default()
        };
        2
    ];
    let path = exchange::dir().join("Diagonal.odp");
    write(&d, &path, true).unwrap();
    let copy = read(&path).unwrap();
    assert_eq!(copy.slides[0].page_name, "A & B");
    assert_eq!(copy.slides[1].page_name, "A & B (2)");
    let obj = &copy.slides[0].objects[0];
    assert_eq!(obj.kind, "line");
    assert!((obj.angle + 57.).abs() < 0.001);
    assert!((obj.x - 110.).abs() < 0.001 && (obj.y - 180.).abs() < 0.001);
}

#[test]
fn inherited_line_style() {
    let doc=parse(r##"<root><style name="base"><graphic-properties stroke="solid" stroke-width="3pt" stroke-color="#127a02"/></style><style name="derived" parent-style-name="base"><graphic-properties/></style></root>"##).unwrap();
    let styles = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut o = Obj::default();
    line_properties(&mut o, &styles, "derived");
    assert_eq!(o.border, "#127a02");
    assert_eq!(o.stroke, 4.);
}

#[test]
fn impress_bullet_only_on_first_paragraph() {
    let doc=parse(r#"<doc><list-style name="L"><list-level-style-bullet level="1" bullet-char="•"/></list-style><list style-name="L"><list-item><p>One</p><p>More</p></list-item><list-item><p>Two</p></list-item></list></doc>"#).unwrap();
    let styles = HashMap::from([("L", find(doc.root(), "list-style").unwrap())]);
    let mut paras = vec![];
    assert_eq!(
        od_paragraphs(doc.root(), &styles, &mut paras).unwrap(),
        "One\nMore\nTwo"
    );
    assert_eq!(paras.iter().map(|p| p.list).collect::<Vec<_>>(), [1, 0, 1]);
}

#[test]
fn fitted_png_keeps_source_and_editable_opacity() {
    let mut obj = Obj::new("image", 0., 0., 80., 80.);
    obj.data = Arc::new("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=".into());
    assert_eq!(
        original_png(&obj).unwrap(),
        glib::base64_decode(obj.data.as_str())
    );
    obj.crop = 1.5;
    assert!(original_png(&obj).is_none());
    obj.crop = 1.;
    obj.w = 140.;
    assert!(original_png(&obj).is_none());
    obj.odp_stretch = true;
    obj.opacity = 0.49;
    let mut d = Deck::default();
    d.slides[0].objects = vec![obj.clone()];
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for _ in 0..2 {
        write(&d, &path, true).unwrap();
        d = read(&path).unwrap();
        let out = &d.slides[0].objects[0];
        assert_eq!(out.opacity, 0.49);
        assert_eq!(out.data, obj.data);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn custom_odp_bullets_survive_edit() {
    let mut d = Deck::default();
    let mut o = Obj::new("text", 10., 10., 300., 90.);
    o.text = "one\ntwo".into();
    o.paras = vec![Para { list: 1, level: 0 }, Para { list: 1, level: 1 }];
    let mut marks = [None; 9];
    marks[0] = Some('●');
    marks[1] = Some('−');
    o.odp_bullets = Some(marks);
    o.odp_bullet_styles.get_or_insert_with(Default::default)[0] = Some(BulletStyle {
        font: "StarSymbol".into(),
        percent: 45,
        left: 0.,
        width: 17.,
    });
    d.slides[0].objects = vec![o];
    let dir = std::env::temp_dir();
    let path = dir.join(format!("{}.odp", glib::uuid_string_random()));
    for _ in 0..2 {
        write(&d, &path, true).unwrap();
        d = read(&path).unwrap();
        let o = &mut d.slides[0].objects[0];
        assert_eq!(o.prefixes(), ["●", "−"]);
        assert_eq!(
            o.odp_bullet_styles.as_ref().unwrap()[0]
                .as_ref()
                .unwrap()
                .percent,
            45
        );
        o.text.push('!');
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn numbered_labels_keep_spacing_and_punctuation() {
    let mut d = Deck::default();
    let mut o = Obj::new("text", 10., 10., 300., 90.);
    o.text = "First".into();
    o.paras = vec![Para { list: 2, level: 0 }];
    o.odp_numbers.get_or_insert_with(Default::default)[0] = Some(OdpNumber {
        kind: '1',
        prefix: "(".into(),
        suffix: ")".into(),
        left: 4.,
        width: 19.,
    });
    d.slides[0].objects = vec![o];
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    write(&d, &path, true).unwrap();
    let copy = read(&path).unwrap();
    let saved = &copy.slides[0].objects[0];
    assert_eq!(saved.prefixes(), ["(1)"]);
    assert_eq!(
        saved.odp_numbers.as_ref().unwrap()[0]
            .as_ref()
            .unwrap()
            .width,
        19.
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn odp_background_opacity() {
    let path = exchange::dir().join("opacity.odp");
    let mut d = read(std::path::Path::new("assets/Datos.mslide")).unwrap();
    d.slides[0].bg = "#729fcf".into();
    d.slides[0].bg_opacity = Some(58);
    write(&d, &path, true).unwrap();
    let copy = read(&path).unwrap();
    assert_eq!(copy.slides[0].bg_opacity, Some(58));
    assert_eq!(copy.slides[1].bg_opacity, None);
}
