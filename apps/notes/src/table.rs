use super::*;
use blocks::{Block, Data};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Value {
    Plain(String),
    Styled {
        raw: String,
        number: u8,
        align: u8,
        bold: bool,
    },
}
impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::Plain(s.into())
    }
}
impl std::ops::Deref for Value {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Self::Plain(s) | Self::Styled { raw: s, .. } => s,
        }
    }
}
impl Value {
    fn set(&mut self, s: String) {
        match self {
            Self::Plain(x) | Self::Styled { raw: x, .. } => *x = s,
        }
    }
    fn style(&mut self, k: &str) {
        if let Self::Plain(x) = self {
            *self = Self::Styled {
                raw: x.clone(),
                number: 0,
                align: 0,
                bold: false,
            }
        }
        if let Self::Styled {
            number,
            align,
            bold,
            ..
        } = self
        {
            match k {
                "num" => *number = 1,
                "pct" => *number = 2,
                "plain" => *number = 0,
                "al" => *align = 0,
                "ac" => *align = 1,
                "ar" => *align = 2,
                "bold" => *bold = !*bold,
                _ => {}
            }
        }
    }
    pub fn display(&self) -> String {
        if let Self::Styled { number, .. } = self
            && let Ok(v) = self.trim().replace(',', ".").parse::<f64>()
            && v.is_finite()
        {
            match number {
                1 => return format!("{v:.2}"),
                2 => return format!("{:.2} %", v * 100.),
                _ => {}
            }
        }
        self.to_string()
    }
    pub fn css(&self) -> String {
        if let Self::Styled { align, bold, .. } = self {
            format!(
                "text-align:{};font-weight:{}",
                ["left", "center", "right"][(*align as usize).min(2)],
                if *bold { "bold" } else { "inherit" }
            )
        } else {
            String::new()
        }
    }
}
pub type Cells = Vec<Vec<Value>>;
fn paste_rows(rows: &mut Cells, r: usize, c: usize, add: Cells) -> bool {
    let width = rows[0].len().max(c + add[0].len());
    let height = rows.len().max(r + add.len());
    if width > 24 || height > 200 {
        return false;
    }
    rows.resize(height, vec![]);
    for row in rows.iter_mut() {
        row.resize(width, "".into())
    }
    for (i, row) in add.into_iter().enumerate() {
        for (j, v) in row.into_iter().enumerate() {
            rows[r + i][c + j].set(v.to_string())
        }
    }
    true
}
pub fn parse(s: &str) -> Option<Cells> {
    let mut rows: Cells = s
        .trim_end_matches(['\r', '\n'])
        .lines()
        .map(|r| r.split('\t').map(Value::from).collect())
        .collect();
    let cols = rows.iter().map(Vec::len).max()?;
    if rows.len() > 200 || cols > 24 {
        return None;
    }
    for r in &mut rows {
        r.resize(cols, Value::from(""))
    }
    Some(rows)
}
fn sort(rows: &mut Cells, c: usize, desc: bool) {
    let number = |s: &str| s.trim().replace(',', ".").parse::<f64>().ok();
    let numeric = rows[1..]
        .iter()
        .all(|r| r[c].is_empty() || number(&r[c]).is_some());
    rows[1..].sort_by(|a, b| {
        let (a, b) = (&a[c], &b[c]);
        if a.is_empty() || b.is_empty() {
            return a.is_empty().cmp(&b.is_empty());
        }
        let cmp = if numeric {
            number(a).unwrap().total_cmp(&number(b).unwrap())
        } else {
            a.to_lowercase().cmp(&b.to_lowercase())
        };
        if desc { cmp.reverse() } else { cmp }
    });
}
pub struct Table {
    data: Data,
    selected: Cell<(usize, usize)>,
    grid: gtk::Grid,
    pane: ScrolledWindow,
    loc: Label,
}
impl Table {
    fn select(&self, r: usize, c: usize) {
        self.selected.set((r, c));
        self.loc
            .set_text(&format!("{}{}", (b'A' + c as u8) as char, r + 1));
    }
    fn redraw(self: &Rc<Self>, u: &Rc<Ui>) {
        while let Some(w) = self.grid.first_child() {
            self.grid.remove(&w)
        }
        let data = self.data.borrow();
        let Block::Table(rows) = &*data else { return };
        for (r, row) in rows.iter().enumerate() {
            for (c, s) in row.iter().enumerate() {
                let e = Entry::builder()
                    .width_chars(9)
                    .max_width_chars(16)
                    .hexpand(true)
                    .text(s.display())
                    .css_classes(["cell"])
                    .build();
                if let Value::Styled { align, bold, .. } = s {
                    gtk::prelude::EditableExt::set_alignment(&e, (*align).min(2) as f32 * 0.5);
                    if *bold {
                        e.add_css_class("heading")
                    }
                }
                if r == 0 {
                    e.add_css_class("column-title")
                }
                e.set_tooltip_text(Some(&format!("{}{}", (b'A' + c as u8) as char, r + 1)));
                let focus = gtk::EventControllerFocus::new();
                let weak = Rc::downgrade(self);
                let ui = Rc::downgrade(u);
                let entry = e.downgrade();
                let updating = Rc::new(Cell::new(false));
                let busy = updating.clone();
                focus.connect_enter(move |_| {
                    if let (Some(t), Some(u), Some(e)) =
                        (weak.upgrade(), ui.upgrade(), entry.upgrade())
                    {
                        t.select(r, c);
                        let raw = if let Block::Table(rows) = &*t.data.borrow() {
                            rows[r][c].to_string()
                        } else {
                            return;
                        };
                        if e.text() != raw {
                            busy.set(true);
                            e.set_text(&raw);
                            busy.set(false)
                        }
                        u.active_table.replace(Rc::downgrade(&t));
                        u.cell_label
                            .set_text(&format!("{} {}", tr("Celda"), t.loc.text()));
                        u.panels.set_visible_child_name("Celda");
                    }
                });
                let weak = Rc::downgrade(self);
                let entry = e.downgrade();
                let busy = updating.clone();
                focus.connect_leave(move |_| {
                    if let (Some(t), Some(e)) = (weak.upgrade(), entry.upgrade())
                        && let Block::Table(rows) = &*t.data.borrow()
                        && let Some(v) = rows.get(r).and_then(|row| row.get(c))
                    {
                        let val = v.display();
                        if e.text() != val {
                            busy.set(true);
                            e.set_text(&val);
                            busy.set(false)
                        }
                    }
                });
                let ctrl = gtk::EventControllerKey::new();
                ctrl.set_propagation_phase(gtk::PropagationPhase::Capture);
                let weak = Rc::downgrade(self);
                let ui = Rc::downgrade(u);
                let entry = e.downgrade();
                ctrl.connect_key_pressed(move |_, k, _, m| {
                    if k == gdk::Key::v
                        && m.contains(gdk::ModifierType::CONTROL_MASK)
                        && let Some(e) = entry.upgrade()
                    {
                        let weak = weak.clone();
                        let ui = ui.clone();
                        let entry = entry.clone();
                        e.clipboard()
                            .read_text_async(gio::Cancellable::NONE, move |res| {
                                if let (Ok(Some(s)), Some(t), Some(u), Some(e)) =
                                    (res, weak.upgrade(), ui.upgrade(), entry.upgrade())
                                    && e.root().is_some()
                                {
                                    if !s.contains(['\t', '\n', '\r']) {
                                        e.delete_selection();
                                        let mut pos = e.position();
                                        e.insert_text(&s, &mut pos);
                                        e.set_position(pos);
                                        return;
                                    }
                                    let Some(add) = parse(&s) else {
                                        u.status.set_text(tr("Revisa los datos pegados"));
                                        return;
                                    };
                                    u.checkpoint(true);
                                    let ok = if let Block::Table(rows) = &mut *t.data.borrow_mut() {
                                        paste_rows(rows, r, c, add)
                                    } else {
                                        false
                                    };
                                    if ok {
                                        u.dirty.set(true);
                                        t.redraw(&u);
                                        if let Some(e) = t.grid.child_at(c as i32, r as i32) {
                                            e.grab_focus();
                                        }
                                    } else {
                                        u.status.set_text(tr("Límite de 200 × 24"))
                                    }
                                }
                            });
                        return glib::Propagation::Stop;
                    }
                    glib::Propagation::Proceed
                });
                e.add_controller(ctrl);
                e.add_controller(focus);
                let table = Rc::downgrade(self);
                let weak = Rc::downgrade(u);
                e.connect_changed(move |e| {
                    if updating.get() {
                        return;
                    }
                    if let (Some(u), Some(t)) = (weak.upgrade(), table.upgrade()) {
                        u.checkpoint(false);
                        if let Block::Table(rows) = &mut *t.data.borrow_mut() {
                            rows[r][c].set(e.text().into());
                        }
                        u.dirty.set(true);
                    }
                });
                let weak = Rc::downgrade(self);
                let ui = Rc::downgrade(u);
                e.connect_activate(move |_| {
                    if let (Some(t), Some(u)) = (weak.upgrade(), ui.upgrade()) {
                        if let Some(next) = t.grid.child_at(c as i32, r as i32 + 1) {
                            next.grab_focus();
                        } else {
                            t.modify(&u, "+f");
                        }
                    }
                });
                self.grid.attach(&e, c as i32, r as i32, 1, 1);
            }
        }
        self.pane
            .set_min_content_height((self.grid.measure(Vertical, -1).1 + 2).clamp(40, 350));
    }
    pub fn modify(self: &Rc<Self>, u: &Rc<Ui>, cmd: &str) {
        let (mut r, mut c) = self.selected.get();
        u.checkpoint(true);
        {
            let mut d = self.data.borrow_mut();
            let Block::Table(rows) = &mut *d else { return };
            let cols = rows[0].len();
            match cmd {
                "num" | "pct" | "plain" | "al" | "ac" | "ar" | "bold" => rows[r][c].style(cmd),
                "+f" if rows.len() < 200 => {
                    r += 1;
                    rows.insert(r, vec![Value::from(""); cols]);
                }
                "+c" if cols < 24 => {
                    c += 1;
                    for row in rows {
                        row.insert(c, Value::from(""))
                    }
                }
                "-f" if rows.len() > 1 && r != 0 => {
                    rows.remove(r);
                    r = r.min(rows.len() - 1)
                }
                "-c" if cols > 1 => {
                    for row in rows {
                        row.remove(c);
                    }
                    c = c.min(cols - 2)
                }
                "asc" | "desc" => sort(rows, c, cmd == "desc"),
                "up" if r > 1 => {
                    rows.swap(r, r - 1);
                    r -= 1
                }
                "down" if r > 0 && r + 1 < rows.len() => {
                    rows.swap(r, r + 1);
                    r += 1
                }
                "left" if c > 0 => {
                    for row in rows {
                        row.swap(c, c - 1)
                    }
                    c -= 1
                }
                "right" if c + 1 < cols => {
                    for row in rows {
                        row.swap(c, c + 1)
                    }
                    c += 1
                }
                _ => {
                    u.status.set_text(tr("Límite de la tabla"));
                    return;
                }
            }
        }
        u.dirty.set(true);
        self.select(r, c);
        self.redraw(u);
        if let Some(cell) = self.grid.child_at(c as i32, r as i32) {
            cell.grab_focus();
        }
    }
}
pub fn build(u: &Rc<Ui>, tools: &Row, body: &Row, data: &Data) {
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .hexpand(true)
        .row_spacing(1)
        .column_spacing(1)
        .build();
    grid.add_css_class("sheet");
    let pane = ScrolledWindow::builder()
        .child(&grid)
        .propagate_natural_height(true)
        .max_content_height(350)
        .build();
    body.append(&pane);
    let table = Rc::new(Table {
        data: data.clone(),
        selected: Cell::new((0, 0)),
        grid,
        pane,
        loc: label("A1", "subdued"),
    });
    table.redraw(u);
    tools.append(&table.loc);
    for (s, k) in [(tr("+ Fila"), "+f"), (tr("+ Col."), "+c")] {
        let b = Button::builder()
            .label(s)
            .focus_on_click(false)
            .css_classes(["flat"])
            .build();
        tools.append(&b);
        let t = table.clone();
        bind(&b, u, move |u| t.modify(u, k));
    }
    let pop = gtk::Popover::new();
    let menu = Row::new(Vertical, 1);
    for (s, k) in [
        (tr("Orden ascendente"), "asc"),
        (tr("Orden descendente"), "desc"),
        (tr("Subir fila"), "up"),
        (tr("Bajar fila"), "down"),
        (tr("Columna a la izquierda"), "left"),
        (tr("Columna a la derecha"), "right"),
        (tr("Eliminar fila"), "-f"),
        (tr("Eliminar columna"), "-c"),
    ] {
        let btn = Button::with_label(s);
        btn.add_css_class("flat");
        menu.append(&btn);
        let t = table.clone();
        let p = pop.downgrade();
        bind(&btn, u, move |u| {
            if let Some(p) = p.upgrade() {
                p.popdown()
            }
            t.modify(u, k)
        });
    }
    pop.set_child(Some(&menu));
    tools.append(
        &gtk::MenuButton::builder()
            .icon_name("view-more-horizontal-symbolic")
            .popover(&pop)
            .css_classes(["flat"])
            .build(),
    );
}
#[test]
fn numbers() {
    let mut a = parse("N\tNombre\n10\tB\n2\tA\n5").unwrap();
    sort(&mut a, 0, false);
    assert_eq!(&*a[1][0], "2");
    assert_eq!(&*a[2][1], "");
    sort(&mut a, 0, true);
    assert_eq!(&*a[1][0], "10");
}

#[test]
fn formats() {
    let mut rows = parse("A\tB\n3\t4").unwrap();
    rows[1][1].style("pct");
    assert!(paste_rows(&mut rows, 1, 1, parse("0,15\tÉté").unwrap()));
    assert_eq!(rows[1][1].display(), "15.00 %");
    assert_eq!(&*rows[1][1], "0,15");
    assert!(!paste_rows(&mut rows, 199, 23, parse("A\tB").unwrap()));
}
