use super::*;
const X15: &str = "http://schemas.microsoft.com/office/spreadsheetml/2010/11/main";
const TS: &str = "http://schemas.microsoft.com/office/drawing/2012/timeslicer";

use timeline::bounds;
pub(super) fn filters(p: &Spec, cols: &[i32]) -> String {
    let cols = cols
        .iter()
        .copied()
        .filter(|c| p.timeline.contains_key(c))
        .collect::<Vec<_>>();
    if cols.is_empty() {
        return String::new();
    }
    let mut xml = format!(r#"<filters count="{}">"#, cols.len());
    for (i, c) in cols.iter().enumerate() {
        let (a, b) = bounds(&p.timeline[c]).unwrap();
        let lo = timeline::serial(&a).unwrap();
        let hi = timeline::serial(&b).unwrap();
        // Apply a range, never a list of the dates present when saving.
        xml += &format!(
            r#"<filter fld="{}" type="dateBetween" id="{}"><autoFilter><filterColumn colId="0"><customFilters and="1"><customFilter operator="greaterThanOrEqual" val="{lo}"/><customFilter operator="lessThan" val="{hi}"/></customFilters></filterColumn></autoFilter></filter>"#,
            c - p.data.left,
            i + 1
        );
    }
    xml + "</filters>"
}

pub(super) fn write(
    m: &Book,
    s: u32,
    p: &Spec,
    cols: &[i32],
    fields: &[Field],
    parts: &mut Parts,
    sheets: &[u32],
) {
    if cols.is_empty() {
        return;
    }
    let id = s + 1;
    let cache_id = sheets[0] + 1;
    let mut controls = String::new();
    let mut anchors = String::new();
    for (i, &c) in cols.iter().enumerate() {
        let field = &fields[(c - p.data.left) as usize];
        let t = p.timeline.get(&c);
        let first = &field.indices.first_key_value().unwrap().0[1..5];
        let last = &field.indices.last_key_value().unwrap().0[1..5];
        let (a, b) = t
            .and_then(bounds)
            .unwrap_or_else(|| (format!("{first}-01-01"), format!("{last}-12-31")));
        let (kind, selection) = if t.is_some() {
            (
                "dateBetween",
                format!(r#"<selection startDate="{a}T00:00:00" endDate="{b}T00:00:00"/>"#),
            )
        } else {
            ("unknown", String::new())
        };
        let lo = first.min(&a[..4]);
        let hi = (last.parse::<u32>().unwrap() + 1)
            .max(b[..4].parse::<u32>().unwrap() + u32::from(!b.ends_with("-01-01")));
        let level = t.map_or_else(|| p.time_panels[&c].1, |t| t.mode) - 2;
        // Only connect reciprocal members with the same interval and physical cache.
        let members: Vec<_> = sheets
            .iter()
            .copied()
            .filter(|&j| {
                j == s
                    || (p.connected(c, m.id(j))
                        && m.settings(j)
                            .and_then(|d| d.pivot.as_ref())
                            .is_some_and(|q| {
                                q.connected(c, m.id(s))
                                    && q.timeline.get(&c) == t
                                    && (t.is_some()
                                        || q.time_panels.get(&c).is_some_and(|v| v.1 <= 5))
                                    && q.connections.get(&c) == p.connections.get(&c)
                            }))
            })
            .collect();
        let key = format!("NativeTimeline_Helion_{}_{c}", members[0] + 1);
        let name = format!("HelionTime{id}_{c}");

        let caption = xml(&value(m, p.sheet(m).unwrap(), p.data.top, c));
        if !parts.timeline_names.contains(&key) {
            let mut refs = String::new();
            for j in members {
                refs += &format!(
                    r#"<pivotTable tabId="{}" name="HelionPivot{}"/>"#,
                    m.id(j),
                    j + 1
                );
            }
            let n = parts.timeline_names.len() + 1;
            let body = format!(
                r#"<timelineCacheDefinition xmlns="{X15}" name="{key}" sourceName="{caption}"><pivotTables>{refs}</pivotTables><state minimalRefreshVersion="6" lastRefreshVersion="6" pivotCacheId="{cache_id}" filterType="{kind}">{selection}<bounds startDate="{lo}-01-01T00:00:00" endDate="{hi}-01-01T00:00:00"/></state></timelineCacheDefinition>"#
            );
            slicers::add(
                parts,
                "_rels/workbook.xml",
                &format!("timeCache{n}"),
                "timelineCache",
                &format!("timelineCaches/timelineCache{n}.xml"),
                body,
            );
            parts.timeline_names.push(key.clone());
        }
        controls += &format!(
            r#"<timeline name="{name}" cache="{key}" caption="{caption}" level="{level}" selectionLevel="{level}" scrollPosition="{a}T00:00:00"/>"#
        );
        let shape = 200000 + c;
        let ((x, y), _) = p
            .time_panels
            .get(&c)
            .copied()
            .unwrap_or((((p.width + 2) * 80, 20 + i as i32 * 150), 4));
        let (x, y) = (
            i64::from(x.clamp(0, 32000)) * 9525,
            i64::from(y.clamp(0, 32000)) * 9525,
        );
        anchors += &format!(
            r#"<xdr:absoluteAnchor><xdr:pos x="{x}" y="{y}"/><xdr:ext cx="4572000" cy="1238250"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:tsle="{TS}"><mc:Choice Requires="tsle"><xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{shape}" name="{name}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="{TS}"><tsle:timeslicer xmlns:tsle="{TS}" name="{name}"/></a:graphicData></a:graphic></xdr:graphicFrame></mc:Choice><mc:Fallback><xdr:sp><xdr:nvSpPr><xdr:cNvPr id="{shape}" name="{name}"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr></xdr:sp></mc:Fallback></mc:AlternateContent><xdr:clientData/></xdr:absoluteAnchor>"#
        );
    }
    slicers::add(
        parts,
        &format!("worksheets/_rels/sheet{id}.xml"),
        "times",
        "timeline",
        &format!("../timelines/timeline{id}.xml"),
        format!(r#"<timelines xmlns="{X15}">{controls}</timelines>"#),
    );
    slicers::draw(parts, id, &anchors);
    parts.slicer_sheets.entry(s).or_default().push_str(&format!(r#"<ext uri="{{7E03D99C-DC04-49d9-9315-930204A7B6E9}}" xmlns:x15="{X15}" xmlns:r="{REL}"><x15:timelineRefs><x15:timelineRef r:id="times"/></x15:timelineRefs></ext>"#));
}
