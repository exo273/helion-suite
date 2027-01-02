pub(crate) mod odf;
mod dates;
pub(crate) mod export;
mod floating;
pub(crate) mod growth;
mod native;
mod slice;
pub(crate) mod timeline;
use super::*;
pub(crate) use native::import;
use records::Block;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
const OPS: [&str; 9] = [
    "Suma",
    "Recuento",
    "Promedio",
    "Mínimo",
    "Máximo",
    "Recuento numérico",
    "Producto",
    "Desv. estándar",
    "Varianza",
];
const SHOW: [&str; 4] = [
    "Valores",
    "% del total general",
    "% de la fila",
    "% de la columna",
];
const ORDER: [&str; 3] = ["A → Z", "↓  Descendente", "↑  Ascendente"];
const MAX_CELLS: usize = 50000;
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Calculation {
    right: i32,
    operator: usize,
}
const MATH: [&str; 4] = ["+", "-", "*", "/"];
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Measure {
    #[serde(default)]
    calc: Option<Calculation>,
    field: i32,
    op: usize,
    caption: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spec {
    pub source: u32,
    data: Block,
    row: i32,
    #[serde(default)]
    detail: Option<i32>,
    #[serde(default)]
    deeper: Vec<i32>,
    #[serde(default)]
    measures: Vec<Measure>,
    #[serde(default)]
    subtotals: Vec<usize>,
    // Physical row types for GETPIVOTDATA: parent, detail, or subtotal by operation.
    #[serde(default)]
    layout: Vec<i32>,
    column: Option<i32>,
    measure: i32,
    op: usize,
    #[serde(default)]
    show: usize,
    #[serde(default)]
    sort: usize,
    #[serde(default)]
    slices: BTreeMap<i32, BTreeSet<String>>,
    #[serde(default)]
    floating: BTreeMap<i32, (i32, i32)>,
    #[serde(default)]
    time_panels: BTreeMap<i32, (Pos, usize)>,
    #[serde(default)]
    shared: BTreeSet<i32>,
    // Stable worksheet IDs, including the current report. Absence means all (RC17).
    #[serde(default)]
    connections: BTreeMap<i32, BTreeSet<u32>>,
    #[serde(default)]
    timeline: BTreeMap<i32, timeline::Period>,
    #[serde(default)]
    fixed_range: bool,
    #[serde(default)]
    appended_from: Option<i32>,
    #[serde(default)]
    date_mode: usize,
    filter: Option<(i32, String)>,
    visible: bool,
    totals: bool,
    #[serde(default)]
    pub offset: (i32, i32),
    #[serde(default)]
    extra_header: bool,
    #[serde(default)]
    caption: Option<String>,
    #[serde(default)]
    rank: BTreeMap<i32, BTreeMap<String, usize>>,
    #[serde(default)]
    excluded: BTreeMap<i32, BTreeSet<String>>,
    pub height: i32,
    pub width: i32,
}
impl Spec {
    /// True if rows or columns `lo..=hi` of sheet `id` overlap the source data
    /// or, when `output` is true, the report itself.
    pub(crate) fn overlaps(&self, id: u32, output: bool, rows: bool, lo: i32, hi: i32) -> bool {
        let (top, bottom, left, right) = (
            self.offset.0 + 1,
            self.offset.0 + self.height,
            self.offset.1 + 1,
            self.offset.1 + self.width,
        );
        let hit = |a: i32, b: i32| a <= hi && b >= lo;
        let source = self.source == id
            && if rows {
                hit(self.data.top, self.data.bottom)
            } else {
                hit(self.data.left, self.data.right)
            };
        let report = output
            && if rows {
                hit(top, bottom)
            } else {
                hit(left, right)
            };
        source || report
    }
    pub(crate) fn panel_count(&self) -> usize {
        self.floating.len()
    }
    pub(crate) fn leaf(&self, i: usize) -> bool {
        self.detail.is_none() || self.layout.get(i) == Some(&-1)
    }
    pub(crate) fn chart_area(&self) -> Res<(Block, i32)> {
        if self.column.is_some() && !self.totals {
            return Err("Activa Totales generales para graficar todas las columnas.".into());
        }
        let top = self.offset.0 + 1 + i32::from(self.extra_header);
        let bottom = self.offset.0 + self.height - i32::from(self.totals);
        let right = self.offset.1 + self.width;
        let first = right - self.measures.len() as i32;
        if bottom <= top || bottom - top > 1000 || first <= self.offset.1 + 1 {
            return Err("El gráfico necesita entre 1 y 1000 filas de datos.".into());
        }
        Ok((
            Block {
                top,
                bottom,
                left: self.offset.1 + 1,
                right,
            },
            first,
        ))
    }
    fn levels(&self) -> Vec<i32> {
        std::iter::once(self.row)
            .chain(self.detail)
            .chain(self.deeper.iter().copied())
            .collect()
    }
    pub fn fields(&self, m: &Book) -> Option<ironcalc::base::SummaryFields> {
        let sheet = self.sheet(m).ok()?;
        let heading = |c| value(m, sheet, self.data.top, c);
        Some(ironcalc::base::SummaryFields {
            top: self.offset.0 + 1,
            left: self.offset.1 + 1,
            height: self.height,
            width: self.width,
            headers: 1 + i32::from(self.extra_header),
            totals: self.totals,

            levels: self.levels().into_iter().map(heading).collect(),
            layout: self.layout.clone(),
            measures: self
                .all()
                .iter()
                .map(|v| (heading(v.field), v.caption.clone(), v.op))
                .collect(),
            column: self.column.map(heading),
        })
    }
    fn sheet(&self, m: &Book) -> Res<u32> {
        m.get_model()
            .workbook
            .worksheets
            .iter()
            .position(|v| v.sheet_id == self.source)
            .map(|v| v as u32)
            .ok_or_else(|| "No se encontró la hoja de origen".into())
    }
    fn all(&self) -> Vec<Measure> {
        let mut all = vec![Measure {
            calc: None,
            field: self.measure,
            op: self.op,
            caption: self.caption.clone(),
        }];
        all.extend(self.measures.iter().cloned());
        all
    }
    fn valid(&self) -> bool {
        let b = self.data;
        let field = |c: i32| (b.left..=b.right).contains(&c);
        b.top > 0
            && b.bottom <= ROWS
            && b.bottom > b.top
            && b.left > 0
            && b.right <= COLS
            && b.right > b.left
            && b.right - b.left < 256
            && self.op < OPS.len()
            && self.show < SHOW.len()
            && self.sort < ORDER.len()
            && self
                .appended_from
                .is_none_or(|r| r > b.top && r <= b.bottom)
            && self.date_mode < dates::MODES.len()
            && self
                .timeline
                .iter()
                .all(|(&c, t)| field(c) && (2..=6).contains(&t.mode) && t.from <= t.to)
            && self.shared.iter().all(|c| field(*c))
            && self.time_panels.len() <= 6
            && self
                .time_panels
                .iter()
                .all(|(&c, (_, mode))| field(c) && (2..=6).contains(mode))
            && self.floating.len() <= 6
            && self.floating.keys().all(|c| field(*c))
            && field(self.row)
            && field(self.measure)
            && self
                .detail
                .is_none_or(|d| field(d) && d != self.row && Some(d) != self.column)
            && self.deeper.len() <= 2
            && (self.deeper.is_empty() || self.detail.is_some())
            && self
                .deeper
                .iter()
                .all(|&d| field(d) && Some(d) != self.column)
            && self.levels().into_iter().collect::<BTreeSet<_>>().len() == self.levels().len()
            && self.measures.len() <= 2
            && self.measures.iter().all(|m| {
                field(m.field)
                    && m.op < OPS.len()
                    && m.calc.as_ref().is_none_or(|k| {
                        field(k.right)
                            && k.operator < MATH.len()
                            && m.op == 0
                            && m.caption.as_ref().is_some_and(|v| !v.trim().is_empty())
                    })
            })
            && self
                .slices
                .iter()
                .all(|(c, set)| field(*c) && !set.is_empty())
            && self.subtotals.len() <= OPS.len()
            && self.subtotals.iter().all(|i| *i < OPS.len())
            && self.column.is_none_or(|c| field(c) && c != self.row)
            && self.filter.as_ref().is_none_or(|(c, _)| field(*c))
            && check(&b.range(0)).is_ok()
            && self.height >= 0
            && self.width >= 0
            && self.excluded.keys().all(|&c| field(c))
            && (0..=ROWS - self.height).contains(&self.offset.0)
            && (0..=COLS - self.width).contains(&self.offset.1)
            && self.height <= ROWS
            && self.width <= COLS
            && self.height as usize * self.width as usize <= MAX_CELLS
    }
    pub fn adjust(&mut self, rows: bool, insert: bool, at: i32, n: i32) -> bool {
        let shift = |v: &mut i32| {
            if *v >= at {
                if !insert && *v < at + n {
                    return false;
                }
                *v += if insert { n } else { -n };
            }
            true
        };
        if !rows {
            for (mut c, period) in std::mem::take(&mut self.timeline) {
                if shift(&mut c) {
                    self.timeline.insert(c, period);
                }
            }
            for (mut c, set) in std::mem::take(&mut self.slices) {
                if !shift(&mut c) {
                    return false;
                }
                self.slices.insert(c, set);
            }
            for mut c in std::mem::take(&mut self.shared) {
                if shift(&mut c) {
                    self.shared.insert(c);
                }
            }
            for (mut c, ids) in std::mem::take(&mut self.connections) {
                if shift(&mut c) {
                    self.connections.insert(c, ids);
                }
            }
            for (mut c, pos) in std::mem::take(&mut self.time_panels) {
                if shift(&mut c) {
                    self.time_panels.insert(c, pos);
                }
            }
            for (mut c, pos) in std::mem::take(&mut self.floating) {
                if shift(&mut c) {
                    self.floating.insert(c, pos);
                }
            }
            let mut excluded = BTreeMap::new();
            for (mut c, set) in std::mem::take(&mut self.excluded) {
                if !shift(&mut c) {
                    return false;
                }
                excluded.insert(c, set);
            }
            self.excluded = excluded;
            for (mut c, rank) in std::mem::take(&mut self.rank) {
                if shift(&mut c) {
                    self.rank.insert(c, rank);
                }
            }
            for c in &mut self.deeper {
                if !shift(c) {
                    return false;
                }
            }
            for m in &mut self.measures {
                if !shift(&mut m.field) || m.calc.as_mut().is_some_and(|k| !shift(&mut k.right)) {
                    return false;
                }
            }
            for c in [
                Some(&mut self.row),
                self.detail.as_mut(),
                self.column.as_mut(),
                Some(&mut self.measure),
                self.filter.as_mut().map(|p| &mut p.0),
            ]
            .into_iter()
            .flatten()
            {
                if !shift(c) {
                    return false;
                }
            }
        }
        if rows
            && let Some(first) = self.appended_from.as_mut()
            && !shift(first)
        {
            *first = at;
        }
        let (lo, hi) = if rows {
            (&mut self.data.top, &mut self.data.bottom)
        } else {
            (&mut self.data.left, &mut self.data.right)
        };
        if !shift(lo) {
            return false;
        }
        if !shift(hi) {
            *hi = at - 1
        }
        if self
            .appended_from
            .is_some_and(|r| r > self.data.bottom || r <= self.data.top)
        {
            self.appended_from = None;
        }
        self.valid()
    }
    fn new(m: &Book, s: u32, data: Block) -> Self {
        let numeric = |c| {
            (data.top + 1..=data.bottom.min(data.top + 40)).any(|r| {
                matches!(
                    m.get_model().get_cell_value_by_index(s, r, c),
                    Ok(CellValue::Number(_))
                )
            })
        };
        let measure = (data.left..=data.right)
            .rev()
            .find(|&c| numeric(c))
            .unwrap_or(data.right);
        let row = (data.left..=data.right)
            .filter(|&c| c != measure && !numeric(c))
            .find(|&c| {
                let mut seen = BTreeSet::new();
                (data.top + 1..=data.bottom.min(data.top + 40))
                    .any(|r| !seen.insert(value(m, s, r, c)))
            })
            .unwrap_or(data.left);
        Self {
            source: m.id(s),
            data,
            row,
            detail: None,
            deeper: vec![],
            measures: vec![],
            subtotals: vec![],
            layout: vec![],
            column: None,
            measure,
            op: if numeric(measure) { 0 } else { 1 },
            show: 0,
            sort: 0,
            slices: BTreeMap::new(),
            floating: BTreeMap::new(),
            time_panels: BTreeMap::new(),
            shared: BTreeSet::new(),
            connections: BTreeMap::new(),
            date_mode: 0,
            fixed_range: false,
            timeline: BTreeMap::new(),
            appended_from: None,
            filter: None,
            visible: true,
            totals: true,
            offset: (0, 0),
            extra_header: false,
            caption: None,
            rank: Default::default(),
            excluded: Default::default(),
            height: 0,
            width: 0,
        }
    }
}
const NS: &str = "urn:helion:pivot:1";
// Save the sheet name on disk because XLSX writers may renumber sheet IDs.
pub fn write(m: &Book, p: &Spec, text: &mut String) {
    let Ok(s) = p.sheet(m) else { return };
    let name = &m.get_model().workbook.worksheets[s as usize].name;
    let Ok(json) = serde_json::to_string(&(name, p)) else {
        return;
    };
    let ext = format!(
        r#"<ext uri="{NS}"><hp:summary xmlns:hp="{NS}">{}</hp:summary></ext>"#,
        validation::xml(&json)
    );
    if let Some(i) = text.rfind("</extLst>") {
        text.insert_str(i, &ext)
    } else if let Some(i) = text.rfind("</worksheet>") {
        text.insert_str(i, &format!("<extLst>{ext}</extLst>"))
    }
}
pub fn read(m: &mut Book, s: u32, text: &str) {
    if let Ok(doc) = roxmltree::Document::parse(text)
        && let Some(t) = doc
            .descendants()
            .find(|n| n.has_tag_name((NS, "summary")))
            .and_then(|n| n.text())
        && let Ok((name, mut p)) = serde_json::from_str::<(String, Spec)>(t)
        && let Some(src) = m
            .get_model()
            .workbook
            .worksheets
            .iter()
            .position(|v| v.name == name)
        && p.valid()
        && p.width >= 2
        && p.height >= 2
    {
        p.source = m.id(src as u32);
        m.settings_mut(s).pivot = Some(p)
    }
}

#[derive(Default, Clone, Copy)]
struct Stats {
    rhs: f64,
    correction: f64,
    rhs_count: usize,
    sum: f64,
    residual: f64,
    product: f64,
    mean: f64,
    m2: f64,
    count: usize,
    n: usize,
    min: f64,
    max: f64,
}
impl Stats {
    fn add(&mut self, v: &CellValue) {
        if !matches!(v, CellValue::None) {
            self.count += 1
        }
        if let CellValue::Number(x) = v {
            if self.n == 0 {
                self.min = *x;
                self.max = *x;
            }
            self.min = self.min.min(*x);
            self.max = self.max.max(*x);
            self.product = if self.n == 0 { *x } else { self.product * x };
            let next = self.sum + x;
            self.residual += if self.sum.abs() >= x.abs() {
                (self.sum - next) + x
            } else {
                (x - next) + self.sum
            };
            self.sum = next;
            self.n += 1;
            let delta = x - self.mean;
            self.mean += delta / self.n as f64;
            self.m2 += delta * (x - self.mean);
        }
    }
    fn operand(&mut self, v: &CellValue) {
        if let CellValue::Number(x) = v {
            self.rhs_count += 1;
            let sum = self.rhs + x;
            self.correction += if self.rhs.abs() >= x.abs() {
                (self.rhs - sum) + x
            } else {
                (x - sum) + self.rhs
            };
            self.rhs = sum;
        }
    }
    fn evaluate(self, op: usize, calc: Option<&Calculation>) -> Option<f64> {
        let Some(k) = calc else {
            return self.result(op);
        };
        let a = self.result(0)?;
        if self.rhs_count == 0 {
            return None;
        }
        let b = self.rhs + self.correction;
        match k.operator {
            0 => Some(a + b),
            1 => Some(a - b),
            2 => Some(a * b),
            3 if b != 0. => Some(a / b),
            _ => None,
        }
    }
    fn result(self, op: usize) -> Option<f64> {
        if op == 1 {
            return Some(self.count as f64);
        }
        if op == 5 {
            return Some(self.n as f64);
        }
        if self.n == 0 || (op >= 7 && self.n < 2) {
            return None;
        }
        Some(match op {
            0 => self.sum + self.residual,
            2 => (self.sum + self.residual) / self.n as f64,
            3 => self.min,
            4 => self.max,
            6 => self.product,
            7 => (self.m2 / (self.n - 1) as f64).sqrt(),
            _ => self.m2 / (self.n - 1) as f64,
        })
    }
}
fn group(t: &str) -> &str {
    if t.is_empty() { "(En blanco)" } else { t }
}
struct Summary {
    headings: Vec<String>,
    rows: Vec<(String, Vec<Option<f64>>)>,
    records: usize,
    layout: Vec<i32>,
}
#[derive(Default)]
struct Branch {
    label: String,
    bucket: Bucket,
    children: BTreeMap<String, Branch>,
}
#[derive(Default)]
struct Bucket {
    total: [Stats; 3],
    cells: BTreeMap<String, [Stats; 3]>,
}
impl Bucket {
    fn add(&mut self, column: &str, values: &[(CellValue, CellValue)]) {
        let cell = self.cells.entry(column.into()).or_default();
        for (i, (v, rhs)) in values.iter().enumerate() {
            self.total[i].operand(rhs);
            cell[i].operand(rhs);
            self.total[i].add(v);
            cell[i].add(v)
        }
    }
    fn stat(&self, key: Option<&String>, i: usize) -> Option<Stats> {
        Some(match key {
            Some(k) => self.cells.get(k)?[i],
            None => self.total[i],
        })
    }
}
fn summarize(m: &Book, p: &Spec) -> Res<Summary> {
    if !p.valid() {
        return Err("Revisa el rango y elige campos distintos para filas y columnas.".into());
    }
    let s = p.sheet(m)?;
    let b = p.data;
    let filter = m
        .settings(s)
        .and_then(|d| d.filter.as_ref())
        .filter(|_| p.visible);
    let all = p.all();
    for (idx, measure) in all.iter().enumerate() {
        if measure.calc.is_some()
            && let Some(name) = measure.caption.as_deref()
        {
            let name = name.to_uppercase();
            let duplicate = all.iter().enumerate().any(|(i, m)| {
                i != idx
                    && m.caption
                        .as_deref()
                        .is_some_and(|s| s.to_uppercase() == name)
            });
            if duplicate || (b.left..=b.right).any(|c| value(m, s, b.top, c).to_uppercase() == name)
            {
                return Err("Elige un nombre distinto para cada campo calculado.".into());
            }
        }
    }
    let levels = p.levels();
    let dates = dates::axes(m, s, p);
    let mut groups = BTreeMap::<String, Branch>::new();
    let mut grand = Bucket::default();
    let mut records = 0;
    let mut height = 1 + usize::from(p.totals) + usize::from(p.extra_header);
    let mut col_labels = BTreeMap::new();
    for r in b.top + 1..=b.bottom {
        if filter.is_some_and(|f| {
            r > f.block.top
                && r <= f.block.bottom
                && f.keep
                    .iter()
                    .any(|(&c, set)| !set.contains(&value(m, s, r, c)))
        }) {
            continue;
        }
        if let Some((c, expected)) = &p.filter
            && value(m, s, r, *c) != *expected
        {
            continue;
        }
        if p.timeline.iter().any(|(&c, t)| !t.includes(m, s, r, c)) {
            continue;
        }
        if p.slices
            .iter()
            .any(|(&c, set)| !set.contains(&value(m, s, r, c)))
        {
            continue;
        }
        if p.excluded
            .iter()
            .any(|(&c, set)| native::key(m, s, r, c).is_some_and(|k| set.contains(&k)))
        {
            continue;
        }
        let path = levels
            .iter()
            .map(|&c| dates::label(&dates, m, s, r, c))
            .collect::<Vec<_>>();
        let column = p
            .column
            .map(|c| dates::label(&dates, m, s, r, c))
            .unwrap_or_default();
        let vals = all
            .iter()
            .map(|v| {
                let get = |c| m.get_model().get_cell_value_by_index(s, r, c);
                Ok((
                    get(v.field)?,
                    if let Some(k) = &v.calc {
                        get(k.right)?
                    } else {
                        CellValue::None
                    },
                ))
            })
            .collect::<Res<Vec<_>>>()?;
        if path.iter().all(String::is_empty)
            && column.is_empty()
            && vals
                .iter()
                .all(|v| matches!(v, (CellValue::None, CellValue::None)))
        {
            continue;
        }
        records += 1;
        let key = column.to_uppercase();
        col_labels.entry(key.clone()).or_insert(column);
        grand.add(&key, &vals);
        let mut children = &mut groups;
        for (depth, label) in path.into_iter().enumerate() {
            let branch = children.entry(label.to_uppercase()).or_insert_with(|| {
                height += 1;
                if depth + 1 < levels.len() {
                    height += p.subtotals.len();
                }
                Branch {
                    label,
                    ..Default::default()
                }
            });
            branch.bucket.add(&key, &vals);
            children = &mut branch.children;
        }
        let width =
            1 + all.len() * (col_labels.len() + usize::from(p.totals && p.column.is_some()));
        if width > 256 || width * height > MAX_CELLS {
            return Err("Demasiados grupos. Filtra los registros o elige otro campo.".into());
        }
    }
    if records == 0 {
        return Err("No hay registros para estos filtros.".into());
    }
    for (i, v) in all.iter().enumerate() {
        if !matches!(v.op, 1 | 5)
            && (grand.total[i].n == 0 || (v.calc.is_some() && grand.total[i].rhs_count == 0))
        {
            return Err("Elige un campo numérico o usa Recuento.".into());
        }
    }
    let heading = |c| {
        let v = value(m, s, b.top, c);
        if v.is_empty() { col(c) } else { v }
    };
    let mut headings = vec![heading(p.row)];
    for &d in &levels[1..] {
        headings[0].push_str(&format!(" / {}", heading(d)));
    }
    let side = p.totals && p.column.is_some();
    let mut keys = col_labels.keys().map(Some).collect::<Vec<_>>();
    if let Some(rank) = p.column.and_then(|c| p.rank.get(&c)) {
        keys.sort_by_key(|k| rank.get(k.unwrap()).copied().unwrap_or(usize::MAX))
    }
    if side {
        keys.push(None)
    }
    for key in &keys {
        let label = key
            .map(|k| group(&col_labels[k]))
            .unwrap_or("Total general");
        for measure in &all {
            let caption = measure
                .caption
                .clone()
                .unwrap_or_else(|| format!("{} · {}", OPS[measure.op], heading(measure.field)));
            headings.push(if p.column.is_none() {
                caption
            } else if all.len() == 1 {
                label.to_string()
            } else {
                format!("{label} · {caption}")
            });
        }
    }
    let numbers = |bucket: &Bucket, override_op: Option<usize>| -> Res<Vec<Option<f64>>> {
        let mut out = vec![];
        for &key in &keys {
            for (i, measure) in all.iter().enumerate() {
                let op = override_op.unwrap_or(measure.op);
                let n = bucket
                    .stat(key, i)
                    .and_then(|v| v.evaluate(op, measure.calc.as_ref()));
                let denom = match p.show {
                    1 => Some(grand.total[i]),
                    2 => Some(bucket.total[i]),
                    3 => grand.stat(key, i),
                    _ => None,
                };
                out.push(match (n, denom) {
                    (Some(n), Some(base)) => match base.evaluate(op, measure.calc.as_ref()) {
                        Some(d) if d == 0. || !d.is_finite() => {
                            return Err("No se puede calcular el porcentaje con este total.".into());
                        }
                        Some(d) => Some(n / d),
                        None => None,
                    },
                    _ => n,
                });
            }
        }
        Ok(out)
    };
    let compare = |a: &Bucket, b: &Bucket| match (a.total[0].result(p.op), b.total[0].result(p.op))
    {
        (Some(x), Some(y)) if p.sort == 1 => y.total_cmp(&x),
        (Some(x), Some(y)) => x.total_cmp(&y),
        (x, y) => y.is_some().cmp(&x.is_some()),
    };
    let mut rows = vec![];
    let mut layout = vec![];
    // Depth-first traversal. Negative codes identify a leaf (-1) or a
    // group (-2-depth). A subtotal stores depth in its upper bits.
    let mut pending = vec![(0, &groups, None::<(&Branch, bool)>)];
    while let Some((depth, children, closing)) = pending.pop() {
        if let Some((branch, opening)) = closing {
            if opening {
                let label = format!("{}{}", "    ".repeat(depth), group(&branch.label));
                if branch.children.is_empty() {
                    rows.push((label, numbers(&branch.bucket, None)?));
                    if levels.len() > 1 {
                        layout.push(-1);
                    }
                } else {
                    rows.push((label, vec![None; headings.len() - 1]));
                    layout.push(-2 - depth as i32);
                }
                continue;
            }
            for &op in &p.subtotals {
                rows.push((
                    format!(
                        "{}{} · {}",
                        "    ".repeat(depth),
                        group(&branch.label),
                        tr(OPS[op])
                    ),
                    numbers(&branch.bucket, Some(op))?,
                ));
                layout.push((depth * 16 + op) as i32);
            }
            continue;
        }
        let mut sorted = children.values().collect::<Vec<_>>();
        if let Some(rank) = p.rank.get(&levels[depth]) {
            sorted.sort_by_key(|g| {
                rank.get(&g.label.to_uppercase())
                    .copied()
                    .unwrap_or(usize::MAX)
            });
        }
        if p.sort != 0 {
            sorted.sort_by(|a, b| compare(&a.bucket, &b.bucket));
        }
        for branch in sorted.into_iter().rev() {
            if !branch.children.is_empty() {
                pending.push((depth, &branch.children, Some((branch, false))));
                pending.push((depth + 1, &branch.children, None));
            }
            pending.push((depth, &branch.children, Some((branch, true))));
        }
    }
    if p.totals {
        rows.push(("Total general".into(), numbers(&grand, None)?))
    }
    if rows
        .iter()
        .any(|(_, v)| v.iter().flatten().any(|n| !n.is_finite()))
    {
        return Err("Resultado fuera de rango".into());
    }
    Ok(Summary {
        headings,
        rows,
        records,
        layout,
    })
}

fn number(n: f64) -> String {
    n.to_string().replace('.', ",")
}
impl Summary {
    fn text(&self, extra: Option<(String, String)>) -> Res<String> {
        let mut w = csv::WriterBuilder::new().delimiter(9).from_writer(vec![]);
        let literal = |s: &String| format!("'{s}");
        if let Some((measure, column)) = extra {
            let mut line = vec![String::new(); self.headings.len()];
            line[0] = literal(&measure);
            line[1] = literal(&column);
            w.write_record(line).map_err(|e| e.to_string())?;
        }
        w.write_record(self.headings.iter().map(literal))
            .map_err(|e| e.to_string())?;
        for (k, v) in &self.rows {
            w.write_record(
                std::iter::once(literal(k))
                    .chain(v.iter().map(|n| n.map(number).unwrap_or_default())),
            )
            .map_err(|e| e.to_string())?;
        }
        String::from_utf8(w.into_inner().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
}
fn peers(m: &Book, p: &Spec) -> Vec<u32> {
    (0..m.get_model().workbook.worksheets.len() as u32)
        .filter(|&s| {
            m.settings(s)
                .and_then(|d| d.pivot.as_ref())
                .is_some_and(|q| q.source == p.source && q.data == p.data)
        })
        .collect()
}

fn publish(m: &mut Book, mut p: Spec, target: Option<u32>) -> Res<u32> {
    let active = m.get_selected_sheet();
    let mut ops = 0;
    let others = peers(m, &p);
    if target.is_none() {
        for &s in &others {
            let q = m.settings(s).unwrap().pivot.as_ref().unwrap();
            for &c in &q.shared {
                if q.connections.contains_key(&c) {
                    continue;
                }
                p.shared.insert(c);
                p.copy_filter(q, c);
            }
        }
    }
    let mut jobs = vec![];
    if let Some(s) = target
        && let Some(before) = m.settings(s).and_then(|d| d.pivot.as_ref())
    {
        let affected = p.shared.union(&before.shared).copied().collect::<Vec<_>>();
        if !affected.is_empty() {
            for other in others.into_iter().filter(|&v| v != s) {
                let mut q = m.settings(other).unwrap().pivot.clone().unwrap();
                let id = m.get_model().workbook.worksheets[other as usize].sheet_id;
                let mut changed = false;
                for &c in &affected {
                    if p.connected(c, id) {
                        q.set_connections(c, p.connections.get(&c).cloned());
                        q.copy_filter(&p, c);
                        changed = true;
                    } else if before.connected(c, id) {
                        q.set_connections(c, Some(BTreeSet::new()));
                        changed = true;
                    } else if let Some(old) = q.connections.get(&c)
                        && old.iter().any(|&member| p.connected(c, member))
                    {
                        // A report moving to another group also leaves its previous group.
                        let rest = old
                            .iter()
                            .copied()
                            .filter(|&member| !p.connected(c, member))
                            .collect();
                        q.set_connections(c, Some(rest));
                        changed = true;
                    }
                }
                if !changed {
                    continue;
                }
                jobs.push((other, q));
            }
        }
    }
    // Check every dependent range before changing cells or the undo stack.
    for (sheet, draft) in &jobs {
        publish_one(m, draft.clone(), Some(*sheet), &mut ops, true)?;
    }
    let mut backups = Vec::new();
    if let Some(s) = target
        && !jobs.is_empty()
    {
        backups.push((s, m.settings(s).unwrap().clone()));
    }
    let id = publish_one(m, p, target, &mut ops, false)?;
    for (other, q) in jobs {
        backups.push((other, m.settings(other).unwrap().clone()));
        let result = m
            .set_selected_sheet(other)
            .and_then(|_| publish_one(m, q, Some(other), &mut ops, false));
        m.set_selected_sheet(active)?;
        if let Err(e) = result {
            for _ in 0..ops {
                m.undo()?;
            }
            for (s, d) in backups {
                *m.settings_mut(s) = d;
            }
            m.set_selected_sheet(active)?;
            return Err(e);
        }
    }
    m.record_report(ops);
    Ok(id)
}
impl Spec {
    fn connected(&self, c: i32, id: u32) -> bool {
        self.shared.contains(&c)
            && self
                .connections
                .get(&c)
                .is_none_or(|members| members.contains(&id))
    }
    fn set_connections(&mut self, c: i32, members: Option<BTreeSet<u32>>) {
        self.connections.remove(&c);
        self.shared.remove(&c);
        if let Some(ids) = members {
            if ids.len() > 1 {
                self.connections.insert(c, ids);
                self.shared.insert(c);
            }
        } else {
            self.shared.insert(c);
        }
    }
    fn copy_filter(&mut self, from: &Self, c: i32) {
        if let Some(t) = from.timeline.get(&c) {
            self.timeline.insert(c, t.clone());
        } else {
            self.timeline.remove(&c);
        }
        if let Some(set) = from.slices.get(&c) {
            self.slices.insert(c, set.clone());
        } else {
            self.slices.remove(&c);
        }
    }
}
fn publish_one(
    m: &mut Book,
    mut p: Spec,
    target: Option<u32>,
    total: &mut usize,
    check_only: bool,
) -> Res<u32> {
    let result = summarize(m, &p)?;
    p.extra_header &= p.column.is_some();
    let extra = if p.extra_header {
        let s = p.sheet(m)?;
        Some((
            p.caption.clone().unwrap_or_else(|| {
                format!("{} · {}", OPS[p.op], value(m, s, p.data.top, p.measure))
            }),
            value(m, s, p.data.top, p.column.unwrap()),
        ))
    } else {
        None
    };
    let text = result.text(extra)?;
    let headers = 1 + i32::from(p.extra_header);
    let h = result.rows.len() as i32 + headers;
    let w = result.headings.len() as i32;
    let active = if check_only {
        target.unwrap()
    } else {
        m.get_selected_sheet()
    };
    let (dr, dc) = p.offset;
    let a = area(target.unwrap_or(active), dr + 1, dc + 1, h, w);
    check(&a)?;
    if let Some(s) = target {
        let old = m
            .settings(s)
            .and_then(|d| d.pivot.as_ref())
            .ok_or("No hay resumen en esta hoja")?;
        if s != active
            || old.offset != p.offset
            || (p.sheet(m)? == s
                && p.data.top <= dr + h.max(old.height)
                && p.data.bottom > dr
                && p.data.left <= dc + w.max(old.width)
                && p.data.right > dc)
        {
            return Err("Selecciona la hoja del resumen".into());
        }
        p.height = old.height;
        p.width = old.width;
        for r in 1..=h {
            for c in 1..=w {
                if (r > p.height || c > p.width)
                    && !m.get_cell_content(s, dr + r, dc + c)?.is_empty()
                {
                    return Err(format!(
                        "{} · {}", tr("El resumen ocuparía esta celda. Muévela primero."),
                        addr(dr + r, dc + c)
                    ));
                }
            }
        }
        if m.get_merged_cells(s)?.iter().any(|g| {
            g.row <= dr + h.max(p.height)
                && g.column <= dc + w.max(p.width)
                && g.last_row() > dr
                && g.last_column() > dc
        }) {
            return Err("Separa las celdas combinadas del resumen antes de actualizarlo.".into());
        }
    }
    let previous_size = (p.height, p.width);
    let mut linked = if target.is_some() {
        m.settings(active).unwrap().charts.clone()
    } else {
        vec![]
    };
    p.height = h;
    p.width = w;
    for chart in &mut linked {
        if let Some(idx) = chart.pivot {
            let (block, first) = p.chart_area()?;
            if idx > p.measures.len() {
                return Err(
                    "La medida está vinculada a un gráfico. Cambia el gráfico antes de quitarla."
                        .into(),
                );
            }
            if chart.title == value(m, active, chart.start - 1, chart.values) {
                chart.title = result.headings[(first - block.left) as usize + idx].clone();
            }
            chart.start = block.top + 1;
            chart.end = block.bottom;
            chart.category = block.left;
            chart.values = first + idx as i32;
            if chart.anchor.1 <= block.right && chart.anchor.0 <= block.bottom + 1 {
                chart.anchor.0 = (block.bottom + 2).min(ROWS);
            }
        }
    }
    if check_only {
        return Ok(active);
    }
    let mut ops = 0;
    let applied = (|| -> Res<u32> {
        if target.is_none() {
            let names = m.get_worksheets_properties();
            let title = (1..)
                .map(|i| format!("Resumen {i}"))
                .find(|t| !names.iter().any(|v| v.name.eq_ignore_ascii_case(t)))
                .unwrap();
            m.new_sheet()?;
            ops += 1;
            let s = m.get_selected_sheet();
            m.rename_sheet(s, &title)?;
            ops += 1;
        }
        let s = m.get_selected_sheet();
        let a = area(s, dr + 1, dc + 1, h, w);
        if target.is_some() {
            m.range_clear_all(&area(s, dr + 1, dc + 1, previous_size.0, previous_size.1))?;
            ops += 1;
        }
        paste(m, s, dr + 1, dc + 1, &text, 9)?;
        ops += 1;
        styles::style_table(m, &a, 0, [true, true, true, p.totals])?;
        ops += 1;
        if p.show != 0 || !p.measures.is_empty() || !matches!(p.op, 1 | 5) {
            m.update_range_style(
                &area(s, dr + headers + 1, dc + 2, h - headers, w - 1),
                "num_fmt",
                if p.show != 0 { "0.00%" } else { "#,##0.00" },
            )?;
            ops += 1;
        }
        if target.is_none() {
            m.set_columns_width(s, 1, w, 176.)?;
            ops += 1;
        }
        if target.is_none() {
            m.set_frozen_rows_count(s, 1)?;
            ops += 1;
        }

        p.layout = result.layout;

        let settings = m.settings_mut(s);
        settings.charts = linked;
        settings.pivot = Some(p);
        Ok(s)
    })();
    match applied {
        Ok(s) => {
            *total += ops;
            Ok(s)
        }
        Err(e) => {
            for _ in 0..ops {
                m.undo()?
            }
            m.set_selected_sheet(active)?;
            Err(e)
        }
    }
}

impl Ui {
    fn publish_pivot(self: &Rc<Self>, p: Spec, target: Option<u32>) -> Res<()> {
        let s = publish(&mut self.book.borrow_mut(), p, target)?;
        self.modified();
        self.switch(s);
        self.error("Tabla dinámica   ·   Datos → Actualizar resumen");
        Ok(())
    }
    pub fn refresh_pivot(self: &Rc<Self>) {
        let s = self.sheet.get();
        let Some(p) = self.book.borrow().settings(s).and_then(|d| d.pivot.clone()) else {
            self.error("Selecciona una hoja de tabla dinámica");
            return;
        };
        if let Err(e) = self.publish_pivot(p, Some(s)) {
            self.alert(&e)
        }
    }
    pub fn pivot_dialog(self: &Rc<Self>) {
        let active = self.sheet.get();
        let m = self.book.borrow();
        let current = m.settings(active).and_then(|d| d.pivot.clone());
        let target = current.as_ref().map(|_| active);
        let p = if let Some(p) = current {
            p
        } else {
            let Some(b) = self.table() else { return };
            if b.left >= b.right || b.right - b.left >= 256 || check(&b.range(active)).is_err() {
                self.error(
                    "Selecciona entre 2 y 256 columnas con encabezados y hasta 250.000 celdas.",
                );
                return;
            }
            Spec::new(&m, active, b)
        };
        let Ok(s) = p.sheet(&m) else {
            self.alert("No se encontró el origen");
            return;
        };
        let b = p.data;
        let source = &m.get_worksheets_properties()[s as usize].name;
        let names: Vec<_> = (b.left..=b.right)
            .map(|c| tools::heading(&m, s, b.top, c))
            .collect();
        let end = dim(&m, s).0.max(b.bottom);
        let (d, body) = tools::dialog(self, "Tabla dinámica");
        d.set_default_size(1060, 646);
        d.set_resizable(true);
        let title = label(&format!(
            "{}   ·   {source}   /   {}",
            tr("Origen"),
            styles::range(&b.range(s))
        ));
        title.set_xalign(0.);
        title.add_css_class("heading");
        body.append(&title);
        let panel = Row::new(Horizontal, 18);
        body.append(&panel);
        let side = Row::new(Vertical, 6);
        side.set_width_request(246);
        side.set_hexpand(false);
        let panes = gtk::Stack::new();
        let levels = Row::new(Vertical, 6);
        panes.add_titled(&side, Some("main"), tr("Campos"));
        panes.add_titled(&levels, Some("levels"), tr("Más campos"));
        let tabs = gtk::StackSwitcher::new();
        tabs.set_stack(Some(&panes));
        let sidebar = Row::new(Vertical, 8);
        sidebar.append(&tabs);
        sidebar.append(&panes);
        panel.append(&sidebar);
        let picker = |side: &Row, title: &str, empty: Option<&str>, v: Option<i32>| {
            let l = label(tr(title));
            l.set_xalign(0.);
            l.add_css_class("heading");
            side.append(&l);
            let items: Vec<_> = empty
                .map(tr)
                .into_iter()
                .chain(names.iter().map(String::as_str))
                .collect();
            let dd = tools::dropdown(&items);
            dd.update_property(&[gtk::accessible::Property::Label(tr(title))]);
            dd.set_enable_search(items.len() > 10);
            dd.set_selected(v.map_or(0, |c| (c - b.left) as u32 + u32::from(empty.is_some())));
            side.append(&dd);
            dd
        };
        let detail = picker(&levels, "Subgrupo", Some("Ninguno"), p.detail);
        let deeper = (0..2)
            .map(|i| {
                picker(
                    &levels,
                    &format!("{} {}", tr("Subgrupo"), i + 2),
                    Some("Ninguno"),
                    p.deeper.get(i).copied(),
                )
            })
            .collect::<Vec<_>>();
        for (a, b) in [(&detail, &deeper[0]), (&deeper[0], &deeper[1])] {
            b.set_sensitive(a.selected() > 0);
            let b = b.clone();
            a.connect_selected_notify(move |dd| {
                if dd.selected() == 0 {
                    b.set_selected(0);
                }
                b.set_sensitive(dd.selected() > 0);
            });
        }
        let subgrid = gtk::Grid::builder().column_spacing(6).build();
        let subs = OPS
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let t = gtk::CheckButton::with_label(tr(k));
                t.set_active(p.subtotals.contains(&i));
                subgrid.attach(&t, (i % 2) as i32, (i / 2) as i32, 1, 1);
                t
            })
            .collect::<Vec<_>>();
        let sublabel = label(tr("Subtotales"));
        sublabel.set_xalign(0.);
        sublabel.add_css_class("heading");
        levels.append(&sublabel);
        subgrid.set_sensitive(p.detail.is_some());
        detail.connect_selected_notify({
            let g = subgrid.clone();
            move |dd| g.set_sensitive(dd.selected() > 0)
        });
        levels.append(&subgrid);
        let calculations = Row::new(Vertical, 8);
        panes.add_titled(&calculations, Some("calc"), tr("Cálculos"));
        let help = label(tr(
            "Cada operación usa las sumas del grupo. Si el divisor es cero, la celda queda vacía.",
        ));
        help.set_wrap(true);
        help.set_max_width_chars(30);
        calculations.append(&help);
        let extras = (0..2)
            .map(|i| {
                let init = p.measures.get(i);
                let dd = picker(
                    &calculations,
                    &format!("{} {}", tr("Valores"), i + 2),
                    Some("Ninguno"),
                    init.map(|v| v.field),
                );
                let mut ops = OPS.map(tr).to_vec();
                ops.extend(["Σ  +  Σ", "Σ  −  Σ", "Σ  ×  Σ", "Σ  ÷  Σ"]);
                let agg = tools::dropdown(&ops);
                let other = tools::dropdown(&names.iter().map(String::as_str).collect::<Vec<_>>());
                let title = Entry::builder()
                    .placeholder_text(tr("Nombre del campo"))
                    .max_length(100)
                    .build();
                let calc = init.and_then(|m| m.calc.as_ref());
                agg.set_selected(
                    init.map_or(0, |v| calc.map_or(v.op, |k| OPS.len() + k.operator) as u32),
                );
                if let Some(k) = calc {
                    other.set_selected((k.right - b.left) as u32);
                    title.set_text(init.unwrap().caption.as_deref().unwrap_or_default());
                }
                agg.set_sensitive(init.is_some());
                other.set_visible(calc.is_some());
                title.set_visible(calc.is_some());
                dd.connect_selected_notify({
                    let a = agg.clone();
                    move |d| {
                        a.set_sensitive(d.selected() > 0);
                        if d.selected() == 0 {
                            a.set_selected(0);
                        }
                    }
                });
                agg.connect_selected_notify({
                    let o = other.clone();
                    let t = title.clone();
                    move |d| {
                        let show = d.selected() as usize >= OPS.len();
                        o.set_visible(show);
                        t.set_visible(show);
                    }
                });
                calculations.append(&agg);
                calculations.append(&other);
                calculations.append(&title);
                (dd, agg, other, title)
            })
            .collect::<Vec<_>>();
        let field =
            |title: &str, empty: Option<&str>, v: Option<i32>| picker(&side, title, empty, v);
        let row = field("Filas", None, Some(p.row));
        let column = field("Columnas", Some("Sin columnas"), p.column);
        let measure = field("Valores", None, Some(p.measure));
        let op = tools::dropdown(&OPS.map(tr));
        op.update_property(&[gtk::accessible::Property::Label(tr("Funciones"))]);
        op.set_selected(p.op as u32);
        side.append(&op);
        let filter = field("Filtro", Some("Sin filtro"), p.filter.as_ref().map(|v| v.0));
        let options = tools::dropdown(&[]);
        options.update_property(&[gtk::accessible::Property::Label(tr("Filtro"))]);
        options.set_enable_search(true);
        side.append(&options);
        let visible = gtk::CheckButton::with_label(tr("Solo filas visibles"));
        visible.set_active(p.visible);
        side.append(&visible);
        let totals = gtk::CheckButton::with_label(tr("Totales generales"));
        totals.set_active(p.totals);
        side.append(&totals);
        let extend = gtk::CheckButton::with_label(&format!("{} {end}", tr("Ampliar hasta la fila")));
        extend.set_visible(end > b.bottom);
        side.append(&extend);
        let auto = gtk::CheckButton::with_label(tr("Incluir filas nuevas"));
        auto.set_active(!p.fixed_range);
        side.append(&auto);
        let keep = gtk::CheckButton::with_label(tr("Conservar filtros de Excel"));
        keep.set_active(true);
        keep.set_visible(!p.excluded.is_empty());
        side.append(&keep);
        let right = Row::new(Vertical, 10);
        right.set_hexpand(true);
        panel.append(&right);
        let status = label("");
        status.set_xalign(0.);
        status.add_css_class("heading");
        right.append(&status);
        let controls = Row::new(Horizontal, 8);
        let show = tools::dropdown(&SHOW.map(tr));
        show.set_selected(p.show as u32);
        let sort = tools::dropdown(&ORDER.map(tr));
        sort.set_selected(p.sort as u32);
        for (title, dd) in [("Valores", &show), ("Ordenar", &sort)] {
            dd.set_hexpand(true);
            dd.update_property(&[gtk::accessible::Property::Label(tr(title))]);
            controls.append(&label(tr(title)));
            controls.append(dd);
        }
        right.append(&controls);
        let dates = tools::dropdown(&dates::MODES.map(tr));
        dates.set_selected(p.date_mode as u32);
        let line = Row::new(Horizontal, 8);
        line.append(&label(tr("Fechas")));
        dates.set_hexpand(true);
        line.append(&dates);
        right.append(&line);
        let scroll = gtk::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .min_content_width(315)
            .build();
        right.append(&scroll);
        let note = label(tr(if target.is_some() {
            "Al actualizar se reemplazan las celdas del resumen."
        } else {
            "Se creará una hoja nueva con el resumen."
        }));
        note.set_xalign(0.);
        note.add_css_class("dim-label");
        right.append(&note);
        drop(m);
        let choices = Rc::new(RefCell::new(Vec::<String>::new()));
        let busy = Rc::new(Cell::new(false));
        let draft = {
            let row = row.clone();
            let column = column.clone();
            let measure = measure.clone();
            let op = op.clone();
            let show = show.clone();
            let sort = sort.clone();
            let dates = dates.clone();
            let filter = filter.clone();
            let options = options.clone();
            let choices = choices.clone();
            let keep = keep.clone();
            let visible = visible.clone();
            let totals = totals.clone();
            let extend = extend.clone();
            let detail = detail.clone();
            let deeper = deeper.clone();
            let extras = extras.clone();
            let subs = subs.clone();
            let initial = p.clone();
            Rc::new(move || {
                let mut spec = initial.clone();
                spec.row = b.left + row.selected() as i32;
                spec.column = column.selected().checked_sub(1).map(|v| b.left + v as i32);
                spec.measure = b.left + measure.selected() as i32;
                if spec.measure != initial.measure || op.selected() as usize != initial.op {
                    spec.caption = None;
                }
                spec.op = op.selected() as usize;
                spec.detail = detail.selected().checked_sub(1).map(|v| b.left + v as i32);
                spec.deeper = deeper
                    .iter()
                    .map_while(|d| d.selected().checked_sub(1).map(|i| b.left + i as i32))
                    .collect();
                spec.subtotals = subs
                    .iter()
                    .enumerate()
                    .filter_map(|(i, t)| (spec.detail.is_some() && t.is_active()).then_some(i))
                    .collect();
                spec.measures = extras
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (dd, a, other, title))| {
                        let field = b.left + dd.selected().checked_sub(1)? as i32;
                        let op = a.selected() as usize;
                        if op >= OPS.len() {
                            let right = b.left + other.selected() as i32;
                            let operator = op - OPS.len();
                            let text = title.text();
                            let name = if text.trim().is_empty() {
                                format!(
                                    "{} {} {}",
                                    names[dd.selected() as usize - 1],
                                    MATH[operator],
                                    names[other.selected() as usize]
                                )
                            } else {
                                text.trim().to_string()
                            };
                            return Some(Measure {
                                field,
                                op: 0,
                                caption: Some(name),
                                calc: Some(Calculation { right, operator }),
                            });
                        }
                        let caption = initial
                            .measures
                            .get(i)
                            .filter(|v| v.calc.is_none() && v.op == op && v.field == field)
                            .and_then(|v| v.caption.clone());
                        Some(Measure {
                            calc: None,
                            field,
                            op,
                            caption,
                        })
                    })
                    .collect();
                spec.show = show.selected() as usize;
                spec.sort = sort.selected() as usize;
                spec.fixed_range = !auto.is_active();
                spec.date_mode = dates.selected() as usize;
                spec.filter = filter.selected().checked_sub(1).and_then(|i| {
                    choices
                        .borrow()
                        .get(options.selected() as usize)
                        .map(|v| (b.left + i as i32, v.clone()))
                });
                spec.totals = totals.is_active();
                if !keep.is_active() {
                    spec.excluded.clear()
                }
                spec.visible = visible.is_active();
                if extend.is_active() {
                    spec.data.bottom = end
                }
                spec
            })
        };
        let update = {
            let u = self.clone();
            let draft = draft.clone();
            let options = options.clone();
            let filter = filter.clone();
            let busy = busy.clone();
            let extend = extend.clone();
            Rc::new(move |rebuild: bool| {
                if busy.replace(true) {
                    return;
                }
                let m = u.book.borrow();
                if rebuild {
                    let c = filter.selected();
                    options.set_visible(c > 0);
                    if c > 0 {
                        let field = b.left + c as i32 - 1;
                        let old = draft().filter.or_else(|| p.filter.clone());
                        let items: Vec<_> =
                            (b.top + 1..=if extend.is_active() { end } else { b.bottom })
                                .map(|r| value(&m, s, r, field))
                                .collect::<BTreeSet<_>>()
                                .into_iter()
                                .collect();
                        let idx = items
                            .iter()
                            .position(|t| old.as_ref().is_some_and(|(k, v)| *k == field && v == t))
                            .unwrap_or(0);
                        options.set_model(Some(&gtk::StringList::new(
                            &items.iter().map(|v| group(v)).collect::<Vec<_>>(),
                        )));
                        choices.replace(items);
                        options.set_selected(idx as u32);
                    }
                }
                let spec = draft();
                match summarize(&m, &spec) {
                    Ok(report) => {
                        status.set_text(&format!(
                            "{}   ·   {} {}   ·   {} {}",
                            tr("Vista previa"),
                            report.records,
                            tr("registros"),
                            if spec.detail.is_some() {
                                report.layout.iter().filter(|v| **v == -1).count()
                            } else {
                                report.rows.len() - usize::from(spec.totals)
                            },
                            tr("grupos")
                        ));
                        let body = Row::new(Vertical, 18);
                        body.append(&preview(&report, &spec));
                        if spec.detail.is_none()
                            && spec.measures.is_empty()
                            && spec.show != 2
                            && (spec.totals || spec.column.is_none())
                        {
                            let title = format!(
                                "{} · {} / {}",
                                tr(OPS[spec.op]),
                                value(&m, s, b.top, spec.measure),
                                value(&m, s, b.top, spec.row)
                            );
                            body.append(&comparison(&report, &title, &spec));
                        }
                        scroll.set_child(Some(&body));
                    }
                    Err(e) => {
                        status.set_text(tr("Vista previa"));
                        let l = Label::new(Some(tr(&e)));
                        l.set_wrap(true);
                        scroll.set_child(Some(&l));
                    }
                }
                busy.set(false);
            })
        };
        for (_, _, _, title) in &extras {
            let weak = Rc::downgrade(&update);
            title.connect_changed(move |_| {
                if let Some(f) = weak.upgrade() {
                    f(false)
                }
            });
        }
        for dd in [
            row,
            column,
            measure,
            op,
            show,
            sort,
            dates,
            options,
            filter.clone(),
            detail,
        ]
        .into_iter()
        .chain(deeper)
        .chain(extras.into_iter().flat_map(|(a, b, c, _)| [a, b, c]))
        {
            let rebuild = dd == filter;
            let weak = Rc::downgrade(&update);
            dd.connect_selected_notify(move |_| {
                if let Some(f) = weak.upgrade() {
                    f(rebuild)
                }
            });
        }
        for t in [totals, visible, keep, extend.clone()]
            .into_iter()
            .chain(subs)
        {
            let rebuild = t == extend;
            let weak = Rc::downgrade(&update);
            t.connect_toggled(move |_| {
                if let Some(f) = weak.upgrade() {
                    f(rebuild)
                }
            });
        }
        d.connect_map(move |_| update(true));
        let u = self.clone();
        tools::apply(
            &d,
            &body,
            if target.is_some() {
                "Actualizar tabla"
            } else {
                "Crear tabla dinámica"
            },
            move || u.publish_pivot(draft(), target),
        );
    }
}
fn comparison(report: &Summary, title: &str, p: &Spec) -> Row {
    let body = Row::new(Vertical, 9);
    let mut items: Vec<_> = report
        .rows
        .iter()
        .take(report.rows.len() - usize::from(p.totals))
        .filter_map(|(key, v)| Some((key, v.last().copied().flatten()?)))
        .collect();
    items.sort_by(|a, b| b.1.total_cmp(&a.1));
    let max = items.iter().map(|(_, n)| n.abs()).fold(0., f64::max);
    let heading = label(&if items.len() > 6 {
        format!("{title}   ·   {}", tr("6 mayores"))
    } else {
        title.into()
    });
    heading.add_css_class("heading");
    heading.set_xalign(0.);
    body.append(&heading);
    for (key, n) in items.into_iter().take(6) {
        let row = Row::new(Horizontal, 12);
        let l = label(key);
        l.set_width_chars(13);
        l.set_max_width_chars(13);
        l.set_xalign(0.);
        l.set_tooltip_text(Some(key));
        row.append(&l);
        let bar = gtk::ProgressBar::new();
        bar.set_valign(gtk::Align::Center);
        bar.set_hexpand(true);
        if max > 0. {
            bar.set_fraction(n.abs() / max)
        }
        if n < 0. {
            bar.add_css_class("negative");
            bar.set_inverted(true);
        }
        bar.add_css_class("summary");
        row.append(&bar);
        let amount = label(&display_value(n, p));
        amount.set_width_chars(12);
        amount.set_max_width_chars(12);
        amount.set_xalign(1.);
        row.append(&amount);
        body.append(&row);
    }
    body
}
fn display_value(x: f64, p: &Spec) -> String {
    if p.show != 0 {
        format!("{:.2}%", x * 100.).replace('.', ",")
    } else if matches!(p.op, 1 | 5) {
        number(x)
    } else {
        format!("{x:.2}").replace('.', ",")
    }
}
fn preview(report: &Summary, p: &Spec) -> gtk::Grid {
    let totals = p.totals;
    let grid = gtk::Grid::new();
    grid.set_valign(gtk::Align::Start);
    let cell = |r: i32, c: i32, t: &str, head: bool| {
        let l = label(t);
        l.set_tooltip_text(Some(t));
        l.set_xalign(if c == 0 { 0. } else { 1. });
        l.set_width_chars(if c == 0 { 12 } else { 8 });
        l.set_max_width_chars(19);
        l.set_hexpand(true);
        l.add_css_class(if head {
            "pivot-head"
        } else if r % 2 == 0 {
            "pivot-band"
        } else {
            "pivot-cell"
        });
        grid.attach(&l, c, r, 1, 1)
    };
    for (i, k) in report.headings.iter().take(16).enumerate() {
        cell(0, i as i32, k, true)
    }
    let n = report.rows.len();
    for (i, (k, values)) in report.rows.iter().enumerate().take(30) {
        let head = (totals && i == n - 1) || report.layout.get(i).is_some_and(|v| *v != -1);
        let r = i as i32 + 1;
        cell(r, 0, k, head);
        for (j, v) in values.iter().take(15).enumerate() {
            let op = report
                .layout
                .get(i)
                .filter(|o| **o >= 0)
                .map(|o| *o as usize % 16)
                .unwrap_or_else(|| p.all()[j % (1 + p.measures.len())].op);
            let t = v
                .map(|x| {
                    if p.show != 0 {
                        display_value(x, p)
                    } else if matches!(op, 1 | 5) {
                        number(x)
                    } else {
                        format!("{x:.2}").replace('.', ",")
                    }
                })
                .unwrap_or_default();
            cell(r, j as i32 + 1, &t, head)
        }
    }
    if n > 30 || report.headings.len() > 16 {
        grid.attach(
            &label(tr("Vista parcial · La hoja incluirá el resumen completo")),
            0,
            31,
            3,
            1,
        )
    }
    grid
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn native_only(bytes: Vec<u8>) -> Vec<u8> {
        use std::io::{Cursor, Read, Write};
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for i in 0..zip.len() {
            let mut file = zip.by_index(i).unwrap();
            let name = file.name().unwrap().into_owned();
            if name.starts_with("xl/worksheets/sheet") || name.starts_with("xl/charts/chart") {
                let mut xml = String::new();
                file.read_to_string(&mut xml).unwrap();
                if let Some(start) = xml.find("<c:extLst>") {
                    let end =
                        start + xml[start..].find("</c:extLst>").unwrap() + "</c:extLst>".len();
                    xml.replace_range(start..end, "");
                }
                if let Some(start) = xml.find(r#"<ext uri="urn:helion:pivot:1""#) {
                    let end = start + xml[start..].find("</ext>").unwrap() + 6;
                    xml.replace_range(start..end, "");
                }
                out.start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                out.write_all(xml.as_bytes()).unwrap();
            } else {
                out.raw_copy_file(file).unwrap();
            }
        }
        out.finish().unwrap().into_inner()
    }
    fn spec(m: &Book) -> Spec {
        let mut p = Spec::new(m, 0, Block::from(&area(0, 1, 1, 9, 7)));
        assert_eq!((p.row, p.measure), (2, 6));
        p.column = Some(3);
        p
    }
    #[test]
    fn numeric_aggregations() {
        let mut st = Stats::default();
        for v in [2., 4., 6.] {
            st.add(&CellValue::Number(v));
        }
        st.add(&CellValue::String("x".into()));
        for (op, n) in [12., 4., 4., 2., 6., 3., 48., 2., 4.]
            .into_iter()
            .enumerate()
        {
            assert_eq!(st.result(op), Some(n));
        }
        let mut sums = Stats::default();
        for n in [1e16, 1., -1e16] {
            sums.add(&CellValue::Number(n));
        }
        assert_eq!(sums.result(0), Some(1.));
    }
    #[test]
    fn percentages_and_ranking() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.sort = 1;
        p.totals = false;
        let sum = |row: &Vec<Option<f64>>| row.iter().flatten().sum::<f64>();
        let raw = summarize(&m, &p).unwrap();
        assert!(raw.rows.windows(2).all(|r| sum(&r[0].1) >= sum(&r[1].1)));
        p.show = 2;
        let r = summarize(&m, &p).unwrap();
        assert!(r.rows.iter().all(|(_, v)| (sum(v) - 1.).abs() < 1e-12));
        p.show = 3;
        let r = summarize(&m, &p).unwrap();
        for i in 0..r.headings.len() - 1 {
            assert!((r.rows.iter().filter_map(|(_, v)| v[i]).sum::<f64>() - 1.).abs() < 1e-12);
        }
        p.show = 1;
        p.totals = true;
        let s = publish(&mut m, p, None).unwrap();
        let copy = decode(&encode(&m).unwrap()).unwrap();
        let p = copy.settings(s).unwrap().pivot.as_ref().unwrap();
        assert_eq!((p.show, p.sort), (1, 1));
        assert!(value(&copy, s, p.height, p.width).contains("100"));
        assert!(matches!(
            copy.get_model()
                .get_cell_value_by_index(s, p.height, p.width),
            Ok(CellValue::Number(1.))
        ));
    }
    #[test]
    fn aggregate() {
        let m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        for (op, total) in [3260., 8., 407.5, 96., 900.].into_iter().enumerate() {
            p.op = op;
            let r = summarize(&m, &p).unwrap();
            assert_eq!(*r.rows.last().unwrap().1.last().unwrap(), Some(total));
        }
        p.op = 0;
        p.filter = Some((7, "Pendiente".into()));
        assert_eq!(summarize(&m, &p).unwrap().records, 2);
    }
    #[test]
    fn shared_filters_roundtrip_and_rollback() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.column = None;
        let first = publish(&mut m, p.clone(), None).unwrap();
        p.row = 3;
        let second = publish(&mut m, p, None).unwrap();
        let mut other = spec(&m);
        other.column = None;
        let third = publish(&mut m, other, None).unwrap();
        m.set_selected_sheet(first).unwrap();
        let get = |book: &Book, s| book.settings(s).unwrap().pivot.clone().unwrap();
        let mut p = get(&m, first);
        p.set_connections(
            7,
            Some(
                [first, second]
                    .map(|s| m.get_model().workbook.worksheets[s as usize].sheet_id)
                    .into(),
            ),
        );
        p.floating.insert(7, (540, 36));
        p.slices.insert(7, BTreeSet::from(["Enviado".to_string()]));
        publish(&mut m, p, Some(first)).unwrap();
        assert_eq!(m.get_selected_sheet(), first);
        assert_eq!(get(&m, second).slices, get(&m, first).slices);
        assert_eq!(get(&m, second).height, 4);
        m.travel(true).unwrap();
        assert_eq!(get(&m, second).height, 6);
        assert!(get(&m, first).shared.is_empty());
        m.travel(false).unwrap();
        assert_eq!(get(&m, second).height, 4);
        let data = encode_named(&m, "Helion-Sheets-RC23-Compartido.xlsx").unwrap();
        if let Some(path) = std::env::var_os("SHEETS_SHARED_SAMPLE") {
            std::fs::write(path, &data).unwrap();
        }
        for bytes in [data.clone(), native_only(data)] {
            let mut copy = decode(&bytes).unwrap();
            copy.set_selected_sheet(first).unwrap();
            let mut p = get(&copy, first);
            assert!(p.shared.contains(&7));
            assert!(get(&copy, second).shared.contains(&7));
            assert!(!get(&copy, third).shared.contains(&7));
            assert!(get(&copy, third).slices.is_empty());
            assert_eq!(p.connections[&7].len(), 2);
            p.slices.clear();
            copy.set_user_input(second, 5, 1, "Reserva").unwrap();
            let prior = value(&copy, first, 2, 2);
            assert!(publish(&mut copy, p.clone(), Some(first)).is_err());
            assert_eq!(value(&copy, first, 2, 2), prior);
            assert_eq!(value(&copy, second, 5, 1), "Reserva");
            assert!(!get(&copy, first).slices.is_empty());
            copy.range_clear_all(&area(second, 5, 1, 1, 1)).unwrap();
            assert_eq!(copy.get_cell_content(first, 5, 1).unwrap(), "");
            assert_eq!(copy.get_cell_content(second, 5, 1).unwrap(), "");
            publish(&mut copy, p, Some(first)).unwrap();
            for s in [first, second] {
                assert_eq!(get(&copy, s).height, if s == first { 5 } else { 6 });
                assert_eq!(summarize(&copy, &get(&copy, s)).unwrap().records, 8);
            }
            let mut draft = get(&copy, first);
            draft.set_connections(7, Some([copy.id(first), copy.id(third)].into()));
            draft.slices.insert(7, BTreeSet::from(["Enviado".into()]));
            publish(&mut copy, draft, Some(first)).unwrap();
            assert!(get(&copy, second).shared.is_empty());
            assert!(get(&copy, second).slices.is_empty());
            assert_eq!(get(&copy, third).slices, get(&copy, first).slices);
            copy.travel(true).unwrap();
            assert!(get(&copy, second).shared.contains(&7));
            assert!(get(&copy, third).shared.is_empty());
        }
    }
    #[test]
    fn two_native_slicers_without_chart() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.floating.insert(2, (100, 150));
        p.floating.insert(7, (400, 200));
        p.slices.insert(7, BTreeSet::from(["Enviado".into()]));
        let sheet = publish(&mut m, p, None).unwrap();
        let bytes = encode(&m).unwrap();
        if let Some(path) = std::env::var_os("SHEETS_PANELS_SAMPLE") {
            std::fs::write(path, &bytes).unwrap();
        }
        let copy = decode(&native_only(bytes)).unwrap();
        let p = copy.settings(sheet).unwrap().pivot.as_ref().unwrap();
        assert_eq!(p.floating[&7], (400, 200));
        assert_eq!(p.floating[&2], (100, 150));
        assert_eq!(p.slices[&7], BTreeSet::from(["Enviado".into()]));
        assert_eq!(summarize(&copy, p).unwrap().records, 3);
    }

    #[test]
    fn calculated_slices_and_linked_chart() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.column = Some(7);
        p.measures.push(Measure {
            field: 6,
            op: 0,
            caption: Some("Precio medio".into()),
            calc: Some(Calculation {
                right: 4,
                operator: 3,
            }),
        });
        let report = summarize(&m, &p).unwrap();
        assert_eq!(
            report.rows.last().unwrap().1.last(),
            Some(&Some(3260. / 41.))
        );
        let sheet = publish(&mut m, p, None).unwrap();
        let mut p = m.settings(sheet).unwrap().pivot.clone().unwrap();
        let (b, first) = p.chart_area().unwrap();
        m.settings_mut(sheet).charts.push(charts::Chart {
            pivot: Some(1),
            title: "Precio medio por zona".into(),
            kind: 0,
            palette: 0,
            finish: 1,
            depth: false,
            projection: Default::default(),
            labels: true,
            start: b.top + 1,
            end: b.bottom,
            category: b.left,
            values: first + 1,
            anchor: (7, 1),
        });
        p.floating.insert(2, (520, 36));
        p.slices
            .insert(7, BTreeSet::from(["Enviado".into(), "Listo".into()]));
        p.slices
            .insert(2, BTreeSet::from(["Centro".into(), "Norte".into()]));
        publish(&mut m, p, Some(sheet)).unwrap();
        let bytes = encode(&m).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut zip.by_name("xl/charts/chart1.xml").unwrap(), &mut xml)
            .unwrap();
        assert!(xml.contains("<c:name>[Libro.xlsx]Resumen 1!HelionPivot2</c:name>"));
        drop(zip);
        assert_eq!(
            decode(&bytes)
                .unwrap()
                .settings(sheet)
                .unwrap()
                .pivot
                .as_ref()
                .unwrap()
                .floating[&2],
            (520, 36)
        );
        if let Some(path) = std::env::var_os("SHEETS_CALC_SAMPLE") {
            std::fs::write(path, &bytes).unwrap();
        }
        for data in [bytes.clone(), native_only(bytes)] {
            let mut copy = decode(&data).unwrap();
            let d = copy.settings(sheet).unwrap();
            let mut p = d.pivot.clone().unwrap();
            let ch = &d.charts[0];
            assert_eq!(p.floating.get(&2), Some(&(520, 36)));
            assert_eq!(p.slices[&2].len(), 2);
            assert_eq!((ch.pivot, ch.start, ch.end, ch.values), (Some(1), 2, 3, 7));
            assert_eq!(
                ch.points(&copy, sheet, false),
                vec![
                    ("Centro".into(), Some(103.)),
                    ("Norte".into(), Some(726. / 13.))
                ]
            );
            let r = summarize(&copy, &p).unwrap();
            assert_eq!(r.records, 5);
            assert_eq!(r.rows.last().unwrap().1.last(), Some(&Some(1550. / 21.)));
            p.slices.clear();
            p.excluded.clear();
            copy.set_selected_sheet(sheet).unwrap();
            publish(&mut copy, p, Some(sheet)).unwrap();
            let ch = &copy.settings(sheet).unwrap().charts[0];
            assert_eq!((ch.end, ch.values), (4, 9));
            assert_eq!(ch.points(&copy, sheet, false).len(), 3);
        }
    }
    #[test]
    fn calculated_operations() {
        let mut st = Stats::default();
        st.add(&CellValue::Number(12.));
        st.operand(&CellValue::Number(4.));
        for (operator, v) in [16., 8., 48., 3.].into_iter().enumerate() {
            assert_eq!(
                st.evaluate(0, Some(&Calculation { operator, right: 2 })),
                Some(v)
            );
        }
        st.operand(&CellValue::Number(-4.));
        assert_eq!(
            st.evaluate(
                0,
                Some(&Calculation {
                    operator: 3,
                    right: 2
                })
            ),
            None
        );
    }
    #[test]
    fn native_four_levels() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.column = None;
        p.detail = Some(7);
        p.deeper = vec![3, 1];
        p.subtotals = vec![0, 1, 2];
        p.measures.push(Measure {
            calc: None,
            field: 4,
            op: 0,
            caption: Some("Unidades".into()),
        });
        let s = publish(&mut m, p, None).unwrap();
        for (i, suffix) in [r#","Producto","Lámpara","Pedido","P-101""#, r#""#]
            .iter()
            .enumerate()
        {
            let f = crate::formulas::translate(
                &m,
                s,
                (i as i32 + 1, 10),
                &format!(
                    r#"=GETPIVOTDATA("Importe",A1,"Zona","Centro","Estado","Enviado"{suffix})"#
                ),
            );
            m.set_user_input(s, i as i32 + 1, 10, &f).unwrap();
        }
        assert_eq!(value(&m, s, 1, 10), "96");
        assert_eq!(value(&m, s, 2, 10), "636");
        let encoded = encode(&m).unwrap();
        assert!(decode(&encoded).unwrap().compatibility.is_empty());
        let bytes = native_only(encoded);
        if let Some(path) = std::env::var_os("SHEETS_NATIVE_SAMPLE") {
            std::fs::write(path, &bytes).unwrap();
        }
        let mut copy = decode(&bytes).unwrap();
        let p = copy.settings(s).unwrap().pivot.clone().unwrap();
        assert_eq!(p.levels(), [2, 7, 3, 1]);
        assert_eq!(p.all().len(), 2);
        assert_eq!(p.subtotals, [0, 1, 2]);
        copy.set_user_input(0, 2, 4, "4").unwrap();
        copy.set_selected_sheet(s).unwrap();
        publish(&mut copy, p, Some(s)).unwrap();
        assert_eq!(value(&copy, s, 1, 10), "128");
        assert_eq!(value(&copy, s, 2, 10), "668");
    }
    #[test]
    fn nested_summary_roundtrip() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        p.detail = Some(3);
        p.column = Some(7);
        p.subtotals = vec![0, 1];
        p.measures.push(Measure {
            calc: None,
            field: 6,
            op: 1,
            caption: Some("Pedidos".into()),
        });
        let s = publish(&mut m, p, None).unwrap();
        let cases = [
            (r#""Pedidos",A1"#, 8.),
            (r#""Importe",A1,"Zona","Centro""#, 824.),
            (r#""Pedidos",A1,"Zona","Centro""#, 3.),
            (
                r#""Importe",A1,"Zona","Norte","Producto","Lámpara","Estado","Enviado""#,
                256.,
            ),
            (r#""Importe",A1,"Zona","Centro","Producto","Lámpara""#, 96.),
        ];
        for (i, (args, _)) in cases.iter().enumerate() {
            let row = i as i32 + 1;
            let f = crate::formulas::translate(&m, s, (row, 20), &format!("=GETPIVOTDATA({args})"));
            m.set_user_input(s, row, 20, &f).unwrap();
        }
        let copy = decode(&encode(&m).unwrap()).unwrap();
        for book in [&m, &copy] {
            for (i, (args, expected)) in cases.iter().enumerate() {
                let actual = value(book, s, i as i32 + 1, 20);
                assert_eq!(actual, expected.to_string(), "{args}");
            }
        }
    }
    #[test]
    fn summary_reference_roundtrip() {
        let mut m = crate::book::spanish_orders().unwrap();
        let p = spec(&m);
        let s = publish(&mut m, p, None).unwrap();
        for (i, suffix) in [
            "",
            r#", "Zona","Centro","Producto","Lámpara""#,
            r#","Zona","Ausente""#,
        ]
        .iter()
        .enumerate()
        {
            let f = crate::formulas::translate(
                &m,
                s,
                (i as i32 + 1, 9),
                &format!(r#"=GETPIVOTDATA("Importe",A1{suffix})"#),
            );
            m.set_user_input(s, i as i32 + 1, 9, &f).unwrap();
        }
        let copy = decode(&encode(&m).unwrap()).unwrap();
        for book in [&m, &copy] {
            assert_eq!(value(book, s, 1, 9), "3260");
            assert_eq!(value(book, s, 2, 9), "96");
            assert!(value(book, s, 3, 9).contains("REF"));
        }
    }
    #[test]
    fn refresh_and_undo() {
        let mut m = overview().unwrap();
        let p = spec(&m);
        let s = publish(&mut m, p, None).unwrap();
        assert_eq!(value(&m, s, 2, 1), tr("Centro"));
        assert_eq!(value(&m, s, 1, 1), tr("Zona"));
        assert_eq!(m.get_cell_content(s, 5, 6).unwrap(), "3260");
        m.travel(true).unwrap();
        assert_eq!(m.get_worksheets_properties().len(), 1);
        m.travel(false).unwrap();
        assert_eq!(value(&m, s, 2, 1), tr("Centro"));
        assert!(m.settings(s).unwrap().pivot.is_some());
        let mut m = decode(&encode(&m).unwrap()).unwrap();
        let p = m.settings(s).unwrap().pivot.clone().unwrap();
        m.set_user_input(0, 2, 4, "4").unwrap();
        m.record(1);
        m.set_selected_sheet(s).unwrap();
        publish(&mut m, p.clone(), Some(s)).unwrap();
        assert_eq!(m.get_cell_content(s, 5, 6).unwrap(), "3292");
        m.travel(true).unwrap();
        assert_eq!(m.get_cell_content(s, 5, 6).unwrap(), "3260");
        m.set_user_input(0, 2, 2, "Oeste").unwrap();
        m.set_user_input(s, 6, 2, "nota").unwrap();
        assert!(publish(&mut m, p, Some(s)).is_err());
        assert_eq!(value(&m, s, 6, 2), "nota");
    }

    #[test]
    fn source_filter_and_structure() {
        let mut m = crate::book::spanish_orders().unwrap();
        let mut p = spec(&m);
        m.settings_mut(0)
            .filter
            .as_mut()
            .unwrap()
            .keep
            .insert(7, BTreeSet::from(["Pendiente".to_string()]));
        let report = summarize(&m, &p).unwrap();
        assert_eq!(report.records, 2);
        assert_eq!(report.rows.last().unwrap().1.last(), Some(&Some(1350.)));
        p.visible = false;
        assert_eq!(summarize(&m, &p).unwrap().records, 8);
        let s = publish(&mut m, p, None).unwrap();
        m.set_selected_sheet(0).unwrap();
        m.restructure(&area(0, 2, 2, 1, 1), false, true).unwrap();
        m.record(1);
        let updated = m.settings(s).unwrap().pivot.clone().unwrap();
        assert_eq!((updated.row, updated.measure), (3, 7));
        assert_eq!(summarize(&m, &updated).unwrap().records, 8);
        m.travel(true).unwrap();
        assert_eq!(m.settings(s).unwrap().pivot.as_ref().unwrap().row, 2);
    }
    #[test]
    fn literals_and_blanks() {
        let mut m = empty();
        paste(&mut m, 0, 1, 1, "Grupo\tPrecio\n'=1+1\t1,5\nA\t\nA\t-2", 9).unwrap();
        let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 4, 2)));
        p.row = 1;
        p.measure = 2;
        p.op = 2;
        let s = publish(&mut m, p, None).unwrap();
        assert_eq!(value(&m, s, 2, 1), "=1+1");
        assert!(
            matches!(m.get_model().get_cell_value_by_index(s,4,2),Ok(CellValue::Number(n)) if n == -0.25)
        );
    }
}
