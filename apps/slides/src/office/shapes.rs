use super::*;
pub(super) fn paint(d: &Deck, o: &Obj) -> String {
    if o.fill.is_empty() {
        return fill(d, "");
    }
    let stop = |v: &str| {
        format!(
            r#"<a:srgbClr val="{}"><a:alpha val="{}"/></a:srgbClr>"#,
            hex(d, v),
            (o.opacity.clamp(0., 1.) * o.surface.alpha() * 100000.) as i32
        )
    };
    if o.gradient.is_empty() {
        return format!("<a:solidFill>{}</a:solidFill>", stop(&o.fill));
    }
    format!(
        r#"<a:gradFill><a:gsLst><a:gs pos="0">{}</a:gs><a:gs pos="100000">{}</a:gs></a:gsLst><a:lin ang="2700000" scaled="1"/></a:gradFill>"#,
        stop(&o.fill),
        stop(&o.gradient)
    )
}
pub(super) fn shadow(o: &Obj) -> &'static str {
    if o.shadow {
        r#"<a:effectLst><a:outerShdw blurRad="76200" dist="38100" dir="5400000"><a:srgbClr val="000000"><a:alpha val="22000"/></a:srgbClr></a:outerShdw></a:effectLst>"#
    } else {
        ""
    }
}
pub(super) fn picture(o: &Obj) -> Option<(Vec<u8>, String)> {
    if o.kind != "image" {
        return None;
    }
    let p = render::pix(&o.data)?;
    let (x, y) = (o.w / p.width() as f64, o.h / p.height() as f64);
    let z = if o.crop > 1. || o.framed || o.oval {
        x.max(y)
    } else {
        x.min(y)
    } * o.crop;
    let edge = |v: f64, at: f64| ((1. - v / z) * at * 100000.).round() as i64;
    let [a, b] = o.crop_origin;
    let crop = format!(
        r#"<a:srcRect l="{}" t="{}" r="{}" b="{}"/>"#,
        edge(x, a),
        edge(y, b),
        edge(x, 1. - a),
        edge(y, 1. - b)
    );
    Some((p.save_to_bufferv("png", &[]).ok()?, crop))
}
pub(super) fn read(n: N, o: &mut Obj, report: &mut Report, i: usize) {
    o.shadow = find(n, "outerShdw").is_some();
    o.dashed = find(n, "prstDash").is_some_and(|v| attr(v, "val") != "solid");
    if let Some(g) = find(n, "gradFill") {
        let stops = g
            .descendants()
            .filter(|v| v.has_tag_name("gs"))
            .collect::<Vec<_>>();
        if stops.len() != 2 || find(g, "path").is_some() {
            report.unsupported(i, "gradFill")
        }
        let colors = stops
            .iter()
            .filter_map(|v| find(*v, "srgbClr"))
            .map(|v| format!("#{}", attr(v, "val")))
            .collect::<Vec<_>>();
        if colors.len() >= 2 {
            o.fill = colors[0].clone();
            o.gradient = colors.last().unwrap().clone()
        } else {
            report.unsupported(i, "gradFill")
        }
    }
    if let Some(a) = find(n, "spPr")
        .and_then(|v| {
            v.children()
                .find(|c| matches!(c.tag_name().name(), "solidFill" | "gradFill"))
        })
        .and_then(|v| find(v, "alpha"))
    {
        o.opacity = (num(a, "val") / 100000.).clamp(0., 1.);
    }
    if o.kind == "image" {
        o.oval = find(n, "prstGeom").is_some_and(|g| attr(g, "prst") == "ellipse");
        if let Some(r) = find(n, "srcRect") {
            let (l, t) = (num(r, "l"), num(r, "t"));
            let (dx, dy) = (l + num(r, "r"), t + num(r, "b"));
            if dx < 100000. && dy < 100000. {
                o.framed = dx > 0. || dy > 0.;
                o.crop = (100000. / (100000. - dx.min(dy))).clamp(1., 100.);
                if dx != 0. {
                    o.crop_origin[0] = (l / dx).clamp(0., 1.)
                }
                if dy != 0. {
                    o.crop_origin[1] = (t / dy).clamp(0., 1.)
                }
            } else {
                report.unsupported(i, "srcRect")
            }
        }
        if let Some(a) = find(n, "alphaModFix") {
            o.opacity = (num(a, "amt") / 100000.).clamp(0., 1.)
        }
    }
    for group in n.ancestors().filter(|v| v.has_tag_name("grpSp")) {
        o.group = group.range().start + 1;
        if let Some(x) = find(group, "grpSpPr").and_then(|p| find(p, "xfrm"))
            && let (Some(off), Some(ext), Some(co), Some(ce)) = (
                find(x, "off"),
                find(x, "ext"),
                find(x, "chOff"),
                find(x, "chExt"),
            )
        {
            let axis = |a, b, v, s| {
                let scale = if num(ce, b) > 0. {
                    num(ext, b) / num(ce, b)
                } else {
                    1.
                };
                (
                    (v - num(co, a) / 9525.) * scale + num(off, a) / 9525.,
                    s * scale,
                )
            };
            (o.x, o.w) = axis("x", "cx", o.x, o.w);
            (o.y, o.h) = axis("y", "cy", o.y, o.h);
            let angle = num(x, "rot") / 60000.;
            let (sn, cs) = angle.to_radians().sin_cos();
            let (cx, cy) = (
                (num(off, "x") + num(ext, "cx") / 2.) / 9525.,
                (num(off, "y") + num(ext, "cy") / 2.) / 9525.,
            );
            let (px, py) = (o.x + o.w / 2. - cx, o.y + o.h / 2. - cy);
            o.x = cx + px * cs - py * sn - o.w / 2.;
            o.y = cy + px * sn + py * cs - o.h / 2.;
            o.angle += angle;
            if attr(x, "flipH") == "1" || attr(x, "flipV") == "1" {
                report.unsupported(i, "flip")
            }
        }
    }
}
pub(super) fn assemble(parts: Vec<(Obj, String)>) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut out = String::new();
    for (j, (o, v)) in parts.iter().enumerate() {
        if o.group == 0 {
            out += v;
            continue;
        }
        if !seen.insert(o.group) {
            continue;
        }
        let members = parts.iter().filter(|(a, _)| a.group == o.group);
        let (mut x, mut y, mut w, mut h) = (o.x, o.y, o.x + o.w, o.y + o.h);
        let mut body = String::new();
        for (a, b) in members {
            x = x.min(a.x);
            y = y.min(a.y);
            w = w.max(a.x + a.w);
            h = h.max(a.y + a.h);
            body += b
        }
        let (x, y, w, h, id) = (em(x), em(y), em(w - x), em(h - y), parts.len() + j + 3);
        out += &format!(
            r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="{id}" name="Group {id}"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/><a:chOff x="{x}" y="{y}"/><a:chExt cx="{w}" cy="{h}"/></a:xfrm></p:grpSpPr>{body}</p:grpSp>"#
        )
    }
    out
}
pub(super) fn placeholder(slot: &str) -> String {
    let idx = match slot {
        "title" => 0,
        "body" => 1,
        "body2" => 2,
        "head" => 3,
        "head2" => 4,
        "image" => 5,
        _ => return String::new(),
    };
    let kind = match slot {
        "title" => "title",
        "image" => "pic",
        _ => "body",
    };
    format!(r#"<p:ph type="{kind}" idx="{idx}"/>"#)
}
pub(super) fn layout(d: &Deck, n: usize) -> String {
    let mut body = String::new();
    for (j, o) in d.layout(n).objects.iter().enumerate() {
        let ph = placeholder(&o.slot);
        if ph.is_empty() {
            continue;
        }
        body += &format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{}" name="{}"/><p:cNvSpPr/><p:nvPr>{ph}</p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:lstStyle><a:lvl1pPr><a:defRPr sz="{}"/></a:lvl1pPr></a:lstStyle><a:p/></p:txBody></p:sp>"#,
            j + 2,
            o.slot,
            em(o.x),
            em(o.y),
            em(o.w),
            em(o.h),
            (o.size * 75.) as u32
        )
    }
    format!(
        r#"<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="cust" preserve="1"><p:cSld name="Helion {n} · {}"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{body}</p:spTree></p:cSld></p:sldLayout>"#,
        esc(LAYOUTS[n])
    )
}
