// Native DrawingML charts. Keep the visual finish in a private extension,
// while the editable series, labels and placement use Excel's own elements.
use super::*;
use crate::records::Block;
use charts::{COLORS, Chart};
use roxmltree::Document;
use std::collections::BTreeMap;
use validation::xml;
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DRAW: &str = "http://schemas.openxmlformats.org/drawingml/2006";
const EXTRA: &str = "urn:helion:sheets:chart:v1";
fn chart_xml(m: &Book, s: u32, ch: &Chart) -> String {
    let name = xml(&m.get_model().workbook.worksheets[s as usize]
        .name
        .replace('\'', "''"));
    let formula = |c| format!("'{name}'!${0}${1}:${0}${2}", col(c), ch.start, ch.end);
    let title = xml(&ch.title);
    let categories = formula(ch.category);
    let values = formula(ch.values);
    let set = COLORS[ch.palette];
    let points = ch.points(m, s, false);
    let n = points.len();
    let mut cats = String::new();
    let mut vals = String::new();
    let mut styles = String::new();
    for (i, (label, num)) in points.iter().enumerate() {
        cats += &format!(r#"<c:pt idx="{i}"><c:v>{}</c:v></c:pt>"#, xml(label));
        if let Some(v) = num {
            vals += &format!(r#"<c:pt idx="{i}"><c:v>{v}</c:v></c:pt>"#)
        }
        if ch.kind != 2 {
            styles += &format!(
                r#"<c:dPt><c:idx val="{i}"/><c:spPr><a:solidFill><a:srgbClr val="{}"/></a:solidFill></c:spPr></c:dPt>"#,
                &set[i % 6][1..]
            )
        }
    }
    let (tag, start, end) = match ch.kind {
        0 => (
            "barChart",
            r#"<c:barDir val="col"/><c:grouping val="clustered"/>"#,
            "",
        ),
        1 => (
            "barChart",
            r#"<c:barDir val="bar"/><c:grouping val="clustered"/>"#,
            "",
        ),
        2 => ("lineChart", r#"<c:grouping val="standard"/>"#, ""),
        3 => ("pieChart", "", ""),
        _ => ("doughnutChart", "", r#"<c:holeSize val="58"/>"#),
    };
    if ch.kind == 2 {
        styles = format!(
            r#"<c:spPr><a:ln w="28575"><a:solidFill><a:srgbClr val="{}"/></a:solidFill></a:ln></c:spPr><c:marker><c:symbol val="circle"/></c:marker>"#,
            &set[0][1..]
        )
    }
    let axis = if ch.kind < 3 {
        r#"<c:axId val="1"/><c:axId val="2"/>"#
    } else {
        ""
    };
    let (cat, val) = if ch.kind == 1 { ("l", "b") } else { ("b", "l") };
    let axes = if ch.kind < 3 {
        format!(
            r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:axPos val="{cat}"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:axPos val="{val}"/><c:majorGridlines/><c:crossAx val="1"/></c:valAx>"#
        )
    } else {
        String::new()
    };
    let legend = if ch.kind >= 3 {
        r#"<c:legend><c:legendPos val="r"/></c:legend>"#
    } else {
        ""
    };
    let show = u8::from(ch.labels && ch.kind < 3);
    let pct = u8::from(ch.labels && ch.kind >= 3);
    let extra = xml(&serde_json::to_string(ch).unwrap_or_default());
    format!(
        r#"<c:chartSpace xmlns:c="{DRAW}/chart" xmlns:a="{DRAW}/main"><c:chart><c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{title}</a:t></a:r></a:p></c:rich></c:tx></c:title><c:plotArea><c:layout/><c:{tag}>{start}<c:varyColors val="1"/><c:ser><c:idx val="0"/><c:order val="0"/><c:tx><c:v>{title}</c:v></c:tx>{styles}<c:cat><c:strRef><c:f>{categories}</c:f><c:strCache><c:ptCount val="{n}"/>{cats}</c:strCache></c:strRef></c:cat><c:val><c:numRef><c:f>{values}</c:f><c:numCache><c:formatCode>General</c:formatCode><c:ptCount val="{n}"/>{vals}</c:numCache></c:numRef></c:val></c:ser><c:dLbls><c:showLegendKey val="0"/><c:showVal val="{show}"/><c:showCatName val="0"/><c:showSerName val="0"/><c:showPercent val="{pct}"/></c:dLbls>{end}{axis}</c:{tag}>{axes}</c:plotArea>{legend}<c:plotVisOnly val="1"/></c:chart><c:extLst><c:ext uri="{{0688498C-12D8-4618-AC33-0B1723BF72D3}}"><hs:finish xmlns:hs="{EXTRA}">{extra}</hs:finish></c:ext></c:extLst></c:chartSpace>"#
    )
}
#[derive(Default)]
pub struct Parts {
    pub date_sheets: String,
    pub dynamic_sources: BTreeMap<String, (String, String)>,
    pub projections: BTreeMap<String, String>,
    pub files: BTreeMap<String, String>,
    pub types: String,
    pub tables: Vec<(u32, Block, String)>,
    pub timeline_names: Vec<String>,
    pub slicer_names: Vec<String>,
    pub slicer_sheets: BTreeMap<u32, String>,
    pub pivot_charts: BTreeMap<u32, Vec<(usize, String)>>,
}
impl Parts {
    pub fn build(m: &Book) -> Self {
        let mut out = Self::default();
        let mut id = 0;
        for s in 0..m.get_worksheets_properties().len() as u32 {
            let Some(d) = m.settings(s) else { continue };
            if d.charts.is_empty() {
                continue;
            }
            let num = s + 1;
            let mut drawing = format!(
                r#"<xdr:wsDr xmlns:xdr="{DRAW}/spreadsheetDrawing" xmlns:a="{DRAW}/main" xmlns:c="{DRAW}/chart" xmlns:r="{OFFICE}">"#
            );
            let mut links = format!(r#"<Relationships xmlns="{PKG}">"#);
            for (index, ch) in d.charts.iter().enumerate() {
                id += 1;
                if ch.pivot.is_some() {
                    out.pivot_charts
                        .entry(s)
                        .or_default()
                        .push((index + 1, format!("xl/charts/chart{id}.xml")));
                }
                let (r, c) = (ch.anchor.0 - 1, ch.anchor.1 - 1);
                drawing += &format!(
                    r#"<xdr:oneCellAnchor><xdr:from><xdr:col>{c}</xdr:col><xdr:colOff>57150</xdr:colOff><xdr:row>{r}</xdr:row><xdr:rowOff>57150</xdr:rowOff></xdr:from><xdr:ext cx="5143500" cy="2647950"/><xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{id}" name="Gráfico {id}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="{DRAW}/chart"><c:chart r:id="rId{id}"/></a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:oneCellAnchor>"#
                );
                links += &format!(
                    r#"<Relationship Id="rId{id}" Type="{OFFICE}/chart" Target="../charts/chart{id}.xml"/>"#
                );
                out.types += &format!(
                    r#"<Override PartName="/xl/charts/chart{id}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.chart+xml"/>"#
                );
                out.files
                    .insert(format!("xl/charts/chart{id}.xml"), chart_xml(m, s, ch));
            }
            out.types += &format!(
                r#"<Override PartName="/xl/drawings/drawing{num}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#
            );
            out.files.insert(
                format!("xl/drawings/drawing{num}.xml"),
                drawing + "</xdr:wsDr>",
            );
            out.files.insert(
                format!("xl/drawings/_rels/drawing{num}.xml.rels"),
                links + "</Relationships>",
            );
            out.files.insert(format!("xl/worksheets/_rels/sheet{num}.xml.rels"),format!(r#"<Relationships xmlns="{PKG}"><Relationship Id="rHelionDrawing" Type="{OFFICE}/drawing" Target="../drawings/drawing{num}.xml"/></Relationships>"#));
        }
        out
    }
}
fn related(path: &str, id: &str, read: &mut impl FnMut(&str) -> Res<String>) -> Option<String> {
    let (dir, file) = path.rsplit_once('/')?;
    let rels = read(&format!("{dir}/_rels/{file}.rels")).ok()?;
    let doc = Document::parse(&rels).ok()?;
    let node = doc.descendants().find(|n| n.attribute("Id") == Some(id))?;
    if node.attribute("TargetMode") == Some("External") {
        return None;
    }
    let target = node.attribute("Target")?;
    let mut parts: Vec<_> = if target.starts_with('/') {
        vec![]
    } else {
        dir.split('/').collect()
    };
    for v in target.split('/') {
        match v {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(v),
        }
    }
    Some(parts.join("/"))
}
fn parse_chart(t: &str, anchor: Pos, sheet: &str) -> Option<Chart> {
    let doc = Document::parse(t).ok()?;
    let tag = |name: &str| doc.descendants().find(|n| n.has_tag_name(name));
    let kind = if tag("barChart").is_some() {
        usize::from(tag("barDir")?.attribute("val") == Some("bar"))
    } else if tag("lineChart").is_some() {
        2
    } else if tag("pieChart").is_some() {
        3
    } else if tag("doughnutChart").is_some() {
        4
    } else {
        return None;
    };
    if doc.descendants().filter(|n| n.has_tag_name("ser")).count() != 1 {
        return None;
    }
    let range = |key: &str| -> Option<(Pos, Pos)> {
        let f = tag(key)?
            .descendants()
            .find(|n| n.has_tag_name("f"))?
            .text()?;
        let (name, span) = f.rsplit_once('!')?;
        if name != sheet && name != format!("'{}'", sheet.replace('\'', "''")) {
            return None;
        }
        let span = span.replace('$', "");
        let (a, b) = span.split_once(':').unwrap_or((&span, &span));
        Some((parse(a)?, parse(b)?))
    };
    let ((start, category), (end, c)) = range("cat")?;
    let ((top, values), (bottom, v)) = range("val")?;
    if c != category || v != values || top != start || bottom != end || category == values {
        return None;
    }
    let extra = doc
        .descendants()
        .find(|n| n.has_tag_name((EXTRA, "finish")))
        .and_then(|n| n.text())
        .and_then(|t| serde_json::from_str::<Chart>(t).ok())
        .filter(Chart::valid);
    let title = tag("title")
        .map(|n| {
            n.descendants()
                .filter(|t| t.has_tag_name("t"))
                .filter_map(|t| t.text())
                .collect()
        })
        .unwrap_or_default();
    let ch = Chart {
        pivot: extra.as_ref().and_then(|v| v.pivot),
        title,
        kind,
        anchor,
        start,
        end,
        category,
        values,
        finish: extra.as_ref().map_or(0, |c| c.finish),
        palette: extra.as_ref().map_or(0, |c| c.palette),
        projection: extra.as_ref().map(|ch| ch.projection).unwrap_or_default(),
        depth: extra.is_some_and(|c| c.depth),
        labels: ["showVal", "showPercent"]
            .iter()
            .any(|v| tag(v).is_some_and(|n| matches!(n.attribute("val"), Some("1" | "true")))),
    };
    ch.valid().then_some(ch)
}
pub fn read(
    m: &mut Book,
    s: u32,
    pending: &mut Vec<(u32, usize)>,
    sheet_path: &str,
    t: &str,
    read: &mut impl FnMut(&str) -> Res<String>,
) {
    let Ok(doc) = Document::parse(t) else { return };
    let Some(id) = doc
        .descendants()
        .find(|n| n.has_tag_name("drawing"))
        .and_then(|n| n.attribute((OFFICE, "id")))
    else {
        return;
    };
    let Some(path) = related(sheet_path, id, read) else {
        return;
    };
    let Ok(data) = read(&path) else { return };
    let Ok(drawing) = Document::parse(&data) else {
        return;
    };
    for obj in drawing.root_element().children().filter(|n| n.is_element()) {
        let Some(from) = obj.children().find(|n| n.has_tag_name("from")) else {
            continue;
        };
        let num = |tag: &str| {
            from.children()
                .find(|n| n.has_tag_name(tag))?
                .text()?
                .parse::<i32>()
                .ok()?
                .checked_add(1)
        };
        let (Some(r), Some(c)) = (num("row"), num("col")) else {
            continue;
        };
        let Some(id) = obj
            .descendants()
            .find(|n| n.has_tag_name("chart"))
            .and_then(|n| n.attribute((OFFICE, "id")))
        else {
            continue;
        };
        let Some(chart) = related(&path, id, read) else {
            continue;
        };
        if let Ok(t) = read(&chart)
            && let Some(ch) = parse_chart(
                &t,
                (r, c),
                &m.get_model().workbook.worksheets[s as usize].name,
            )
        {
            let charts = &mut m.settings_mut(s).charts;
            if ch.pivot.is_none()
                && t.contains("pivotSource")
                && let Ok(doc) = Document::parse(&t)
                && let Some(name) = doc
                    .descendants()
                    .find(|x| x.has_tag_name("pivotSource"))
                    .and_then(|n| n.children().find(|v| v.has_tag_name("name")))
                    .and_then(|v| v.text())
                && name.rsplit('!').next() == Some(format!("HelionPivot{}", s + 1).as_str())
            {
                pending.push((s, charts.len()));
            }
            charts.push(ch)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_charts_xlsx() {
        let mut m = orders().unwrap();
        m.rename_sheet(0, "O'Brien & hijos").unwrap();
        for i in 0..5 {
            let ch = Chart {
                pivot: None,
                title: format!("Ingresos & gastos <{i}>"),
                kind: i,
                palette: i % 4,
                finish: i,
                depth: true,
                projection: crate::volume::Projection {
                    depth: 52,
                    angle: -145,
                    light: 91,
                    transparency: Some(34),
                    rounding: Some(58),
                    roughness: 77,
                    shade: Some(false),
                },
                labels: i % 2 == 0,
                category: 1,
                values: 6,
                start: 2,
                end: 9,
                anchor: (10 + 12 * i as i32, 1),
            };
            m.settings_mut(0).charts.push(ch);
        }
        let bytes = encode(&m).unwrap();
        let mut n = decode(&bytes).unwrap();
        let charts = n.settings(0).unwrap().charts.clone();
        assert_eq!(charts, m.settings(0).unwrap().charts);
        assert_eq!(charts[0].points(&n, 0, false)[0].1, Some(96.));
        n.set_user_input(0, 2, 4, "10").unwrap();
        assert_eq!(charts[0].points(&n, 0, false)[0].1, Some(320.));
        n.restructure(&area(0, 2, 1, 1, 1), true, true).unwrap();
        assert_eq!(n.settings(0).unwrap().charts[0].start, 3);
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        for i in 0..zip.len() {
            let f = zip.by_index(i).unwrap();
            if f.is_dir() {
                continue;
            }
            let t = std::io::read_to_string(f).unwrap();
            Document::parse(&t).unwrap();
        }
    }
}
