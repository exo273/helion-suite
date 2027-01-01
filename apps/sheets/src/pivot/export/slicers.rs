use super::*;
const X14: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";
const MSREL: &str = "http://schemas.microsoft.com/office/2007/relationships";
const SLE: &str = "http://schemas.microsoft.com/office/drawing/2010/slicer";
const DRAW: &str = "http://schemas.openxmlformats.org/drawingml/2006";

pub(super) fn add(
    parts: &mut Parts,
    owner: &str,
    id: &str,
    kind: &str,
    target: &str,
    content: String,
) {
    let msrel = if kind.starts_with("timeline") {
        "http://schemas.microsoft.com/office/2011/relationships"
    } else {
        MSREL
    };
    let rels=parts.files.entry(format!("xl/{owner}.rels")).or_insert_with(||r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#.into());
    rels.insert_str(
        rels.len() - "</Relationships>".len(),
        &format!(r#"<Relationship Id="{id}" Type="{msrel}/{kind}" Target="{target}"/>"#),
    );
    let path = format!("xl/{}", target.trim_start_matches("../"));
    parts.types += &format!(
        r#"<Override PartName="/{path}" ContentType="application/vnd.ms-excel.{kind}+xml"/>"#
    );
    parts.files.insert(path, content);
}

pub(super) fn write(
    m: &Book,
    s: u32,
    p: &Spec,
    fields: &[Field],
    parts: &mut Parts,
    sheets: &[u32],
) {
    if p.floating.is_empty() {
        return;
    }
    let id = s + 1;
    let cache_id = sheets[0] + 1;
    let Ok(src) = p.sheet(m) else { return };
    let mut controls = String::new();
    let mut anchors = String::new();
    for (&col, &(x, y)) in &p.floating {
        let f = &fields[(col - p.data.left) as usize];
        let num = parts.slicer_names.len() + 1;
        let shared = p.shared.contains(&col);
        let key = if shared {
            let group = p
                .connections
                .get(&col)
                .and_then(|ids| ids.first())
                .copied()
                .unwrap_or(0);
            format!("Slicer_Shared_{cache_id}_{col}_{group}")
        } else {
            format!("Slicer_Helion_{id}_{col}")
        };
        let caption = xml(&value(m, src, p.data.top, col));
        let name = format!("Helion_{id}_{col}");
        if !parts.slicer_names.contains(&key) {
            let mut refs = String::new();
            for &j in sheets {
                if j != s
                    && !p.connected(col, m.get_model().workbook.worksheets[j as usize].sheet_id)
                {
                    continue;
                }
                let tab = m.get_model().workbook.worksheets[j as usize].sheet_id;
                refs += &format!(r#"<pivotTable tabId="{tab}" name="HelionPivot{}"/>"#, j + 1);
            }
            let mut items = String::new();
            let mut sorted = f.indices.iter().collect::<Vec<_>>();
            sorted.sort_by_key(|(k, _)| k.to_uppercase());
            for (_, i) in sorted {
                items += &format!(r#"<i x="{i}" s="{}"/>"#, u8::from(!f.hidden.contains(i)));
            }
            let count = f.indices.len();
            let body = format!(
                r#"<slicerCacheDefinition xmlns="{X14}" name="{key}" sourceName="{caption}"><pivotTables>{refs}</pivotTables><data><tabular pivotCacheId="{cache_id}"><items count="{count}">{items}</items></tabular></data></slicerCacheDefinition>"#
            );
            add(
                parts,
                "_rels/workbook.xml",
                &format!("sliceCache{num}"),
                "slicerCache",
                &format!("slicerCaches/slicerCache{num}.xml"),
                body,
            );
            parts.slicer_names.push(key.clone());
        }
        controls += &format!(
            r#"<slicer name="{name}" cache="{key}" caption="{caption}" style="SlicerStyleLight2" rowHeight="228600"/>"#
        );
        let (x, y) = (
            i64::from(x.clamp(0, 32000)) * 9525,
            i64::from(y.clamp(0, 32000)) * 9525,
        );
        let shape = 100000 + col;
        anchors += &format!(
            r#"<xdr:absoluteAnchor><xdr:pos x="{x}" y="{y}"/><xdr:ext cx="1905000" cy="2190750"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main"><mc:Choice Requires="a14"><xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{shape}" name="{name}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="{SLE}"><sle:slicer xmlns:sle="{SLE}" name="{name}"/></a:graphicData></a:graphic></xdr:graphicFrame></mc:Choice><mc:Fallback><xdr:sp><xdr:nvSpPr><xdr:cNvPr id="{shape}" name="{name}"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr></xdr:sp></mc:Fallback></mc:AlternateContent><xdr:clientData/></xdr:absoluteAnchor>"#
        );
    }
    let owner = format!("worksheets/_rels/sheet{id}.xml");
    add(
        parts,
        &owner,
        "slices",
        "slicer",
        &format!("../slicers/slicer{id}.xml"),
        format!(r#"<slicers xmlns="{X14}">{controls}</slicers>"#),
    );
    draw(parts, id, &anchors);
    parts.slicer_sheets.insert(s,format!(r#"<ext uri="{{A8765BA9-456A-4dab-B4F3-ACF838C121DE}}" xmlns:x14="{X14}" xmlns:r="{REL}"><x14:slicerList><x14:slicer r:id="slices"/></x14:slicerList></ext>"#));
}
pub(super) fn draw(parts: &mut Parts, id: u32, anchors: &str) {
    let owner = format!("worksheets/_rels/sheet{id}.xml");
    let path = format!("xl/drawings/drawing{id}.xml");
    if !parts.files.contains_key(&path) {
        link(
            parts,
            format!("xl/{owner}.rels"),
            "rHelionDrawing",
            "drawing",
            &format!("../drawings/drawing{id}.xml"),
        );
        parts.types += &format!(
            r#"<Override PartName="/{path}" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#
        );
        parts.files.insert(path.clone(),format!(r#"<xdr:wsDr xmlns:xdr="{DRAW}/spreadsheetDrawing" xmlns:a="{DRAW}/main"></xdr:wsDr>"#));
    }
    let drawing = parts.files.get_mut(&path).unwrap();
    drawing.insert_str(drawing.len() - "</xdr:wsDr>".len(), anchors);
}
pub(super) fn attach_cache(cache: &mut String, id: u32) {
    cache.insert_str(cache.len()-"</pivotCacheDefinition>".len(),&format!(r#"<extLst><ext uri="{{725AE2AE-9491-48be-B2B4-4EB974FC3084}}" xmlns:x14="{X14}"><x14:pivotCacheDefinition pivotCacheId="{id}"/></ext></extLst>"#));
}
