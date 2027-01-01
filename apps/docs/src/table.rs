use super::*;
use crate::table_style::Look;
use std::ops::Range;

pub const PARA: char = '\u{2029}';
#[derive(Clone, Debug, PartialEq)]
pub struct GridCell {
    pub(crate) numeric: Option<std::sync::Arc<crate::odt::calc::Numeric>>,
    pub odt_box: Option<CellBox>,
    pub span: usize,
    pub fill: Option<u32>,
}
impl Default for GridCell {
    fn default() -> Self {
        Self {
            numeric: None,
            odt_box: None,
            span: 1,
            fill: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GridRow {
    pub odt_left: Option<f64>,
    pub cells: Vec<GridCell>,
    pub widths: Vec<f64>,
    pub height: f64,
    pub repeat: bool,
    pub keep: bool,
    pub start: bool,
    pub look: Look,
}
impl GridRow {
    pub fn normalized(&self, n: usize) -> Self {
        let mut r = self.clone();
        r.cells.resize(n, GridCell::default());
        let size = r.cells.iter().map(|c| c.span).sum::<usize>();
        r.widths.resize(size, 1.);
        r
    }
    pub fn column(&self, j: usize) -> usize {
        self.cells[..j].iter().map(|c| c.span).sum()
    }
    pub fn sizes(&self, width: f64) -> Vec<f64> {
        let sum = self.widths.iter().sum::<f64>();
        self.widths.iter().map(|w| w / sum * width).collect()
    }
    pub fn geometry(&self, width: f64) -> Vec<(f64, f64)> {
        let widths = self.sizes(width);
        let mut x = 0.;
        let mut i = 0;
        self.cells
            .iter()
            .map(|cell| {
                let w = widths[i..i + cell.span].iter().sum::<f64>();
                i += cell.span;
                x += w;
                (x - w, w)
            })
            .collect()
    }
}
#[derive(Clone)]
pub struct RowInfo {
    pub range: Range<usize>,
    pub cells: Vec<Range<usize>>,
    pub row: GridRow,
}
impl Doc {
    pub fn table_start(&self, i: usize) -> bool {
        i == 0
            || self.paras[i - 1].table.is_none()
            || self.paras[i].section.is_some()
            || self.paras[i].table.as_ref().is_some_and(|r| r.start)
    }
    pub fn table_end(&self, i: usize) -> bool {
        self.paras.get(i + 1).is_none_or(|p| p.table.is_none()) || self.table_start(i + 1)
    }
}
pub struct Grid {
    pub first: usize,
    pub rows: Vec<RowInfo>,
    pub i: usize,
    pub j: usize,
}
impl Grid {
    pub fn at(d: &Doc, pos: usize) -> Option<Self> {
        let index = d.index(pos);
        d.paras[index].table.as_ref()?;
        let mut first = index;
        while !d.table_start(first) {
            first -= 1
        }
        let mut start = d.paragraph(pos).start;
        for _ in first..index {
            start = d.paragraph(start - 1).start;
        }
        let mut rows = vec![];
        for k in first..d.paras.len() {
            let range = d.paragraph(start);
            let cells: Vec<_> = d.text[range.clone()]
                .split('\t')
                .scan(start, |at, t| {
                    let r = *at..*at + t.len();
                    *at = r.end + 1;
                    Some(r)
                })
                .collect();
            let row = d.paras[k].table.as_ref()?.normalized(cells.len());
            start = range.end + 1;
            rows.push(RowInfo { range, cells, row });
            if d.table_end(k) {
                break;
            }
        }
        let i = index - first;
        let j = rows[i].cells.partition_point(|r| r.end < pos);
        Some(Self { first, rows, i, j })
    }
    fn current(&self) -> &RowInfo {
        &self.rows[self.i]
    }
}
impl State {
    pub fn insert_table(&mut self, text: &str) {
        self.block(text, |p| p.table = Some(GridRow::default()));
        let first = self.doc.index(self.pos);
        for (k, t) in text.split('\n').enumerate() {
            let mut row = GridRow::default().normalized(t.split('\t').count());
            row.start = k == 0;
            row.repeat = k == 0;
            self.doc().paras[first + k].table = Some(row);
        }
    }
    pub fn table_tab(&mut self, back: bool) {
        let Some(g) = Grid::at(&self.doc, self.pos) else {
            return;
        };
        let row = g.current();
        let target = if back {
            if g.j > 0 {
                Some(row.cells[g.j - 1].start)
            } else if g.i > 0 {
                Some(g.rows[g.i - 1].cells.last().unwrap().start)
            } else {
                None
            }
        } else if g.j + 1 < row.cells.len() {
            Some(row.cells[g.j + 1].start)
        } else if g.i + 1 < g.rows.len() {
            Some(g.rows[g.i + 1].range.start)
        } else {
            None
        };
        if let Some(at) = target {
            self.go(at, false)
        } else if !back {
            let _ = self.table_edit("Añadir fila");
        }
    }
    fn splice(&mut self, r: Range<usize>, s: &str) {
        let f = self.doc.font(r.start);
        self.doc().replace(r, s, &f);
    }
    pub fn table_edit(&mut self, key: &str) -> Result<()> {
        let g = Grid::at(&self.doc, self.pos).ok_or("Coloca el cursor dentro de una tabla.")?;
        let row = g.current();
        let i = g.first + g.i;
        let j = g.j;
        let start = row.cells[j].start;
        let mut dest = start;
        match key {
            "Añadir fila" | "Insertar encima" => {
                let above = key == "Insertar encima";
                let n = row.row.widths.len();
                let mut next = row.row.clone();
                next.cells = vec![GridCell::default(); n];
                next.height = 0.;
                next.repeat = false;
                next.start = false;
                let idx = if above { i } else { i + 1 };
                if above {
                    dest = row.range.start;
                    let section = self.doc().paras[i].section.take();
                    let old = self.doc().paras[i].table.take();
                    self.splice(dest..dest, &format!("{}\n", "\t".repeat(n - 1)));
                    self.doc().paras[i].section = section;
                    let mut old = old.unwrap();
                    next.start = old.start;
                    old.start = false;
                    next.repeat = old.repeat;
                    old.repeat = false;
                    self.doc().paras[i + 1].table = Some(old);
                } else {
                    let at = row.range.end;
                    self.splice(at..at, &format!("\n{}", "\t".repeat(n - 1)));
                    dest = at + 1;
                }
                self.doc().paras[idx].table = Some(next);
            }
            "Eliminar fila" => {
                if g.rows.len() == 1 {
                    self.splice(row.range.clone(), "");
                    self.doc().paras[i].table = None;
                    dest = row.range.start;
                } else if g.i == 0 {
                    let section = self.doc().paras[i].section.take();
                    self.splice(row.range.start..g.rows[1].range.start, "");
                    let p = &mut self.doc().paras[i];
                    p.section = section;
                    let meta = p.table.as_mut().unwrap();
                    meta.start = true;
                    meta.repeat = row.row.repeat;
                    dest = row.range.start;
                } else {
                    self.splice(row.range.start - 1..row.range.end, "");
                    dest = row.range.start - 1;
                }
            }
            "Añadir columna" | "Insertar izquierda" | "Eliminar columna" => {
                let remove = key == "Eliminar columna";
                let mut col = row.row.column(j);
                if key == "Añadir columna" {
                    col += row.row.cells[j].span
                }
                if remove && row.row.widths.len() == 1 {
                    return Err("La tabla necesita al menos una columna.".into());
                }
                if g.rows
                    .iter()
                    .any(|r| r.row.widths.len() != row.row.widths.len())
                {
                    return Err(
                        "Distribuye primero las filas con distinto número de columnas.".into(),
                    );
                }
                for (k, r) in g.rows.iter().enumerate().rev() {
                    let mut meta = r.row.clone();
                    let mut c = 0;
                    let mut x = 0;
                    while c < meta.cells.len() && x + meta.cells[c].span <= col {
                        x += meta.cells[c].span;
                        c += 1
                    }
                    if remove {
                        meta.widths.remove(col);
                        if meta.cells[c].span > 1 {
                            meta.cells[c].span -= 1
                        } else {
                            let range = r.cells[c].clone();
                            self.splice(
                                if c == 0 {
                                    range.start..range.end + 1
                                } else {
                                    range.start - 1..range.end
                                },
                                "",
                            );
                            meta.cells.remove(c);
                        }
                    } else {
                        let mean = meta.widths.iter().sum::<f64>() / meta.widths.len() as f64;
                        meta.widths.insert(col, mean);
                        if x < col {
                            meta.cells[c].span += 1
                        } else {
                            let at = r.cells.get(c).map_or(r.range.end, |v| v.start);
                            self.splice(at..at, "\t");
                            meta.cells.insert(c, GridCell::default());
                        }
                    }
                    self.doc().paras[g.first + k].table = Some(meta);
                }
                let at = self
                    .doc
                    .text
                    .split_inclusive('\n')
                    .take(i)
                    .map(str::len)
                    .sum::<usize>();
                let new = Grid::at(&self.doc, at).unwrap();
                let idx = j + usize::from(key == "Añadir columna");
                dest = new.current().cells[idx.min(new.current().cells.len() - 1)].start;
            }
            "Combinar" => {
                let r = self.selection();
                if r.start < row.range.start || r.end > row.range.end {
                    return Err("Selecciona celdas de una misma fila.".into());
                }
                let a = row.cells.partition_point(|x| x.end < r.start);
                let b = row.cells.partition_point(|x| x.end < r.end).max(a + 1);
                if b >= row.cells.len() {
                    return Err(
                        "Selecciona dos celdas o sitúate a la izquierda de la unión.".into(),
                    );
                }
                let mut meta = row.row.clone();
                meta.cells[a].span = meta.cells[a..=b].iter().map(|c| c.span).sum();
                meta.cells.drain(a + 1..=b);
                for cell in row.cells[a..b].iter().rev() {
                    self.splice(cell.end..cell.end + 1, "\u{2029}");
                }
                self.doc().paras[i].table = Some(meta);
                dest = row.cells[a].start;
            }
            "Dividir" => {
                let mut meta = row.row.clone();
                let span = meta.cells[j].span;
                if span == 1 {
                    return Err("Elige una celda combinada.".into());
                }
                let range = row.cells[j].clone();
                let breaks = self.doc.text[range.clone()]
                    .match_indices(PARA)
                    .take(span - 1)
                    .map(|(k, _)| k + start)
                    .collect::<Vec<_>>();
                self.splice(range.end..range.end, &"\t".repeat(span - 1 - breaks.len()));
                for k in breaks.into_iter().rev() {
                    self.splice(k..k + PARA.len_utf8(), "\t");
                }
                meta.cells[j].span = 1;
                meta.cells
                    .splice(j + 1..j + 1, vec![GridCell::default(); span - 1]);
                self.doc().paras[i].table = Some(meta);
            }
            "Distribuir columnas" | "Distribuir filas" | "Convertir en texto" => {
                let height = g.rows.iter().map(|r| r.row.height).fold(0., f64::max);
                for (k, r) in g.rows.iter().enumerate().rev() {
                    let mut meta = r.row.clone();
                    match key {
                        "Distribuir columnas" => meta.widths.fill(1.),
                        "Distribuir filas" => meta.height = height,
                        _ => {
                            self.doc().paras[g.first + k].table = None;
                            let text = &self.doc.text[r.range.clone()];
                            for at in text
                                .match_indices(PARA)
                                .map(|(idx, _)| r.range.start + idx)
                                .collect::<Vec<_>>()
                                .into_iter()
                                .rev()
                            {
                                self.splice(at..at + 3, "\n");
                            }
                            continue;
                        }
                    }
                    self.doc().paras[g.first + k].table = Some(meta);
                }
                dest = g.rows[0].range.start;
            }
            _ => return Err("Acción desconocida".into()),
        }
        self.go(dest, false);
        Ok(())
    }
}

impl State {
    pub fn resize_table(&mut self, edge: layout::Edge, dx: f64, dy: f64) {
        let at = self
            .doc
            .text
            .split_inclusive('\n')
            .take(edge.row)
            .map(str::len)
            .sum();
        let Some(g) = Grid::at(&self.doc, at) else {
            return;
        };
        if edge.col == 0 {
            self.doc().paras[edge.row].table.as_mut().unwrap().height =
                (edge.height + dy).clamp(0., 1500.);
            return;
        }
        let mut widths = g.current().row.sizes(edge.width);
        let j = edge.col;
        if j >= widths.len() {
            return;
        }
        let min = 16f64.min((widths[j - 1] + widths[j]) * 0.45);
        let change = dx.clamp(min - widths[j - 1], widths[j] - min);
        widths[j - 1] += change;
        widths[j] -= change;
        for (k, r) in g.rows.iter().enumerate() {
            if r.row.widths.len() == widths.len() {
                self.doc().paras[g.first + k]
                    .table
                    .as_mut()
                    .unwrap()
                    .widths
                    .clone_from(&widths)
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellBox {
    pub indent: Option<f64>,
    pub writing_mode: Option<&'static str>,
    pub padding: Option<f64>,
    pub side_padding: [Option<f64>; 4],
    pub borders: [Option<(f64, u32, &'static str)>; 4],
    pub double_widths: [Option<[f64; 3]>; 4],
}
