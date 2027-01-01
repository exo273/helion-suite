use super::*;
use serde::{Deserialize, Serialize};
pub const LIMIT: &str = "Máximo 80 filas y 32 columnas";
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CellMetrics {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<CellFill>,
    pub row: usize,
    pub col: usize,
    // Points, clockwise from the top.
    pub padding: [Option<f64>; 4],
    pub widths: [Option<f64>; 4],
}
pub type Rows = Vec<Vec<String>>;
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Style {
    #[serde(skip_serializing_if = "table_style::Look::original")]
    pub look: table_style::Look,
    pub heights: Vec<f64>,
    pub widths: Vec<f64>,
    // Impress rounds individual column widths independently of the frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_grid_width: Option<f64>,
    pub vertical: Vec<(usize, usize, usize)>,
    pub edges: Vec<(usize, usize, [String; 4])>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub series_colors: Vec<String>,
    // Sparse overrides. Middle is the native default, true means bottom.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alignment: Vec<(usize, usize, bool)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub metrics: Vec<CellMetrics>,
    pub series: Vec<String>,
    pub legend: bool,
    pub axes: bool,
    pub unit: String,
    pub stacked: bool,
    pub hide_labels: bool,
}
impl Style {
    pub fn valid(&self) -> bool {
        self.odp_grid_width.is_none_or(|v| v.is_finite() && v > 0.)
            && self.metrics.iter().all(|m| {
                m.fill.as_ref().is_none_or(CellFill::valid)
                    && m.row < 80
                    && m.col < 32
                    && m.padding
                        .iter()
                        .chain(&m.widths)
                        .flatten()
                        .all(|x| (0.0..=1000.).contains(x))
            })
            && self
                .widths
                .iter()
                .chain(&self.heights)
                .all(|v| (0.000001..=1e10).contains(v))
            && self
                .vertical
                .iter()
                .all(|&(r, k, h)| r < 80 && k < 32 && (1..=80).contains(&h))
    }
}
pub fn supported(o: &Obj) -> bool {
    matches!(o.kind.as_str(), "table" | "column" | "plot" | "bar" | "pie")
}
pub fn check(text: &str) -> Res<()> {
    if text.split('\n').count() > 80 || text.split('\n').any(|l| l.split('\t').count() > 32) {
        return Err(tr(LIMIT).into());
    }
    Ok(())
}
fn rectangular(mut rows: Rows) -> Rows {
    let n = rows.iter().map(Vec::len).max().unwrap_or(1);
    for row in &mut rows {
        row.resize(n, String::new())
    }
    rows
}
pub fn set(o: &mut Obj, rows: Rows) -> Res<()> {
    let rows = rectangular(rows);
    let h = rows.len();
    let w = rows[0].len();
    if h > 80 || w > 32 {
        return Err(tr(LIMIT).into());
    }
    if o.kind == "pie" && w > 2 {
        return Err(tr("El gráfico circular admite una serie").into());
    }
    o.text = rows
        .iter()
        .map(|r| r.join("\t"))
        .collect::<Vec<_>>()
        .join("\n");
    o.sheet.heights.truncate(h);
    o.sheet.metrics.retain(|m| m.row < h && m.col < w);
    o.sheet.alignment.retain(|&(r, k, _)| r < h && k < w);
    o.sheet.widths.truncate(w);
    o.sheet.series.truncate(w.saturating_sub(1));
    o.cells.retain_mut(|(r, k, n, _)| {
        *n = (*n).min(w.saturating_sub(*k));
        *r < h && *n > 0
    });
    o.sheet.vertical.retain_mut(|(r, k, n)| {
        *n = (*n).min(h.saturating_sub(*r));
        *k < w && *n > 1
    });
    o.sheet.edges.retain(|(r, k, _)| *r < h && *k < w);
    Ok(())
}
pub fn resize(o: &mut Obj, key: &str) -> Res<()> {
    let mut rows = rectangular(o.rows());
    let n = rows[0].len();
    let table = o.kind == "table";
    match key {
        "+ Fila" => {
            let mut line = vec![if table { String::new() } else { "0".into() }; n];
            if !table {
                line[0] = "X".into()
            }
            rows.push(line)
        }
        "− Fila" if rows.len() > 1 => {
            rows.pop();
        }
        "+ Columna" => {
            for line in &mut rows {
                line.push(if table { String::new() } else { "0".into() })
            }
        }
        "− Columna" if n > if table { 1 } else { 2 } => {
            for line in &mut rows {
                line.pop();
            }
        }
        _ => return Ok(()),
    }
    set(o, rows)
}
fn tsv(s: &str) -> Rows {
    let clean = s.replace("\r\n", "\n").replace('\r', "\n");
    let mut rows = vec![];
    let mut line = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = clean
        .strip_suffix('\n')
        .unwrap_or(&clean)
        .chars()
        .peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"')
            }
            '"' if field.is_empty() || quoted => quoted = !quoted,
            '\t' | '\n' if quoted => field.push(' '),
            '\t' | '\n' => {
                line.push(std::mem::take(&mut field));
                if ch == '\n' {
                    rows.push(std::mem::take(&mut line))
                }
            }
            _ => field.push(ch),
        }
    }
    line.push(field);
    rows.push(line);
    rows
}
fn paste(o: &mut Obj, r: usize, k: usize, s: &str) -> Res<()> {
    let mut v = tsv(s);
    let chart = o.kind != "table";
    let header = chart
        && r == 0
        && k == 0
        && v.len() > 1
        && v[0].len() > 1
        && v[0][1..].iter().all(|a| number(a).is_none());
    let names = if header {
        Some(v.remove(0)[1..].to_vec())
    } else {
        None
    };
    let w = k + v.iter().map(Vec::len).max().unwrap_or(1);
    let h = r + v.len();
    if h > 80 || w > 32 {
        return Err(tr(LIMIT).into());
    }
    let mut rows = if chart && r == 0 && k == 0 && w >= 2 && h > 1 {
        vec![]
    } else {
        o.rows()
    };
    rows.resize_with(h.max(rows.len()), Vec::new);
    for row in &mut rows {
        row.resize_with(w.max(row.len()), || {
            if chart { "0".into() } else { String::new() }
        })
    }
    for (i, line) in v.into_iter().enumerate() {
        for (j, value) in line.into_iter().enumerate() {
            rows[r + i][k + j] = value
        }
    }
    set(o, rows)?;
    if let Some(names) = names {
        o.sheet.series = names;
        o.sheet.legend = true
    }
    Ok(())
}
pub fn lengths(v: &[f64], n: usize, total: f64) -> Vec<f64> {
    let mut sizes = v.to_vec();
    sizes.resize(n, 1.);
    let sum = sizes.iter().sum::<f64>();
    for x in &mut sizes {
        *x = total * (*x / sum)
    }
    sizes
}
pub struct CellBox {
    pub r: usize,
    pub k: usize,
    pub h: usize,
    pub w: usize,
    pub xywh: [f64; 4],
    pub bg: String,
    pub edges: Option<[String; 4]>,
}
impl CellBox {
    pub fn contains(&self, r: usize, k: usize) -> bool {
        (self.r..self.r + self.h).contains(&r) && (self.k..self.k + self.w).contains(&k)
    }
    pub fn content(&self, rows: &Rows) -> String {
        rows.iter()
            .skip(self.r)
            .take(self.h)
            .flat_map(|row| row.iter().skip(self.k).take(self.w))
            .filter(|v| !v.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    }
}
pub fn boxes(o: &Obj, rows: &Rows) -> Vec<CellBox> {
    let n = rows.len();
    let m = rows.iter().map(Vec::len).max().unwrap_or(1);
    let ws = lengths(&o.sheet.widths, m, o.w);
    let hs = lengths(&o.sheet.heights, n, o.h);
    let mut seen = vec![vec![false; m]; n];
    let mut cells = vec![];
    for r in 0..n {
        for k in 0..m {
            if seen[r][k] {
                continue;
            }
            let info = o.cells.iter().find(|v| v.0 == r && v.1 == k);
            let w = info.map_or(1, |v| v.2.clamp(1, m - k));
            let h = o
                .sheet
                .vertical
                .iter()
                .find(|v| v.0 == r && v.1 == k)
                .map_or(1, |v| v.2.clamp(1, n - r));
            for line in &mut seen[r..r + h] {
                line[k..k + w].fill(true)
            }
            let bg = info.map(|v| v.3.clone()).unwrap_or_default();
            let edges = o
                .sheet
                .edges
                .iter()
                .find(|v| v.0 == r && v.1 == k)
                .map(|v| v.2.clone());
            cells.push(CellBox {
                r,
                k,
                h,
                w,
                xywh: [
                    ws[..k].iter().sum(),
                    hs[..r].iter().sum(),
                    ws[k..k + w].iter().sum(),
                    hs[r..r + h].iter().sum(),
                ],
                bg,
                edges,
            })
        }
    }
    cells
}
fn number(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}
pub struct Chart {
    pub names: Vec<String>,
    pub categories: Vec<String>,
    pub values: Vec<Vec<f64>>,
}
pub fn chart(o: &Obj) -> Option<Chart> {
    if !supported(o) || o.kind == "table" {
        return None;
    }
    let rows = o.rows();
    let n = rows[0].len().checked_sub(1)?;
    if n == 0 || o.kind == "pie" && n > 1 {
        return None;
    }
    let mut values = vec![];
    let mut categories = vec![];
    for row in rows {
        if row.len() != n + 1 {
            return None;
        }
        let nums = row[1..]
            .iter()
            .map(|v| number(v))
            .collect::<Option<Vec<_>>>()?;
        if nums
            .iter()
            .any(|v| v.abs() > 1e100 || o.kind == "pie" && *v < 0.)
        {
            return None;
        }
        categories.push(row[0].clone());
        values.push(nums)
    }
    let names = (0..n).map(|j| series_name(o, j)).collect();
    Some(Chart {
        names,
        categories,
        values,
    })
}
fn series_name(o: &Obj, j: usize) -> String {
    o.sheet
        .series
        .get(j)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("{} {}", tr("Serie"), j + 1))
}

fn on_paste(entry: &gtk::Entry, f: impl Fn(&str) + 'static) {
    let key = gtk::EventControllerKey::new();
    key.set_propagation_phase(gtk::PropagationPhase::Capture);
    let f = Rc::new(f);
    key.connect_key_pressed(move |ctrl, k, _, mods| {
        if k == gdk::Key::v && mods.contains(gdk::ModifierType::CONTROL_MASK) {
            let w = ctrl.widget().unwrap();
            let f = f.clone();
            gtk::prelude::WidgetExt::clipboard(&w).read_text_async(
                gio::Cancellable::NONE,
                move |res| {
                    if let Ok(Some(t)) = res
                        && w.is_mapped()
                    {
                        if t.contains(['\t', '\n']) {
                            f(&t)
                        } else if let Ok(e) = w.downcast::<gtk::Entry>() {
                            e.delete_selection();
                            let mut pos = e.position();
                            e.insert_text(&t, &mut pos);
                            e.set_position(pos)
                        }
                    }
                },
            );
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    entry.add_controller(key)
}
pub fn paste_selected(u: &Rc<Ui>, cb: &gdk::Clipboard) -> bool {
    let Some((j, o)) = tools::selected(u) else {
        return false;
    };
    if !supported(&o)
        || !cb.formats().contain_mime_type("text/plain")
            && !cb.formats().contain_mime_type("text/plain;charset=utf-8")
    {
        return false;
    }
    let index = u.index.get();
    let weak = Rc::downgrade(u);
    cb.read_text_async(gio::Cancellable::NONE, move |v| {
        if let Ok(Some(text)) = v
            && let Some(u) = weak.upgrade()
            && u.index.get() == index
            && u.deck.borrow().slides[index].objects.get(j) == Some(&o)
        {
            if !text.contains(['\t', '\n']) {
                u.insert(Obj::text(&text, 120., 120., 600., 240., 32., false));
                return;
            }
            let mut obj = o;
            if let Err(e) = paste(&mut obj, 0, 0, &text) {
                u.error(&e);
                return;
            }
            if obj.kind != "table" && chart(&obj).is_none() {
                u.error(tr("Datos no válidos"));
                return;
            }
            u.change(|d, i| d.slides[i].objects[j] = obj)
        }
    });
    true
}
pub fn direct(u: &Rc<Ui>, j: usize, a: f64, b: f64) {
    let o = u.deck.borrow().slides[u.index.get()].objects[j].clone();
    let (cx, cy) = o.center();
    let (dx, dy) = geometry::turn(a - cx, b - cy, -o.angle);
    let (px, py) = (dx + o.w / 2., dy + o.h / 2.);
    let rows = o.rows();
    let Some(cell) = boxes(&o, &rows).into_iter().find(|v| {
        let [l, t, w, h] = v.xywh;
        px >= l && px <= l + w && py >= t && py <= t + h
    }) else {
        return;
    };
    let (r, k) = (cell.r, cell.k);
    edit_at(u, j, o, (r, k))
}
// Change one track without redistributing its delta to the other cells.
fn resize_track(weights: &mut Vec<f64>, total: &mut f64, count: usize, index: usize, value: f64) {
    weights.resize(count, 1.);
    let unit = *total / weights.iter().sum::<f64>();
    weights[index] = value;
    *total = unit * weights.iter().sum::<f64>();
}

fn properties(u: &Rc<Ui>, parent: &gtk::Window, editor: Rc<Editor>) {
    let (r, k) = editor.selected.get();
    let o = editor.draft.borrow().clone();
    let rows = o.rows();
    let n = rows.len();
    let m = rows.iter().map(Vec::len).max().unwrap_or(1);
    let cells = boxes(&o, &rows);
    let Some(c) = cells.iter().find(|c| c.contains(r, k)) else {
        return;
    };
    let (r, k) = (c.r, c.k);
    let (win, col) = tools::dialog(u, "Celda");
    win.set_transient_for(Some(parent));
    col.append(&label(
        &format!("{} {}   ·   {} {}", tr("Fila"), r + 1, tr("Columna"), k + 1),
        "heading",
    ));
    let mut spins = vec![];
    for (name, val, max, step) in [
        ("Combinar filas", c.h as f64, (n - r) as f64, 1.),
        ("Combinar columnas", c.w as f64, (m - k) as f64, 1.),
        (
            "Altura de fila",
            o.sheet.heights.get(r).copied().unwrap_or(1.),
            100.,
            0.1,
        ),
        (
            "Ancho de columna",
            o.sheet.widths.get(k).copied().unwrap_or(1.),
            100.,
            0.1,
        ),
    ] {
        let line = Row::new(Horizontal, 5);
        let l = label(tr(name), "");
        l.set_hexpand(true);
        line.append(&l);
        let b = gtk::SpinButton::with_range(step, max, step);
        b.set_value(val);
        line.append(&b);
        col.append(&line);
        spins.push(b)
    }
    let mut colors = vec![];
    let edges = c
        .edges
        .clone()
        .unwrap_or_else(|| std::array::from_fn(|i| o.sheet.look.line(&o.border, i).to_string()));
    for (i, name) in ["Fondo", "Arriba", "Derecha", "Abajo", "Izquierda"]
        .iter()
        .enumerate()
    {
        let line = Row::new(Horizontal, 5);
        let check = gtk::CheckButton::with_label(tr(name));
        check.set_hexpand(true);
        let v = if i == 0 { &c.bg } else { &edges[i - 1] };
        check.set_active(!v.is_empty());
        let picker = gtk::ColorDialogButton::new(Some(gtk::ColorDialog::new()));
        if let Ok(rgba) = gdk::RGBA::parse(editor.style.color(v)) {
            picker.set_rgba(&rgba)
        }
        let ch = check.clone();
        picker.connect_rgba_notify(move |_| ch.set_active(true));
        line.append(&check);
        line.append(&picker);
        col.append(&line);
        colors.push((check, picker.clone(), v.clone(), picker.rgba()))
    }
    tools::apply(u, &win, &col, move |_| {
        let h = spins[0].value_as_int() as usize;
        let w = spins[1].value_as_int() as usize;
        let get = |i: usize| {
            if colors[i].0.is_active() {
                if colors[i].1.rgba() == colors[i].3 && !colors[i].2.is_empty() {
                    colors[i].2.clone()
                } else {
                    tools::hex(colors[i].1.rgba())
                }
            } else {
                String::new()
            }
        };
        let overlap = |a: usize, b: usize| {
            cells.iter().any(|v| {
                v.r == a && v.k == b && a < r + h && a + v.h > r && b < k + w && b + v.w > k
            })
        };
        {
            let mut o = editor.draft.borrow_mut();
            o.cells.retain(|v| !overlap(v.0, v.1));
            o.sheet.vertical.retain(|v| !overlap(v.0, v.1));
            let bg = get(0);
            if bg != colors[0].2 {
                for m in &mut o.sheet.metrics {
                    if overlap(m.row, m.col) {
                        m.fill = None;
                    }
                }
            }
            o.cells.push((r, k, w, bg));
            if h > 1 {
                o.sheet.vertical.push((r, k, h))
            }
            let updated = std::array::from_fn(|i| get(i + 1));
            if updated != edges {
                o.sheet.edges.retain(|v| v.0 != r || v.1 != k);
                o.sheet.edges.push((r, k, updated));
            }
            let o = &mut *o;
            if spins[2].value() != o.sheet.heights.get(r).copied().unwrap_or(1.) {
                resize_track(&mut o.sheet.heights, &mut o.h, n, r, spins[2].value());
            }
            if spins[3].value() != o.sheet.widths.get(k).copied().unwrap_or(1.) {
                resize_track(&mut o.sheet.widths, &mut o.w, m, k, spins[3].value());
                o.sheet.odp_grid_width = None;
            }
        }
        if get(0) != colors[0].2 && !get(0).is_empty() {
            editor.keep.set_active(true);
        }
        editor.select(r, k);
    })
}
fn column_name(i: usize) -> String {
    let letter = (b'A' + (i % 26) as u8) as char;
    if i < 26 {
        letter.to_string()
    } else {
        format!("A{letter}")
    }
}
// Rebuild styles from visible spans so removing an anchor keeps the
// surviving part of a merged cell and shifts custom borders with it.
fn remove_table_item(o: &mut Obj, row: Option<usize>, col: usize) {
    let mut rows = rectangular(o.rows());
    let (vertical, index, len) = match row {
        Some(r) => (true, r, rows.len()),
        None => (false, col, rows[0].len()),
    };
    if len <= 1 || index >= len {
        return;
    }
    let cells = boxes(o, &rows);
    let sizes = if vertical {
        rows.remove(index);
        &mut o.sheet.heights
    } else {
        for line in &mut rows {
            line.remove(index);
        }
        &mut o.sheet.widths
    };
    o.sheet.metrics.retain_mut(|m| {
        let pos = if vertical { &mut m.row } else { &mut m.col };
        if *pos == index {
            return false;
        }
        if *pos > index {
            *pos -= 1;
        }
        true
    });
    o.sheet.alignment.retain_mut(|(r, k, _)| {
        let pos = if vertical { r } else { k };
        if *pos == index {
            return false;
        }
        if *pos > index {
            *pos -= 1;
        }
        true
    });
    if index < sizes.len() {
        sizes.remove(index);
    }
    o.cells.clear();
    o.sheet.edges.clear();
    o.sheet.vertical.clear();
    for mut cell in cells {
        let (start, span) = if vertical {
            (&mut cell.r, &mut cell.h)
        } else {
            (&mut cell.k, &mut cell.w)
        };
        if index < *start {
            *start -= 1;
        } else if index < *start + *span {
            *span -= 1;
            if *span == 0 {
                continue;
            }
        }
        if cell.w > 1 || !cell.bg.is_empty() {
            o.cells.push((cell.r, cell.k, cell.w, cell.bg));
        }
        if cell.h > 1 {
            o.sheet.vertical.push((cell.r, cell.k, cell.h));
        }
        if let Some(edges) = cell.edges {
            o.sheet.edges.push((cell.r, cell.k, edges));
        }
    }
    set(o, rows).expect("removing a dimension cannot increase the table size");
}
fn fit(o: &Obj, w: f64, h: f64) -> (f64, f64, f64) {
    let z = (w / o.w).min(h / o.h) * 0.94;
    ((w - o.w * z) / 2., (h - o.h * z) / 2., z)
}
// Remove the chosen dimension, keeping custom series names aligned with values.
fn remove_chart_item(o: &mut Obj, row: Option<usize>, col: usize) {
    let mut rows = rectangular(o.rows());
    match row {
        Some(r) if rows.len() > 1 && r < rows.len() => {
            rows.remove(r);
        }
        None if rows[0].len() > 2 && col > 0 && col < rows[0].len() => {
            for line in &mut rows {
                line.remove(col);
            }
            if col <= o.sheet.series.len() {
                o.sheet.series.remove(col - 1);
            }
        }
        _ => return,
    }
    let _ = set(o, rows);
}
struct Editor {
    dimensions: Option<[gtk::SpinButton; 2]>,
    address: Label,
    keep: gtk::CheckButton,
    view: DrawingArea,
    legend: gtk::CheckButton,
    style: Rc<Deck>,
    finish: Rc<Cell<surface::Finish>>,

    draft: Rc<RefCell<Obj>>,
    grid: gtk::Grid,
    selected: Cell<(usize, usize)>,
    error: Label,
}
impl Editor {
    fn select(&self, r: usize, k: usize) {
        self.selected.set((r, k));
        if let Some(spins) = &self.dimensions {
            let o = self.draft.borrow();
            spins[0].set_value(o.sheet.widths.get(k).copied().unwrap_or(1.));
            spins[1].set_value(o.sheet.heights.get(r).copied().unwrap_or(1.));
        }
        self.address
            .set_text(&format!("{}  {}{}", tr("Celda"), column_name(k), r + 1));
        self.view.queue_draw();
    }
    fn focus(&self, r: usize, k: usize) {
        if let Some(e) = self
            .grid
            .child_at(k as i32 + 1, r as i32 + 1)
            .and_then(|w| w.downcast::<gtk::Entry>().ok())
        {
            e.grab_focus();
            e.select_region(0, -1);
        }
    }
    fn table_preview(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.view.set_draw_func(move |_, c, w, h| {
            let Some(p) = weak.upgrade() else { return };
            let mut o = p.draft.borrow().clone();
            o.x = 0.;
            o.y = 0.;
            o.angle = 0.;
            let (x, y, z) = fit(&o, w as f64, h as f64);
            shapes::path(c, "roundRect", w as f64, h as f64);
            render::color(c, p.style.color("paper"));
            c.fill().unwrap();
            c.translate(x, y);
            c.scale(z, z);
            render::draw(c, &p.style, &o, 0);
            let (r, k) = p.selected.get();
            if let Some(cell) = boxes(&o, &o.rows()).iter().find(|v| v.contains(r, k)) {
                let [l, t, w, h] = cell.xywh;
                c.rectangle(l, t, w, h);
                c.set_source_rgba(0.1, 0.5, 1., 0.14);
                c.fill_preserve().unwrap();
                c.set_source_rgb(0.1, 0.5, 1.);
                c.set_line_width(2. / z);
                c.stroke().unwrap();
            }
        });
        let weak = Rc::downgrade(self);
        let tap = gtk::GestureClick::new();
        tap.connect_pressed(move |_, _, x, y| {
            let Some(p) = weak.upgrade() else { return };
            let o = p.draft.borrow();
            let (dx, dy, z) = fit(&o, p.view.width() as f64, p.view.height() as f64);
            let (a, b) = ((x - dx) / z, (y - dy) / z);
            if let Some(cell) = boxes(&o, &o.rows()).into_iter().find(|v| {
                let [l, t, w, h] = v.xywh;
                a >= l && a < l + w && b >= t && b < t + h
            }) {
                p.select(cell.r, cell.k);
                if p.grid.is_mapped() {
                    p.focus(cell.r, cell.k);
                }
            }
        });
        self.view.add_controller(tap);
        self.view.set_cursor_from_name(Some("pointer"));
    }

    fn remove(self: &Rc<Self>, row: Option<usize>, col: usize) -> Button {
        let table = self.draft.borrow().kind == "table";
        let tip = tr(if row.is_some() {
            "− Fila"
        } else if table {
            "− Columna"
        } else {
            "− Serie"
        });
        let b = Button::builder()
            .icon_name("window-close-symbolic")
            .css_classes(["flat", "circular"])
            .tooltip_text(tip)
            .build();
        let weak = Rc::downgrade(self);
        b.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                if table {
                    remove_table_item(&mut p.draft.borrow_mut(), row, col);
                } else {
                    remove_chart_item(&mut p.draft.borrow_mut(), row, col);
                }
                p.refresh();
            }
        });
        b
    }
    fn marker(&self, i: usize) -> DrawingArea {
        let dot = DrawingArea::builder()
            .content_width(12)
            .content_height(12)
            .build();
        let d = self.style.clone();
        let f = self.finish.clone();
        dot.set_draw_func(move |_, c, _, h| {
            let o = Obj {
                surface: f.get(),
                ..Default::default()
            };
            render::color(c, d.color(surface::series(&o, i)));
            c.arc(6., h as f64 / 2., 5., 0., std::f64::consts::TAU);
            c.fill().unwrap();
        });
        dot
    }
    fn refresh(self: &Rc<Self>) {
        self.view.queue_draw();
        let legend = self.draft.borrow().sheet.legend;
        self.legend.set_active(legend);

        while let Some(c) = self.grid.first_child() {
            self.grid.remove(&c)
        }
        self.error.set_text("");
        let o = self.draft.borrow();
        let rows = rectangular(o.rows());
        let table = o.kind == "table";
        let count = rows[0].len();
        let by_row =
            o.kind == "pie" || count == 2 && o.kind != "plot" && self.finish.get().palette != 0;
        if table {
            let (r, k) = self.selected.get();
            self.select(r.min(rows.len() - 1), k.min(count - 1));
        }
        for j in 0..count {
            let col = column_name(j);
            if j == 0 || table {
                let header = Row::new(Horizontal, 4);
                let title = label(if table { &col } else { tr("Categoría") }, "heading");
                title.set_hexpand(true);
                if table {
                    title.set_xalign(0.5);
                }
                header.append(&title);
                if table && count > 1 {
                    header.append(&self.remove(None, j));
                }
                self.grid.attach(&header, j as i32 + 1, 0, 1, 1)
            } else {
                let name = gtk::Entry::builder()
                    .text(series_name(&o, j - 1))
                    .width_chars(6)
                    .hexpand(true)
                    .build();
                name.add_css_class("heading");
                let weak = Rc::downgrade(self);
                name.connect_changed(move |e| {
                    if let Some(p) = weak.upgrade() {
                        let mut o = p.draft.borrow_mut();
                        while o.sheet.series.len() < j {
                            o.sheet.series.push(String::new())
                        }
                        o.sheet.series[j - 1] = e.text().to_string();
                        p.view.queue_draw()
                    }
                });
                let head = Row::new(Horizontal, 4);
                if !by_row {
                    head.append(&self.marker(j - 1));
                }
                head.append(&name);
                if count > 2 {
                    head.append(&self.remove(None, j));
                }
                self.grid.attach(&head, j as i32 + 1, 0, 1, 1)
            }
        }
        for (r, line) in rows.iter().enumerate() {
            let idx = Row::new(Horizontal, 6);
            idx.append(&label(&(r + 1).to_string(), "dim-label"));
            if !table && by_row {
                idx.append(&self.marker(r));
            }
            self.grid.attach(&idx, 0, r as i32 + 1, 1, 1);
            if rows.len() > 1 {
                self.grid.attach(
                    &self.remove(Some(r), 0),
                    count as i32 + 1,
                    r as i32 + 1,
                    1,
                    1,
                );
            }
            for (k, value) in line.iter().enumerate() {
                let e = gtk::Entry::builder()
                    .text(value)
                    .width_chars(7)
                    .hexpand(true)
                    .build();
                if table {
                    e.update_property(&[gtk::accessible::Property::Label(&format!(
                        "{}{}",
                        column_name(k),
                        r + 1
                    ))]);
                    if r == 0 {
                        e.add_css_class("heading");
                    }
                } else {
                    e.update_property(&[gtk::accessible::Property::Label(&format!(
                        "{} {}",
                        if k == 0 {
                            tr("Categoría").to_string()
                        } else {
                            series_name(&o, k - 1)
                        },
                        r + 1
                    ))]);
                    if k > 0 {
                        gtk::prelude::EditableExt::set_alignment(&e, 1.);
                        let pie = o.kind == "pie";
                        let validate = move |e: &gtk::Entry| {
                            if number(&e.text())
                                .is_some_and(|v| v.abs() <= 1e100 && (!pie || v >= 0.))
                            {
                                e.remove_css_class("error");
                                e.set_tooltip_text(None)
                            } else {
                                e.add_css_class("error");
                                e.set_tooltip_text(Some(tr("Datos no válidos")))
                            }
                        };
                        validate(&e);
                        e.connect_changed(validate);
                    }
                }
                let weak = Rc::downgrade(self);
                e.connect_activate(move |_| {
                    if let Some(p) = weak.upgrade() {
                        p.focus(r + 1, k)
                    }
                });
                let weak = Rc::downgrade(self);
                e.connect_changed(move |e| {
                    if let Some(p) = weak.upgrade() {
                        let mut o = p.draft.borrow_mut();
                        let mut rows = rectangular(o.rows());
                        rows[r][k] = e.text().replace(['\n', '\r', '\t'], " ");
                        let _ = set(&mut o, rows);
                        p.view.queue_draw();
                        p.error.set_text("");
                    }
                });
                let weak = Rc::downgrade(self);
                let focus = gtk::EventControllerFocus::new();
                focus.connect_enter(move |_| {
                    if let Some(p) = weak.upgrade() {
                        p.select(r, k)
                    }
                });
                e.add_controller(focus);
                let weak = Rc::downgrade(self);
                on_paste(&e, move |text| {
                    if let Some(p) = weak.upgrade() {
                        let result = paste(&mut p.draft.borrow_mut(), r, k, text);
                        match result {
                            Ok(()) => p.refresh(),
                            Err(s) => p.error.set_text(&s),
                        }
                    }
                });
                self.grid.attach(&e, k as i32 + 1, r as i32 + 1, 1, 1)
            }
        }
    }
}
pub fn edit(u: &Rc<Ui>, j: usize, o: Obj) {
    edit_at(u, j, o, (0, 0))
}
fn edit_at(u: &Rc<Ui>, j: usize, o: Obj, initial: (usize, usize)) {
    let table = o.kind == "table";
    let (w, col) = tools::dialog(u, if table { "Tabla" } else { "Datos del gráfico" });
    w.set_default_size(1030, 596);
    let draft = Rc::new(RefCell::new(o.clone()));
    let style = Rc::new({
        let d = u.deck.borrow();
        d.local_style(u.index.get())
            .unwrap_or_else(|| d.style_only())
    });
    let material = (!table).then(|| surface::panel(u, draft.clone()));
    let finish = material
        .as_ref()
        .map(|(_, f)| f.clone())
        .unwrap_or_default();
    let view = surface::preview(
        style.clone(),
        draft.clone(),
        finish.clone(),
        250,
        145,
        false,
    );
    view.set_vexpand(true);
    view.connect_map(|v| v.queue_draw());
    let p = Rc::new(Editor {
        view,
        style,
        finish,
        legend: gtk::CheckButton::with_label(tr("Leyenda")),
        grid: gtk::Grid::builder()
            .column_spacing(4)
            .row_spacing(3)
            .build(),
        draft,
        selected: Cell::new(initial),
        dimensions: table
            .then(|| std::array::from_fn(|_| gtk::SpinButton::with_range(0.1, 100., 0.1))),
        address: label("", "heading"),
        keep: gtk::CheckButton::with_label(tr("Fondos de celda")),
        error: label("", "error"),
    });
    let root = col;
    let saved = Rc::new(RefCell::new(p.style.table_styles.clone()));
    let aside = Row::new(Vertical, 10);
    let (col, finish) = if table {
        let split = Row::new(Horizontal, 20);
        let data = Row::new(Vertical, 10);
        data.set_hexpand(true);
        aside.set_hexpand(false);
        aside.set_width_request(410);
        aside.append(&label(tr("Vista previa"), "heading"));
        aside.append(&p.view);
        p.table_preview();
        let controls = Row::new(Horizontal, 8);
        p.address.set_hexpand(true);
        controls.append(&p.address);
        let weak = w.downgrade();
        let editor = p.clone();
        let b = btn(u, "Celda", move |u| {
            if let Some(parent) = weak.upgrade() {
                properties(u, &parent, editor.clone())
            }
        });
        b.set_label(tr("Formato"));
        b.set_tooltip_text(Some(tr("Celda")));
        controls.append(&b);
        aside.append(&controls);
        for (i, spin) in p.dimensions.as_ref().unwrap().iter().enumerate() {
            let line = Row::new(Horizontal, 8);
            let title = label(
                tr(if i == 0 {
                    "Ancho de columna"
                } else {
                    "Altura de fila"
                }),
                "dim-label",
            );
            title.set_hexpand(true);
            line.append(&title);
            line.append(spin);
            let weak = Rc::downgrade(&p);
            spin.connect_value_changed(move |b| {
                let Some(p) = weak.upgrade() else { return };
                // During selection the displayed values are being read from the draft.
                let Ok(mut o) = p.draft.try_borrow_mut() else {
                    return;
                };
                let (r, k) = p.selected.get();
                let (sizes, index) = if i == 0 {
                    (&mut o.sheet.widths, k)
                } else {
                    (&mut o.sheet.heights, r)
                };
                if sizes.len() <= index {
                    sizes.resize(index + 1, 1.);
                }
                sizes[index] = b.value();
                p.view.queue_draw();
            });
            aside.append(&line);
        }
        let pages = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let tabs = gtk::StackSwitcher::builder()
            .stack(&pages)
            .halign(gtk::Align::Center)
            .build();
        let styles = table_style::gallery(
            p.style.clone(),
            p.draft.clone(),
            &p.view,
            &p.keep,
            saved.clone(),
        );
        pages.add_titled(&data, Some("data"), tr("Datos"));
        pages.add_titled(&styles, Some("styles"), tr("Estilos"));
        pages.set_visible_child_name("data");
        split.append(&pages);
        split.append(&aside);
        root.append(&tabs);
        root.append(&split);
        (data, None)
    } else {
        let pages = gtk::Stack::builder().vexpand(true).build();
        let tabs = gtk::StackSwitcher::builder()
            .stack(&pages)
            .halign(gtk::Align::Center)
            .build();
        let data = Row::new(Vertical, 10);
        let (panel, finish) = material.unwrap();
        let split = Row::new(Horizontal, 20);
        split.set_homogeneous(true);
        split.append(&data);
        split.append(&aside);
        aside.append(&label(tr("Vista previa"), "heading"));
        aside.append(&p.view);
        let weak = Rc::downgrade(&p);
        pages.connect_visible_child_name_notify(move |s| {
            if s.visible_child_name().as_deref() == Some("data") {
                if let Some(p) = weak.upgrade() {
                    p.refresh();
                }
            }
        });
        pages.add_titled(&split, Some("data"), tr("Datos del gráfico"));
        pages.add_titled(&panel, Some("finish"), tr("Materiales y 3D"));
        pages.set_visible_child_name("data");
        root.append(&tabs);
        root.append(&pages);
        w.set_default_size(900, 548);
        (data, Some(finish))
    };
    let buttons = Row::new(Horizontal, 5);
    for (name, key) in [
        ("+ Fila", "+ Fila"),
        ("− Fila", "− Fila"),
        (if table { "+ Columna" } else { "+ Serie" }, "+ Columna"),
        (if table { "− Columna" } else { "− Serie" }, "− Columna"),
    ] {
        if key.starts_with('−') || (o.kind == "pie" && key.ends_with("Columna")) {
            continue;
        }
        let p = p.clone();
        buttons.append(&btn(u, name, move |_| {
            let result = resize(&mut p.draft.borrow_mut(), key);
            match result {
                Err(s) => p.error.set_text(&s),
                Ok(()) => {
                    p.refresh();
                    {
                        let rows = p.draft.borrow().rows();
                        let (x, y) = if key == "+ Fila" {
                            (1, rows.len() as i32)
                        } else {
                            (rows[0].len() as i32, if table { 1 } else { 0 })
                        };
                        if let Some(cell) = p.grid.child_at(x, y) {
                            let entry = if y == 0 {
                                cell.first_child().and_then(|a| a.next_sibling())
                            } else {
                                Some(cell)
                            };
                            if let Some(e) = entry.and_then(|w| w.downcast::<gtk::Entry>().ok()) {
                                glib::idle_add_local_once(move || {
                                    e.grab_focus();
                                    e.select_region(0, -1);
                                });
                            }
                        }
                    }
                }
            }
        }))
    }
    {
        let weak = Rc::downgrade(&p);
        let paste_btn = Button::with_label(tr("Pegar"));
        paste_btn.add_css_class("flat");
        paste_btn.connect_clicked(move |b| {
            let weak = weak.clone();
            b.clipboard()
                .read_text_async(None::<&gio::Cancellable>, move |result| {
                    if let Some(p) = weak.upgrade() {
                        let Ok(Some(text)) = result else {
                            p.error.set_text(tr("Datos no válidos"));
                            return;
                        };
                        if !table && !text.contains('\t') {
                            p.error.set_text(tr("Datos no válidos"));
                            return;
                        }
                        let (r, k) = if table { p.selected.get() } else { (0, 0) };
                        let result = paste(&mut p.draft.borrow_mut(), r, k, &text);
                        match result {
                            Ok(()) => p.refresh(),
                            Err(s) => p.error.set_text(&s),
                        }
                    }
                });
        });
        buttons.append(&paste_btn);
    }
    col.append(&buttons);
    col.append(
        &gtk::ScrolledWindow::builder()
            .child(&p.grid)
            .vexpand(true)
            .build(),
    );
    if !table {
        let hint = label(
            tr("Cada fila es una categoría. Cada serie añade una columna de valores."),
            "dim-label",
        );
        hint.set_wrap(true);
        hint.set_max_width_chars(46);
        hint.add_css_class("caption");
        if o.kind != "pie" {
            col.append(&hint);
        }
        let opts = gtk::Grid::builder()
            .column_spacing(14)
            .row_spacing(3)
            .build();
        let mut pos = 0;
        for (key, on) in [
            ("Leyenda", o.sheet.legend),
            ("Ejes", o.sheet.axes),
            ("Etiquetas", !o.sheet.hide_labels),
            ("Apilado", o.sheet.stacked),
        ] {
            if key == "Apilado" && !matches!(o.kind.as_str(), "bar" | "column")
                || key == "Ejes" && o.kind == "pie"
            {
                continue;
            }
            let b = if key == "Leyenda" {
                p.legend.clone()
            } else {
                gtk::CheckButton::with_label(tr(key))
            };
            b.set_active(on);
            let weak = Rc::downgrade(&p);
            b.connect_toggled(move |b| {
                let Some(p) = weak.upgrade() else { return };
                p.view.queue_draw();
                let mut o = p.draft.borrow_mut();
                let v = b.is_active();
                match key {
                    "Leyenda" => o.sheet.legend = v,
                    "Ejes" => o.sheet.axes = v,
                    "Etiquetas" => o.sheet.hide_labels = !v,
                    _ => o.sheet.stacked = v,
                }
            });
            opts.attach(&b, pos % 2, pos / 2, 1, 1);
            pos += 1;
        }
        let unit = gtk::Entry::builder()
            .placeholder_text(tr("Unidad"))
            .text(&o.sheet.unit)
            .width_chars(8)
            .build();
        let p = p.clone();
        unit.connect_changed(move |e| {
            p.draft.borrow_mut().sheet.unit = e.text().to_string();
            p.view.queue_draw()
        });
        opts.attach(&label(tr("Unidad"), "dim-label"), 0, 2, 1, 1);
        opts.attach(&unit, 1, 2, 1, 1);
        aside.append(&opts)
    }
    root.append(&p.error);
    p.refresh();
    if table {
        p.focus(initial.0, initial.1);
    }
    let weak = w.downgrade();
    let save = btn(u, "Aplicar", move |u| {
        let mut o = p.draft.borrow().clone();
        if let Some(f) = &finish {
            o.surface = f.get()
        }
        if !table && chart(&o).is_none() {
            p.error.set_text(tr("Datos no válidos"));
            return;
        }
        u.change(|d, i| {
            d.slides[i].objects[j] = o.clone();
            if table {
                d.table_styles = saved.borrow().clone();
            }
        });
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    save.set_css_classes(&["suggested-action"]);
    root.append(&save);
    w.present()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_removal_preserves_spans_and_dimensions() {
        let mut o = Obj::new("table", 0., 0., 500., 300.);
        o.text = "a\tb\tc\nd\te\tf\ng\th\ti".into();
        o.cells.push((0, 0, 2, "accent".into()));
        o.sheet.vertical.push((0, 0, 2));
        o.sheet
            .edges
            .push((2, 2, std::array::from_fn(|_| "ink".into())));
        o.sheet.widths = vec![1., 2., 3.];
        o.sheet.heights = vec![4., 5., 6.];
        remove_table_item(&mut o, Some(0), 0);
        remove_table_item(&mut o, None, 1);
        assert_eq!(o.text, "d\tf\ng\ti");
        assert_eq!(o.cells, [(0, 0, 1, "accent".into())]);
        assert!(o.sheet.vertical.is_empty());
        assert_eq!(o.sheet.widths, [1., 3.]);
        assert_eq!(o.sheet.heights, [5., 6.]);
        assert_eq!(o.sheet.edges[0].0, 1);
        assert_eq!(o.sheet.edges[0].1, 1);
        assert_eq!(column_name(26), "AA");
        assert_eq!(column_name(31), "AF");
    }
    #[test]
    fn chart_removes_selected_row_and_series() {
        let mut o = Obj::new("column", 0., 0., 400., 200.);
        paste(
            &mut o,
            0,
            0,
            "Mes\tA\tB\tC\nEne\t1\t2\t3\nFeb\t4\t5\t6\nMar\t7\t8\t9",
        )
        .unwrap();
        remove_chart_item(&mut o, Some(1), 0);
        remove_chart_item(&mut o, None, 2);
        let data = chart(&o).unwrap();
        assert_eq!(data.names, ["A", "C"]);
        assert_eq!(data.categories, ["Ene", "Mar"]);
        assert_eq!(data.values, [[1., 3.], [7., 9.]]);
        for _ in 0..2 {
            remove_chart_item(&mut o, Some(0), 0);
            remove_chart_item(&mut o, None, 1);
        }
        assert_eq!(o.text, "Mar\t9");
        assert_eq!(chart(&o).unwrap().names, ["C"]);
    }
    #[test]
    fn paste_preserves_data_on_overflow() {
        let mut t = Obj::new("table", 0., 0., 500., 300.);
        paste(&mut t, 0, 0, "A\tB\r\n1\t2\r\n").unwrap();
        paste(&mut t, 1, 1, "3\t4\n5\t6").unwrap();
        assert_eq!(t.text, "A\tB\t\n1\t3\t4\n\t5\t6");
        let before = t.clone();
        assert!(paste(&mut t, 79, 0, "1\n2").is_err());
        assert!(paste(&mut t, 0, 31, "1\t2").is_err());
        assert_eq!(t, before)
    }
    #[test]
    fn calc_series() {
        let mut o = Obj::new("column", 0., 0., 500., 300.);
        paste(&mut o, 0, 0, "Mes\tA\tB\nEne\t1,2\t-3\nFeb\t4\t5\n").unwrap();
        let values = chart(&o).unwrap();
        assert_eq!(values.names, ["A", "B"]);
        assert_eq!(values.values[0], [1.2, -3.]);
        assert_eq!(values.categories, ["Ene", "Feb"]);
    }
    #[test]
    fn native_and_pptx() {
        let mut d = office::read(Path::new("assets/Datos.mslide")).unwrap();
        let video = &d.slides[3].objects[1];
        assert!(video.autoplay && video.embedded && video.payload.len() > 10000);
        d.slides[1].objects[1].text = d.slides[1].objects[1].text.replace("24", "27");
        let path = std::env::temp_dir().join(format!("{}.mslide", glib::uuid_string_random()));
        fs::write(&path, files::native(&d).unwrap()).unwrap();
        let copy = office::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(d, copy);
        let dir = std::env::var_os("SLIDES_TEST")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let file = dir.join(format!("datos-{}.pptx", glib::uuid_string_random()));
        office::write(&d, &file, false).unwrap();
        let back = office::read(&file).unwrap();
        if std::env::var_os("SLIDES_TEST").is_none() {
            fs::remove_file(file).unwrap()
        }
        let obj = &back.slides[1].objects[1];
        assert_eq!(obj.text, d.slides[1].objects[1].text);
        assert_eq!(obj.sheet, d.slides[1].objects[1].sheet);
        let t = &back.slides[2].objects[1];
        assert_eq!(t.sheet.vertical, [(1, 0, 2)]);
        assert_eq!(t.sheet.edges, d.slides[2].objects[1].sheet.edges);
        assert!((t.sheet.widths[0] / t.sheet.widths[2] - 1.2).abs() < 1e-4);
        let cells = boxes(t, &t.rows());
        assert_eq!(cells.len(), 18);
        assert!(cells.iter().any(|c| c.contains(2, 0) && c.h == 2));
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum GradientKind {
    Linear,
    Axial,
    Radial,
    Ellipsoid,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum CellFill {
    Gradient {
        kind: GradientKind,
        start: String,
        end: String,
        angle: u16,
        border: f64,
        cx: f64,
        cy: f64,
        first: f64,
        last: f64,
    },
    Clear,
    Linear {
        start: String,
        end: String,
        angle: u16,
    },
    Tile {
        #[serde(default)]
        stretch: bool,
        png: Arc<String>,
        w: f64,
        h: f64,
    },
}
pub fn valid_tile(data: &[u8]) -> bool {
    data.starts_with(b"\x89PNG\r\n\x1a\n")
        && data.len() >= 24
        && [16, 20]
            .iter()
            .all(|&i| (1..=4096).contains(&u32::from_be_bytes(data[i..i + 4].try_into().unwrap())))
}
impl CellFill {
    pub fn valid(&self) -> bool {
        match self {
            Self::Clear => true,
            Self::Gradient {
                border,
                cx,
                cy,
                first,
                last,
                ..
            } if ![border, cx, cy, first, last]
                .into_iter()
                .all(|v| (0.0..=100.).contains(v)) =>
            {
                false
            }
            Self::Gradient {
                start, end, angle, ..
            }
            | Self::Linear { start, end, angle } => {
                *angle < 3600
                    && [start, end].iter().all(|s| {
                        s.len() == 7
                            && s.starts_with('#')
                            && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
                    })
            }
            Self::Tile { w, h, png, .. } => {
                (0.01..=10000.).contains(w)
                    && (0.01..=10000.).contains(h)
                    && png.len() <= 3 * 1024 * 1024
                    && valid_tile(&glib::base64_decode(png.as_str()))
            }
        }
    }
}

#[test]
fn individual_track_resize_preserves_neighbors() {
    let mut o = Obj::new("table", 0., 0., 300., 120.);
    let rows = vec![vec![String::new(); 3]; 3];
    o.cells.push((0, 0, 2, String::new()));
    o.sheet.vertical.push((0, 0, 2));
    resize_track(&mut o.sheet.heights, &mut o.h, 3, 1, 2.);
    resize_track(&mut o.sheet.widths, &mut o.w, 3, 0, 0.5);
    let cells = boxes(&o, &rows);
    assert_eq!(cells[0].xywh, [0., 0., 150., 120.]);
    assert_eq!(cells.last().unwrap().xywh, [150., 120., 100., 40.]);
}
