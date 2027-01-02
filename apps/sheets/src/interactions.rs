use super::*;

#[derive(Default)]
pub(crate) enum Gesture {
    #[default]
    Idle,
    Select,
    Move {
        index: usize,
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
    },
    Reference {
        start: Pos,
        end: Pos,
        before: String,
        after: String,
    },
    Fill(Option<Pos>),
    /// Drag across row or column headers to select more of them.
    Header {
        rows: bool,
    },
    /// Drag selected rows or columns by a header to a new place.
    Reorder {
        rows: bool,
        first: i32,
        count: i32,
        grab: i32,
        delta: i32,
    },
    Resize {
        column: i32,
        left: f64,
        width: f64,
        initial: f64,
    },
}

fn bounds(a: &Area) -> (Pos, Pos) {
    (
        (a.row, a.column),
        (a.row + a.height - 1, a.column + a.width - 1),
    )
}
fn order(a: Pos, b: Pos) -> (Pos, Pos) {
    ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
}
fn span(a: Pos, b: Pos) -> String {
    let ((r, c), (y, x)) = order(a, b);
    if a == b {
        addr(r, c)
    } else {
        format!("{}:{}", addr(r, c), addr(y, x))
    }
}
fn edge(axis: &Axis, n: i32) -> Option<(f64, f64)> {
    axis.iter().find(|v| v.0 == n).map(|v| (v.1, v.1 + v.2))
}
fn formula_parts(e: &Entry) -> Option<(String, String)> {
    let (a, b) = e.selection_bounds().unwrap_or((e.position(), e.position()));
    reference_slot(&e.text(), a.min(b), a.max(b))
}
// Check both selection boundaries. Doubled quotes close and immediately
// reopen the same quoted span, including apostrophes in sheet names.
fn inside_quotes(prefix: &str) -> bool {
    let mut quote = None;
    for ch in prefix.chars() {
        match quote {
            Some(delimiter) if ch == delimiter => quote = None,
            None if matches!(ch, '"' | '\'') => quote = Some(ch),
            _ => {}
        }
    }
    quote.is_some()
}

/// Splits a formula around the characters `a..b`, where a clicked reference
/// goes. The slot must sit between operators, with or without a selection.
/// A slot inside a reference, such as after "Hoja!" or in "$B$3", would join
/// the new address to the old text and make an invalid name.
fn reference_slot(t: &str, a: i32, b: i32) -> Option<(String, String)> {
    if !t.starts_with('=') {
        return None;
    }
    let left: String = t.chars().take(a as usize).collect();
    let right: String = t.chars().skip(b as usize).collect();
    let prev = left.trim_end().chars().last()?;
    let next = right.trim_start().chars().next();
    // The Spanish formula engine uses semicolons for arguments and commas
    // for decimals. Never split a number or a compound comparison.
    if inside_quotes(&left)
        || (a != b && inside_quotes(&t[..t.len() - right.len()]))
        || (a == b && matches!((prev, next), ('<', Some('=' | '>')) | ('>', Some('='))))
        || !"=+-*/^(;:&<>".contains(prev)
        || next.is_some_and(|c| !"+-*/^);:&<>=%".contains(c))
    {
        return None;
    }
    Some((left, right))
}
impl Ui {
    fn editor(&self) -> &Entry {
        if gtk::prelude::WidgetExt::is_visible(&self.inline)
            && !gtk::prelude::GtkWindowExt::focus(&self.win)
                .is_some_and(|w| w.is_ancestor(&self.fx))
        {
            &self.inline
        } else {
            &self.fx
        }
    }
    pub(crate) fn place_editor(&self) {
        if !gtk::prelude::WidgetExt::is_visible(&self.inline) {
            return;
        }
        let (cols, rows) = self.axes();
        let (r, c) = self.anchor.get();
        let (Some((x, right)), Some((y, bottom))) = (edge(&cols, c), edge(&rows, r)) else {
            self.fx.grab_focus_without_selecting();
            self.fx.set_position(self.inline.position());
            self.inline.set_visible(false);
            return;
        };
        self.inline.set_margin_start(x as i32);
        self.inline.set_margin_top(y as i32);
        let w = (right - x)
            .max(24.)
            .min((self.grid.width() as f64 - x).max(24.));
        self.inline.set_size_request(w as i32, (bottom - y) as i32);
    }
    fn corner(&self, cols: &Axis, rows: &Axis) -> Option<(f64, f64)> {
        if self.editing.get() {
            return None;
        }
        let (r, c) = bounds(&self.area()).1;
        if self
            .book
            .borrow()
            .get_merged_cells(self.sheet.get())
            .ok()?
            .iter()
            .any(|g| r >= g.row && r <= g.last_row() && c >= g.column && c <= g.last_column())
        {
            return None;
        }
        Some((edge(cols, c)?.1, edge(rows, r)?.1))
    }
    pub(super) fn guides(&self, cr: &Context, cols: &Axis, rows: &Axis, accent: &str) {
        let gesture = self.gesture.borrow();
        if let Gesture::Resize { left, width, .. } = *gesture {
            color(cr, accent);
            rect(cr, left + width - 1., 0., 2., self.grid.height() as f64);
            return;
        }
        if let Gesture::Reorder {
            rows: vertical,
            first,
            count,
            delta,
            ..
        } = *gesture
        {
            // Show the line where the group will land.
            let (axis, n, after) = match (vertical, delta > 0) {
                (true, true) => (rows, first + count - 1 + delta, true),
                (true, false) => (rows, first + delta, false),
                (false, true) => (cols, first + count - 1 + delta, true),
                (false, false) => (cols, first + delta, false),
            };
            if delta != 0
                && let Some((a, b)) = edge(axis, n)
            {
                let at = if after { b } else { a } - 1.5;
                color(cr, accent);
                if vertical {
                    rect(cr, 0., at, self.grid.width() as f64, 3.)
                } else {
                    rect(cr, at, 0., 3., self.grid.height() as f64)
                }
            }
            return;
        }
        if let Some((x, y)) = self.corner(cols, rows) {
            color(cr, "#ffffff");
            rect(cr, x - 5., y - 5., 10., 10.);
            color(cr, accent);
            rect(cr, x - 4., y - 4., 8., 8.);
        }
        let ((r, c), (y, x)) = match *gesture {
            Gesture::Reference { start, end, .. } => order(start, end),
            Gesture::Idle if self.editing.get() => match self.reference.get() {
                Some(pair) => pair,
                None => return,
            },
            Gesture::Fill(Some(p)) => {
                let (lo, hi) = bounds(&self.area());
                (order(lo, p).0, order(hi, p).1)
            }
            _ => return,
        };
        if let (Some((l, _)), Some((_, right)), Some((t, _)), Some((_, bottom))) =
            (edge(cols, c), edge(cols, x), edge(rows, r), edge(rows, y))
        {
            cr.set_source_rgba(0.19, 0.54, 1., 0.14);
            rect(cr, l, t, right - l, bottom - t);
            color(cr, "#459afa");
            cr.set_dash(&[5., 3.], 0.);
            cr.rectangle(l + 1., t + 1., right - l - 2., bottom - t - 2.);
            let _ = cr.stroke();
        }
    }
    fn grip(&self, x: f64, y: f64) -> Gesture {
        let (cols, rows) = self.axes();
        if y < Y {
            if let Some(&(column, left, width)) =
                cols.iter().find(|(_, l, w)| (x - l - w).abs() <= 5.)
            {
                return Gesture::Resize {
                    column,
                    left,
                    width,
                    initial: width,
                };
            }
        } else if self
            .corner(&cols, &rows)
            .is_some_and(|(a, b)| (x - a).abs() <= 6. && (y - b).abs() <= 6.)
        {
            return Gesture::Fill(None);
        }
        Gesture::Idle
    }
    /// The selected rows or columns as (first, count), if the selection covers
    /// whole rows or columns of the used area, as a header click makes it.
    fn header_group(&self, rows: bool) -> Option<(i32, i32)> {
        let a = self.area();
        let (h, w) = dim(&self.book.borrow(), a.sheet);
        if rows {
            (a.column == 1 && a.width >= w).then_some((a.row, a.height))
        } else {
            (a.row == 1 && a.height >= h).then_some((a.column, a.width))
        }
    }
    /// A move gesture if (x, y) is on the header of a selected row or column.
    fn reorder_at(&self, x: f64, y: f64) -> Option<Gesture> {
        let (r, c) = self.hit(x, y);
        if (r == 0) == (c == 0) || self.editing.get() {
            return None;
        }
        let rows = c == 0;
        let grab = if rows { r } else { c };
        let (first, count) = self.header_group(rows)?;
        (first..first + count)
            .contains(&grab)
            .then_some(Gesture::Reorder {
                rows,
                first,
                count,
                grab,
                delta: 0,
            })
    }
    /// Selects whole rows or columns `a..=b` of the used area.
    fn select_headers(&self, rows: bool, a: i32, b: i32) {
        let (h, w) = dim(&self.book.borrow(), self.sheet.get());
        if rows {
            self.select((a, 1), false);
            self.select((b, w), true)
        } else {
            self.select((1, a), false);
            self.select((h, b), true)
        }
    }
    pub(crate) fn press(self: &Rc<Self>, x: f64, y: f64, n: i32, extend: bool) {
        self.gesture.take();
        if let Some((index, left, top)) = self.chart_at(x, y) {
            if !self.commit() {
                return;
            }
            self.grid.grab_focus();
            if n == 2 {
                self.chart_dialog(Some(index))
            } else {
                self.gesture.replace(Gesture::Move {
                    index,
                    x: left,
                    y: top,
                    dx: 0.,
                    dy: 0.,
                });
                self.error("Doble clic para editar · Arrastra para mover");
            }
            return;
        }
        if self.menu_hit(x, y) {
            return;
        }
        let grip = self.grip(x, y);
        if !matches!(grip, Gesture::Idle) {
            if self.commit() {
                self.gesture.replace(grip);
            }
            return;
        }
        let (mut r, mut c) = self.hit(x, y);
        if r == 0 || c == 0 {
            if !extend && let Some(g) = self.reorder_at(x, y) {
                if self.commit() {
                    self.gesture.replace(g);
                    self.grid.set_cursor_from_name(Some("grabbing"));
                }
                return;
            }
            let (rows, cols) = dim(&self.book.borrow(), self.sheet.get());
            self.select((r.max(1), c.max(1)), false);
            self.select(
                (if r == 0 { rows } else { r }, if c == 0 { cols } else { c }),
                true,
            );
            if (r == 0) != (c == 0) {
                self.gesture.replace(Gesture::Header { rows: c == 0 });
            }
            return;
        }
        if let Some(g) = self
            .book
            .borrow()
            .get_merged_cells(self.sheet.get())
            .unwrap_or_default()
            .iter()
            .find(|g| r >= g.row && r <= g.last_row() && c >= g.column && c <= g.last_column())
        {
            (r, c) = (g.row, g.column)
        }
        if self.editing.get()
            && let Some((before, after)) = formula_parts(self.editor())
        {
            self.gesture.replace(Gesture::Reference {
                start: (r, c),
                end: (r, c),
                before,
                after,
            });
            self.motion(x, y, 0., 0.);
            return;
        }
        self.select((r, c), extend);
        if n == 2 {
            self.edit(None)
        } else {
            self.gesture.replace(Gesture::Select);
        }
    }
    pub(crate) fn motion(&self, x: f64, y: f64, dx: f64, dy: f64) {
        let p = self.hit(x, y);
        let mut g = self.gesture.borrow_mut();
        match &mut *g {
            Gesture::Move { dx: a, dy: b, .. } => {
                *a = dx;
                *b = dy;
            }
            Gesture::Resize { initial, width, .. } => {
                let z = self.zoom.get();
                *width = ((*initial + dx) / z).round().clamp(16., 1000.) * z;
                self.error(&format!("{}   {:.0} px", tr("Ancho"), *width / z))
            }
            Gesture::Header { rows } => {
                let k = if *rows { p.0 } else { p.1 };
                let (h, w) = dim(&self.book.borrow(), self.sheet.get());
                let end = if *rows { (k, w) } else { (h, k) };
                if k == 0 || end == self.end.get() {
                    return;
                }
                self.end.set(end);
                self.refresh()
            }
            Gesture::Reorder {
                rows,
                first,
                count,
                grab,
                delta,
            } => {
                let k = if *rows { p.0 } else { p.1 };
                let limit = if *rows { ROWS } else { COLS };
                let d = (k - *grab).clamp(1 - *first, limit - (*first + *count - 1));
                if k == 0 || d == *delta {
                    return;
                }
                *delta = d;
                let (a, b) = (*first + d, *first + *count - 1 + d);
                let name = |v: i32| if *rows { v.to_string() } else { col(v) };
                let target = if a == b {
                    name(a)
                } else {
                    format!("{}:{}", name(a), name(b))
                };
                self.error(&format!("{}   {target}", tr("Mover a")))
            }
            _ if p.0 == 0 || p.1 == 0 => return,
            Gesture::Reference {
                start,
                end,
                before,
                after,
            } => {
                *end = p;
                let range = span(*start, p);
                let editor = self.editor();
                editor.set_text(&format!("{before}{range}{after}"));
                editor.set_position((before.chars().count() + range.len()) as i32);
                self.reference.set(Some(order(*start, p)));
                self.error(&format!("{}   {range}", tr("Referencia")))
            }
            Gesture::Fill(target) => {
                let (lo, hi) = bounds(&self.area());
                let vertical = p.0 < lo.0 || p.0 > hi.0;
                let horizontal = p.1 < lo.1 || p.1 > hi.1;
                *target = if dx.abs().max(dy.abs()) < 5. {
                    None
                } else if vertical && (!horizontal || dy.abs() >= dx.abs()) {
                    Some((p.0, hi.1))
                } else if horizontal {
                    Some((hi.0, p.1))
                } else {
                    None
                };
                if let Some(q) = *target {
                    self.error(&format!(
                        "{}   {}", tr("Rellenar"),
                        span(order(lo, q).0, order(hi, q).1)
                    ))
                }
            }
            Gesture::Select if p != self.end.get() => {
                self.end.set(p);
                self.refresh()
            }
            _ => return,
        }
        self.grid.queue_draw()
    }
    pub(crate) fn finish_drag(&self, dx: f64, dy: f64) {
        // The pointer may have moved since GTK's last drag-update.
        if let Gesture::Move { dx: x, dy: y, .. } = &mut *self.gesture.borrow_mut() {
            *x = dx;
            *y = dy;
        }
        self.finish();
    }
    pub(crate) fn finish(&self) {
        match self.gesture.take() {
            Gesture::Move {
                index,
                x,
                y,
                dx,
                dy,
            } if dx.abs() + dy.abs() > 4. => {
                let pos = self.hit((x + dx).max(X + 1.), (y + dy).max(Y + 1.));
                let sheet = self.sheet.get();
                let mut book = self.book.borrow_mut();
                if pos.0 > 0 && pos.1 > 0
                    && let Some(chart) = book.settings(sheet).and_then(|s| s.charts.get(index))
                    && chart.anchor != pos
                {
                    book.settings_mut(sheet).charts[index].anchor = pos;
                    drop(book);
                    self.changed(0)
                }
            }
            Gesture::Resize {
                column,
                width,
                initial,
                ..
            } => {
                if (initial - width).abs() < 0.5 {
                    self.error("Listo");
                    self.grid.queue_draw();
                    return;
                }
                let w = width / self.zoom.get();
                self.change(|m, a| m.set_columns_width(a.sheet, column, column, w))
            }
            Gesture::Fill(Some(p)) => self.change(|m, a| {
                let (lo, hi) = bounds(a);
                let (r, c) = order(lo, p).0;
                let (last, right) = order(hi, p).1;
                check(&area(a.sheet, r, c, last - r + 1, right - c + 1))?;
                if p.0 != hi.0 {
                    m.auto_fill_rows(a, p.0)?
                } else {
                    m.auto_fill_columns(a, p.1)?
                }
                self.anchor.set((r, c));
                self.end.set((last, right));
                Ok(())
            }),
            Gesture::Reorder {
                rows,
                first,
                count,
                grab,
                delta,
            } => {
                self.grid.set_cursor_from_name(None);
                if delta == 0 {
                    // A click without a drag selects only the clicked header.
                    self.select_headers(rows, grab, grab);
                    return;
                }
                let s = self.sheet.get();
                let mut m = self.book.borrow_mut();
                match m.move_span(s, rows, first, count, delta) {
                    Ok(()) => {
                        m.record(1);
                        drop(m);
                        self.modified();
                        self.select_headers(rows, first + delta, first + delta + count - 1);
                        self.error("Listo")
                    }
                    Err(e) => {
                        drop(m);
                        self.refresh();
                        self.error(&e)
                    }
                }
            }
            Gesture::Reference { .. } | Gesture::Fill(None) => self.error("Listo"),
            _ => {}
        }
        self.grid.queue_draw()
    }
    pub(super) fn pointer(self: &Rc<Self>) {
        let click = gtk::GestureClick::new();
        click.set_button(0);
        let weak = Rc::downgrade(self);
        click.connect_pressed(move |g, n, x, y| {
            let Some(u) = weak.upgrade() else { return };
            if g.current_button() == 3 {
                if let Some((i, _, _)) = u.chart_at(x, y) {
                    u.chart_dialog(Some(i));
                    return;
                }
                if !u.commit() {
                    return;
                }
                let (r, c) = u.hit(x, y);
                if r == 0 || c == 0 {
                    let (h, w) = dim(&u.book.borrow(), u.sheet.get());
                    u.select((r.max(1), c.max(1)), false);
                    u.select(
                        (if r == 0 { h } else { r }, if c == 0 { w } else { c }),
                        true,
                    );
                    u.context(x, y);
                    return;
                }
                let a = u.area();
                if r < a.row || r >= a.row + a.height || c < a.column || c >= a.column + a.width {
                    u.select((r, c), false)
                }
                u.context(x, y)
            } else if g.current_button() == 1 {
                let (r, c) = u.hit(x, y);
                if r > 0
                    && c > 0
                    && g.current_event_state()
                        .contains(gdk::ModifierType::CONTROL_MASK)
                    && u.follow(r, c)
                {
                    return;
                }
                u.press(
                    x,
                    y,
                    n,
                    g.current_event_state()
                        .contains(gdk::ModifierType::SHIFT_MASK),
                )
            }
        });
        self.grid.add_controller(click);
        let drag = gtk::GestureDrag::new();
        let weak = Rc::downgrade(self);
        drag.connect_drag_update(move |d, dx, dy| {
            if let Some(u) = weak.upgrade()
                && let Some((x, y)) = d.start_point()
            {
                u.motion(x + dx, y + dy, dx, dy)
            }
        });
        let weak = Rc::downgrade(self);
        drag.connect_drag_end(move |_, dx, dy| {
            if let Some(u) = weak.upgrade() {
                u.finish_drag(dx, dy)
            }
        });
        self.grid.add_controller(drag);
        let hover = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(self);
        hover.connect_motion(move |_, x, y| {
            if let Some(u) = weak.upgrade()
                && matches!(*u.gesture.borrow(), Gesture::Idle)
            {
                if u.chart_at(x, y).is_some() {
                    u.grid.set_cursor_from_name(Some("move"));
                    return;
                }
                u.grid.set_cursor_from_name(match u.grip(x, y) {
                    Gesture::Resize { .. } => Some("col-resize"),
                    Gesture::Fill(_) => Some("crosshair"),
                    _ if u.reorder_at(x, y).is_some() => Some("grab"),
                    _ => None,
                });
            }
        });
        self.grid.add_controller(hover)
    }
}

#[test]
#[ignore = "Necesita una pantalla GTK aislada"]
fn header_drag_selects_and_moves() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsHeaderDragTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let mut m = empty();
    for (c, v) in ["a", "b", "c", "d"].iter().enumerate() {
        m.set_user_input(0, 1, c as i32 + 1, v).unwrap();
        m.set_user_input(0, 2, c as i32 + 1, &(c + 1).to_string())
            .unwrap();
    }
    let u = build(&app, m, None);
    let settle = || {
        for _ in 0..24 {
            let ctx = glib::MainContext::default();
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    settle();
    let (cols, rows) = u.axes();
    let x = |c: i32| {
        cols.iter()
            .find(|v| v.0 == c)
            .map(|v| v.1 + v.2 / 2.)
            .unwrap()
    };
    let y = |r: i32| {
        rows.iter()
            .find(|v| v.0 == r)
            .map(|v| v.1 + v.2 / 2.)
            .unwrap()
    };
    let head = Y / 2.;
    // Drag across the headers of B and C to select both columns.
    u.press(x(2), head, 1, false);
    u.motion(x(3), head, x(3) - x(2), 0.);
    u.finish();
    let a = u.area();
    assert_eq!((a.column, a.width, a.row, a.height), (2, 2, 1, 2));
    // Drag the selected group by the C header one column to the right.
    u.press(x(3), head, 1, false);
    assert!(matches!(*u.gesture.borrow(), Gesture::Reorder { .. }));
    u.motion(x(4), head, x(4) - x(3), 0.);
    u.finish();
    settle();
    let text = |r, c| value(&u.book.borrow(), 0, r, c);
    assert_eq!([1, 2, 3, 4].map(|c| text(1, c)), ["a", "d", "b", "c"]);
    let a = u.area();
    assert_eq!((a.column, a.width), (3, 2));
    // Undo puts the columns back.
    u.book.borrow_mut().travel(true).unwrap();
    assert_eq!([1, 2, 3, 4].map(|c| text(1, c)), ["a", "b", "c", "d"]);
    // A click on a selected header without a drag selects only that header.
    u.press(x(1), head, 1, false);
    u.finish();
    u.press(x(1), head, 1, false);
    u.finish();
    assert_eq!(u.area().width, 1);
    // Rows move the same way, by the row header.
    let left = X / 2.;
    u.press(left, y(2), 1, false);
    u.finish();
    u.press(left, y(2), 1, false);
    u.motion(left, y(1), 0., y(1) - y(2));
    u.finish();
    assert_eq!(text(1, 1), "1");
    assert_eq!(text(2, 1), "a");
    u.allow_close.set(true);
    u.page.close();
}

#[test]
fn clicks_respect_formula_tokens() {
    for (formula, start, end) in [
        ("='Plan-A-B'!$B$3", 7, 8),
        ("='O''Neil-A-B'!B3", 10, 11),
        ("='Plan-A-B'!B3", 1, 8),
        ("=A1<=B1", 4, 4),
        ("=A1>=B1", 4, 4),
        ("=A1<>B1", 4, 4),
        ("=1,25+3", 3, 5),
        ("=1,25+3", 1, 2),
    ] {
        assert_eq!(reference_slot(formula, start, end), None, "{formula}");
    }
    assert!(reference_slot("=A1<=", 5, 5).is_some());
    assert!(reference_slot("=SUMA(1,25;)", 11, 11).is_some());
    assert!(reference_slot("='Plan-A-B'!B3", 1, 14).is_some());
}

#[test]
fn clicked_reference_needs_a_slot_between_operators() {
    let t = "=600*Parameters!$B$3";
    let n = t.chars().count() as i32;
    // Selecting only part of a reference must not splice the click into it.
    assert_eq!(reference_slot(t, 15, n), None);
    assert_eq!(reference_slot(t, 16, n), None);
    assert_eq!(reference_slot(t, 17, 19), None);
    assert_eq!(reference_slot(t, 5, 15), None);
    // A caret in or next to a name also keeps the formula.
    assert_eq!(reference_slot(t, 10, 10), None);
    assert_eq!(reference_slot(t, 5, 5), None);
    // A whole selected reference, or a caret after an operator, takes the click.
    assert_eq!(
        reference_slot(t, 5, n),
        Some(("=600*".into(), String::new()))
    );
    assert_eq!(
        reference_slot("=SUMA(", 6, 6),
        Some(("=SUMA(".into(), String::new()))
    );
    assert_eq!(
        reference_slot("=SUMA()", 6, 6),
        Some(("=SUMA(".into(), ")".into()))
    );
    assert_eq!(
        reference_slot("=A1+B1*2", 4, 6),
        Some(("=A1+".into(), "*2".into()))
    );
    assert_eq!(reference_slot("=\"a+", 4, 4), None);
    assert_eq!(reference_slot("600*", 4, 4), None);
}

#[test]
#[ignore = "Necesita una pantalla GTK aislada"]
fn click_keeps_partly_selected_reference() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsPointModeTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let mut m = empty();
    m.rename_sheet(0, "Items").unwrap();
    m.new_sheet().unwrap();
    m.rename_sheet(1, "Parameters").unwrap();
    m.set_user_input(1, 3, 2, "2").unwrap();
    m.set_user_input(0, 9, 2, "=600*Parameters!$B$3").unwrap();
    m.set_selected_sheet(0).unwrap();
    let u = build(&app, m, None);
    let settle = || {
        for _ in 0..24 {
            let ctx = glib::MainContext::default();
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    settle();
    u.select((9, 2), false);
    u.edit(None);
    settle();
    let t = u.inline.text().to_string();
    assert_eq!(t, "=600*Parameters!$B$3");
    let n = t.chars().count() as i32;
    // Select "!$B$3", then click E15 as if to leave the cell.
    u.inline.select_region(15, n);
    let (cols, rows) = u.axes();
    let x = cols
        .iter()
        .find(|v| v.0 == 5)
        .map(|v| v.1 + v.2 / 2.)
        .unwrap();
    let y = rows
        .iter()
        .find(|v| v.0 == 15)
        .map(|v| v.1 + v.2 / 2.)
        .unwrap();
    u.press(x, y, 1, false);
    u.finish();
    settle();
    if u.editing.get() {
        assert_eq!(u.inline.text(), "=600*Parameters!$B$3");
        u.action("Aceptar");
        settle();
    }
    let formula = u
        .book
        .borrow()
        .get_model()
        .get_cell_formula(0, 9, 2)
        .unwrap();
    assert_eq!(formula.as_deref(), Some("=600*Parameters!$B$3"));
    assert_eq!(value(&u.book.borrow(), 0, 9, 2), "1200");
    u.allow_close.set(true);
    u.page.close();
}
