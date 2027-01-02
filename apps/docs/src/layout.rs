use crate::model::*;
use crate::objects::{Flow, Frame};
use gtk::{
    cairo,
    pango::{self as p, Layout},
};
use pangocairo::functions as pc;
use std::{io::Cursor, ops::Range};
const S: f64 = p::SCALE as f64;
fn unit(v: i32) -> f64 {
    v as f64 / S
}
fn desc(f: &Font) -> p::FontDescription {
    let mut d = p::FontDescription::new();
    d.set_family(&f.family);
    d.set_absolute_size(f.size * S);
    if f.bold {
        d.set_weight(p::Weight::Bold)
    }
    if f.italic {
        d.set_style(p::Style::Italic)
    }
    d
}
fn rgb(n: u32) -> (u16, u16, u16) {
    let v = |i: u32| (((n >> i) & 255) * 257) as u16;
    (v(16), v(8), v(0))
}
// Offsets are relative to the cached paragraph, not the document.
#[derive(Clone)]
struct Turn {
    range: Range<usize>,
    glyphs: Layout,
    radians: f64,
    advance: f64,
    depth: f64,
    height: f64,
    scale: f64,
}

fn typeset(
    ctx: &p::Context,
    d: &Doc,
    r: Range<usize>,
    para: &Para,
    w: f64,
    paper: &Paper,
    ink: Option<u32>,
    vertical: bool,
    turns: &mut Vec<Turn>,
) -> Layout {
    let l = Layout::new(ctx);
    let text = &d.text[r.clone()];
    if text.contains('\x0b') {
        l.set_text(&text.replace('\x0b', "\t"))
    } else {
        l.set_text(text)
    }
    l.set_width((w.max(10.) * S) as i32);
    l.set_wrap(p::WrapMode::WordChar);
    l.set_indent((para.first.clamp(-w * 0.5, w * 0.8) * S) as i32);
    l.set_alignment(match para.align {
        1 => p::Alignment::Center,
        2 => p::Alignment::Right,
        _ => p::Alignment::Left,
    });
    if !para.tabs.is_empty() {
        let mut tabs = p::TabArray::new(para.tabs.len() as i32, false);
        for (i, x) in para.tabs.iter().enumerate() {
            tabs.set_tab(i as i32, p::TabAlign::Left, (x * S).round() as i32)
        }
        l.set_tabs(Some(&tabs));
    }
    l.set_justify(para.align == 3);
    l.set_font_description(Some(&desc(&para.font)));
    let attrs = p::AttrList::new();
    let mut spaces = std::collections::BTreeMap::<usize, f64>::new();
    for (range, f) in d.runs(r.clone()) {
        // Give existing inter-word spaces room for the adjacent border. Keeping
        // this in Pango preserves byte indices and line-breaking opportunities.
        if f.odt_edges.visible() {
            let [left, right, ..] = f.odt_edges.insets(f.size * para.line);
            if left > 0.
                && range.start > r.start
                && d.text.as_bytes()[range.start - 1] == b' '
                && d.font(range.start).odt_edges != f.odt_edges
            {
                *spaces.entry(range.start - r.start - 1).or_default() += left;
            }
            if right > 0.
                && range.end < r.end
                && d.text.as_bytes()[range.end] == b' '
                && d.font(range.end + 1).odt_edges != f.odt_edges
            {
                *spaces.entry(range.end - r.start).or_default() += right;
            }
        }
        let add = |mut a: p::Attribute| {
            a.set_start_index((range.start - r.start) as u32);
            a.set_end_index((range.end - r.start) as u32);
            attrs.insert(a)
        };
        add(p::AttrFontDesc::new(&desc(f)).into());
        let (a, b, c) = rgb(ink.unwrap_or(f.ink));
        add(p::AttrColor::new_foreground(a, b, c).into());
        if let Some(n) = f.mark {
            let (a, b, c) = rgb(n);
            add(p::AttrColor::new_background(a, b, c).into())
        }
        if f.script != 0 {
            add(p::AttrFloat::new_scale(0.7).into());
            let rise = if f.script > 0 { 0.35 } else { -0.2 };
            add(p::AttrInt::new_rise((rise * f.size * S) as i32).into());
        }
        if f.small_caps {
            add(p::AttrInt::new_variant(p::Variant::SmallCaps).into())
        }
        if f.underline {
            let line = if f.double_line {
                p::Underline::Double
            } else {
                p::Underline::Single
            };
            if f.words_only {
                for word in d.text[range.clone()].split_whitespace() {
                    let start = word.as_ptr() as usize - d.text.as_ptr() as usize - r.start;
                    let mut a: p::Attribute = p::AttrInt::new_underline(line).into();
                    a.set_start_index(start as u32);
                    a.set_end_index((start + word.len()) as u32);
                    attrs.insert(a)
                }
            } else {
                add(p::AttrInt::new_underline(line).into())
            }
        }
        if f.strike {
            add(p::AttrInt::new_strikethrough(true).into())
        }
    }
    for (i, w) in spaces {
        let mut a: p::Attribute = p::AttrInt::new_letter_spacing((w * S).round() as i32).into();
        a.set_start_index(i as u32);
        a.set_end_index(i as u32 + 1);
        attrs.insert(a);
    }
    {
        // Shape the inner text horizontally. Cairo composes its rotation
        // with the column transform, without applying East gravity twice.
        let horizontal = std::cell::LazyCell::new(context);
        for (range, font) in d.runs(r.clone()) {
            let Some((angle, fixed)) = font.odt_rotation.filter(|(a, _)| *a != 0.) else {
                continue;
            };
            let mut start = range.start;
            for part in d.text[range].split_inclusive(['\u{fffc}', '\t', '\u{2028}', '\x0b']) {
                let raw = part.trim_end_matches(['\u{fffc}', '\t', '\u{2028}', '\x0b']);
                let a = start - r.start;
                start += part.len();
                if raw.is_empty() {
                    continue;
                }
                let end = a + raw.len();
                let glyphs = Layout::new(if vertical { &*horizontal } else { ctx });
                glyphs.set_font_description(Some(&desc(font)));
                glyphs.set_text(raw);
                let style = p::AttrList::new();
                let (red, g, b) = rgb(ink.unwrap_or(font.ink));
                style.insert(p::AttrColor::new_foreground(red, g, b));
                if let Some(n) = font.mark {
                    let (red, g, b) = rgb(n);
                    style.insert(p::AttrColor::new_background(red, g, b));
                }
                if font.underline {
                    style.insert(p::AttrInt::new_underline(p::Underline::Single))
                }
                if font.strike {
                    style.insert(p::AttrInt::new_strikethrough(true))
                }
                glyphs.set_attributes(Some(&style));
                let (gw, gh) = glyphs.size();
                let bound = if fixed {
                    (paper.h - paper.margins[1] - paper.margins[3] - 24.).max(1.)
                        / para.line.max(1.)
                } else {
                    unit(gh)
                };
                // Project all four corners before reserving the line box.
                let radians = -angle.to_radians();
                let (sin, cos) = radians.sin_cos();
                let projected_w = unit(gw) * cos.abs() + unit(gh) * sin.abs();
                let projected_h = unit(gw) * sin.abs() + unit(gh) * cos.abs();
                let scale = (bound / projected_h.max(1.))
                    .min(w.max(1.) / projected_w.max(1.))
                    .min(1.);
                let (width, height) = (projected_w * scale, projected_h * scale);
                // Pango repeats a shape per character. Keep the span indivisible.
                let h = (height * S).ceil() as i32;
                let rect = p::Rectangle::new(
                    0,
                    -h,
                    (width * S / raw.chars().count() as f64).ceil() as i32,
                    h,
                );
                let shape: p::Attribute = p::AttrShape::new(&rect, &rect).into();
                for mut attr in [shape, p::AttrInt::new_allow_breaks(false).into()] {
                    attr.set_start_index(a as u32);
                    attr.set_end_index(end as u32);
                    attrs.insert(attr);
                }
                turns.push(Turn {
                    range: a..end,
                    glyphs,
                    radians,
                    advance: unit(gw) * scale,
                    depth: unit(gh) * scale,
                    height,
                    scale,
                });
            }
        }
    }
    for (&at, im) in d.images.range(r.clone()) {
        let (iw, ih) = if vertical { (im.h, im.w) } else { (im.w, im.h) };
        let k = if d.object_flow(at) != Flow::Inline {
            0.
        } else {
            (w.max(1.) / iw)
                .min((paper.h - paper.margins[1] - paper.margins[3] - 24.).max(1.) / para.line / ih)
                .min(1.)
        };
        let h = (ih * k * S) as i32;
        let rect = p::Rectangle::new(0, -h, (iw * k * S) as i32, h);
        let mut a: p::Attribute = p::AttrShape::new(&rect, &rect).into();
        a.set_start_index((at - r.start) as u32);
        a.set_end_index((at - r.start + 3) as u32);
        attrs.insert(a);
    }
    l.set_attributes(Some(&attrs));
    l
}
fn border_space(d: &Doc, r: Range<usize>, h: f64) -> [f64; 4] {
    let mut space = [0_f64; 4];
    for (_, f) in d.runs(r) {
        if f.odt_edges.visible() {
            for (v, n) in space.iter_mut().zip(f.odt_edges.insets(h)) {
                *v = v.max(n)
            }
        }
    }
    space
}
// Keep Pango byte indices in inline coordinates. Painting, selection, links and
// pointer hits use the same quarter turn about the column's physical origin.
#[derive(Clone, Copy)]
struct Column {
    up: bool,
    thickness: f64,
    offset: f64,
    continuation: bool,
}
pub struct Line {
    turns: Vec<Turn>,
    column: Option<Column>,
    inset: f64,
    ink_height: f64,
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub start: usize,
    pub end: usize,
    baseline: f64,
    /// Pango's alignment offset for this line, already included in `x`.
    shift: f64,
    base: usize,
    line: p::LayoutLine,
    _layout: Layout,
}
impl Line {
    fn thickness(&self) -> f64 {
        self.column.map_or(self.h, |v| v.thickness)
    }
    fn transform(&self, c: &cairo::Context) {
        if let Some(v) = self.column {
            c.translate(self.x, self.y);
            if v.up {
                c.translate(0., self.h - v.offset)
            } else {
                c.translate(v.thickness, v.offset)
            }
            c.rotate(if v.up {
                -std::f64::consts::FRAC_PI_2
            } else {
                std::f64::consts::FRAC_PI_2
            });
            c.translate(-self.x, -self.y);
        }
    }
    fn paint(&self, c: &cairo::Context, d: &Doc, dx: f64, dy: f64) {
        let _ = c.save();
        c.translate(dx, dy);
        self.transform(c);
        self.paint_edges(c, d, 0., 0.);
        c.move_to(self.x, self.y + self.baseline);
        pc::show_layout_line(c, &self.line);
        for t in &self.turns {
            let (x, y) = self.turn_origin(t);
            let _ = c.save();
            c.translate(x, y);
            c.rotate(t.radians);
            c.scale(t.scale, t.scale);
            c.move_to(0., 0.);
            pc::show_layout(c, &t.glyphs);
            let _ = c.restore();
        }
        let _ = c.restore();
    }
    fn inline(&self, x: f64, y: f64) -> f64 {
        self.column.map_or(x, |v| {
            self.x
                + (if v.up {
                    self.h - (y - self.y)
                } else {
                    y - self.y
                })
                - v.offset
        })
    }
    fn turn_origin(&self, t: &Turn) -> (f64, f64) {
        let x = self
            .cx(self.base + t.range.start)
            .min(self.cx(self.base + t.range.end));
        let (sin, cos) = t.radians.sin_cos();
        (
            x - cos.min(0.) * t.advance + sin.max(0.) * t.depth,
            self.y + self.baseline - t.height - sin.min(0.) * t.advance - cos.min(0.) * t.depth,
        )
    }
    fn point(&self, x: f64, y: f64) -> usize {
        let (x, y) = (
            self.inline(x, y),
            self.column.map_or(y, |v| {
                self.y
                    + if v.up {
                        x - self.x
                    } else {
                        v.thickness - (x - self.x)
                    }
            }),
        );
        for t in &self.turns {
            let (a, b) = self.turn_origin(t);
            let (sin, cos) = t.radians.sin_cos();
            let inline = cos * (x - a) + sin * (y - b);
            let cross = cos * (y - b) - sin * (x - a);
            if (-0.01..=t.depth + 0.01).contains(&cross)
                && (-0.01..=t.advance + 0.01).contains(&inline)
            {
                let (_, idx, trailing) = t
                    .glyphs
                    .xy_to_index((inline * S / t.scale).round() as i32, 0);
                let i = idx.max(0) as usize;
                let tail = t.glyphs.text();
                let extra = tail
                    .get(i..)
                    .unwrap_or("")
                    .chars()
                    .take(trailing as usize)
                    .map(char::len_utf8)
                    .sum::<usize>();
                return self.base + (t.range.start + i + extra).min(t.range.end);
            }
        }
        self.at(x)
    }
    fn local_caret(&self, pos: usize) -> (f64, f64, f64, f64) {
        for t in &self.turns {
            if let Some(i) = pos.checked_sub(self.base).filter(|i| t.range.contains(i)) {
                let (x, y) = self.turn_origin(t);
                let advance = unit(t.glyphs.index_to_pos((i - t.range.start) as i32).x()) * t.scale;
                let (sin, cos) = t.radians.sin_cos();
                let w = sin.abs() * t.depth + cos.abs() * 1.1;
                let h = cos.abs() * t.depth + sin.abs() * 1.1;
                return (
                    x + cos * advance - sin * t.depth / 2. - w / 2.,
                    y + sin * advance + cos * t.depth / 2. - h / 2.,
                    w,
                    h,
                );
            }
        }
        (
            self.cx(pos)
                - if self.column.is_some_and(|v| v.up) {
                    1.1
                } else {
                    0.
                },
            self.y,
            1.1,
            self.thickness(),
        )
    }
    pub fn caret(&self, pos: usize) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = self.local_caret(pos);
        let Some(v) = self.column else {
            return (x, y, w, h);
        };
        let inline = x - self.x + v.offset;
        let cross = y - self.y;
        if v.up {
            (self.x + cross, self.y + self.h - inline - w, h, w)
        } else {
            (self.x + v.thickness - cross - h, self.y + inline, h, w)
        }
    }
    fn continuation(&self) -> bool {
        self.column.is_some_and(|v| v.continuation)
    }
    fn place(&mut self, y: &mut f64) {
        if self.continuation() {
            self.y = *y - self.h
        } else {
            self.y = *y;
            *y += self.h
        }
    }

    fn paint_edges(&self, c: &cairo::Context, d: &Doc, dx: f64, dy: f64) {
        let mut runs = d.runs(self.start..self.end).peekable();
        while let Some((mut range, font)) = runs.next() {
            if !font.odt_edges.visible() {
                continue;
            }
            while let Some((next, _)) =
                runs.next_if(|(r, f)| r.start == range.end && f.odt_edges == font.odt_edges)
            {
                range.end = next.end;
            }
            let (left, right) = (self.cx(range.start), self.cx(range.end));
            font.odt_edges.draw(
                c,
                left.min(right) + dx,
                self.y + dy + self.inset,
                (left - right).abs(),
                self.ink_height,
            );
        }
    }
    /// The x position and width of each highlight piece for the bytes
    /// `from..to` of this line. `x_ranges` includes the alignment offset, and
    /// `x` already holds it, so it is taken out once here. Without this, a
    /// centered or right-aligned selection shifts to the right.
    fn highlight(&self, from: usize, to: usize) -> Vec<(f64, f64)> {
        if from >= to {
            return vec![];
        }
        self.line
            .x_ranges(from as i32, to as i32)
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| (self.x - self.shift + unit(pair[0]), unit(pair[1] - pair[0])))
            .collect()
    }
    pub fn cx(&self, pos: usize) -> f64 {
        self.x
            + unit(
                self.line
                    .index_to_x((pos.clamp(self.start, self.end) - self.base) as i32, false),
            )
    }
    pub fn at(&self, x: f64) -> usize {
        let hit = self.line.x_to_index(((x - self.x) * S) as i32);
        let i = hit.index().max(0) as usize;
        let t = self._layout.text();
        let extra = t
            .get(i..)
            .unwrap_or("")
            .chars()
            .take(hit.trailing() as usize)
            .map(char::len_utf8)
            .sum::<usize>();
        (self.base + i + extra).clamp(self.start, self.end)
    }
}
#[derive(Copy, Clone)]
pub struct Edge {
    pub row: usize,
    pub col: usize,
    pub height: f64,
    pub width: f64,
}
#[derive(Clone)]
struct Tile {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    fill: u32,
    border: Option<u32>,
    edge: Edge,
    range: Range<usize>,
}
struct Header {
    tiles: Vec<Tile>,
    lines: Range<usize>,
    location: (usize, usize),
}
enum Art {
    Box([f64; 4], Option<u32>, Option<(f64, u32)>),
    Repeat(Range<usize>, f64, f64),
    Mark(String, f64, f64, f64, f64),
    Cell(Tile),
    Picture(cairo::ImageSurface, Frame),
}
#[derive(Default)]
struct Page {
    paper: Paper,
    band: Band,
    number: u32,
    offset: f64,
    index: usize,
    lines: Vec<usize>,
    art: Vec<Art>,
    shapes: Vec<(crate::odt::geometry::Shape, f64, f64)>,
}
#[derive(Clone, Copy)]
struct Checkpoint {
    page: usize,
    line: usize,
    y: f64,
    column: usize,
    offset: usize,
}
struct Tail {
    start: usize,
    lines: Vec<Line>,
    checkpoints: Vec<Checkpoint>,
}
// Reuse only immutable inputs. Paragraph offsets move when typing above a table.
struct Shaped {
    para: Para,
    width: f64,
    runs: Vec<(usize, Font)>,
    layout: Layout,
}
#[derive(Default)]
struct Resources {
    shaped: std::collections::HashMap<usize, Shaped>,
    pictures: Vec<(std::sync::Weak<Vec<u8>>, cairo::ImageSurface)>,
}
impl Resources {
    fn picture(&mut self, bytes: &std::sync::Arc<Vec<u8>>) -> Option<cairo::ImageSurface> {
        let key = std::sync::Arc::downgrade(bytes);
        if let Some((_, pic)) = self.pictures.iter().find(|(k, _)| k.ptr_eq(&key)) {
            return Some(pic.clone());
        }
        let pic = cairo::ImageSurface::create_from_png(&mut Cursor::new(&**bytes)).ok()?;
        self.pictures.push((key, pic.clone()));
        Some(pic)
    }
}
#[derive(Default)]
pub struct Book {
    resources: Resources,
    checkpoints: Vec<Checkpoint>,
    pub dirty_from: usize,
    #[cfg(test)]
    pub recomposed: usize,
    pub lines: Vec<Line>,
    pages: Vec<Page>,
}
fn context() -> p::Context {
    let ctx = pc::create_context(
        &cairo::Context::new(cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).unwrap())
            .unwrap(),
    );
    ctx.set_round_glyph_positions(false);
    let mut opts = cairo::FontOptions::new().unwrap();
    opts.set_hint_metrics(cairo::HintMetrics::Off);
    pc::context_set_font_options(&ctx, Some(&opts));
    ctx
}
fn label(c: &cairo::Context, t: &str, x: f64, y: f64, w: f64, size: f64, right: bool) {
    let l = pc::create_layout(c);
    l.set_text(t);
    l.set_width((w * S) as i32);
    l.set_single_paragraph_mode(true);
    l.set_ellipsize(p::EllipsizeMode::End);
    if right {
        l.set_alignment(p::Alignment::Right)
    }
    l.set_font_description(Some(&desc(&Font {
        size,
        family: "Sans".into(),
        ..Font::default()
    })));
    c.move_to(x, y);
    pc::show_layout(c, &l)
}
impl Book {
    fn page(&mut self, sec: &Section, first: bool) {
        let n = self.pages.last().map_or(1, |p| p.number.saturating_add(1));
        let number = if first { sec.restart.unwrap_or(n) } else { n };
        let band = if first && sec.first.is_some() {
            sec.first.as_ref()
        } else if number.is_multiple_of(2) {
            sec.even.as_ref()
        } else {
            None
        };
        let offset = self.pages.last().map_or(0., |p| p.offset + p.paper.h);
        self.pages.push(Page {
            index: self.pages.len(),
            paper: sec.paper.clone(),
            band: band.unwrap_or(&sec.normal).clone(),
            number,
            offset,
            ..Default::default()
        })
    }
    pub fn paper(&self, n: usize) -> &Paper {
        &self.pages[n].paper
    }
    pub fn width(&self) -> f64 {
        self.pages.iter().map(|p| p.paper.w).fold(0., f64::max)
    }
    pub fn origin(&self, n: usize, k: f64) -> f64 {
        self.pages.get(n).map_or_else(
            || self.pages.last().unwrap().offset + self.pages.last().unwrap().paper.h,
            |p| p.offset,
        ) * k
            + (n + 1) as f64 * crate::GAP
    }
    pub fn at_y(&self, y: f64, k: f64) -> usize {
        self.pages
            .partition_point(|p| {
                (p.offset + p.paper.h) * k + crate::GAP <= y - p.index as f64 * crate::GAP
            })
            .min(self.len() - 1)
    }
    fn art(&mut self, a: Art) {
        self.pages.last_mut().unwrap().art.push(a)
    }
    pub fn len(&self) -> usize {
        self.pages.len()
    }
    pub fn start(&self, page: usize) -> usize {
        self.pages[page]
            .lines
            .first()
            .map(|&i| &self.lines[i])
            .map_or(0, |l| l.start)
    }
    pub fn index(&self, pos: usize) -> usize {
        self.lines
            .partition_point(|l| l.start <= pos)
            .saturating_sub(1)
    }
    pub fn vertical(&self, d: &Doc, j: usize, x: f64) -> usize {
        let line = &self.lines[j];
        let pos = line.at(x);
        if pos > line.start && self.lines.get(j + 1).is_some_and(|next| next.start == pos) {
            d.prev(pos)
        } else {
            pos
        }
    }
    pub fn frames(&self, n: usize) -> impl Iterator<Item = Frame> + '_ {
        self.pages[n].art.iter().filter_map(|a| {
            if let Art::Picture(_, f) = a {
                Some(*f)
            } else {
                None
            }
        })
    }
    pub fn edge(&self, n: usize, x: f64, y: f64) -> Option<Edge> {
        self.pages[n].art.iter().find_map(|a| {
            if let Art::Cell(t) = a {
                if t.edge.col > 0 && (x - t.x - t.w).abs() < 3. && y >= t.y && y <= t.y + t.h {
                    return Some(t.edge);
                }
                if (y - t.y - t.h).abs() < 3. && x >= t.x && x <= t.x + t.w {
                    return Some(Edge { col: 0, ..t.edge });
                }
            }
            None
        })
    }
    pub fn hit(&self, n: usize, x: f64, y: f64) -> usize {
        let page = &self.pages[n.min(self.len() - 1)];
        let target = page.art.iter().find_map(|a| match a {
            Art::Cell(t) if x >= t.x && x < t.x + t.w && y >= t.y && y < t.y + t.h => Some(t),
            _ => None,
        });
        page.lines
            .iter()
            .filter(|&&i| target.is_none_or(|t| t.range.contains(&self.lines[i].start)))
            .map(|&i| &self.lines[i])
            .min_by(|a, b| {
                let dist = |l: &Line| {
                    if let Some(v) = l.column {
                        let dx = x - x.clamp(l.x, l.x + v.thickness);
                        let dy = y - l.caret(l.point(x, y)).1;
                        return dx * dx * 100. + dy * dy;
                    }
                    let dx = l.cx(l.at(x)) - x;
                    let dy = y - y.clamp(l.y, l.y + l.h);
                    dx * dx + dy * dy * 100.
                };
                dist(a).total_cmp(&dist(b))
            })
            .map_or_else(
                || target.map_or(self.start(n), |t| t.range.start),
                |l| l.point(x, y),
            )
    }
    pub fn number_at(&self, at: usize) -> u32 {
        self.pages[self.lines[self.index(at)].page].number
    }
    pub fn new(d: &Doc) -> Self {
        Self::rebuild(d, Resources::default())
    }
    fn rebuild(d: &Doc, mut resources: Resources) -> Self {
        resources.pictures.retain(|(key, _)| {
            d.images
                .values()
                .any(|im| std::sync::Arc::downgrade(&im.png).ptr_eq(key))
        });
        resources.shaped.retain(|i, _| *i < d.paras.len());
        use crate::refs::Field;
        let mut reserve = Vec::<f64>::new();
        let mut b = Self::compose(d, &reserve, resources);
        let notes: Vec<_> = d
            .spans
            .iter()
            .filter_map(|span| {
                if let Some(Field::Note(end, t, _)) = &span.style.field {
                    Some((
                        span.range.start,
                        *end,
                        format!("{}  {t}", &d.text[span.range.clone()]),
                    ))
                } else {
                    None
                }
            })
            .collect();
        if notes.is_empty() {
            return b;
        }
        let ctx = context();
        let wrap = |text: &str, w: f64| {
            let layout = Layout::new(&ctx);
            layout.set_font_description(Some(&desc(&Font {
                size: 9.,
                ..Default::default()
            })));
            layout.set_width((w * S) as i32);
            layout.set_wrap(p::WrapMode::WordChar);
            layout.set_text(text);
            layout
                .lines_readonly()
                .iter()
                .map(|l| {
                    let start = l.start_index() as usize;
                    text[start..start + l.length() as usize].to_string()
                })
                .collect::<Vec<_>>()
        };
        for pass in 0..10 {
            let mut foot = vec![vec![]; b.len()];
            let mut endnotes = vec![];
            for (at, end, t) in &notes {
                let page = b.lines[b.index(*at)].page;
                let paper = b.paper(page);
                let width = paper.w - paper.margins[0] - paper.margins[2];
                if *end {
                    endnotes.push(t.clone())
                } else {
                    foot[page].extend(wrap(t, width))
                }
            }
            reserve.resize(b.len(), 0.);
            let mut changed = false;
            for (n, rows) in foot.iter().enumerate() {
                if rows.is_empty() {
                    continue;
                }
                let p = b.paper(n);
                let cap = (p.h - p.margins[1] - p.margins[3]) * 0.35;
                let need = (rows.len() as f64 * 14. + 10.).min(cap);
                if need > reserve[n] {
                    reserve[n] = need;
                    changed = true
                }
            }
            if changed && pass < 9 {
                b = Self::compose(d, &reserve, b.resources);
                continue;
            }
            let mut overflow = vec![];
            for (n, rows) in foot.into_iter().enumerate() {
                let p = b.paper(n);
                let [x, _, r, bot] = p.margins;
                let width = p.w - x - r;
                let bottom = p.h - bot;
                let mut y = bottom - reserve[n] + 6.;
                for t in rows {
                    if y + 13. > bottom {
                        overflow.push(t)
                    } else {
                        b.pages[n].art.push(Art::Mark(t, x, y, 9., width));
                        y += 14.;
                    }
                }
            }
            if !overflow.is_empty() || !endnotes.is_empty() {
                let sec = d.section(d.paras.len() - 1);
                let p = &sec.paper;
                let [x, top, r, bot] = p.margins;
                let width = p.w - x - r;
                b.page(sec, false);
                b.art(Art::Mark("Notas".into(), x, top, 15., width));
                let mut y = top + 30.;
                for text in overflow.into_iter().chain(endnotes) {
                    for line in wrap(&text, width) {
                        if y + 14. > p.h - bot {
                            b.page(sec, false);
                            y = top
                        }
                        b.art(Art::Mark(line, x, y, 9., width));
                        y += 14.
                    }
                    y += 4.;
                }
            }
            break;
        }
        b
    }
    // Only reuse positions when both the preceding flow and trailing styles are identical.
    pub fn reflow(&mut self, old: &Doc, d: &Doc, at: usize) {
        let rebuild =
            |book: &mut Self| *book = Self::rebuild(d, std::mem::take(&mut book.resources));
        if old.initial != d.initial
            || old.paras != d.paras
            || !old.images.is_empty()
            || !d.images.is_empty()
            || d.paras.iter().any(|p| {
                p.section.is_some() || p.table.is_some() || p.odt_box_frame.is_some() || p.list != 0
            })
            || old
                .spans
                .iter()
                .chain(&d.spans)
                .any(|s| s.style.field.is_some())
            || !d.text.is_char_boundary(at)
        {
            return rebuild(self);
        }
        let a = old.paragraph(at);
        let b = d.paragraph(at);
        if a.start != b.start
            || old.text[..a.start] != d.text[..b.start]
            || old.text[a.end..] != d.text[b.end..]
            || !old.runs(0..a.start).eq(d.runs(0..b.start))
            || !old
                .runs(a.end..old.text.len())
                .map(|(r, f)| (r.len(), f))
                .eq(d.runs(b.end..d.text.len()).map(|(r, f)| (r.len(), f)))
        {
            return rebuild(self);
        }
        let edited = old.index(at);
        let start = if edited > 0 && d.paras[edited - 1].keep_next {
            edited - 1
        } else {
            edited
        };
        let cp = self.checkpoints[start];
        self.pages.truncate(cp.page + 1);
        self.pages[cp.page].lines.retain(|&i| i < cp.line);
        self.dirty_from = cp.page;
        let tail = Tail {
            start,
            lines: self.lines.split_off(cp.line),
            checkpoints: self.checkpoints.split_off(start),
        };
        *self = Self::flow(d, &[], std::mem::take(self), Some((edited, tail)));
    }
    fn compose(d: &Doc, reserve: &[f64], resources: Resources) -> Self {
        Self::flow(
            d,
            reserve,
            Self {
                resources,
                ..Default::default()
            },
            None,
        )
    }
    fn flow(d: &Doc, reserve: &[f64], mut b: Self, reuse: Option<(usize, Tail)>) -> Self {
        let east = std::cell::LazyCell::new(|| {
            let ctx = context();
            ctx.set_base_gravity(p::Gravity::East);
            ctx.set_gravity_hint(p::GravityHint::Natural);
            ctx
        });
        let ctx = context();
        let mut sec = &d.initial;
        let mut top = sec.paper.margins[1];
        let (begin, mut y, mut column, mut offset) = if let Some((_, tail)) = &reuse {
            let cp = tail.checkpoints[0];
            (tail.start, cp.y, cp.column, cp.offset)
        } else {
            b.page(sec, true);
            (0, top, 0, 0)
        };
        let mut bottom_used = y;
        let mut header: Option<Header> = None;
        let mut first = 0;
        #[cfg(test)]
        {
            b.recomposed = 0;
        }
        let markers = d.markers();
        let texts: Vec<_> = d.text.split('\n').collect();
        for (i, (para, &text)) in d.paras.iter().zip(&texts).enumerate().skip(begin) {
            if let Some((edited, tail)) = &reuse
                && i > *edited
            {
                let k = i - tail.start;
                let cp = tail.checkpoints[k];
                if cp.page + 1 == b.len() && cp.column == column && cp.y == y {
                    let shift = offset as isize - cp.offset as isize;
                    let delta = b.lines.len() as isize - cp.line as isize;
                    b.checkpoints
                        .extend(tail.checkpoints[k..].iter().map(|p| Checkpoint {
                            line: p.line.checked_add_signed(delta).unwrap(),
                            offset: p.offset.checked_add_signed(shift).unwrap(),
                            ..*p
                        }));
                    let (_, tail) = reuse.unwrap();
                    for mut l in tail
                        .lines
                        .into_iter()
                        .skip(cp.line - tail.checkpoints[0].line)
                    {
                        while b.len() <= l.page {
                            b.page(sec, false)
                        }
                        l.start = l.start.checked_add_signed(shift).unwrap();
                        l.end = l.end.checked_add_signed(shift).unwrap();
                        l.base = l.base.checked_add_signed(shift).unwrap();
                        b.pages[l.page].lines.push(b.lines.len());
                        b.lines.push(l);
                    }
                    return b;
                }
            }
            b.checkpoints.push(Checkpoint {
                page: b.len() - 1,
                line: b.lines.len(),
                column,
                y,
                offset,
            });
            #[cfg(test)]
            {
                b.recomposed += 1;
            }
            if let Some(next) = para.section.as_deref() {
                let shared = next.continuous
                    && next.paper == sec.paper
                    && !para.page
                    && next.restart.is_none();
                sec = next;
                column = 0;
                if shared {
                    top = bottom_used;
                } else {
                    b.page(sec, true);
                    top = sec.paper.margins[1];
                }
                y = top;
                bottom_used = y;
            } else if para.page && i > 0 {
                b.page(sec, false);
                column = 0;
                top = sec.paper.margins[1];
                y = top;
                bottom_used = y;
            }
            let paper = &sec.paper;
            let left = paper.margins[0];
            let page_bottom =
                |n: usize| paper.h - paper.margins[3] - reserve.get(n - 1).copied().unwrap_or(0.);
            let mut limit = page_bottom(b.len());
            let (width, gap) = sec.geometry();
            let stride = width + gap;
            // A column following a continuous break starts below all previous columns.
            macro_rules! advance {
                () => {{
                    if column + 1 < sec.columns && top < limit - 12. {
                        column += 1;
                    } else {
                        b.page(sec, false);
                        limit = page_bottom(b.len());
                        column = 0;
                        top = paper.margins[1];
                        bottom_used = top;
                    }
                    y = top;
                }};
            }
            if y > top {
                y += para.before;
            }
            let marker = &markers[i];
            let marker_w = para
                .marker_width()
                .max(marker.len() as f64 * para.font.size * 0.58 + 5.);
            let indent = (para.indent
                + if para.list > 0 {
                    marker_w + para.depth as f64 * 18.
                } else {
                    0.
                })
            .clamp(0., (width - 12.).max(0.));
            let floating = d
                .images
                .range(offset..offset + text.len())
                .find_map(|(&at, im)| {
                    let flow = d.object_flow(at);
                    if flow == Flow::Inline {
                        return None;
                    }
                    let (w, h) = im.fit(width - indent, limit - paper.margins[1] - 24., flow);
                    Some((
                        Frame {
                            at,
                            x: 0.,
                            y: 0.,
                            w,
                            h,
                        },
                        flow,
                    ))
                });
            let (side, shift, above) = floating.map_or((0., 0., 0.), |(f, flow)| match flow {
                Flow::Left => (f.w + 12., f.w + 12., 0.),
                Flow::Right => (f.w + 12., 0., 0.),
                _ => (0., 0., f.h + 8.),
            });
            let mut cols = vec![];
            let mut start = offset;
            let frame_area = para
                .odt_box_frame
                .as_ref()
                .filter(|f| {
                    para.table.is_none()
                        && floating.is_none()
                        && (!f.leading || f.boundary(text).is_some())
                })
                .map(|f| f.area(paper, width - indent));
            let box_info = para.odt_box_frame.as_ref().filter(|_| frame_area.is_some());
            let boundary = box_info.and_then(|b| b.boundary(text));
            let split = boundary.is_some();
            let cells: Vec<_> = if let Some(b) = box_info {
                let inside = &text[..boundary.unwrap_or(text.len())];
                let mut chunks = if b.blocks.is_empty() {
                    vec![inside]
                } else {
                    inside.split('\u{2029}').collect()
                };
                if let Some(at) = boundary {
                    chunks.push(&text[at + 3..]);
                }
                chunks
            } else if para.table.is_some() {
                text.split('\t').collect()
            } else {
                vec![text]
            };
            let n_inner = if box_info.is_some() {
                cells.len() - usize::from(split)
            } else {
                0
            };
            let row = para.table.as_ref().map(|r| r.normalized(cells.len()));
            if row.is_some() && d.table_start(i) {
                first = i;
                header = None
            }
            let geom = row.as_ref().map_or_else(
                || vec![(0., width - indent)],
                |r| r.geometry(width - indent),
            );
            let pad = if para.table.is_some() { 5. } else { 0. };
            let mut max_h: f64 = 0.;
            let mut frame_height = 0.;
            let mut inner_height: f64 = 0.;
            // Per-row origin, maximum bottom and current cell cursor. Paragraphs
            // within the same cell stack while the next column starts at the top.
            let mut row_bounds = std::collections::HashMap::new();
            let mut previous_cell = None;
            let mut cell_cursor = 0.;
            let mut beside = false;
            for (j, cell) in cells.into_iter().enumerate() {
                let frame = frame_area.filter(|_| j < n_inner);
                let block = box_info
                    .and_then(|b| b.blocks.get(j))
                    .filter(|_| frame.is_some());
                let inner = block.map(|v| {
                    let mut next = para.clone();
                    next.align = v.align;
                    next.line = v.line;
                    next.first = v.first;
                    next.odt_direction = v.direction;
                    next
                });
                let para = inner.as_ref().unwrap_or(para);
                let (mut dx, mut cw) = if let Some(f) = frame {
                    (f.x + f.pad[0], (f.w - f.pad[0] - f.pad[1]).max(1.))
                } else if let Some(f) = frame_area
                    .filter(|f| f.wrap && split && (width - indent - f.x - f.w).max(f.x) > 78.)
                {
                    beside = true;
                    let right = width - indent - f.x - f.w;
                    if right >= f.x {
                        (f.x + f.w + 10., right - 10.)
                    } else {
                        (0., f.x - 10.)
                    }
                } else {
                    geom[if split { 0 } else { j }]
                };
                if let Some(v) = block {
                    cw = cw.min(v.path.width.unwrap_or(cw));
                    if let Some((_, col, count)) = v.path.cell {
                        cw /= count as f64;
                        let data = v.path.data.as_deref().unwrap();
                        dx += cw * col as f64 + data.padding;
                        cw = (cw * data.columns as f64 - 2. * data.padding).max(1.);
                    }
                    let space = (v.indent + v.path.inset).clamp(0., (cw - 1.).max(0.));
                    dx += space;
                    cw -= space;
                }
                let mode = row
                    .as_ref()
                    .and_then(|r| r.cells[j].odt_box.as_ref()?.writing_mode)
                    .or(block.and_then(|v| v.direction))
                    .or(frame.and_then(|v| v.mode))
                    .or(para.odt_direction)
                    .unwrap_or("");
                let vertical = matches!(mode, "bt-lr" | "tb-rl90" | "tb-lr" | "tb-rl" | "tb")
                    && floating.is_none();
                let up = mode == "bt-lr";
                let rtl = matches!(mode, "tb-rl" | "tb" | "tb-rl90");
                let available = (limit - top - 2. * pad).max(10.);
                let extent = row
                    .as_ref()
                    .map(|r| r.height - 2. * pad)
                    .or(frame.and_then(|v| v.h.map(|h| h - v.pad[2] - v.pad[3])))
                    .filter(|&h| h >= 10.)
                    .unwrap_or(if row.is_some() {
                        cw.min(available)
                    } else {
                        available
                    })
                    .clamp(10., available);
                let column_ctx = if vertical && matches!(mode, "tb-rl" | "tb-lr" | "tb") {
                    &*east
                } else {
                    &ctx
                };
                let mut col = vec![];
                let mut height = 0.;
                let mut base = start;
                let mut narrow = side > 0.;
                let mut wrap_end = frame_area
                    .filter(|_| beside && !vertical)
                    .map(|f| f.y + frame_height);
                loop {
                    let range = base..start + cell.len();
                    let [before, after, ..] = border_space(d, range.clone(), 256.);
                    let inline_width = if vertical {
                        extent
                    } else {
                        cw - 2. * pad - if narrow { side } else { 0. }
                    };
                    let wrap = (inline_width - before - after).max(1.);
                    let mut turns = vec![];
                    let mut shape = || {
                        typeset(
                            column_ctx,
                            d,
                            range.clone(),
                            para,
                            wrap,
                            paper,
                            row.as_ref()
                                .and_then(|r| r.look.paint(i - first, j, d.table_end(i)).1),
                            vertical,
                            &mut turns,
                        )
                    };
                    let l = if vertical
                        || d.runs(range.clone()).any(|(_, f)| f.odt_rotation.is_some())
                        || row.is_some()
                        || floating.is_some()
                        || cell.contains('\x0b')
                        || d.images.range(range.clone()).next().is_some()
                    {
                        shape()
                    } else if let Some(hit) = b.resources.shaped.get(&i)
                        && hit.width == wrap
                        && &hit.para == para
                        && hit.layout.text().as_str() == cell
                        && hit
                            .runs
                            .iter()
                            .map(|(len, f)| (*len, f))
                            .eq(d.runs(range.clone()).map(|(r, f)| (r.len(), f)))
                    {
                        hit.layout.clone()
                    } else {
                        let layout = shape();
                        let runs = d.runs(range).map(|(r, f)| (r.len(), f.clone())).collect();
                        b.resources.shaped.insert(
                            i,
                            Shaped {
                                para: para.clone(),
                                width: wrap,
                                runs,
                                layout: layout.clone(),
                            },
                        );
                        layout
                    };
                    let mut turns = turns.into_iter().peekable();
                    let mut it = l.iter();
                    let mut complete = false;

                    loop {
                        let line = it.line_readonly().unwrap();
                        let rect = it.line_extents().1;
                        let h = unit(rect.height()).max(1.) * para.line;
                        let a = base + line.start_index() as usize;
                        if wrap_end.is_some_and(|end| height >= end) {
                            wrap_end = None;
                            (dx, cw) = geom[0];
                            base = a;
                            break;
                        }
                        if narrow && height >= floating.unwrap().0.h + 6. {
                            base = a;
                            narrow = false;
                            break;
                        }
                        let [_, _, inset, below] =
                            border_space(d, a..a + line.length() as usize, h);
                        let ink_height = h;
                        let h = h + inset + below;
                        let mut line_turns = vec![];
                        while let Some(t) =
                            turns.next_if(|t| base + t.range.start < a + line.length() as usize)
                        {
                            line_turns.push(t)
                        }
                        col.push(Line {
                            turns: line_turns,
                            column: vertical.then_some(Column {
                                up,
                                thickness: h,
                                offset: before + unit(rect.x()),
                                continuation: false,
                            }),
                            inset,
                            ink_height,
                            page: 0,
                            x: left
                                + before
                                + indent
                                + dx
                                + pad
                                + unit(rect.x())
                                + if narrow { shift } else { 0. },
                            y: 0.,
                            h,
                            start: a,
                            end: a + line.length() as usize,
                            baseline: inset + unit(it.baseline() - rect.y()),
                            shift: unit(rect.x()),
                            base,
                            line,
                            _layout: l.clone(),
                        });
                        height += h;
                        if !it.next_line() {
                            complete = true;
                            break;
                        }
                    }
                    if complete {
                        break;
                    }
                }
                if vertical {
                    // A short standalone vertical paragraph only consumes its actual inline extent.
                    let extent = if (frame.is_none() || n_inner > 1)
                        && row.is_none()
                        && para.align == 0
                        && col.len() == 1
                    {
                        let l = &col[0];
                        let right = border_space(d, l.start..l.end, 256.)[1];
                        (l.column.unwrap().offset + unit(l.line.extents().1.width()) + right)
                            .max(l.h)
                            .min(extent)
                    } else {
                        extent
                    };
                    let width = cw;
                    let across = (width - 2. * pad).max(1.);
                    let mut used = 0.;
                    height = 0.;
                    for l in &mut col {
                        let v = l.column.as_mut().unwrap();
                        if used + v.thickness > across {
                            used = 0.;
                        }
                        v.continuation = used > 0.;
                        if !v.continuation {
                            height += extent;
                        }
                        l.x = left
                            + indent
                            + dx
                            + pad
                            + if rtl {
                                (across - used - v.thickness).max(0.)
                            } else {
                                used
                            };
                        l.h = extent;
                        used += v.thickness;
                    }
                }
                if let Some(f) = frame {
                    let total = height + block.map_or(0., |b| b.before.max(0.) + b.after.max(0.));
                    if let Some(cell) = block.and_then(|b| b.path.cell) {
                        let bounds = row_bounds
                            .entry(cell.0)
                            .or_insert((inner_height, inner_height));
                        let padding = block.unwrap().path.data.as_ref().unwrap().padding;
                        if previous_cell != Some(cell) {
                            cell_cursor = bounds.0 + padding;
                        }
                        previous_cell = Some(cell);
                        cell_cursor += total;
                        bounds.1 = bounds.1.max(cell_cursor + padding);
                        inner_height = bounds.1;
                    } else {
                        inner_height += total;
                    }
                    frame_height = (inner_height + f.pad[2] + f.pad[3])
                        .max(f.h.unwrap_or(0.))
                        .min((limit - top).max(1.));
                    height = frame_height + f.y;
                }
                max_h = if frame.is_none() && split && !beside {
                    max_h + height
                } else {
                    max_h.max(height)
                };
                cols.push(col);
                start += cell.len() + if box_info.is_some() { 3 } else { 1 };
            }
            let row_h = (max_h + 2. * pad).max(row.as_ref().map_or(0., |r| r.height));
            let mut min = if let Some(r) = &row {
                if r.keep || r.repeat || r.height >= max_h + 2. * pad {
                    row_h
                } else {
                    cols.iter().map(|col| col[0].h).fold(0., f64::max) + 2. * pad
                }
            } else if para.together || para.level > 0 || (para.widow && cols[0].len() <= 3) {
                max_h
            } else {
                cols[0]
                    .iter()
                    .take(if para.widow { 2 } else { 1 })
                    .map(|l| l.h)
                    .sum()
            };
            if para.keep_next
                && let Some(next) = d.paras.get(i + 1)
                && !next.page
                && next.section.is_none()
            {
                let from = offset + text.len() + 1;
                let next_range = from..from + texts[i + 1].len();
                let [before, after, ..] = border_space(d, next_range.clone(), 256.);
                let next_layout = typeset(
                    &ctx,
                    d,
                    from..from + texts[i + 1].len(),
                    next,
                    (width - next.indent - before - after).max(1.),
                    paper,
                    None,
                    false,
                    &mut vec![],
                );
                let mut it = next_layout.iter();
                let measure = |it: &mut p::LayoutIter| {
                    let h = unit(it.line_extents().1.height()).max(1.) * next.line;
                    let line = it.line_readonly().unwrap();
                    let start = from + line.start_index() as usize;
                    let [_, _, t, b] = border_space(d, start..start + line.length() as usize, h);
                    h + t + b
                };
                let mut required = measure(&mut it);
                if next.together || next.level > 0 || (next.widow && next_layout.line_count() <= 3)
                {
                    while it.next_line() {
                        required += measure(&mut it);
                    }
                } else if next.widow && it.next_line() {
                    required += measure(&mut it);
                }
                min = max_h + para.after + next.before + required;
            }
            if let Some((f, _)) = floating {
                min = (min + above).max(f.h + 8.)
            }
            if let Some(f) = frame_area {
                min = min.max(f.y + frame_height);
            }
            if top > paper.margins[1] && top + min > limit {
                column = sec.columns - 1;
            }
            if y + min > limit && (y > top || top > paper.margins[1]) {
                advance!();
            }
            let mut floor = None;
            if let Some((mut f, flow)) = floating {
                f.x = left
                    + column as f64 * stride
                    + indent
                    + match flow {
                        Flow::Right => width - indent - f.w,
                        Flow::Block => (width - indent - f.w) / 2.,
                        _ => 0.,
                    };
                f.y = y;
                if let Some(pic) = b.resources.picture(&d.images[&f.at].png) {
                    b.art(Art::Picture(pic, f))
                }
                floor = Some((b.len(), column, y + f.h + 8.));
                y += above;
            }
            if para.list != 0 {
                b.art(Art::Mark(
                    marker.clone(),
                    left + column as f64 * stride + indent - marker_w,
                    y,
                    para.font.size,
                    marker_w,
                ));
            }
            if let Some(row) = row {
                let mut indices = vec![0; cols.len()];
                let mut remaining = row.height;
                let mut segment = 0;
                loop {
                    let dx = column as f64 * stride;
                    let location = (b.len() - 1, column);
                    if let Some(h) = &mut header
                        && h.location != location
                    {
                        let t = &h.tiles[0];
                        let sx = left + dx + indent - t.x;
                        let sy = y - t.y;
                        let need = if segment == 0 {
                            min
                        } else {
                            cols.iter()
                                .zip(&indices)
                                .filter_map(|(v, &k)| v.get(k))
                                .map(|l| l.h)
                                .fold(0., f64::max)
                                + 2. * pad
                        };
                        if y + t.h + need <= limit {
                            for tile in &h.tiles {
                                b.art(Art::Cell(Tile {
                                    x: tile.x + sx,
                                    y: tile.y + sy,
                                    ..tile.clone()
                                }))
                            }
                            b.art(Art::Repeat(h.lines.clone(), sx, sy));
                            y += t.h;
                        }
                        h.location = location;
                    }
                    let mut height = remaining.min((limit - y).max(0.));
                    let mut done = true;
                    for (col, k) in cols.iter_mut().zip(&mut indices) {
                        let mut yy = y + pad;
                        while let Some(line) = col.get_mut(*k) {
                            if !line.continuation() && yy + line.h + pad > limit && yy > y + pad {
                                done = false;
                                break;
                            }
                            line.page = location.0;
                            line.x += dx;
                            line.place(&mut yy);
                            *k += 1;
                        }
                        height = height.max(yy + pad - y);
                    }
                    let mut tiles = vec![];
                    let mut edge = 0;
                    for (j, &(x, w)) in geom.iter().enumerate() {
                        edge += row.cells[j].span;
                        let tile = Tile {
                            x: left + indent + dx + x,
                            y,
                            w,
                            h: height,
                            fill: row.cells[j]
                                .fill
                                .unwrap_or_else(|| row.look.paint(i - first, j, d.table_end(i)).0),
                            border: row.look.border,
                            range: cols[j][0].start..cols[j].last().unwrap().end + 1,
                            edge: Edge {
                                row: i,
                                col: if edge < row.widths.len() { edge } else { 0 },
                                height,
                                width: width - indent,
                            },
                        };
                        b.art(Art::Cell(tile.clone()));
                        tiles.push(tile);
                    }
                    if i == first && row.repeat && done && segment == 0 {
                        header = Some(Header {
                            tiles,
                            lines: b.lines.len()
                                ..b.lines.len() + cols.iter().map(Vec::len).sum::<usize>(),
                            location,
                        })
                    }
                    y += height;
                    bottom_used = bottom_used.max(y);
                    if done {
                        break;
                    }
                    remaining = (remaining - height).max(0.);
                    segment += 1;
                    advance!();
                }
                for line in cols.into_iter().flatten() {
                    b.pages[line.page].lines.push(b.lines.len());
                    b.lines.push(line)
                }
            } else {
                if let Some(f) = frame_area {
                    let anchor = (b.len(), column, y);
                    let y0 = y + f.y.min((limit - y - frame_height).max(0.));
                    b.art(Art::Box(
                        [
                            left + indent + column as f64 * stride + f.x,
                            y0,
                            f.w,
                            frame_height,
                        ],
                        f.fill,
                        f.stroke,
                    ));
                    y = y0 + f.pad[2];
                    let mut last_cell = None;
                    for (j, group) in cols.drain(..n_inner).enumerate() {
                        let block = box_info.and_then(|b| b.blocks.get(j));
                        let cell = block.and_then(|v| v.path.cell);
                        if (b.len(), column) == (anchor.0, anchor.1) {
                            if let Some((id, col, count)) = cell.filter(|c| Some(*c) != last_cell) {
                                let (start, end) = row_bounds[&id];
                                let w = (f.w - f.pad[0] - f.pad[1])
                                    .min(block.and_then(|b| b.path.width).unwrap_or(f.w))
                                    .max(1.)
                                    / count as f64;
                                let x = left
                                    + indent
                                    + column as f64 * stride
                                    + f.x
                                    + f.pad[0]
                                    + col as f64 * w;
                                y = y0 + f.pad[2] + start;
                                let data = block.unwrap().path.data.as_ref().unwrap();
                                if !data.covered {
                                    let bottom =
                                        row_bounds.get(&data.last_row).map_or(end, |v| v.1);
                                    b.art(Art::Box(
                                        [x, y, w * data.columns as f64, bottom - start],
                                        data.fill,
                                        data.stroke,
                                    ));
                                }
                                y += data.padding;
                            } else if cell.is_none()
                                && let Some((id, _, _)) = last_cell
                            {
                                y = y0 + f.pad[2] + row_bounds[&id].1;
                            }
                        }
                        last_cell = cell;
                        if let Some(block) = block {
                            y += block.before.max(0.);
                            if let Some(mark) = &block.path.marker
                                && let Some(l) = group.first()
                            {
                                b.art(Art::Mark(
                                    mark.clone(),
                                    l.x + column as f64 * stride - 18.,
                                    y,
                                    para.font.size,
                                    18.,
                                ));
                            }
                        }
                        for mut line in group {
                            if !line.continuation() && y + line.h > limit && y > top {
                                advance!();
                            }
                            line.page = b.len() - 1;
                            line.x += column as f64 * stride;
                            line.place(&mut y);
                            b.pages[line.page].lines.push(b.lines.len());
                            b.lines.push(line);
                        }
                        if let Some(b) = block {
                            y += b.after.max(0.);
                        }
                    }
                    if (b.len(), column) == (anchor.0, anchor.1) {
                        y = y.max(y0 + frame_height);
                        if beside {
                            floor = Some((anchor.0, anchor.1, y));
                            y = anchor.2;
                        }
                    }
                }
                let mut lines = cols.pop().unwrap_or_default().into_iter().peekable();
                let mut placed = 0;
                while let Some(mut line) = lines.next() {
                    let stranded = line.column.is_none()
                        && para.widow
                        && placed >= 2
                        && lines.len() == 1
                        && y + line.h + lines.peek().unwrap().h > limit;
                    if !line.continuation() && (stranded || y + line.h > limit) && y > top {
                        advance!();
                        placed = 0;
                    }
                    line.page = b.len() - 1;
                    line.x += column as f64 * stride;
                    line.place(&mut y);
                    placed += 1;
                    bottom_used = bottom_used.max(y);
                    b.pages[line.page].lines.push(b.lines.len());
                    b.lines.push(line);
                }
                if let Some((n, col, end)) = floor
                    && n == b.len()
                    && col == column
                {
                    y = y.max(end)
                }
                y += para.after;
            }
            bottom_used = bottom_used.max(y);
            offset += text.len() + 1;
        }
        // Rebuild anchors against the final pagination, including reused pages.
        for page in &mut b.pages {
            page.shapes.clear();
        }
        for (para, cp) in d.paras.iter().zip(&b.checkpoints) {
            if para.odt_shapes.is_empty() {
                continue;
            }
            if let Some(line) = b.lines.get(cp.line) {
                let page = &mut b.pages[line.page];
                for shape in &para.odt_shapes {
                    page.shapes
                        .push((shape.placed(&page.paper), line.x, line.y));
                }
            }
        }
        for page in &mut b.pages {
            page.shapes.sort_by_key(|(shape, _, _)| shape.z);
        }
        if d.images.is_empty() {
            return b;
        }
        for l in &b.lines {
            for (&at, im) in d.images.range(l.start..l.end) {
                if d.object_flow(at) != Flow::Inline {
                    continue;
                }
                if let Some(pic) = b.resources.picture(&im.png) {
                    let rect = l._layout.index_to_pos((at - l.base) as i32);
                    let inline = unit(rect.width()).abs();
                    let frame = if let Some(v) = l.column {
                        let h = inline;
                        let w = h * im.w / im.h;
                        let left = l.cx(at).min(l.cx(at + 3)) - l.x + v.offset;
                        let (x, y) = if v.up {
                            (l.x + l.baseline - w, l.y + l.h - left - h)
                        } else {
                            (l.x + v.thickness - l.baseline, l.y + left)
                        };
                        Frame { at, x, y, w, h }
                    } else {
                        let w = inline;
                        let h = w * im.h / im.w;
                        Frame {
                            at,
                            x: l.cx(at).min(l.cx(at + 3)),
                            y: l.y + l.baseline - h,
                            w,
                            h,
                        }
                    };
                    b.pages[l.page].art.push(Art::Picture(pic, frame));
                }
            }
        }
        b
    }
    pub fn paint(
        &self,
        c: &cairo::Context,
        _d: &Doc,
        n: usize,
        sel: Range<usize>,
        cursor: Option<usize>,
    ) {
        let p = self.paper(n);
        let band = &self.pages[n].band;
        let [left, top, right, bot] = p.margins;
        let _ = c.save();
        c.rectangle(0., 0., p.w, p.h);
        c.clip();
        c.set_source_rgb(1., 1., 1.);
        let _ = c.paint();
        let w = p.w - left - right;
        c.set_source_rgb(0.26, 0.31, 0.4);
        if !band.header.is_empty() {
            label(c, &band.header, left, (top - 11.) / 2., w, 9., false)
        }
        let fy = p.h - (bot + 11.) / 2.;
        if !band.footer.is_empty() {
            label(c, &band.footer, left, fy, w - 36., 9., false)
        }
        if band.number {
            label(c, &self.pages[n].number.to_string(), left, fy, w, 9., true)
        }
        let draw_shapes = |behind| {
            for (shape, x, y) in &self.pages[n].shapes {
                if shape.behind == behind {
                    shape.draw(c, *x, *y);
                }
            }
        };
        draw_shapes(true);
        for art in &self.pages[n].art {
            match art {
                Art::Repeat(ids, dx, dy) => {
                    for i in ids.clone() {
                        let l = &self.lines[i];
                        l.paint(c, _d, *dx, *dy)
                    }
                }
                Art::Cell(t) => {
                    let set = |n| {
                        let (r, g, b) = rgb(n);
                        c.set_source_rgb(r as f64 / 65535., g as f64 / 65535., b as f64 / 65535.)
                    };
                    c.rectangle(t.x, t.y, t.w, t.h);
                    set(t.fill);
                    let _ = c.fill_preserve();
                    if let Some(n) = t.border {
                        set(n);
                        c.set_line_width(0.55);
                        let _ = c.stroke();
                    } else {
                        c.new_path()
                    }
                }
                Art::Mark(t, x, y, s, w) => {
                    c.set_source_rgb(0.1, 0.1, 0.1);
                    label(c, t, *x, *y, *w, *s, false)
                }
                Art::Box([x, y, w, h], fill, stroke) => {
                    let _ = c.save();
                    let set = |n| {
                        let (r, g, b) = rgb(n);
                        c.set_source_rgb(r as f64 / 65535., g as f64 / 65535., b as f64 / 65535.);
                    };
                    c.rectangle(*x, *y, *w, *h);
                    if let Some(n) = fill {
                        set(*n);
                        let _ = c.fill_preserve();
                    }
                    if let Some((width, n)) = stroke {
                        set(*n);
                        c.set_line_width(*width);
                        let _ = c.stroke();
                    }
                    c.new_path();
                    let _ = c.restore();
                }
                Art::Picture(pic, f) => {
                    let _ = c.save();
                    c.translate(f.x, f.y);
                    crate::objects::draw_image(c, pic, _d.images[&f.at].crop, f.w, f.h);
                    let _ = c.restore();
                }
            }
        }
        for &idx in &self.pages[n].lines {
            let l = &self.lines[idx];
            c.set_source_rgb(0., 0., 0.);
            l.paint(c, _d, 0., 0.);
        }
        draw_shapes(false);
        let _ = c.restore();
        if !sel.is_empty() || cursor.is_some() {
            self.overlay(c, n, sel, cursor);
        }
    }
    pub fn overlay(&self, c: &cairo::Context, n: usize, sel: Range<usize>, cursor: Option<usize>) {
        let _ = c.save();
        let p = self.paper(n);
        c.rectangle(0., 0., p.w, p.h);
        c.clip();
        let caret = cursor.map(|pos| self.index(pos));
        for &idx in &self.pages[n].lines {
            let l = &self.lines[idx];
            let _ = c.save();
            l.transform(c);
            if !sel.is_empty() && sel.start < l.end && sel.end > l.start {
                c.set_source_rgba(0.16, 0.44, 0.97, 0.25);
                let mut start = sel.start.max(l.start) - l.base;
                let end = sel.end.min(l.end) - l.base;
                let normal = |from: usize, to: usize| {
                    for (x, w) in l.highlight(from, to) {
                        c.rectangle(x, l.y, w, l.thickness());
                        let _ = c.fill();
                    }
                };
                for t in &l.turns {
                    if t.range.end <= start || t.range.start >= end {
                        continue;
                    }
                    normal(start, t.range.start);
                    let (x, y) = l.turn_origin(t);
                    let pos = |i| unit(t.glyphs.index_to_pos(i).x()) * t.scale;
                    let first = pos(start.saturating_sub(t.range.start) as i32);
                    let last = pos((end.min(t.range.end) - t.range.start) as i32);
                    let _ = c.save();
                    c.translate(x, y);
                    c.rotate(t.radians);
                    c.rectangle(first.min(last), 0., (last - first).abs(), t.depth);
                    let _ = c.fill();
                    let _ = c.restore();
                    start = t.range.end;
                }
                normal(start, end);
            }
            if let Some(pos) = cursor
                && caret == Some(idx)
            {
                c.set_source_rgb(0.1, 0.32, 0.88);
                if let Some(t) = l.turns.iter().find(|t| {
                    pos.checked_sub(l.base)
                        .is_some_and(|i| t.range.contains(&i))
                }) {
                    let (x, y) = l.turn_origin(t);
                    c.translate(x, y);
                    c.rotate(t.radians);
                    let a = unit(
                        t.glyphs
                            .index_to_pos((pos - l.base - t.range.start) as i32)
                            .x(),
                    ) * t.scale;
                    c.rectangle(a - 0.55, 0., 1.1, t.depth);
                } else {
                    let (x, y, w, h) = l.local_caret(pos);
                    c.rectangle(x, y, w, h);
                }
                let _ = c.fill();
            }
            let _ = c.restore();
        }
        let _ = c.restore();
    }
    pub fn pdf(&self, d: &Doc) -> Result<Vec<u8>> {
        self.pdf_with_options(d, None)
    }
    pub fn pdf_with_options(
        &self,
        d: &Doc,
        job: Option<&helion_core::cli::Job>,
    ) -> Result<Vec<u8>> {
        let pages = match job {
            Some(j) => j.selected_pages(self.len())?,
            None => (0..self.len()).collect(),
        };
        let mut numbers = vec![0; self.len()];
        for (i, &n) in pages.iter().enumerate() {
            numbers[n] = i + 1;
        }
        let surface =
            cairo::PdfSurface::for_stream(self.paper(0).w, self.paper(0).h, Vec::<u8>::new())
                .map_err(|e| e.to_string())?;
        if let Some(j) = job {
            j.configure_pdf(&surface)?
        }
        let c = cairo::Context::new(&surface).map_err(|e| e.to_string())?;
        let mut parents = vec![(0u8, 0i32)];
        let mut destinations = std::collections::HashMap::new();
        for target in d.targets() {
            let l = &self.lines[self.index(target.at)];
            if numbers[l.page] == 0 {
                continue;
            }
            let attrs = format!("page={} pos=[{} {}]", numbers[l.page], l.x, l.y);
            if !target.name.is_empty() {
                destinations.insert(format!("#{}", target.name), attrs.clone());
            }
            let level = if target.level > 0 { target.level } else { 4 };
            while parents.last().unwrap().0 >= level {
                parents.pop();
            }
            let name = if target.level > 0 {
                target.title
            } else {
                target.name
            };
            let id = surface
                .add_outline(
                    parents.last().unwrap().1,
                    &name.replace('\0', ""),
                    &attrs,
                    cairo::PdfOutline::OPEN,
                )
                .map_err(|e| e.to_string())?;
            parents.push((level, id));
        }
        for n in pages {
            surface
                .set_size(self.paper(n).w, self.paper(n).h)
                .map_err(|e| e.to_string())?;
            self.paint(&c, d, n, 0..0, None);
            for &i in &self.pages[n].lines {
                let l = &self.lines[i];
                for (r, f) in d.runs(l.start..l.end) {
                    if let Some(dest) = f.link.as_ref().and_then(|url| destinations.get(url)) {
                        let (a, b, w, h) = l.caret(r.start);
                        let (x, y, ..) = l.caret(r.end);
                        let attrs = format!(
                            "{} rect=[{} {} {} {}]",
                            dest,
                            a.min(x),
                            b.min(y),
                            (a - x).abs().max(w),
                            (b - y).abs().max(h)
                        );
                        c.tag_begin("Link", &attrs);
                        c.tag_end("Link");
                    }
                }
            }
            if let Some(j) = job {
                j.watermark(&c, self.paper(n).w, self.paper(n).h)?
            }
            c.show_page().map_err(|e| e.to_string())?
        }
        drop(c);
        Ok(*surface
            .finish_output_stream()
            .map_err(|e| e.to_string())?
            .downcast::<Vec<u8>>()
            .unwrap())
    }
}

impl Book {
    pub fn guides(&self, c: &cairo::Context, d: &Doc, n: usize, ruler: bool, marks: bool) {
        if !ruler && !marks {
            return;
        }
        let paper = self.paper(n);
        let _ = c.save();
        c.set_source_rgba(0.21, 0.48, 0.84, 0.85);
        if ruler {
            c.set_line_width(0.6);
            let left = paper.margins[0];
            let width = paper.w - left - paper.margins[2];
            for i in 0..=(mm(width) / 5.) as usize {
                let x = left + pt(i as f64 * 5.);
                c.move_to(x, -2.);
                c.line_to(x, if i % 2 == 0 { -7. } else { -4. });
                let _ = c.stroke();
                if i % 2 == 0 {
                    label(c, &(i / 2).to_string(), x + 1., -10., 14., 6., false)
                }
            }
        }
        if marks {
            for &i in &self.pages[n].lines {
                let l = &self.lines[i];
                let y = l.y + l.baseline - 9.;
                for (at, ch) in d.text[l.start..l.end].char_indices() {
                    let symbol = match ch {
                        ' ' => "·",
                        '\t' => "→",
                        '\u{2028}' => "↵",
                        _ => continue,
                    };
                    label(c, symbol, l.cx(l.start + at), y, 12., 8., false)
                }
                if d.text.as_bytes().get(l.end).is_none_or(|&b| b == 10) {
                    label(c, "¶", l.cx(l.end) + 1., y, 12., 8., false);
                }
                let idx = d.index(l.start);
                let para = &d.paras[idx];
                if (para.page || para.section.is_some()) && d.paragraph(l.start).start == l.start {
                    label(
                        c,
                        if para.section.is_some() { "§" } else { "↡" },
                        l.x - 15.,
                        y,
                        12.,
                        9.,
                        false,
                    )
                }
            }
        }
        let _ = c.restore();
    }
}

impl Book {
    pub fn revision_marks(&self, c: &cairo::Context, review: &crate::revisions::Review, n: usize) {
        if review.empty() {
            return;
        }
        for &i in &self.pages[n].lines {
            let l = &self.lines[i];
            let mark = |r: &Range<usize>, comment: bool| {
                if r.is_empty() && self.index(r.start) == i {
                    if comment {
                        c.set_source_rgb(0.93, 0.61, 0.08)
                    } else {
                        c.set_source_rgb(0.83, 0.17, 0.23)
                    }
                    c.rectangle(l.cx(r.start) - 2., l.y, 2., l.h);
                    let _ = c.fill();
                } else if r.start < l.end && r.end > l.start {
                    let x = l.cx(l.start.max(r.start));
                    let z = l.cx(l.end.min(r.end));
                    if comment {
                        c.set_source_rgba(1., 0.76, 0.1, 0.32);
                        c.rectangle(x.min(z), l.y, (z - x).abs(), l.h)
                    } else {
                        c.set_source_rgb(0.06, 0.58, 0.35);
                        c.rectangle(x.min(z), l.y + l.baseline + 2., (z - x).abs(), 1.4)
                    }
                    let _ = c.fill();
                }
            };
            for t in &review.comments {
                if !t.resolved {
                    mark(&t.range, true)
                }
            }
            for v in &review.changes {
                mark(&v.range, false)
            }
        }
    }
}

pub(crate) fn run_width(text: &str, font: &Font) -> f64 {
    let layout = Layout::new(&context());
    layout.set_font_description(Some(&desc(font)));
    layout.set_text(text);
    unit(layout.size().0)
}

#[test]
fn highlight_follows_alignment() {
    for align in 0..=2 {
        let mut d = Doc::default();
        d.replace(0..0, "Texto corto", &Font::default());
        d.paras[0].align = align;
        let b = Book::new(&d);
        let l = &b.lines[0];
        let (from, to) = (l.start - l.base, l.end - l.base);
        let parts = l.highlight(from, to);
        assert_eq!(parts.len(), 1, "align {align}");
        let (x, w) = parts[0];
        // The caret positions at both ends of the text bound the highlight.
        assert!(
            (x - l.cx(l.start)).abs() < 0.5,
            "align {align}: {x} vs {}",
            l.cx(l.start)
        );
        assert!(
            (x + w - l.cx(l.end)).abs() < 0.5,
            "align {align}: {} vs {}",
            x + w,
            l.cx(l.end)
        );
    }
    // Centered and right text must start to the right of the left margin.
    let mut d = Doc::default();
    d.replace(0..0, "Texto corto", &Font::default());
    d.paras[0].align = 2;
    let b = Book::new(&d);
    assert!(b.lines[0].shift > 100.);
}
