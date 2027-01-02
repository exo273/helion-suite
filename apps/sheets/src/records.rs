use super::*;
use ironcalc::base::{UserModel, expressions::types::CellReferenceIndex};
use std::sync::Arc;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    ops::{Deref, DerefMut},
};
#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    List(Vec<String>),
    Range(u32, Block),
    Between(bool, f64, f64),
}
impl Rule {
    pub fn is_list(&self) -> bool {
        matches!(self, Self::List(_) | Self::Range(..))
    }
    pub fn options(&self, m: &Book) -> Vec<String> {
        match self {
            Self::List(v) => v.clone(),
            Self::Between(..) => vec![],
            Self::Range(id, b) => {
                let Some(i) = m
                    .get_model()
                    .workbook
                    .worksheets
                    .iter()
                    .position(|w| w.sheet_id == *id)
                else {
                    return vec![];
                };
                let mut seen = BTreeSet::new();
                let mut items = Vec::new();
                let (h, w) = dim(m, i as u32);
                for r in b.top..=b.bottom.min(h) {
                    for c in b.left..=b.right.min(w) {
                        let item = value(m, i as u32, r, c);
                        if !item.trim().is_empty() && seen.insert(item.to_lowercase()) {
                            items.push(item)
                        }
                    }
                }
                items
            }
        }
    }
    pub fn accepts(&self, m: &Book, text: &str) -> bool {
        if text.is_empty() {
            return true;
        }
        match self {
            Rule::Range(..) => self
                .options(m)
                .iter()
                .any(|s| s.to_lowercase() == text.to_lowercase()),
            Rule::List(v) => v.iter().any(|s| s.to_lowercase() == text.to_lowercase()),
            Rule::Between(whole, lo, hi) => text
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .is_ok_and(|n| n >= *lo && n <= *hi && (!whole || n.fract() == 0.)),
        }
    }
    pub fn message(&self) -> String {
        match self {
            Rule::List(_) | Rule::Range(..) => tr("Elige un valor de la lista").into(),
            Rule::Between(whole, a, b) => format!(
                "{} {a} {} {b}",
                if *whole { tr("Escribe un entero entre") } else { tr("Escribe un número entre") }, tr("y")
            ),
        }
    }
}
/// Where index `v` goes when `count` rows or columns from `first` move by `delta`.
/// The moved group shifts by `delta`. The rows or columns that it passes
/// shift by `count` in the other direction. All others stay.
pub(crate) fn moved(v: i32, first: i32, count: i32, delta: i32) -> i32 {
    let last = first + count - 1;
    if (first..=last).contains(&v) {
        v + delta
    } else if delta > 0 && v > last && v <= last + delta {
        v - count
    } else if delta < 0 && v >= first + delta && v < first {
        v + count
    } else {
        v
    }
}
/// The interval `lo..=hi` after a move, as sorted and merged intervals.
/// Inside each piece the move is a plain shift, so the result is exact.
fn moved_pieces(lo: i32, hi: i32, first: i32, count: i32, delta: i32) -> Vec<(i32, i32)> {
    let last = first + count - 1;
    let (passed, from, to) = if delta > 0 {
        ((last + 1, last + delta), first, last + delta)
    } else {
        ((first + delta, first - 1), first + delta, last)
    };
    let mut out: Vec<(i32, i32)> = [
        (i32::MIN, from - 1),
        (first, last),
        passed,
        (to + 1, i32::MAX),
    ]
    .into_iter()
    .filter_map(|(a, b)| {
        let (a, b) = (a.max(lo), b.min(hi));
        (a <= b).then(|| (moved(a, first, count, delta), moved(b, first, count, delta)))
    })
    .collect();
    out.sort_unstable();
    let mut merged: Vec<(i32, i32)> = Vec::with_capacity(out.len());
    for (a, b) in out {
        match merged.last_mut() {
            Some(prev) if a <= prev.1 + 1 => prev.1 = prev.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
}
impl Block {
    fn adjust(&mut self, rows: bool, insert: bool, at: i32, n: i32, limit: i32) -> bool {
        let (lo, hi) = if rows {
            (&mut self.top, &mut self.bottom)
        } else {
            (&mut self.left, &mut self.right)
        };
        if insert {
            if *lo >= at {
                *lo += n
            }
            if *hi >= at {
                *hi = (*hi + n).min(limit)
            }
        } else {
            if *lo >= at {
                *lo = (*lo - n).max(at)
            }
            if *hi >= at {
                *hi = (*hi - n).max(at - 1)
            }
        }
        *lo <= *hi
    }

    fn with(self, rows: bool, (lo, hi): (i32, i32)) -> Self {
        if rows {
            Self {
                top: lo,
                bottom: hi,
                ..self
            }
        } else {
            Self {
                left: lo,
                right: hi,
                ..self
            }
        }
    }
    /// The exact cells of this block after a move. A block can split in parts.
    fn split_move(self, rows: bool, first: i32, count: i32, delta: i32) -> Vec<Self> {
        let (lo, hi) = if rows {
            (self.top, self.bottom)
        } else {
            (self.left, self.right)
        };
        moved_pieces(lo, hi, first, count, delta)
            .into_iter()
            .map(|v| self.with(rows, v))
            .collect()
    }
    /// The smallest block that holds all the cells of this block after a move.
    fn hull_move(&mut self, rows: bool, first: i32, count: i32, delta: i32) {
        let parts = self.split_move(rows, first, count, delta);
        let (lo, hi) = if rows {
            (parts[0].top, parts[parts.len() - 1].bottom)
        } else {
            (parts[0].left, parts[parts.len() - 1].right)
        };
        *self = self.with(rows, (lo, hi));
    }
    pub fn from(a: &Area) -> Self {
        Self {
            top: a.row,
            left: a.column,
            bottom: a.row + a.height - 1,
            right: a.column + a.width - 1,
        }
    }
    pub fn contains(self, r: i32, c: i32) -> bool {
        r >= self.top && r <= self.bottom && c >= self.left && c <= self.right
    }
    pub fn range(self, s: u32) -> Area {
        area(
            s,
            self.top,
            self.left,
            self.bottom - self.top + 1,
            self.right - self.left + 1,
        )
    }
    fn outside(self, b: Self) -> Vec<Self> {
        let top = self.top.max(b.top);
        let bottom = self.bottom.min(b.bottom);
        let left = self.left.max(b.left);
        let right = self.right.min(b.right);
        if top > bottom || left > right {
            return vec![self];
        }
        [
            Self {
                bottom: top - 1,
                ..self
            },
            Self {
                top: bottom + 1,
                ..self
            },
            Self {
                top,
                bottom,
                right: left - 1,
                ..self
            },
            Self {
                top,
                bottom,
                left: right + 1,
                ..self
            },
        ]
        .into_iter()
        .filter(|v| v.top <= v.bottom && v.left <= v.right)
        .collect()
    }
}
#[derive(Clone)]
pub struct Filter {
    pub block: Block,
    pub keep: BTreeMap<i32, BTreeSet<String>>,
}
#[derive(Default, Clone)]
pub struct Settings {
    // Preserve OOXML protection flags and password metadata per worksheet.
    pub(crate) xlsx_protection: Option<Vec<(String, String)>>,
    pub(crate) odf_shapes: Vec<crate::ods::shapes::Shape>,
    pub(crate) odf_charts: Vec<crate::ods::graphs::SheetChart>,
    pub(crate) odf_filtered: Vec<Block>,
    pub(crate) odf_extra: BTreeMap<(i32, i32), crate::ods::CellExtra>,
    pub(crate) odf_visible_notes: Vec<(Block, crate::ods::notes::Note)>,
    pub(crate) odf_native_bars: bool,
    pub(crate) odf_skip_print: bool,
    pub(crate) odf_heights: Vec<(Block, f64)>,
    pub(crate) odf_page: Option<crate::ods::print::Page>,
    pub pivot: Option<crate::pivot::Spec>,
    pub charts: Vec<crate::charts::Chart>,
    pub rules: Vec<(Block, Rule)>,
    pub filter: Option<Filter>,
}
impl Settings {
    fn detach_pivot(&mut self) {
        self.pivot = None;
        for chart in &mut self.charts {
            chart.pivot = None;
        }
    }
}
type Meta = Arc<BTreeMap<u32, Settings>>;
struct Step {
    us_numbers: bool,
    ops: usize,
    meta: Meta,
}
pub struct Book {
    pub(crate) ods_font: Option<crate::ods::DefaultFont>,
    pub number_warning: Option<String>,
    pub pivot_warning: Option<String>,
    pub compatibility: Vec<&'static str>,
    pub macros: Option<crate::macros::Project>,
    inner: UserModel<'static>,
    meta: Meta,
    previous: Meta,
    previous_us_numbers: bool,
    undo_stack: Vec<Step>,
    redo_stack: Vec<Step>,
    pub hidden: BTreeSet<i32>,
}
impl Deref for Book {
    type Target = UserModel<'static>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl DerefMut for Book {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl Book {
    pub fn new(inner: UserModel<'static>) -> Self {
        let meta = Meta::default();
        Self {
            inner,
            compatibility: Vec::new(),
            ods_font: None,
            number_warning: None,
            pivot_warning: None,
            macros: None,
            previous: meta.clone(),
            previous_us_numbers: false,
            meta,
            undo_stack: vec![],
            redo_stack: vec![],
            hidden: Default::default(),
        }
    }
    // Copy cells once on the GTK thread. Rebuild formula state and compress off-thread.
    pub fn snapshot(&self) -> impl FnOnce() -> Res<Vec<u8>> + Send + 'static {
        let workbook = self.get_model().workbook.clone();
        let phonetics = self.get_model().phonetics.clone();
        let meta = self.meta.clone();
        let us = self.us_text_numbers();
        move || {
            let mut copy = Book::new(UserModel::from_model(ironcalc::base::Model::from_workbook(
                workbook, "es",
            )?));
            copy.meta = meta;
            if !phonetics.is_empty() {
                copy.set_phonetics(phonetics);
            }
            if us {
                copy.set_us_text_numbers(true)
            } else {
                copy.evaluate()
            }
            copy.refilter();
            encode(&copy)
        }
    }
    pub fn forget(&mut self, id: u32) {
        let meta = Arc::make_mut(&mut self.meta);
        meta.remove(&id);
        for d in meta.values_mut() {
            d.rules
                .retain(|(_, rule)| !matches!(rule,Rule::Range(source,_) if *source==id));
            if d.pivot.as_ref().is_some_and(|p| p.source == id) {
                d.detach_pivot()
            }
        }
    }
    pub fn id(&self, s: u32) -> u32 {
        self.get_model().workbook.worksheets[s as usize].sheet_id
    }
    pub fn get_row_height(&self, s: u32, row: i32) -> Res<f64> {
        if let Some(settings) = self.settings(s) {
            let ranges = &settings.odf_heights;
            let i = ranges.partition_point(|(b, _)| b.bottom < row);
            if let Some((b, height)) = ranges.get(i)
                && row >= b.top
                && !self.get_model().workbook.worksheets[s as usize]
                    .rows
                    .iter()
                    .any(|r| r.r == row)
            {
                return Ok(*height * ironcalc::base::ROW_HEIGHT_FACTOR);
            }
        }
        self.get_model().get_row_height(s, row)
    }
    pub fn settings(&self, s: u32) -> Option<&Settings> {
        self.meta.get(
            &self
                .get_model()
                .workbook
                .worksheets
                .get(s as usize)?
                .sheet_id,
        )
    }
    pub fn settings_mut(&mut self, s: u32) -> &mut Settings {
        let id = self.id(s);
        Arc::make_mut(&mut self.meta).entry(id).or_default()
    }
    // Validate the whole destination before starting an undoable fill.
    fn check_fill(&self, src: &Area, to: i32, vertical: bool) -> Res<()> {
        let s = src.sheet;
        if self.settings(s).is_none_or(|d| d.rules.is_empty()) {
            return Ok(());
        }
        let b = Block::from(src);
        let (r1, r2, c1, c2) = if vertical {
            (b.top.min(to), b.bottom.max(to), b.left, b.right)
        } else {
            (b.top, b.bottom, b.left.min(to), b.right.max(to))
        };
        check(&area(s, r1, c1, r2 - r1 + 1, c2 - c1 + 1))?;
        for r in r1..=r2 {
            for c in c1..=c2 {
                if !b.contains(r, c) && self.rule(s, r, c).is_some() {
                    let source = self.get_cell_content(
                        s,
                        b.top + (r - b.top).rem_euclid(src.height),
                        b.left + (c - b.left).rem_euclid(src.width),
                    )?;
                    self.validate(s, r, c, &source)?;
                }
            }
        }
        Ok(())
    }
    pub fn auto_fill_rows(&mut self, src: &Area, to: i32) -> Res<()> {
        self.check_fill(src, to, true)?;
        self.inner.auto_fill_rows(src, to)
    }
    pub fn auto_fill_columns(&mut self, src: &Area, to: i32) -> Res<()> {
        self.check_fill(src, to, false)?;
        self.inner.auto_fill_columns(src, to)
    }
    pub fn loaded(&mut self) {
        self.previous = self.meta.clone();
        self.previous_us_numbers = self.us_text_numbers();
    }
    pub fn record(&mut self, ops: usize) {
        let extra = if ops > 0 && self.meta.values().any(|d| d.pivot.is_some()) {
            crate::pivot::growth::appended(self, ops).unwrap_or_else(|e| {
                self.pivot_warning = Some(e);
                0
            })
        } else {
            0
        };
        self.record_report(ops + extra);
    }
    pub(crate) fn record_report(&mut self, ops: usize) {
        self.inner.flush_send_queue();
        self.undo_stack.push(Step {
            ops,
            meta: self.previous.clone(),
            us_numbers: self.previous_us_numbers,
        });
        self.loaded();
        self.redo_stack.clear();
        self.refilter();
    }
    pub fn has_step(&self, back: bool) -> bool {
        if back {
            !self.undo_stack.is_empty()
        } else {
            !self.redo_stack.is_empty()
        }
    }
    pub fn travel(&mut self, back: bool) -> Res<()> {
        let from = if back {
            &mut self.undo_stack
        } else {
            &mut self.redo_stack
        };
        let Some(step) = from.pop() else {
            return Ok(());
        };
        for _ in 0..step.ops {
            if back {
                self.inner.undo()?
            } else {
                self.inner.redo()?
            }
        }
        let other = Step {
            ops: step.ops,
            meta: self.meta.clone(),
            us_numbers: self.us_text_numbers(),
        };
        if back {
            self.redo_stack.push(other)
        } else {
            self.undo_stack.push(other)
        }
        self.meta = step.meta;
        self.set_us_text_numbers(step.us_numbers);
        self.loaded();
        self.refilter();
        Ok(())
    }
    pub fn refilter(&mut self) {
        let summaries = self
            .get_model()
            .workbook
            .worksheets
            .iter()
            .enumerate()
            .filter_map(|(i, _)| {
                let s = i as u32;
                Some((s, self.settings(s)?.pivot.as_ref()?.fields(self)?))
            })
            .collect();
        self.inner.set_summary_fields(summaries);
        let mut filters = std::collections::BTreeMap::new();
        for (s, ws) in self.get_model().workbook.worksheets.iter().enumerate() {
            let s = s as u32;
            if let Some(settings) = self.settings(s) {
                for range in &settings.odf_filtered {
                    filters
                        .entry(ws.sheet_id)
                        .or_insert_with(BTreeSet::new)
                        .extend(range.top..=range.bottom);
                }
            }
            if let Some(f) = self.settings(s).and_then(|d| d.filter.as_ref())
                && !f.keep.is_empty()
            {
                let excluded: BTreeSet<_> = (f.block.top + 1..=f.block.bottom)
                    .filter(|&r| {
                        f.keep
                            .iter()
                            .any(|(&c, allowed)| !allowed.contains(&value(self, s, r, c)))
                    })
                    .collect();
                if !excluded.is_empty() {
                    filters.entry(ws.sheet_id).or_default().extend(excluded);
                }
            }
        }
        self.hidden = filters
            .get(&self.id(self.get_selected_sheet()))
            .cloned()
            .unwrap_or_default();
        self.inner.set_filtered_rows(filters);
    }
    pub fn rule(&self, s: u32, r: i32, c: i32) -> Option<&Rule> {
        self.settings(s)?
            .rules
            .iter()
            .find(|(b, _)| b.contains(r, c))
            .map(|(_, v)| v)
    }
    pub fn validate(&self, s: u32, r: i32, c: i32, text: &str) -> Res<()> {
        if let Some(rule) = self.rule(s, r, c)
            && !rule.accepts(self, text)
        {
            return Err(format!("{} · {}", addr(r, c), rule.message()));
        }
        Ok(())
    }
    pub fn set_rule(&mut self, a: &Area, rule: Option<Rule>) {
        let b = Block::from(a);
        let rules = &mut self.settings_mut(a.sheet).rules;
        *rules = rules
            .drain(..)
            .flat_map(|(old, v)| old.outside(b).into_iter().map(move |p| (p, v.clone())))
            .collect();
        if let Some(v) = rule {
            rules.push((b, v))
        }
    }
    /// Moves `count` rows or columns from `first` by `delta` positions, as one
    /// undo step. The data that the app keeps beside the engine moves with them.
    pub fn move_span(&mut self, s: u32, rows: bool, first: i32, count: i32, delta: i32) -> Res<()> {
        let limit = if rows { ROWS } else { COLS };
        let last = first + count - 1;
        let (from, to) = if delta > 0 {
            (first, last + delta)
        } else {
            (first + delta, last)
        };
        if delta == 0 || count < 1 || from < 1 || to > limit {
            return Err("No se puede mover fuera de la hoja".into());
        }
        let ws = self.get_model().workbook.worksheet(s)?;
        // The engine skips hidden rows and columns, so the landing place would
        // differ from the place shown while dragging.
        let hidden = if rows {
            ws.rows
                .iter()
                .any(|v| v.hidden && (from..=to).contains(&v.r))
        } else {
            ws.cols
                .iter()
                .any(|v| v.hidden && v.min <= to && v.max >= from)
        };
        if hidden {
            return Err("Muestra las filas y columnas ocultas antes de moverlas".into());
        }
        let id = self.id(s);
        if self.meta.iter().any(|(&k, d)| {
            d.pivot
                .as_ref()
                .is_some_and(|p| p.overlaps(id, k == id, rows, from, to))
        }) {
            return Err("No se pueden mover filas o columnas de una tabla dinámica".into());
        }
        // A validation source must remain a single range. Expanding its
        // bounding box would silently add unrelated values to the list.
        if self.meta.values().any(|d| {
            d.rules.iter().any(|(_, rule)| {
                matches!(rule, Rule::Range(source, b) if *source == id
                    && b.split_move(rows, first, count, delta).len() > 1)
            })
        }) {
            return Err("El movimiento dividiría el origen de una lista desplegable".into());
        }
        if rows {
            self.move_rows_action(s, first, count, delta)
        } else {
            self.move_columns_action(s, first, count, delta)
        }
        .map_err(|e| {
            if e.contains("merged cell") {
                "No se puede mover porque dividiría una celda combinada".to_string()
            } else if e.contains("array formula") {
                "No se puede mover porque dividiría una fórmula matricial".to_string()
            } else {
                e
            }
        })?;
        let at = |v: &mut i32| *v = moved(*v, first, count, delta);
        for d in Arc::make_mut(&mut self.meta).values_mut() {
            for chart in &mut d.odf_charts {
                for (source, b) in &mut chart.ranges {
                    if *source == id {
                        b.hull_move(rows, first, count, delta)
                    }
                }
            }
            for (_, rule) in &mut d.rules {
                if let Rule::Range(source, b) = rule
                    && *source == id
                {
                    b.hull_move(rows, first, count, delta)
                }
            }
        }
        let d = self.settings_mut(s);
        d.odf_extra = std::mem::take(&mut d.odf_extra)
            .into_iter()
            .map(|((mut r, mut c), v)| {
                at(if rows { &mut r } else { &mut c });
                ((r, c), v)
            })
            .collect();
        for (b, _) in &mut d.odf_visible_notes {
            b.hull_move(rows, first, count, delta)
        }
        for shape in &mut d.odf_shapes {
            shape.cells.hull_move(rows, first, count, delta)
        }
        d.rules = std::mem::take(&mut d.rules)
            .into_iter()
            .flat_map(|(b, v)| {
                b.split_move(rows, first, count, delta)
                    .into_iter()
                    .map(move |p| (p, v.clone()))
            })
            .collect();
        if rows {
            d.odf_filtered = std::mem::take(&mut d.odf_filtered)
                .into_iter()
                .flat_map(|b| b.split_move(true, first, count, delta))
                .collect();
            d.odf_heights = std::mem::take(&mut d.odf_heights)
                .into_iter()
                .flat_map(|(b, h)| {
                    b.split_move(true, first, count, delta)
                        .into_iter()
                        .map(move |p| (p, h))
                })
                .collect();
            // get_row_height searches this list by position.
            d.odf_heights.sort_by_key(|(b, _)| b.top);
        }
        for chart in &mut d.charts {
            if rows {
                at(&mut chart.anchor.0);
                let mut b = Block {
                    top: chart.start,
                    bottom: chart.end,
                    left: 1,
                    right: 1,
                };
                b.hull_move(true, first, count, delta);
                (chart.start, chart.end) = (b.top, b.bottom);
            } else {
                at(&mut chart.anchor.1);
                at(&mut chart.category);
                at(&mut chart.values);
            }
        }
        d.filter = None;
        Ok(())
    }
    pub fn restructure(&mut self, a: &Area, rows: bool, insert: bool) -> Res<()> {
        let s = a.sheet;
        let (at, n, limit) = if rows {
            (a.row, a.height, ROWS)
        } else {
            (a.column, a.width, COLS)
        };
        match (rows, insert) {
            (true, true) => self.insert_rows(s, at, n)?,
            (true, false) => self.delete_rows(s, at, n)?,
            (false, true) => self.insert_columns(s, at, n)?,
            (false, false) => self.delete_columns(s, at, n)?,
        }
        let id = self.id(s);
        for d in Arc::make_mut(&mut self.meta).values_mut() {
            d.odf_charts.retain_mut(|chart| {
                chart
                    .ranges
                    .iter_mut()
                    .all(|(source, b)| *source != id || b.adjust(rows, insert, at, n, limit))
            });
            d.rules.retain_mut(|(_, rule)| match rule {
                Rule::Range(source, b) if *source == id => b.adjust(rows, insert, at, n, limit),
                _ => true,
            });
            if let Some(p) = &mut d.pivot
                && p.source == id
                && !p.adjust(rows, insert, at, n)
            {
                d.detach_pivot()
            }
        }
        let d = self.settings_mut(s);
        if !d.odf_extra.is_empty() {
            d.odf_extra = std::mem::take(&mut d.odf_extra)
                .into_iter()
                .filter_map(|((r, c), v)| {
                    let mut cell = Block {
                        top: r,
                        left: c,
                        bottom: r,
                        right: c,
                    };
                    cell.adjust(rows, insert, at, n, limit)
                        .then_some(((cell.top, cell.left), v))
                })
                .collect();
        }
        d.odf_visible_notes
            .retain_mut(|(b, _)| b.adjust(rows, insert, at, n, limit));
        if rows {
            d.odf_filtered
                .retain_mut(|b| b.adjust(true, insert, at, n, limit));
            d.odf_heights
                .retain_mut(|(b, _)| b.adjust(true, insert, at, n, limit));
        }
        if d.pivot.as_ref().is_some_and(|p| {
            at <= if rows {
                p.height + p.offset.0
            } else {
                p.width + p.offset.1
            }
        }) {
            d.detach_pivot()
        }
        d.filter = None;
        d.odf_shapes
            .retain_mut(|v| v.cells.adjust(rows, insert, at, n, limit));
        d.charts.retain_mut(|c| c.adjust(rows, insert, at, n));
        d.rules
            .retain_mut(|(b, _)| b.adjust(rows, insert, at, n, limit));
        Ok(())
    }
}
#[derive(PartialEq)]
enum Key {
    Number(f64),
    Text(String),
    Blank,
}
fn compare(a: &Key, b: &Key, desc: bool) -> Ordering {
    use Key::*;
    let cmp = match (a, b) {
        (Blank, Blank) => return Ordering::Equal,
        (Blank, _) => return Ordering::Greater,
        (_, Blank) => return Ordering::Less,
        (Number(a), Number(b)) => a.total_cmp(b),
        (Number(_), _) => Ordering::Less,
        (_, Number(_)) => Ordering::Greater,
        (Text(a), Text(b)) => a.cmp(b),
    };
    if desc { cmp.reverse() } else { cmp }
}
pub fn sort(m: &mut Book, a: &Area, levels: &[(i32, bool)]) -> Res<()> {
    check(a)?;
    let s = a.sheet;
    if a.height < 2 || levels.is_empty() {
        return Err("Selecciona al menos dos filas de datos".into());
    }
    if m.get_merged_cells(s)?.iter().any(|g| {
        g.row < a.row + a.height
            && g.last_row() >= a.row
            && g.column < a.column + a.width
            && g.last_column() >= a.column
    }) {
        return Err("Excluye del rango las celdas combinadas".into());
    }
    let mut rows = Vec::new();
    for r in a.row..a.row + a.height {
        let keys = levels
            .iter()
            .map(
                |&(c, _)| match m.get_model().get_cell_value_by_index(s, r, c) {
                    Ok(CellValue::Number(n)) => Key::Number(n),
                    Ok(CellValue::None) => Key::Blank,
                    _ => Key::Text(value(m, s, r, c).to_lowercase()),
                },
            )
            .collect::<Vec<_>>();
        rows.push((r, keys))
    }
    rows.sort_by(|(_, a), (_, b)| {
        levels
            .iter()
            .enumerate()
            .map(|(i, &(_, d))| compare(&a[i], &b[i], d))
            .find(|v| !v.is_eq())
            .unwrap_or(Ordering::Equal)
    });
    let last = a.row + a.height - 1;
    let right = a.column + a.width - 1;
    let (maxr, maxc) = dim(m, s);
    if last > maxr || right > maxc {
        return Err("Ajusta el rango al área con datos".into());
    }
    m.set_selected_cell(a.row, a.column)?;
    m.set_selected_range(a.row, a.column, last, right)?;
    // Keep the entire permutation in a single clipboard edit, including cell styles.
    let mut clip = serde_json::to_value(m.copy_to_clipboard()?).map_err(|e| e.to_string())?;
    let mut formulas = None;
    let mut data = serde_json::Map::new();
    for (i, (src, _)) in rows.into_iter().enumerate() {
        let dest = a.row + i as i32;
        let mut row = clip["data"][src.to_string()].take();
        for c in a.column..=right {
            let cell = &mut row[c.to_string()];
            if cell["is_spill"] == true {
                return Err("El rango contiene una fórmula matricial".into());
            }
            let text = cell["text"].as_str().ok_or("Rango incompleto")?;
            let pos = |row| CellReferenceIndex {
                sheet: s,
                row,
                column: c,
            };
            if src == dest || !text.starts_with('=') {
                m.validate(s, dest, c, text)?;
                continue;
            }
            if formulas.is_none() {
                formulas = Some(ironcalc::base::Model::from_workbook(
                    m.get_model().workbook.clone(),
                    "es",
                )?);
            }
            let moved =
                formulas
                    .as_mut()
                    .unwrap()
                    .extend_copied_value(text, &pos(src), &pos(dest))?;
            m.validate(s, dest, c, &moved)?;
            cell["text"] = moved.into();
        }
        data.insert(dest.to_string(), row);
    }
    let payload = serde_json::from_value(data.into()).map_err(|e| e.to_string())?;
    m.paste_from_clipboard(s, (a.row, a.column, last, right), &payload, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_maps_blocks_exactly() {
        // Column C moves to H. D and E shift left to C and D.
        assert_eq!(moved_pieces(2, 5, 3, 1, 5), vec![(2, 4), (8, 8)]);
        assert_eq!(moved_pieces(3, 3, 3, 1, 5), vec![(8, 8)]);
        // Columns E:F move left to B:C. B:D shift right to D:F.
        assert_eq!(moved_pieces(2, 6, 5, 2, -3), vec![(2, 6)]);
        assert_eq!(moved_pieces(9, 12, 5, 2, -3), vec![(9, 12)]);
        for v in 1..20 {
            let back = moved(moved(v, 5, 2, -3), 2, 2, 3);
            assert_eq!(back, v);
        }
    }
    #[test]
    fn move_columns_with_rules_and_undo() {
        let mut m = empty();
        for (c, v) in ["1", "2", "3", "=A1+B1"].iter().enumerate() {
            m.set_user_input(0, 1, c as i32 + 1, v).unwrap();
        }
        m.set_rule(&area(0, 1, 2, 5, 1), Some(Rule::Between(true, 0., 9.)));
        m.loaded();
        let before = m.settings(0).unwrap().rules.clone();
        m.move_span(0, false, 2, 1, 2).unwrap();
        m.record(1);
        assert_eq!(value(&m, 0, 1, 2), "3");
        assert_eq!(value(&m, 0, 1, 4), "2");
        assert_eq!(m.get_cell_content(0, 1, 3).unwrap(), "=A1+D1");
        assert_eq!(value(&m, 0, 1, 3), "3");
        let rules = &m.settings(0).unwrap().rules;
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].0.left, 4);
        assert_eq!(rules[0].0.right, 4);
        m.travel(true).unwrap();
        assert_eq!(value(&m, 0, 1, 2), "2");
        assert_eq!(m.get_cell_content(0, 1, 4).unwrap(), "=A1+B1");
        assert_eq!(m.settings(0).unwrap().rules, before);
    }
    #[test]
    fn move_rows_rejects_out_of_sheet() {
        let mut m = empty();
        m.set_user_input(0, 2, 1, "x").unwrap();
        assert!(m.move_span(0, true, 2, 1, -2).is_err());
        m.move_span(0, true, 2, 1, -1).unwrap();
        assert_eq!(value(&m, 0, 1, 1), "x");
    }
    #[test]
    fn stable_sort_and_undo() {
        let mut m = empty();
        paste(&mut m,0,1,1,"Equipo\tPuntos\tDoble\tNombre\nB\t4\t=B2*2\tPablo\nA\t2\t=B3*2\tLaura\nA\t10\t=B4*2\tJosé\nA\t10\t=B5*2\tLucía",b'\t').unwrap();
        m.update_range_style(&area(0, 4, 4, 1, 1), "font.b", "true")
            .unwrap();
        sort(&mut m, &area(0, 2, 1, 4, 4), &[(1, false), (2, true)]).unwrap();
        m.record(1);
        assert_eq!(value(&m, 0, 2, 4), "José");
        assert_eq!(value(&m, 0, 3, 4), "Lucía");
        assert_eq!(m.get_cell_content(0, 2, 3).unwrap(), "=B2*2");
        assert_eq!(value(&m, 0, 2, 3), "20");
        assert!(m.get_cell_style(0, 2, 4).unwrap().font.b);
        m.travel(true).unwrap();
        assert_eq!(value(&m, 0, 2, 4), "Pablo");
        m.travel(false).unwrap();
        assert_eq!(value(&m, 0, 2, 4), "José");
    }
    #[test]
    fn filtered_totals_roundtrip() {
        let mut m = empty();
        for (i, v) in ["Clave", "X", "Y", "X"].iter().enumerate() {
            m.set_user_input(0, i as i32 + 1, 1, v).unwrap();
            m.set_user_input(0, i as i32 + 1, 2, &i.to_string())
                .unwrap();
        }
        m.set_user_input(0, 5, 2, "=AGREGADO(9;4;B2:B4)").unwrap();
        m.set_user_input(0, 6, 2, "=SUBTOTALES(9;B2:B4)").unwrap();
        m.settings_mut(0).filter = Some(Filter {
            block: Block::from(&area(0, 1, 1, 4, 2)),
            keep: BTreeMap::from([(1, BTreeSet::from(["X".into()]))]),
        });
        m.record(0);
        for r in [5, 6] {
            assert_eq!(value(&m, 0, r, 2), "4")
        }
        m.new_sheet().unwrap();
        m.set_selected_sheet(1).unwrap();
        m.refilter();
        assert!(m.hidden.is_empty());
        let mut copy = decode(&m.snapshot()().unwrap()).unwrap();
        for r in [5, 6] {
            assert_eq!(value(&copy, 0, r, 2), "4")
        }
        copy.settings_mut(0).filter = None;
        copy.refilter();
        for r in [5, 6] {
            assert_eq!(value(&copy, 0, r, 2), "6")
        }
    }

    #[test]
    fn data_roundtrip() {
        let mut m = sample().unwrap();
        m.set_frozen_rows_count(0, 2).unwrap();
        m.set_frozen_columns_count(0, 1).unwrap();
        m.set_rule(&area(0, 3, 2, 4, 3), Some(Rule::Between(false, 0., 2000.)));
        m.set_rule(
            &area(0, 3, 6, 4, 1),
            Some(Rule::List(vec!["A & B".into(), "En revisión".into()])),
        );
        m.settings_mut(0).filter = Some(Filter {
            block: Block::from(&area(0, 2, 1, 5, 5)),
            keep: BTreeMap::from([
                (
                    1,
                    BTreeSet::from([tr("Alquiler").into(), tr("Servicios").into()]),
                ),
                (2, BTreeSet::from(["850,00".into()])),
            ]),
        });
        m.record(0);
        assert_eq!(m.hidden, BTreeSet::from([4, 5, 6]));
        m.new_sheet().unwrap();
        m.set_rule(&area(1, 1, 1, 2, 1), Some(Rule::Between(true, -1., 2.)));
        m.set_selected_sheet(0).unwrap();
        let bytes = encode(&m).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let xml =
            std::io::read_to_string(archive.by_name("xl/worksheets/sheet1.xml").unwrap()).unwrap();
        let doc = roxmltree::Document::parse(&xml).unwrap();
        assert_eq!(
            doc.descendants()
                .filter(|n| n.has_tag_name("row") && n.attribute("hidden") == Some("1"))
                .count(),
            3
        );
        let mut n = decode(&bytes).unwrap();
        n.set_selected_sheet(0).unwrap();
        n.refilter();
        assert_eq!(n.hidden, BTreeSet::from([4, 5, 6]));
        assert_eq!(n.get_frozen_rows_count(0).unwrap(), 2);
        assert_eq!(n.get_frozen_columns_count(0).unwrap(), 1);
        assert!(n.validate(0, 3, 6, "A & B").is_ok());
        assert!(n.validate(0, 3, 6, "X").is_err());
        assert!(n.validate(1, 1, 1, "1,5").is_err());
        assert!(n.validate(0, 3, 2, "1,5").is_ok());
        assert!(n.validate(0, 3, 2, "-1").is_err());
        n.settings_mut(0).filter = None;
        n.record(0);
        assert!(n.hidden.is_empty());
        assert!(n.get_row_height(0, 4).unwrap() > 0.);
        n.travel(true).unwrap();
        assert_eq!(n.hidden.len(), 3);
    }
    #[test]
    fn rules_follow_edits() {
        let mut m = empty();
        m.set_rule(&area(0, 1, 1, 10, 2), Some(Rule::Between(true, 1., 5.)));
        m.record(0);
        m.set_rule(&area(0, 2, 1, 3, 1), None);
        m.record(0);
        assert!(m.rule(0, 2, 1).is_none());
        assert!(m.rule(0, 2, 2).is_some());
        m.restructure(&area(0, 1, 1, 2, 1), true, true).unwrap();
        m.record(1);
        assert!(m.rule(0, 1, 1).is_none());
        m.travel(true).unwrap();
        assert!(m.rule(0, 1, 1).is_some());
        assert!(paste(&mut m, 0, 1, 1, "1\t10", b'\t').is_err());
        assert_eq!(value(&m, 0, 1, 1), "");
    }
}
