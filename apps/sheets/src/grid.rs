use super::*;
#[path = "interactions.rs"]
mod interactions;
use gtk::cairo::Context;
pub(super) use interactions::Gesture;
use ironcalc::base::types::{Color, HorizontalAlignment as Align};
const X: f64 = 52.;
const Y: f64 = 29.;
pub(crate) type Axis = Vec<(i32, f64, f64)>;
fn anchor_position(z: f64, v: &Axis, n: i32, limit: f64, get: &dyn Fn(i32) -> f64) -> Option<f64> {
    if let Some(item) = v.iter().find(|p| p.0 == n) {
        return Some(item.1);
    }
    let next = v.iter().find(|p| p.0 > n)?;
    let mut pos = next.1;
    for p in (n..next.0).rev().take(1024) {
        pos -= (get(p) * z).round();
        if pos + limit * z < 0. {
            return None;
        }
        if p == n {
            return Some(pos);
        }
    }
    None
}
fn axis(
    start: i32,
    frozen: i32,
    limit: i32,
    offset: f64,
    size: f64,
    dim: impl Fn(i32) -> f64,
) -> Axis {
    let mut v = vec![];
    let mut x = offset;
    for i in (1..=frozen).chain((start + frozen).min(limit)..=limit) {
        if x >= size {
            break;
        }
        let n = dim(i);
        if n <= 0. {
            continue;
        }
        v.push((i, x, n));
        x += n;
    }
    v
}
pub(crate) fn color(cr: &Context, s: &str) {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    cr.set_source_rgb(
        ((n >> 16) & 255) as f64 / 255.,
        ((n >> 8) & 255) as f64 / 255.,
        (n & 255) as f64 / 255.,
    );
}
fn rect(cr: &Context, x: f64, y: f64, w: f64, h: f64) {
    cr.rectangle(x, y, w, h);
    let _ = cr.fill();
}
fn ink(m: &Book, c: &Color, default: &str) -> String {
    if matches!(c, Color::None) {
        default.into()
    } else {
        m.resolve_color(c)
    }
}
fn cell_text(m: &Book, font: &Color, bg: &str, paper: &str, fg: &str, dark: bool) -> String {
    if bg != paper && matches!(font, Color::None | Color::Theme(1, 0.0)) {
        return crate::styles::contrast(bg).into();
    }
    let tone = ink(m, font, fg);
    if dark && bg == paper && tone.eq_ignore_ascii_case("#000000") {
        fg.into()
    } else {
        tone
    }
}

fn edges(
    cr: &Context,
    m: &Book,
    border: &ironcalc::base::types::Border,
    bounds: (f64, f64, f64, f64),
    auto: &str,
) {
    use ironcalc::base::types::BorderStyle::*;
    let (x, y, w, h) = bounds;
    for (side, vertical, end) in [
        (&border.left, true, false),
        (&border.right, true, true),
        (&border.top, false, false),
        (&border.bottom, false, true),
    ] {
        let Some(edge) = side else { continue };
        let thickness = match edge.style {
            Thick => 3.,
            Medium | MediumDashed | MediumDashDot | MediumDashDotDot => 2.,
            _ => 1.,
        };
        let _ = cr.save();
        color(cr, &ink(m, &edge.color, auto));
        cr.set_line_width(thickness);
        match edge.style {
            Dotted => cr.set_dash(&[1., 2.], 0.),
            MediumDashed => cr.set_dash(&[6., 3.], 0.),
            MediumDashDot | SlantDashDot => cr.set_dash(&[6., 3., 2., 3.], 0.),
            MediumDashDotDot => cr.set_dash(&[6., 3., 2., 3., 2., 3.], 0.),
            _ => {}
        }
        let double = matches!(edge.style, Double);
        for step in 0..=u8::from(double) {
            let offset = thickness / 2. + f64::from(step) * 2.;
            if vertical {
                let xx = x + if end { w - offset } else { offset };
                cr.move_to(xx, y);
                cr.line_to(xx, y + h);
            } else {
                let yy = y + if end { h - offset } else { offset };
                cr.move_to(x, yy);
                cr.line_to(x + w, yy)
            }
            let _ = cr.stroke();
        }
        let _ = cr.restore();
    }
}
impl Ui {
    pub(crate) fn axes(&self) -> (Axis, Axis) {
        let m = self.book.borrow();
        let s = self.sheet.get();
        let z = self.zoom.get();
        let cols = axis(
            self.h.value() as i32,
            m.get_frozen_columns_count(s).unwrap_or(0),
            COLS,
            X,
            self.grid.width() as f64,
            |c| (m.get_column_width(s, c).unwrap_or(90.) * z).round(),
        );
        let rows = axis(
            self.v.value() as i32,
            m.get_frozen_rows_count(s).unwrap_or(0),
            ROWS,
            Y,
            self.grid.height() as f64,
            |r| {
                if m.hidden.contains(&r) {
                    0.
                } else {
                    (m.get_row_height(s, r).unwrap_or(25.) * z).round()
                }
            },
        );
        (cols, rows)
    }
    pub fn reveal(&self, pos: Pos) {
        self.reveal_area(pos, 0., 0.)
    }
    pub fn reveal_chart(&self, pos: Pos) {
        self.reveal_area(
            pos,
            charts::W * self.zoom.get() + 12.,
            charts::H * self.zoom.get() + 12.,
        )
    }
    fn reveal_area(&self, (r, c): Pos, width: f64, height: f64) {
        if self.grid.width() == 0 || self.grid.height() == 0 {
            return;
        }
        let (cols, rows) = self.axes();
        let m = self.book.borrow();
        let s = self.sheet.get();
        for (n, v, adj, size, extent, fixed) in [
            (
                c,
                cols,
                &self.h,
                self.grid.width(),
                width,
                m.get_frozen_columns_count(s).unwrap_or(0),
            ),
            (
                r,
                rows,
                &self.v,
                self.grid.height(),
                height,
                m.get_frozen_rows_count(s).unwrap_or(0),
            ),
        ] {
            if n <= fixed
                || v.iter().any(|(i, x, w)| {
                    *i == n && x + if extent > 0. { extent } else { *w } <= size as f64
                })
            {
                continue;
            }
            let start = adj.value() as i32 + fixed;
            let top = if n < start || extent > 0. {
                n
            } else {
                let last = v.iter().rev().find(|a| a.0 > fixed).map_or(start, |a| a.0);
                (start + (n - last).max(0) + 1).min(n)
            };
            adj.set_value((top - fixed).max(1) as f64);
        }
    }
    pub(super) fn menu_hit(self: &Rc<Self>, x: f64, y: f64) -> bool {
        let (r, c) = self.hit(x, y);
        if r < 1 || c < 1 || self.editing.get() {
            return false;
        }
        let (cols, _) = self.axes();
        if !cols
            .iter()
            .any(|&(i, left, w)| i == c && x > left + w - 20.)
        {
            return false;
        }
        let s = self.sheet.get();
        let m = self.book.borrow();
        let filter = m
            .settings(s)
            .and_then(|d| d.filter.as_ref())
            .is_some_and(|f| r == f.block.top && f.block.contains(r, c));
        let list = m.rule(s, r, c).is_some_and(records::Rule::is_list);
        drop(m);
        if filter {
            self.filter_pop(c, x, y)
        } else if list {
            self.choices(r, c, x, y)
        } else {
            return false;
        }
        true
    }
    fn chart_rects(&self, cols: &Axis, rows: &Axis) -> Vec<(usize, f64, f64)> {
        let m = self.book.borrow();
        let s = self.sheet.get();
        let z = self.zoom.get();
        let mut out = vec![];
        if let Some(d) = m.settings(s) {
            for (i, ch) in d.charts.iter().enumerate() {
                if let (Some(x), Some(y)) = (
                    anchor_position(z, cols, ch.anchor.1, charts::W, &|c| {
                        m.get_column_width(s, c).unwrap_or(90.)
                    }),
                    anchor_position(z, rows, ch.anchor.0, charts::H, &|r| {
                        if m.hidden.contains(&r) {
                            0.
                        } else {
                            m.get_row_height(s, r).unwrap_or(25.)
                        }
                    }),
                ) {
                    out.push((i, x + 6., y + 6.))
                }
            }
        }
        out
    }
    fn chart_at(&self, x: f64, y: f64) -> Option<(usize, f64, f64)> {
        if x < X || y < Y {
            return None;
        }
        let (cols, rows) = self.axes();
        let z = self.zoom.get();
        self.chart_rects(&cols, &rows)
            .into_iter()
            .rev()
            .find(|(_, a, b)| {
                x >= *a && y >= *b && x < *a + charts::W * z && y < *b + charts::H * z
            })
    }
    pub(crate) fn hit(&self, x: f64, y: f64) -> Pos {
        let (cols, rows) = self.axes();
        let find = |a: Axis, p: f64| {
            a.into_iter()
                .find(|(_, t, w)| p >= *t && p < t + w)
                .map(|v| v.0)
                .unwrap_or(0)
        };
        (find(rows, y), find(cols, x))
    }
    fn draw(&self, cr: &Context) {
        let (cols, rows) = self.axes();
        self.paint_grid(cr, cols, rows, None);
    }
    pub fn paint_grid(&self, cr: &Context, cols: Axis, rows: Axis, print_lines: Option<bool>) {
        Self::draw_cells(
            Some(self),
            &self.book.borrow(),
            self.sheet.get(),
            cr,
            cols,
            rows,
            print_lines,
        );
    }
    pub(crate) fn draw_cells(
        ui: Option<&Ui>,
        m: &Book,
        s: u32,
        cr: &Context,
        cols: Axis,
        rows: Axis,
        print_lines: Option<bool>,
    ) {
        let screen = ui.is_some() && print_lines.is_none();
        let z = ui.map_or(1., |u| u.zoom.get());
        let a = ui.map_or_else(|| area(s, 1, 1, 1, 1), Ui::area);
        let anchor = ui.map_or((0, 0), |u| u.anchor.get());
        let dark = screen && adw::StyleManager::default().is_dark();
        let (paper, fg, head, lines, sel, accent) = if dark {
            (
                "#202225", "#e8eaec", "#292c2f", "#393c40", "#164b41", "#39d7a7",
            )
        } else {
            (
                "#ffffff", "#222b33", "#f5f6f7", "#e2e5e7", "#d2f4e9", "#00835f",
            )
        };
        color(cr, paper);
        if screen {
            let _ = cr.paint();
        }
        let layout = pangocairo::functions::create_layout(cr);
        layout.set_single_paragraph_mode(true);
        let print = |txt: &str,
                     x: f64,
                     y: f64,
                     w: f64,
                     h: f64,
                     align: i32,
                     font: &str,
                     size: f64,
                     bold: bool,
                     italic: bool,
                     under: bool,
                     strike: bool| {
            if w < 9. || txt.is_empty() {
                return;
            }
            let mut fd = gtk::pango::FontDescription::new();
            fd.set_family(font);
            fd.set_absolute_size(size * 1024.);
            if bold {
                fd.set_weight(gtk::pango::Weight::Bold)
            }
            if italic {
                fd.set_style(gtk::pango::Style::Italic)
            }
            layout.set_font_description(Some(&fd));
            layout.set_text(txt);
            layout.set_width(-1);
            let (tw, th) = layout.pixel_size();
            let tx = match align {
                1 => x + (w - tw as f64) / 2.,
                2 => x + w - tw as f64 - 6.,
                _ => x + 6.,
            }
            .max(x + 3.);
            let _ = cr.save();
            cr.rectangle(x + 2., y, w - 4., h - 1.);
            cr.clip();
            cr.move_to(tx.round(), (y + (h - th as f64) / 2.).round());
            pangocairo::functions::show_layout(cr, &layout);
            if strike {
                rect(cr, tx, y + h / 2., tw as f64, 1.);
            }
            if under {
                rect(cr, tx, y + (h + th as f64) / 2. - 1., tw as f64, 1.)
            }
            let _ = cr.restore();
        };
        let merges = m.get_merged_cells(s).unwrap_or_default();
        let mut selected = None;
        for &(row, y, h) in &rows {
            let inrow = row >= a.row && row < a.row + a.height;
            if screen {
                color(cr, if inrow { sel } else { head });
                rect(cr, 0., y, X, h);
                color(cr, if inrow { accent } else { fg });
                print(
                    &row.to_string(),
                    0.,
                    y,
                    X,
                    h,
                    1,
                    "Sans",
                    12.,
                    inrow,
                    false,
                    false,
                    false,
                );
            }
            for &(col, x, w) in &cols {
                let mut width = w;
                let mut height = h;
                let mut r = row;
                let mut c = col;
                if let Some(g) = merges.iter().find(|g| {
                    row >= g.row && row <= g.last_row() && col >= g.column && col <= g.last_column()
                }) {
                    if row != g.row.max(rows[0].0) || col != g.column.max(cols[0].0) {
                        continue;
                    }
                    r = g.row;
                    c = g.column;
                    width = cols
                        .iter()
                        .filter(|(i, _, _)| *i >= col && *i <= g.last_column())
                        .map(|v| v.2)
                        .sum();
                    height = rows
                        .iter()
                        .filter(|(i, _, _)| *i >= row && *i <= g.last_row())
                        .map(|v| v.2)
                        .sum();
                }
                let Ok(ext) = m.get_model().get_extended_style_for_cell(s, r, c) else {
                    continue;
                };
                let st = ext.style;
                let bg = ink(&m, &st.fill.color, paper);
                color(cr, &bg);
                rect(cr, x, y, width, height);
                if let Some(bar) = &ext.data_bar {
                    let start = bar.axis_position;
                    let end = bar.value;
                    let tone = ink(
                        &m,
                        if start > end {
                            &bar.negative_color
                        } else {
                            &bar.positive_color
                        },
                        accent,
                    );
                    crate::styles::bar(
                        cr,
                        (
                            x + 3. + (width - 6.) * start.min(end),
                            y + 3.,
                            (width - 6.) * (start - end).abs(),
                            height - 6.,
                        ),
                        &tone,
                        bar.is_gradient,
                        start > end,
                    );
                }
                if print_lines.unwrap_or(ui.is_some_and(|u| u.gridlines.get())) {
                    color(cr, lines);
                    rect(cr, x + width - 1., y, 1., height);
                    rect(cr, x, y + height - 1., width, 1.);
                }
                edges(
                    cr,
                    &m,
                    &st.border,
                    (x, y, width, height),
                    if bg == paper {
                        fg
                    } else {
                        crate::styles::contrast(&bg)
                    },
                );
                if screen
                    && inrow
                    && col >= a.column
                    && col < a.column + a.width
                    && anchor != (row, col)
                {
                    cr.set_source_rgba(0., 0.72, 0.5, 0.14);
                    rect(cr, x, y, width, height)
                }
                if anchor == (r, c) {
                    selected = Some((x, y, width, height))
                }
                let filter = m
                    .settings(s)
                    .and_then(|d| d.filter.as_ref())
                    .filter(|f| r == f.block.top && f.block.contains(r, c));
                if screen
                    && width >= 24.
                    && (filter.is_some() || m.rule(s, r, c).is_some_and(records::Rule::is_list))
                {
                    let active = filter.is_some_and(|f| f.keep.contains_key(&c));
                    color(cr, if active { "#008460" } else { head });
                    rect(cr, x + width - 19., y + (height - 18.) / 2., 17., 18.);
                    color(cr, if active { "#ffffff" } else { accent });
                    print(
                        if active { "●" } else { "▾" },
                        x + width - 19.,
                        y,
                        17.,
                        height,
                        1,
                        "Sans",
                        13.,
                        true,
                        false,
                        false,
                        false,
                    );
                    width -= 20.;
                }
                let t = if screen && ui.is_some_and(|u| u.show_formulas.get()) {
                    m.get_model()
                        .get_cell_formula(s, r, c)
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| value(&m, s, r, c))
                } else {
                    value(&m, s, r, c)
                };
                if t.is_empty() || ext.data_bar.as_ref().is_some_and(|b| !b.show_value) {
                    continue;
                }
                let f = &st.font;
                let linked = m.get_model().effective_link(s, r, c).is_some();
                let mut fc = cell_text(&m, &f.color, &bg, paper, fg, dark);
                if !m.get_model().workbook.worksheets[s as usize]
                    .conditional_formatting
                    .is_empty()
                    && bg != paper
                    && m.get_model()
                        .get_style_for_cell(s, r, c)
                        .is_ok_and(|v| v.fill != st.fill)
                {
                    fc = crate::styles::contrast(&bg).into();
                }
                color(cr, &fc);
                let align = match st.alignment.as_ref().map(|a| &a.horizontal) {
                    Some(Align::Right) => 2,
                    Some(Align::Center) => 1,
                    Some(Align::Left) => 0,
                    _ => {
                        if matches!(
                            m.get_model().get_cell_value_by_index(s, r, c),
                            Ok(CellValue::Number(_))
                        ) {
                            2
                        } else {
                            0
                        }
                    }
                };
                print(
                    &t,
                    x,
                    y,
                    width,
                    height,
                    align,
                    &f.name,
                    (f.sz as f64 * 1.3 * z).clamp(7., 120.),
                    f.b,
                    f.i,
                    f.u || linked,
                    f.strike,
                );
            }
        }
        let Some(ui) = ui.filter(|_| screen) else {
            return;
        };
        for &(c, x, w) in &cols {
            let on = c >= a.column && c < a.column + a.width;
            color(cr, if on { sel } else { head });
            rect(cr, x, 0., w, Y);
            color(cr, if on { accent } else { fg });
            print(
                &col(c),
                x,
                0.,
                w,
                Y,
                1,
                "Sans",
                12.,
                on,
                false,
                false,
                false,
            );
            color(cr, lines);
            rect(cr, x + w - 1., 0., 1., Y)
        }
        color(cr, head);
        rect(cr, 0., 0., X, Y);
        color(cr, lines);
        rect(cr, X - 1., 0., 1., ui.grid.height() as f64);
        rect(cr, 0., Y - 1., ui.grid.width() as f64, 1.);
        color(cr, accent);
        cr.set_line_width(2.);
        if let Some((x, y, w, h)) = selected {
            cr.rectangle(x + 1., y + 1., w - 2., h - 2.);
            let _ = cr.stroke();
        }
        if let (Some(left), Some(right), Some(top), Some(bottom)) = (
            cols.iter().find(|v| v.0 == a.column),
            cols.iter().find(|v| v.0 == a.column + a.width - 1),
            rows.iter().find(|v| v.0 == a.row),
            rows.iter().find(|v| v.0 == a.row + a.height - 1),
        ) && a.height + a.width > 2
        {
            cr.rectangle(
                left.1 + 1.,
                top.1 + 1.,
                right.1 + right.2 - left.1 - 2.,
                bottom.1 + bottom.2 - top.1 - 2.,
            );
            let _ = cr.stroke();
        }
        color(cr, accent);
        if let Some((_, x, w)) = cols
            .iter()
            .find(|v| v.0 == m.get_frozen_columns_count(s).unwrap_or(0))
        {
            rect(cr, x + w - 1., 0., 1., ui.grid.height() as f64)
        }
        if let Some((_, y, h)) = rows
            .iter()
            .find(|v| v.0 == m.get_frozen_rows_count(s).unwrap_or(0))
        {
            rect(cr, 0., y + h - 1., ui.grid.width() as f64, 1.)
        }
        ui.guides(cr, &cols, &rows, accent);
        if let Some(d) = m.settings(s)
            && (!d.charts.is_empty() || !d.odf_shapes.is_empty())
        {
            let _ = cr.save();
            cr.rectangle(
                X,
                Y,
                ui.grid.width() as f64 - X,
                ui.grid.height() as f64 - Y,
            );
            cr.clip();
            let pos = |axis: &Axis, n| axis.iter().find(|p| p.0 == n).map(|v| v.1);
            for shape in &d.odf_shapes {
                let b = shape.cells;
                if let (Some(x), Some(y)) = (
                    anchor_position(z, &cols, b.left, 8192., &|c| {
                        m.get_column_width(s, c).unwrap_or(90.)
                    }),
                    anchor_position(z, &rows, b.top, 8192., &|r| {
                        if m.hidden.contains(&r) {
                            0.
                        } else {
                            m.get_row_height(s, r).unwrap_or(25.)
                        }
                    }),
                ) {
                    shape.paint(cr, x, y, pos(&cols, b.right), pos(&rows, b.bottom), z);
                }
            }
            for (i, mut x, mut y) in ui.chart_rects(&cols, &rows) {
                if let Gesture::Move { index, dx, dy, .. } = *ui.gesture.borrow()
                    && index == i
                {
                    x += dx;
                    y += dy
                }
                let ch = &d.charts[i];
                let _ = cr.save();
                cr.translate(x, y);
                cr.scale(z, z);
                charts::render(cr, ch, &ch.points(&m, s, true), dark);
                let _ = cr.restore();
            }
            let _ = cr.restore();
        }
    }
    pub fn wire(self: &Rc<Self>) {
        charts::follow_theme(&self.grid);
        let weak = Rc::downgrade(self);
        self.win.connect_close_request(move |_| {
            weak.upgrade()
                .map_or(glib::Propagation::Proceed, |u| u.closing())
        });
        let weak = Rc::downgrade(self);
        self.grid.set_draw_func(move |_, cr, _, _| {
            if let Some(u) = weak.upgrade() {
                u.draw(cr)
            }
        });
        for adj in [&self.h, &self.v] {
            let weak = Rc::downgrade(self);
            adj.connect_value_changed(move |_| {
                if let Some(u) = weak.upgrade() {
                    u.place_editor();
                    u.grid.queue_draw()
                }
            });
        }
        let weak = Rc::downgrade(self);
        self.name.connect_activate(move |v| {
            if let Some(u) = weak.upgrade() {
                if let Some(p) = parse(&v.text()) {
                    u.select(p, false)
                } else {
                    u.error("Referencia no válida")
                }
            }
        });
        let weak = Rc::downgrade(self);
        self.fx.connect_changed(move |v| {
            if let Some(u) = weak.upgrade()
                && u.reference.take().is_some()
            {
                u.grid.queue_draw()
            }
            if let Some(u) = weak.upgrade()
                && gtk::prelude::GtkWindowExt::focus(&u.win).is_some_and(|f| f.is_ancestor(v))
            {
                u.editing.set(true);
                u.caption()
            }
        });
        let weak = Rc::downgrade(self);
        self.fx.connect_activate(move |_| {
            if let Some(u) = weak.upgrade() {
                u.action("Aceptar")
            }
        });
        self.pointer();
        let weak = Rc::downgrade(self);
        self.inline.connect_activate(move |_| {
            if let Some(u) = weak.upgrade() {
                u.action("Aceptar")
            }
        });
        let scroll = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::BOTH_AXES | gtk::EventControllerScrollFlags::DISCRETE,
        );
        let weak = Rc::downgrade(self);
        scroll.connect_scroll(move |e, x, y| {
            if let Some(u) = weak.upgrade() {
                if x != 0.
                    || e.current_event_state()
                        .contains(gdk::ModifierType::SHIFT_MASK)
                {
                    u.h.set_value(u.h.value() + x + y)
                } else {
                    u.v.set_value(u.v.value() + y * 3.)
                }
            }
            glib::Propagation::Stop
        });
        self.grid.add_controller(scroll);
        let keys = gtk::EventControllerKey::new();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, k, _, mods| {
            let Some(u) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            u.key(k, mods)
        });
        self.grid.add_controller(keys);
        for e in [&self.fx, &self.name, &self.inline] {
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let weak = Rc::downgrade(self);
            keys.connect_key_pressed(move |controller, k, _, mods| {
                if let Some(u) = weak.upgrade() {
                    if matches!(k, gdk::Key::Return | gdk::Key::KP_Enter)
                        && mods.contains(gdk::ModifierType::CONTROL_MASK)
                        && !mods.intersects(
                            gdk::ModifierType::ALT_MASK
                                | gdk::ModifierType::SHIFT_MASK
                                | gdk::ModifierType::SUPER_MASK,
                        )
                        && controller.widget().is_some_and(|w| w != u.name)
                    {
                        u.fill_entry();
                        return glib::Propagation::Stop;
                    }
                    if k == gdk::Key::F4
                        && !mods.intersects(
                            gdk::ModifierType::CONTROL_MASK
                                | gdk::ModifierType::ALT_MASK
                                | gdk::ModifierType::SHIFT_MASK,
                        )
                        && let Some(entry) = controller.widget().and_downcast::<Entry>()
                        && entry != u.name
                        && commands::toggle_reference(&entry)
                    {
                        return glib::Propagation::Stop;
                    }
                    if k == gdk::Key::Escape {
                        u.action("Cancelar");
                        return glib::Propagation::Stop;
                    }
                    if k == gdk::Key::Tab
                        || (k == gdk::Key::Return && mods.contains(gdk::ModifierType::SHIFT_MASK))
                        || k == gdk::Key::ISO_Left_Tab
                        || mods.contains(gdk::ModifierType::CONTROL_MASK)
                            && matches!(k, gdk::Key::s | gdk::Key::S)
                    {
                        return u.key(k, mods);
                    }
                }
                glib::Propagation::Proceed
            });
            e.add_controller(keys);
        }
    }
    pub(crate) fn menu_pos(&self) -> (f64, f64) {
        let (cols, rows) = self.axes();
        let (r, c) = self.anchor.get();
        let pick = |a: Axis, n, origin| {
            a.iter()
                .find(|v| v.0 == n)
                .map_or(origin, |v| v.1 + v.2 / 2.)
        };
        (pick(cols, c, X + 10.), pick(rows, r, Y + 10.))
    }
    pub(crate) fn key(self: &Rc<Self>, k: gdk::Key, mods: gdk::ModifierType) -> glib::Propagation {
        use gdk::{Key as K, ModifierType as M};
        use glib::Propagation::*;
        let shift = mods.contains(M::SHIFT_MASK);
        let ctrl = mods.contains(M::CONTROL_MASK);
        if self.extra_key(k, mods) {
            return Stop;
        }
        if mods.intersects(M::ALT_MASK | M::SUPER_MASK | M::META_MASK) {
            return Proceed;
        }
        if ctrl {
            let a = match k.to_lower() {
                K::l if shift => "Filtro",
                K::p => "Imprimir",
                K::s if shift => "Guardar como",
                K::s => "Guardar",
                K::o => "Abrir",
                K::n => "Nuevo",
                K::z if shift => "Rehacer",
                K::z => "Deshacer",
                K::y => "Rehacer",
                K::c => "Copiar",
                K::x => "Cortar",
                K::v => "Pegar",
                K::b => "Negrita",
                K::i => "Cursiva",
                K::u => "Subrayado",
                K::g => "Ir a",
                K::a => "Seleccionar todo",
                K::f => "Buscar",
                K::Home => {
                    self.select((1, 1), shift);
                    return Stop;
                }
                K::End => {
                    let p = dim(&self.book.borrow(), self.sheet.get());
                    self.select(p, shift);
                    return Stop;
                }
                _ => return Proceed,
            };
            self.action(a);
            return Stop;
        }
        let (r, c) = self.end.get();
        let p = match k {
            K::Up => (r - 1, c),
            K::Down => (r + 1, c),
            K::Left => (r, c - 1),
            K::Right => (r, c + 1),
            K::Home => (r, 1),
            K::Page_Down | K::Page_Up => {
                let step = (self.axes().1.len() as i32 - 1).max(1);
                (
                    if k == K::Page_Down {
                        r + step
                    } else {
                        r - step
                    },
                    c,
                )
            }
            K::Return | K::KP_Enter => (r + if shift { -1 } else { 1 }, c),
            K::Tab => (r, c + 1),
            K::ISO_Left_Tab => (r, c - 1),
            K::Delete | K::BackSpace => {
                self.action("Borrar");
                return Stop;
            }
            K::F9 => {
                self.action("Recalcular");
                return Stop;
            }
            K::F2 => {
                self.edit(None);
                return Stop;
            }
            _ => {
                if let Some(ch) = k.to_unicode().filter(|c| !c.is_control())
                    && !mods.intersects(M::ALT_MASK | M::SUPER_MASK)
                {
                    self.edit(Some(&ch.to_string()));
                    return Stop;
                }
                return Proceed;
            }
        };
        self.select(
            p,
            shift && !matches!(k, K::Tab | K::ISO_Left_Tab | K::Return | K::KP_Enter),
        );
        Stop
    }
}

#[test]
fn automatic_text_on_filled_cells() {
    let m = empty();
    let tone = |font: &Color, bg: &str| cell_text(&m, font, bg, "#202225", "#e8eaec", true);
    assert_eq!(tone(&Color::None, "#F2F2F2"), "#172333");
    assert_eq!(tone(&Color::None, "#202225"), "#e8eaec");
    assert_eq!(tone(&Color::Theme(1, 0.), "#162333"), "#ffffff");
    assert_eq!(tone(&Color::Rgb("#CC0000".into()), "#F2F2F2"), "#CC0000");
}
