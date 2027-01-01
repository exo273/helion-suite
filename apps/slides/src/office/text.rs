use super::*;
pub(super) fn write_text(d: &Deck, o: &Obj, id: usize, rel: &mut String) -> String {
    let mut out = String::new();
    let chars = o.text.chars().collect::<Vec<_>>();
    let align = ["l", "ctr", "r"][o.align.min(2)];
    let line = (o.spacing * 100000.).round() as u32;
    let gap = (o.gap * 75.).round() as u32;
    let baseline = match o.script {
        1 => 30000,
        2 => -25000,
        _ => 0,
    };
    let strike = if o.strike { "sngStrike" } else { "noStrike" };
    let mut offset = 0;
    for (i, row) in o.text.split('\n').enumerate() {
        let end = offset + row.chars().count();
        let para = o.para(i);
        let level = para.level.min(8);
        let bullet = match para.list {
            1 => r#"<a:buChar char="•"/>"#,
            2 => r#"<a:buAutoNum type="arabicPeriod"/>"#,
            _ => "<a:buNone/>",
        };
        let unit = em(o.size * 1.3);
        let indent = if para.list > 0 { unit } else { 0 };
        let left = level as i64 * unit + indent;
        out += &format!(
            r#"<a:p><a:pPr algn="{align}" lvl="{level}" marL="{left}" indent="{}"><a:lnSpc><a:spcPct val="{line}"/></a:lnSpc><a:spcAft><a:spcPts val="{gap}"/></a:spcAft>{bullet}</a:pPr>"#,
            -indent
        );
        let mut parts = o.segments(offset, end);
        if parts.is_empty() {
            parts.push((end, end, Style::default()))
        }
        for (a, b, style) in parts {
            let value = esc(&chars[a..b].iter().collect::<String>());
            let name = esc(style.font.as_deref().unwrap_or(if o.font.is_empty() {
                &d.font
            } else {
                &o.font
            }));
            let size = (style.size.unwrap_or(o.size) * 75.).round() as i32;
            let mut link = String::new();
            if rich::url(&style.link) {
                let key = format!("link{id}_{a}");
                *rel += &format!(
                    r#"<Relationship Id="{key}" Type="{REL}/hyperlink" Target="{}" TargetMode="External"/>"#,
                    esc(&style.link)
                );
                link = format!(r#"<a:hlinkClick r:id="{key}"/>"#)
            }
            let underline = if style.underline.unwrap_or(o.underline) || !link.is_empty() {
                "sng"
            } else {
                "none"
            };
            let ink = fill(
                d,
                style
                    .ink
                    .as_deref()
                    .unwrap_or(if link.is_empty() { &o.ink } else { "#2877d3" }),
            );
            let mark = if style.highlight.is_empty() {
                String::new()
            } else {
                format!(
                    r#"<a:highlight><a:srgbClr val="{}"/></a:highlight>"#,
                    hex(d, &style.highlight)
                )
            };
            out += &format!(
                r#"<a:r><a:rPr sz="{size}" b="{}" i="{}" u="{underline}" strike="{strike}" baseline="{baseline}">{ink}{mark}<a:latin typeface="{name}"/>{link}</a:rPr><a:t>{value}</a:t></a:r>"#,
                style.bold.unwrap_or(o.bold) as u8,
                style.italic.unwrap_or(o.italic) as u8
            );
        }
        out += "</a:p>";
        offset = end + 1;
    }
    out
}

pub(super) fn read_text(n: N, o: &mut Obj, rel: &HashMap<String, String>) {
    let Some(body) = find(n, "txBody") else {
        return;
    };
    let mut offset = 0;
    let mut text = String::new();
    for (i, p) in body.children().filter(|v| v.has_tag_name("p")).enumerate() {
        if i > 0 {
            text.push('\n');
            offset += 1
        }
        let mut para = Para::default();
        if let Some(props) = find(p, "pPr") {
            para.level = (num(props, "lvl") as usize).min(8);
            para.list = if find(props, "buChar").is_some() {
                1
            } else if find(props, "buAutoNum").is_some() {
                2
            } else {
                0
            };
        }
        o.paras.push(para);
        for r in p.children().filter(Node::is_element) {
            if r.has_tag_name("br") {
                text.push('\n');
                offset += 1;
                o.paras.push(para);
                continue;
            }
            if !matches!(r.tag_name().name(), "r" | "fld") {
                continue;
            }
            let value = find(r, "t").and_then(|v| v.text()).unwrap_or("");
            text += value;
            let a = offset;
            offset += value.chars().count();
            let Some(props) = find(r, "rPr") else {
                continue;
            };
            let mut style = Style::default();
            let flag = |k, base| {
                let s = attr(props, k);
                let b = matches!(s, "true" | "1" | "sng");
                (!s.is_empty() && b != base).then_some(b)
            };
            style.bold = flag("b", o.bold);
            style.italic = flag("i", o.italic);
            style.underline = flag("u", o.underline);
            let size = num(props, "sz") / 75.;
            if size > 0. && size != o.size {
                style.size = Some(size)
            }
            let color = pptcolor(props, "rPr");
            if !color.is_empty() && color != o.ink {
                style.ink = Some(color)
            }
            if let Some(font) = find(props, "latin").map(|n| attr(n, "typeface"))
                && font != o.font
            {
                style.font = Some(font.into())
            }
            if let Some(v) = find(props, "highlight").and_then(|v| find(v, "srgbClr")) {
                style.highlight = format!("#{}", attr(v, "val"))
            }
            if let Some(url) =
                find(props, "hlinkClick").and_then(|v| rel.get(&format!("url/{}", attr(v, "id"))))
            {
                style.link = url.clone()
            }
            if offset > a && style != Style::default() {
                o.runs.push(Run {
                    start: a,
                    end: offset,
                    style,
                })
            }
        }
    }
    if o.paras.iter().all(|p| p.level == 0 && p.list == o.list) {
        o.paras.clear()
    }
    o.text = text
}
