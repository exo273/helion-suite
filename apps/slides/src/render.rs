use super::*;
use crate::files::msg;
use cairo::{Context as C, Format, ImageSurface};
use gtk::{gdk_pixbuf::Pixbuf, pango};
use std::f64::consts::{PI, TAU};
// ODF zero-width strokes are hairlines at every zoom level.
fn set_stroke_width(c: &C, width: f64) {
    let width = if width == 0. {
        c.device_to_user_distance(1., 0.)
            .map(|(x, y)| x.hypot(y))
            .unwrap_or(1.)
    } else {
        width
    };
    c.set_line_width(width);
}
pub fn rgb(s: &str) -> (f64, f64, f64) {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    (
        ((v >> 16) & 255) as f64 / 255.,
        ((v >> 8) & 255) as f64 / 255.,
        (v & 255) as f64 / 255.,
    )
}
pub fn color(c: &C, s: &str) {
    let (r, g, b) = rgb(s);
    c.set_source_rgb(r, g, b)
}
pub fn font(name: &str) -> &str {
    match name {
        "Calibri" | "Calibri Light" => "Carlito",
        "Arial" => "Liberation Sans",
        "Times New Roman" => "Liberation Serif",
        "Courier New" => "Liberation Mono",
        _ => name,
    }
}
fn text(c: &C, d: &Deck, o: &Obj, value: &str) {
    rich_text(c, d, o, value, None, 0.);
}
fn rich_text(
    c: &C,
    d: &Deck,
    o: &Obj,
    value: &str,
    measure: Option<&Cell<f64>>,
    vertical: f64,
) -> Vec<((f64, f64, f64, f64), String)> {
    let mut link_boxes = vec![];
    let cols = o.columns.clamp(1, 10);
    let [left_pad, top, right, bottom] = o.text_insets.unwrap_or([4., 0., 4., 0.]);
    let left_pad = left_pad + o.text_indent_left;
    let vertical = if o.text_vertical > 0 {
        f64::from(o.text_vertical) * 0.5
    } else {
        vertical
    };
    let width = (o.w / cols as f64 - left_pad - right).max(1.);
    let layout = pangocairo::functions::create_layout(c);
    layout.set_width((width * pango::SCALE as f64) as i32);
    layout.set_wrap(pango::WrapMode::WordChar);
    layout.set_alignment(match o.align {
        1 => pango::Alignment::Center,
        2 => pango::Alignment::Right,
        _ => pango::Alignment::Left,
    });
    layout.set_spacing((o.gap * 1024.) as i32);
    if (o.spacing - 1.).abs() > 0.001 {
        layout.set_line_spacing(o.spacing as f32);
    }
    let mut desc = pango::FontDescription::new();
    desc.set_family(font(if o.font.is_empty() { &d.font } else { &o.font }));
    if o.bold {
        desc.set_weight(pango::Weight::Bold)
    }
    if o.italic {
        desc.set_style(pango::Style::Italic)
    }
    let mut offset = 0;
    let prefixes = o.prefixes();
    let chars = value.chars().collect::<Vec<_>>();
    let lines:Vec<_>=value.split('\n').enumerate().map(|(i,v)|{
        let p=o.para(i);
        let mut prefix="    ".repeat(p.level.min(8));
        if p.list>0{
            prefix.push_str(prefixes.get(i).map_or("•",String::as_str));
            prefix.push_str("  ");
        }
        let mut markup=prefix.clone();
        let mut links=vec![];
        let mut bytes=prefix.len();
        let end=offset+v.chars().count();
        for (a,b,style) in o.segments(offset,end){
            let raw:String=chars[a..b].iter().collect();
            let mut part=glib::markup_escape_text(&raw).to_string();
            if style!=Style::default(){
                let link=rich::url(&style.link);
                if link{links.push((bytes,bytes+raw.len(),style.link.clone()))}
                let mut attrs=String::new();
                if let Some(size)=style.size{attrs+=&format!(" size=\"{:.4}%\"",100.*size/o.size)}
                if let Some(font)=&style.font{attrs+=&format!(" font_family=\"{}\"",glib::markup_escape_text(font))}
                if !style.highlight.is_empty(){attrs+=&format!(" background=\"{}\"",glib::markup_escape_text(d.color(&style.highlight)))}
                let ink=style.ink.as_deref().unwrap_or(if link{"#2877d3"}else{&o.ink});
                part=format!(r#"<span weight="{}" style="{}" underline="{}" foreground="{}"{attrs}>{part}</span>"#,if style.bold.unwrap_or(o.bold){"bold"}else{"normal"},if style.italic.unwrap_or(o.italic){"italic"}else{"normal"},if link||style.underline.unwrap_or(o.underline){"single"}else{"none"},glib::markup_escape_text(d.color(ink)));
            }else if o.underline{part=format!("<u>{part}</u>")}
            bytes+=raw.len();
            markup+=&part
        }
        offset=end+1;
        (markup,bytes,links)
    }).collect();
    color(c, d.color(&o.ink));
    for (i, part) in lines.chunks(lines.len().div_ceil(cols)).enumerate() {
        let mut s = part
            .iter()
            .map(|v| v.0.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for (on, tag) in [
            (o.strike, "s"),
            (o.script == 1, "sup"),
            (o.script == 2, "sub"),
        ] {
            if on {
                s = format!("<{tag}>{s}</{tag}>")
            }
        }
        layout.set_markup(&s);
        let mut size = o.size;
        loop {
            desc.set_absolute_size(size * 1024.);
            layout.set_font_description(Some(&desc));
            if !o.fit || layout.pixel_size().1 as f64 <= o.h - top - bottom || size <= 6. {
                break;
            }
            size *= 0.93
        }
        if let Some(target) = measure {
            target.set(target.get().min(size));
            continue;
        }
        let left = left_pad + i as f64 * (width + left_pad + right);
        let y_offset = top + (o.h - top - bottom - layout.pixel_size().1 as f64).max(0.) * vertical;
        let mut base = 0;
        for (_, len, links) in part {
            for (a, b, url) in links {
                for line in layout.lines_readonly() {
                    let start = line.start_index() as usize;
                    let end = start + line.length() as usize;
                    let x = start.max(base + a);
                    let y = end.min(base + b);
                    if y <= x {
                        continue;
                    }
                    let pos = layout.index_to_pos(x as i32);
                    for pair in line.x_ranges(x as i32, y as i32).chunks_exact(2) {
                        let rect = (
                            left + pair[0] as f64 / 1024.,
                            y_offset + pos.y() as f64 / 1024.,
                            (pair[1] - pair[0]) as f64 / 1024.,
                            pos.height() as f64 / 1024.,
                        );
                        if c.target().type_() == cairo::SurfaceType::Pdf {
                            let (px, py) = c.user_to_device(rect.0, rect.1);
                            let (w, h) = c
                                .user_to_device_distance(rect.2, rect.3)
                                .unwrap_or((0., 0.));
                            if w > 0. && h > 0. {
                                c.tag_begin(
                                    "Link",
                                    &format!("uri='{url}' rect=[{px} {py} {w} {h}]"),
                                );
                                c.tag_end("Link");
                            }
                        }
                        link_boxes.push((rect, url.clone()));
                    }
                }
            }
            base += len + 1;
        }
        c.move_to(left, y_offset);
        pangocairo::functions::show_layout(c, &layout);
    }
    link_boxes
}
pub fn link_at(d: &Deck, o: &Obj, x: f64, y: f64) -> Option<String> {
    if !o.runs.iter().any(|r| rich::url(&r.style.link)) {
        return None;
    }
    let surf = ImageSurface::create(Format::ARgb32, 1, 1).ok()?;
    let c = C::new(&surf).ok()?;
    let (cx, cy) = o.center();
    let (sin, cos) = o.angle.to_radians().sin_cos();
    let (u, v) = (
        (x - cx) * cos + (y - cy) * sin + o.w / 2.,
        (y - cy) * cos - (x - cx) * sin + o.h / 2.,
    );
    rich_text(&c, d, o, &o.text, None, 0.)
        .into_iter()
        .find(|((a, b, w, h), _)| u >= *a && u < a + w && v >= *b && v < b + h)
        .map(|v| v.1)
}

thread_local! {static CACHE:RefCell<Vec<(std::sync::Weak<String>,Pixbuf)>>=const{RefCell::new(vec![])}}
pub fn pix(data: &Arc<String>) -> Option<Pixbuf> {
    CACHE.with_borrow_mut(|cache| {
        let key = Arc::downgrade(data);
        cache.retain(|(k, _)| k.strong_count() > 0);
        if let Some(idx) = cache.iter().position(|(k, _)| k.ptr_eq(&key)) {
            let item = cache.remove(idx);
            let result = item.1.clone();
            cache.push(item);
            return Some(result);
        }
        let bytes = glib::Bytes::from_owned(glib::base64_decode(data.as_str()));
        let p = Pixbuf::from_read(std::io::Cursor::new(bytes.clone()))
            .ok()
            .or_else(|| {
                let tex = gdk::Texture::from_bytes(&bytes).ok()?;
                Pixbuf::from_read(std::io::Cursor::new(tex.save_to_png_bytes())).ok()
            })?;
        const LIMIT: u64 = 128 * 1024 * 1024;
        let bytes = |b: &Pixbuf| b.rowstride() as u64 * b.height() as u64;
        if bytes(&p) <= LIMIT {
            let mut total = bytes(&p) + cache.iter().map(|(_, b)| bytes(b)).sum::<u64>();
            while cache.len() >= 20 || total > LIMIT {
                total -= bytes(&cache.remove(0).1);
            }
            cache.push((key, p.clone()));
        }
        Some(p)
    })
}
fn paint_cell(c: &C, d: &Deck, bg: &str, fill: Option<&sheet::CellFill>, [x, y, w, h]: [f64; 4]) {
    match fill {
        Some(sheet::CellFill::Clear) => (),
        Some(sheet::CellFill::Gradient {
            kind,
            start,
            end,
            angle,
            border,
            cx,
            cy,
            first,
            last,
        }) => {
            let stop = |s: &str, intensity: f64| {
                let (r, g, b) = rgb(s);
                let a = intensity / 100.;
                (r * a, g * a, b * a)
            };
            let (ar, ag, ab) = stop(start, *first);
            let (br, bg, bb) = stop(end, *last);
            let edge = border / 100.;
            let rad = (f64::from(*angle) / 10.).to_radians();
            use sheet::GradientKind::*;
            c.save().unwrap();
            if matches!(kind, Radial | Ellipsoid) {
                c.translate(x + w * cx / 100., y + h * cy / 100.);
                if matches!(kind, Ellipsoid) {
                    c.rotate(-rad);
                    c.scale(w.max(0.01) / 2f64.sqrt(), h.max(0.01) / 2f64.sqrt());
                } else {
                    let r = w.hypot(h).max(0.01) / 2.;
                    c.scale(r, r);
                }
                let g = cairo::RadialGradient::new(0., 0., 0., 0., 0., 1.);
                g.add_color_stop_rgb(0., br, bg, bb);
                g.add_color_stop_rgb(1. - edge, ar, ag, ab);
                let _ = c.set_source(&g);
            } else {
                let (a, b) = rad.sin_cos();
                let len = (a.abs() * w + b.abs() * h) / 2.;
                let (mx, my) = (x + w / 2., y + h / 2.);
                let g = cairo::LinearGradient::new(
                    mx - a * len,
                    my - b * len,
                    mx + a * len,
                    my + b * len,
                );
                if matches!(kind, Axial) {
                    g.add_color_stop_rgb(edge / 2., br, bg, bb);
                    g.add_color_stop_rgb(0.5, ar, ag, ab);
                    g.add_color_stop_rgb(1. - edge / 2., br, bg, bb);
                } else {
                    g.add_color_stop_rgb(edge, ar, ag, ab);
                    g.add_color_stop_rgb(1., br, bg, bb);
                }
                let _ = c.set_source(&g);
            }
            let _ = c.paint();
            c.restore().unwrap();
        }
        Some(sheet::CellFill::Linear { start, end, angle }) => {
            let (dx, dy) = (f64::from(*angle) / 10.).to_radians().sin_cos();
            let half = (dx.abs() * w + dy.abs() * h) / 2.;
            let (cx, cy) = (x + w / 2., y + h / 2.);
            let gradient = cairo::LinearGradient::new(
                cx - dx * half,
                cy - dy * half,
                cx + dx * half,
                cy + dy * half,
            );
            for (at, s) in [(0., start), (1., end)] {
                let (r, g, b) = rgb(s);
                gradient.add_color_stop_rgb(at, r, g, b);
            }
            let _ = c.set_source(&gradient);
            let _ = c.paint();
        }
        Some(sheet::CellFill::Tile {
            png,
            w: tw,
            h: th,
            stretch,
        }) => {
            let (w, h) = if *stretch { (w, h) } else { (*tw, *th) };
            if let Some(p) = pix(png) {
                c.save().unwrap();
                c.translate(x, y);
                c.scale(w / f64::from(p.width()), h / f64::from(p.height()));
                c.set_source_pixbuf(&p, 0., 0.);
                c.source().set_extend(if *stretch {
                    cairo::Extend::Pad
                } else {
                    cairo::Extend::Repeat
                });
                let _ = c.paint();
                c.restore().unwrap();
            }
        }
        None => {
            color(c, d.color(bg));
            c.paint().unwrap();
        }
    }
}
pub(crate) fn gradient_png(d: &Deck, fill: &sheet::CellFill, w: i32, h: i32) -> Res<Vec<u8>> {
    let surface = ImageSurface::create(Format::ARgb32, w, h).map_err(msg)?;
    let c = C::new(&surface).map_err(msg)?;
    paint_cell(&c, d, "", Some(fill), [0., 0., w.into(), h.into()]);
    c.status().map_err(msg)?;
    drop(c);
    pixels(surface).save_to_bufferv("png", &[]).map_err(msg)
}
fn table(c: &C, d: &Deck, o: &Obj) {
    let rows = o.rows();
    let cells = sheet::boxes(o, &rows);
    for cell in &cells {
        let [x, y, w, h] = cell.xywh;
        let paint = o.sheet.look.paint(d, cell.r, cell.k, rows.len(), &cell.bg);
        let bg = &paint.bg;
        c.save().unwrap();
        c.rectangle(x, y, w, h);
        c.clip();
        let fill = o
            .sheet
            .metrics
            .iter()
            .find(|m| m.row == cell.r && m.col == cell.k)
            .and_then(|m| m.fill.as_ref());
        paint_cell(c, d, bg, fill, cell.xywh);
        let mut t = Obj::text(
            "",
            0.,
            0.,
            (w - 5.).max(1.),
            (h - 4.).max(1.),
            o.size,
            paint.bold,
        );
        t.font = o.font.clone();
        t.ink = paint.ink;
        c.translate(x + 2., y + 2.);
        let vertical = o
            .sheet
            .alignment
            .iter()
            .find(|v| (v.0, v.1) == (cell.r, cell.k))
            .map_or(0.5, |v| if v.2 { 1. } else { 0. });
        rich_text(c, d, &t, &cell.content(&rows), None, vertical);
        c.restore().unwrap()
    }
    // Custom edges take priority over the adjacent cell's default grid.
    let mut custom = std::collections::HashSet::new();
    for v in &cells {
        if v.edges.is_some() {
            for k in v.k..v.k + v.w {
                custom.insert((true, v.r, k));
                custom.insert((true, v.r + v.h, k));
            }
            for r in v.r..v.r + v.h {
                custom.insert((false, r, v.k));
                custom.insert((false, r, v.k + v.w));
            }
        }
    }
    let ws = sheet::lengths(
        &o.sheet.widths,
        rows.iter().map(Vec::len).max().unwrap_or(1),
        o.w,
    );
    let hs = sheet::lengths(&o.sheet.heights, rows.len(), o.h);
    for cell in &cells {
        let [x, y, w, h] = cell.xywh;
        for (i, (ax, ay, bx, by)) in [
            (x, y, x + w, y),
            (x + w, y, x + w, y + h),
            (x, y + h, x + w, y + h),
            (x, y, x, y + h),
        ]
        .into_iter()
        .enumerate()
        {
            let default = o.sheet.look.line(&o.border, i);
            let ink = cell.edges.as_ref().map_or(default, |e| e[i].as_str());
            if ink.is_empty() {
                continue;
            }
            color(c, d.color(ink));
            c.set_line_width(o.stroke * if cell.edges.is_some() { 0.85 } else { 0.4 });
            if cell.edges.is_some() {
                c.move_to(ax, ay);
                c.line_to(bx, by)
            } else if ay == by {
                let mut pos = ax;
                for k in cell.k..cell.k + cell.w {
                    if !custom.contains(&(true, if i == 0 { cell.r } else { cell.r + cell.h }, k)) {
                        c.move_to(pos, ay);
                        c.line_to(pos + ws[k], ay)
                    }
                    pos += ws[k]
                }
            } else {
                let mut pos = ay;
                for r in cell.r..cell.r + cell.h {
                    if !custom.contains(&(false, r, if i == 1 { cell.k + cell.w } else { cell.k }))
                    {
                        c.move_to(ax, pos);
                        c.line_to(ax, pos + hs[r])
                    }
                    pos += hs[r]
                }
            }
            c.stroke().unwrap()
        }
    }
}
pub fn series_color(j: usize) -> &'static str {
    const COLORS: [&str; 10] = [
        "accent", "gold", "#288f83", "#9163c7", "#d66088", "#509bd3", "#b9954f", "#3e6f90",
        "#ae6250", "ink",
    ];
    COLORS[j % COLORS.len()]
}
fn chart(c: &C, d: &Deck, o: &Obj) {
    let Some(data) = sheet::chart(o) else {
        text(c, d, o, tr("Datos no válidos"));
        return;
    };
    let (w, h) = (o.w, o.h);
    let m = data.names.len();
    let n = data.values.len();
    let opt = &o.sheet;
    let size = o.size.min(h / 10.).min(w / 12.).max(1.);
    let caption = |s: &str, x: f64, y: f64, width: f64, height: f64, ink: &str| {
        if width < 2. || height < 2. {
            return;
        }
        let layout = pangocairo::functions::create_layout(c);
        let mut desc = pango::FontDescription::new();
        desc.set_family(font(if o.font.is_empty() { &d.font } else { &o.font }));
        desc.set_absolute_size(size.min(height * 0.72) * 1024.);
        layout.set_font_description(Some(&desc));
        layout.set_text(s);
        // Keep short numeric labels readable when several series share a slot.
        if s.starts_with(|ch: char| ch.is_ascii_digit() || ch == '-') && s.chars().count() <= 10 {
            let natural = layout.pixel_size().0 as f64;
            if natural > width {
                desc.set_absolute_size(
                    size.min(height * 0.72) * 1024. * (width / natural * 0.96).max(0.68),
                );
                layout.set_font_description(Some(&desc));
            }
        }
        layout.set_width((width * 1024.) as i32);
        layout.set_ellipsize(pango::EllipsizeMode::End);
        layout.set_alignment(pango::Alignment::Center);
        layout.set_single_paragraph_mode(true);
        color(c, d.color(ink));
        c.move_to(x, y + (height - layout.pixel_size().1 as f64) / 2.);
        pangocairo::functions::show_layout(c, &layout);
        c.new_path()
    };
    let fmt = |v: f64| {
        format!(
            "{}{}",
            format!("{v:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.'),
            opt.unit
        )
    };
    if o.kind == "pie" {
        let sum = data.values.iter().map(|v| v[0]).sum::<f64>();
        if sum <= 0. {
            text(c, d, o, tr("Datos no válidos"));
            return;
        }
        let mut a = -PI / 2.;
        let show = opt.legend || !opt.hide_labels;
        let cx = w * if show { 0.28 } else { 0.5 };
        let rad = cx.min(h / 2.) * (0.96 - o.surface.amount() * 0.16);
        // Draw the shadow under the whole ring, not on adjacent slices.
        let mut finish = o.surface;
        if finish.material == surface::Material::Frosted
            && finish.shade
            && rad > 0.
            && finish.depth > 0
        {
            c.save().unwrap();
            c.translate(cx, h / 2. + rad * finish.amount() * 0.25);
            c.scale(rad, rad * (1. - finish.amount() * 0.32));
            let g = cairo::RadialGradient::new(0., 0., 0., 0., 0., 1.24);
            let alpha = finish.alpha();
            if finish.ring {
                g.add_color_stop_rgba(0.29, 0., 0., 0., 0.);
            }
            g.add_color_stop_rgba(0.62, 0.17, 0.10, 0.22, 0.22 * alpha);
            g.add_color_stop_rgba(0.8, 0.17, 0.10, 0.22, 0.14 * alpha);
            g.add_color_stop_rgba(1., 0.17, 0.10, 0.22, 0.);
            c.set_source(&g).unwrap();
            c.arc(0., 0., 1.24, 0., TAU);
            c.fill().unwrap();
            c.restore().unwrap();
            finish.shade = false;
        }
        let row = (h / n as f64).min(size * 1.75);
        let mut sectors = Vec::with_capacity(n);
        let angle = (finish.angle as f64).to_radians();
        for (i, v) in data.values.iter().enumerate() {
            let end = a + TAU * v[0] / sum;
            let distance = ((a + end) * 0.5 - angle).cos();
            sectors.push((i, a, end, distance));
            a = end;
        }
        // All sectors share one projection and one alpha layer. A rear wall
        // must not bleed through the top face of the neighbouring slice.
        if finish.depth > 0 {
            sectors.sort_by(|a, b| a.3.total_cmp(&b.3));
        }
        let styled = finish.active() || finish.ring || finish.round() > 0. || finish.alpha() < 1.;
        finish.layer(c, || {
            let solid = surface::Finish {
                transparency: Some(0),
                ..finish
            };
            for (i, a, end, _) in sectors {
                let ink = d.color(surface::series(o, i));
                if styled {
                    solid.sector(c, ink, cx, h / 2., rad, a, end, n <= 32);
                } else {
                    color(c, ink);
                    c.move_to(cx, h / 2.);
                    c.arc(cx, h / 2., rad, a, end);
                    c.fill().unwrap();
                }
            }
        });
        for (i, v) in data.values.iter().enumerate() {
            color(c, d.color(surface::series(o, i)));
            let y = (h - row * n as f64) / 2. + row * i as f64;
            if show {
                c.rectangle(w * 0.59, y + row * 0.3, row * 0.4, row * 0.4)
            }
            c.fill().unwrap();
            if show {
                let s = if opt.hide_labels {
                    data.categories[i].clone()
                } else {
                    format!("{}  {}", data.categories[i], fmt(v[0]))
                };
                caption(&s, w * 0.63, y, w * 0.36, row, "ink")
            }
        }
        return;
    }
    let bar = o.kind == "bar";
    let plot = o.kind == "plot";
    let stacked = opt.stacked && !plot;
    let (mut low, mut high) = (0f64, 0f64);
    for row in &data.values {
        let (mut neg, mut pos) = (0f64, 0f64);
        for &v in row {
            if stacked {
                neg += v.min(0.);
                pos += v.max(0.)
            } else {
                neg = neg.min(v);
                pos = pos.max(v)
            }
        }
        low = low.min(neg);
        high = high.max(pos)
    }
    if low == high {
        high = 1.
    }
    let lh = size * 1.5;
    let mut top = if opt.hide_labels { size * 0.6 } else { lh };
    if opt.legend {
        let per = (w / (size * 6.)).floor().max(1.) as usize;
        let lines = m.div_ceil(per);
        let line = lh.min(h * 0.3 / lines as f64);
        for (j, name) in data.names.iter().enumerate() {
            let slot = (w / per.min(m) as f64).min(size * 9.);
            let x = (w - slot * per.min(m) as f64) / 2. + (j % per) as f64 * slot;
            let y = (j / per) as f64 * line;
            color(c, d.color(surface::series(o, j)));
            c.rectangle(x + 3., y + line * 0.31, line * 0.38, line * 0.38);
            c.fill().unwrap();
            caption(
                name,
                x + line * 0.65,
                y,
                slot - line * 0.65 - 4.,
                line,
                "ink",
            )
        }
        top += line * lines as f64 + 4.
    }
    let left = if bar {
        w * 0.2
    } else if opt.axes {
        (size * 4.5).min(w * 0.23)
    } else {
        2.
    };
    let right = w - if bar && !opt.hide_labels {
        (size * 4.).min(w * 0.2)
    } else {
        4.
    };
    let bottom = (h
        - lh
        - if low < 0. && !bar && !opt.hide_labels {
            lh
        } else {
            0.
        })
    .max(top + 1.);
    let scale = |v: f64| {
        let t = (v - low) / (high - low);
        if bar {
            left + t * (right - left)
        } else {
            bottom - t * (bottom - top)
        }
    };
    if opt.axes {
        for tick in 0..=4 {
            let v = low + (high - low) * tick as f64 / 4.;
            let q = scale(v);
            let (r, g, b) = rgb(d.color("ink"));
            c.set_source_rgba(r, g, b, 0.16);
            c.set_line_width(1.);
            if bar {
                c.move_to(q, top);
                c.line_to(q, bottom)
            } else {
                c.move_to(left, q);
                c.line_to(right, q)
            }
            c.stroke().unwrap();
            if bar {
                caption(&fmt(v), q - lh * 1.5, bottom, lh * 3., lh, "ink")
            } else {
                caption(&fmt(v), 0., q - lh / 2., left - 3., lh, "ink")
            }
        }
        color(c, d.color("ink"));
        c.set_line_width(1.5);
        if bar {
            c.move_to(scale(0.), top);
            c.line_to(scale(0.), bottom)
        } else {
            c.move_to(left, scale(0.));
            c.line_to(right, scale(0.))
        }
        c.stroke().unwrap()
    }
    let slot = if bar { bottom - top } else { right - left } / n as f64;
    let group = if stacked || plot { 1 } else { m };
    let thick = slot * 0.79 / group as f64;
    let mut last = vec![None; m];
    for (i, row) in data.values.iter().enumerate() {
        let origin = if bar { top } else { left } + slot * i as f64;
        if bar {
            caption(
                &data.categories[i],
                0.,
                origin + (slot - lh).max(0.) / 2.,
                left - 4.,
                slot.min(lh),
                "ink",
            )
        } else {
            caption(&data.categories[i], origin, h - lh, slot, lh, "ink")
        }
        let (mut pos, mut neg) = (0., 0.);
        for (j, &v) in row.iter().enumerate() {
            let base = if !stacked {
                0.
            } else if v < 0. {
                neg += v;
                neg - v
            } else {
                pos += v;
                pos - v
            };
            let (a, b) = (scale(base), scale(base + v));
            let p = origin + slot * 0.105 + thick * (j % group) as f64;
            let ink = surface::series(
                o,
                if m == 1 && !plot && o.surface.palette != 0 {
                    i
                } else {
                    j
                },
            );
            color(c, d.color(ink));
            let center = origin + slot / 2.;
            if plot {
                if let Some((x, y)) = last[j] {
                    let (r, g, b0) = rgb(d.color(ink));
                    c.set_source_rgba(r, g, b0, o.surface.alpha());
                    c.move_to(x, y);
                    c.line_to(center, b);
                    c.set_line_width(3.);
                    c.stroke().unwrap()
                }
                last[j] = Some((center, b));
                if o.surface.active() || o.surface.alpha() < 1. {
                    c.arc(center, b, 6., 0., TAU);
                    o.surface
                        .layer(c, || o.surface.shape(c, d.color(ink), 12., 12.));
                    c.new_path();
                } else {
                    c.arc(center, b, 4., 0., TAU)
                }
            } else if o.surface.active() || o.surface.round() > 0. || o.surface.alpha() < 1. {
                if bar {
                    o.surface
                        .column(c, d.color(ink), a, p, b - a, thick * 0.97, true)
                } else {
                    o.surface
                        .column(c, d.color(ink), p, a, thick * 0.97, b - a, false)
                }
            } else if bar {
                c.rectangle(a, p, b - a, thick * 0.97)
            } else {
                c.rectangle(p, a, thick * 0.97, b - a)
            }
            c.fill().unwrap();
            if opt.hide_labels {
                continue;
            }
            let value = fmt(v);
            if stacked {
                let (r, g, z) = rgb(d.color(ink));
                let fg = if r * 0.3 + g * 0.6 + z * 0.1 > 0.6 {
                    "#161821"
                } else {
                    "#ffffff"
                };
                if bar {
                    caption(&value, a.min(b), p, (a - b).abs(), thick, fg)
                } else {
                    caption(&value, p, a.min(b), thick, (a - b).abs(), fg)
                }
            } else if bar {
                caption(
                    &value,
                    if v < 0. { b - size * 4. } else { b },
                    p,
                    size * 4.,
                    thick,
                    "ink",
                )
            } else {
                caption(
                    &value,
                    p,
                    if v >= 0. { b - lh } else { b },
                    thick,
                    lh,
                    if plot { ink } else { "ink" },
                )
            }
        }
    }
}
pub fn draw(c: &C, d: &Deck, o: &Obj, index: usize) {
    draw_live(c, d, o, index, None)
}
fn draw_live(c: &C, d: &Deck, o: &Obj, index: usize, live: Option<(&media::Players, usize)>) {
    let (w, h) = (o.w, o.h);
    c.save().unwrap();
    c.translate(o.x + w / 2., o.y + h / 2.);
    c.rotate(o.angle.to_radians());
    c.translate(-w / 2., -h / 2.);
    if o.opacity < 1. {
        c.push_group()
    }
    let kind = if o.oval { "ellipse" } else { &o.kind };
    let shape = shapes::lookup(kind).is_some();
    let path = |c: &C, k: &str, w: f64, h: f64| {
        if let Some(p) = &o.outline {
            c.new_path();
            if let Some(curve) = &p.curve {
                use kurbo::PathEl::*;
                for el in curve.iter() {
                    match el {
                        MoveTo(a) => c.move_to(a.x * w, a.y * h),
                        LineTo(a) => c.line_to(a.x * w, a.y * h),
                        CurveTo(a, b, d) => {
                            c.curve_to(a.x * w, a.y * h, b.x * w, b.y * h, d.x * w, d.y * h)
                        }
                        QuadTo(a, b) => {
                            let (x, y) = c.current_point().unwrap_or_default();
                            c.curve_to(
                                (x + 2. * a.x * w) / 3.,
                                (y + 2. * a.y * h) / 3.,
                                (b.x + 2. * a.x) * w / 3.,
                                (b.y + 2. * a.y) * h / 3.,
                                b.x * w,
                                b.y * h,
                            );
                        }
                        ClosePath => c.close_path(),
                    }
                }
                return;
            }
            for (i, [x, y]) in p.points.iter().enumerate() {
                if i == 0 {
                    c.move_to(x * w, y * h)
                } else {
                    c.line_to(x * w, y * h)
                }
            }
            if p.closed {
                c.close_path();
            }
        } else {
            shapes::rounded(c, k, w, h, o.surface.rounding)
        }
    };
    let finish = if shape {
        o.surface
    } else {
        surface::Finish::default()
    };
    c.save().unwrap();
    if finish.alpha() < 1. {
        let pad = w.min(h) * 0.21 + o.stroke + 36.;
        c.rectangle(-pad, -pad, w + 2. * pad, h + 2. * pad);
        c.clip();
    }
    finish.layer(c, || {
        if o.shadow {
            for i in 0..10 {
                c.save().unwrap();
                let f = i as f64;
                c.translate(4. - f, 8. - f);
                path(c, kind, w + 2. * f, h + 2. * f);
                c.set_source_rgba(0., 0., 0., 0.023);
                c.fill().unwrap();
                c.restore().unwrap()
            }
        }
        if !o.fill.is_empty() || !o.border.is_empty() {
            path(c, kind, w, h);
            if !o.fill.is_empty() && o.surface.active() && shapes::lookup(kind).is_some() {
                o.surface.shape(c, d.color(&o.fill), w, h)
            } else if !o.fill.is_empty() {
                color(c, d.color(&o.fill));
                if !o.gradient.is_empty() {
                    let g = cairo::LinearGradient::new(0., 0., w, h);
                    for (i, s) in [(0., &o.fill), (1., &o.gradient)] {
                        let (r, b, a) = rgb(d.color(s));
                        g.add_color_stop_rgb(i, r, b, a)
                    }
                    let _ = c.set_source(g);
                }
                c.fill_preserve().unwrap()
            }
            if !o.border.is_empty() {
                color(c, d.color(&o.border));
                set_stroke_width(c, o.stroke);
                if let Some(p) = &o.outline {
                    c.set_line_cap(match p.cap {
                        1 => cairo::LineCap::Round,
                        2 => cairo::LineCap::Square,
                        _ => cairo::LineCap::Butt,
                    });
                    c.set_line_join(match p.join {
                        1 => cairo::LineJoin::Round,
                        2 => cairo::LineJoin::Bevel,
                        _ => cairo::LineJoin::Miter,
                    });
                    if o.dashed {
                        c.set_dash(&p.dash.map(|n| n as f64 * o.stroke.max(0.1) / 100.), 0.);
                    }
                } else if o.dashed
                    && let Some(dash) = &o.odp_dash
                {
                    dash.apply(c, o.stroke);
                } else if o.dashed {
                    c.set_dash(&[9., 6.], 0.)
                }
                c.stroke().unwrap()
            }
            c.new_path()
        }
    });
    c.restore().unwrap();
    path(c, if kind == "line" { "rect" } else { kind }, w, h);
    c.clip();
    match o.kind.as_str() {
        "image" | "Pizarrón" | "Mermaid" | "TeX" => {
            if let Some(p) = pix(&o.data) {
                let sw = w / p.width() as f64;
                let sh = h / p.height() as f64;
                let z = if o.crop > 1. || o.framed || o.oval {
                    sw.max(sh)
                } else {
                    sw.min(sh)
                } * o.crop;
                if o.odp_stretch && o.crop == 1. && !o.oval && !o.framed {
                    c.scale(sw, sh);
                } else {
                    c.translate(
                        (w - p.width() as f64 * z) * o.crop_origin[0].clamp(0., 1.),
                        (h - p.height() as f64 * z) * o.crop_origin[1].clamp(0., 1.),
                    );
                    c.scale(z, z);
                }
                c.set_source_pixbuf(&p, 0., 0.);
                c.paint().unwrap()
            }
        }
        "table" => table(c, d, o),
        "bar" | "column" | "pie" | "plot" => chart(c, d, o),
        "media" => {
            let caption = live
                .and_then(|(players, j)| players.paint(c, j, o))
                .unwrap_or_else(|| media::caption(o));
            if !caption.is_empty() {
                text(c, d, o, &caption)
            }
        }
        "number" => text(c, d, o, &(index + 1).to_string()),
        _ => {
            if !o.text.is_empty() {
                text(c, d, o, &o.text)
            }
        }
    }
    if o.opacity < 1. {
        c.reset_clip();
        let _ = c.pop_group_to_source();
        let _ = c.paint_with_alpha(o.opacity);
    }
    c.restore().unwrap()
}
pub fn scene(c: &C, d: &Deck, i: usize, stage: Option<&[animation::Pose]>) {
    numbered_scene(c, d, i, i, stage)
}
pub fn numbered_scene(c: &C, d: &Deck, i: usize, number: usize, stage: Option<&[animation::Pose]>) {
    live_scene(c, d, i, number, stage, None)
}
pub fn live_scene(
    c: &C,
    d: &Deck,
    i: usize,
    number: usize,
    stage: Option<&[animation::Pose]>,
    players: Option<&media::Players>,
) {
    let scoped = d.local_style(i);
    paint_slide(
        c,
        scoped.as_ref().unwrap_or(d),
        &d.slides[i],
        number,
        stage,
        players,
    )
}
pub fn thumbnail(c: &C, d: &Deck, i: usize, s: &Slide) {
    let scoped = d.local_style(i);
    paint_slide(c, scoped.as_ref().unwrap_or(d), s, i, None, None)
}
fn paint_slide(
    c: &C,
    d: &Deck,
    s: &Slide,
    number: usize,
    stage: Option<&[animation::Pose]>,
    players: Option<&media::Players>,
) {
    c.save().unwrap();
    c.rectangle(0., 0., d.w, d.h);
    c.clip();
    let bg = d.color(if s.bg.is_empty() { "paper" } else { &s.bg });
    if let Some(opacity) = s.bg_opacity.filter(|n| *n < 100) {
        let (r, g, b) = rgb(bg);
        let tint = |v: f64| 1. - (1. - v) * f64::from(opacity) / 100.;
        c.set_source_rgb(tint(r), tint(g), tint(b));
    } else {
        color(c, bg);
    }
    c.paint().unwrap();
    if !d.master_svg.is_empty()
        && let Some(image) = pix(&d.master_svg)
    {
        c.save().unwrap();
        let [x, y, w, h] = d.master_bounds();
        c.translate(x, y);
        c.scale(w / image.width() as f64, h / image.height() as f64);
        c.set_source_pixbuf(&image, 0., 0.);
        c.paint().unwrap();
        c.restore().unwrap();
    }
    let at = |j: usize| {
        let o = &s.objects[j];
        stage.map_or_else(|| std::borrow::Cow::Borrowed(o), |v| v[j].apply(o, d.w))
    };
    for (j, original) in s.objects.iter().enumerate() {
        if !s.visible(original) {
            continue;
        }
        let o = at(j);
        if o.opacity <= 0. {
            continue;
        }
        if let Some((a, b)) = o.connector {
            let (p, q) = (at(a), at(b));
            let alpha = o.opacity.min(p.opacity).min(q.opacity);
            if alpha <= 0. {
                continue;
            }
            let (x, y) = p.center();
            let (u, v) = q.center();
            c.push_group();
            color(c, d.color(&o.ink));
            set_stroke_width(c, o.stroke);
            c.move_to(x, y);
            c.line_to(u, v);
            let _ = c.stroke();
            let _ = c.pop_group_to_source();
            let _ = c.paint_with_alpha(alpha);
        } else {
            draw_live(c, d, &o, number, players.map(|p| (p, j)))
        }
    }
    for o in d.decorations(number, false) {
        draw(c, d, &o, number)
    }
    c.restore().unwrap()
}
pub fn bitmap(d: &Deck, i: usize) -> Pixbuf {
    let s = ImageSurface::create(Format::ARgb32, d.w.ceil() as i32, d.h.ceil() as i32).unwrap();
    {
        let c = C::new(&s).unwrap();
        scene(&c, d, i, None)
    }
    pixels(s)
}
fn pixels(mut s: ImageSurface) -> Pixbuf {
    let (w, h) = (s.width(), s.height());
    let stride = s.stride();
    let mut pixels = s.data().unwrap().to_vec();
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2)
    }
    Pixbuf::from_mut_slice(
        pixels,
        gtk::gdk_pixbuf::Colorspace::Rgb,
        true,
        8,
        w,
        h,
        stride,
    )
}

pub fn fitted_size(d: &Deck, o: &Obj) -> f64 {
    let size = Cell::new(o.size);
    if o.fit
        && let Ok(s) = ImageSurface::create(Format::ARgb32, 1, 1)
        && let Ok(c) = C::new(&s)
    {
        rich_text(&c, d, o, &o.text, Some(&size), 0.);
    }
    size.get()
}
