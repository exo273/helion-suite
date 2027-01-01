use super::*;
use blocks::{Block, Data};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub name: String,
    pub note: String,
    pub status: usize,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collection {
    pub mode: usize,
    pub title: String,
    pub records: Vec<Record>,
}
const STATES: [&str; 3] = ["Pendiente", "En curso", "Listo"];
impl Default for Collection {
    fn default() -> Self {
        Self {
            mode: 0,
            title: tr("Colección").into(),
            records: vec![Record::default()],
        }
    }
}
impl Collection {
    pub fn rows(&self) -> table::Cells {
        let mut rows = vec![vec![
            tr("Título").into(),
            tr("Detalle").into(),
            tr("Estado").into(),
        ]];
        rows.extend(self.records.iter().map(|x| {
            vec![
                x.name.as_str().into(),
                x.note.as_str().into(),
                tr(STATES[x.status.min(2)]).into(),
            ]
        }));
        rows
    }
}
struct Board {
    data: Data,
    body: Row,
    token: String,
}
impl Board {
    fn change(&self, u: &Ui, force: bool, f: impl FnOnce(&mut Collection)) {
        u.checkpoint(force);
        if let Block::Collection(c) = &mut *self.data.borrow_mut() {
            f(c);
            u.dirty.set(true)
        }
    }
    fn entry(self: &Rc<Self>, u: &Rc<Ui>, i: usize, k: usize, s: &str) -> Entry {
        let e = Entry::builder()
            .text(s)
            .placeholder_text([tr("Título"), tr("Detalle"), tr("Colección")][k])
            .width_chars(5)
            .hexpand(true)
            .has_frame(false)
            .build();
        if k != 1 {
            e.add_css_class("heading")
        }
        let (weak, ui) = (Rc::downgrade(self), Rc::downgrade(u));
        e.connect_changed(move |e| {
            if let (Some(b), Some(u)) = (weak.upgrade(), ui.upgrade()) {
                b.change(&u, false, |c| {
                    let val = e.text().to_string();
                    if k == 2 {
                        c.title = val
                    } else if let Some(r) = c.records.get_mut(i) {
                        if k == 0 { r.name = val } else { r.note = val }
                    }
                });
            }
        });
        e
    }
    fn redraw(self: &Rc<Self>, u: &Rc<Ui>) {
        while let Some(x) = self.body.first_child() {
            self.body.remove(&x)
        }
        let Block::Collection(c) = self.data.borrow().clone() else {
            return;
        };
        let title = self.entry(u, 0, 2, &c.title);
        self.body.append(&title);
        let mode = c.mode.min(2);
        let grid = gtk::Grid::builder()
            .column_spacing(8)
            .row_spacing(7)
            .column_homogeneous(mode != 0)
            .hexpand(true)
            .build();
        let pane = ScrolledWindow::builder()
            .propagate_natural_height(true)
            .max_content_height(420)
            .child(&grid)
            .build();
        self.body.append(&pane);
        let mut lanes = vec![];
        if mode == 2 {
            for (state, name) in STATES.iter().enumerate() {
                let lane = Row::new(Vertical, 7);
                lane.set_width_request(145);
                lane.set_vexpand(true);
                lane.set_height_request(145);
                lane.add_css_class("lane");
                lane.add_css_class(["todo", "doing", "done"][state]);
                let n = c.records.iter().filter(|r| r.status == state).count();
                lane.append(&label(&format!("{}   {n}", tr(name)), "heading"));
                grid.attach(&lane, state as i32, 0, 1, 1);
                let target = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
                target.set_propagation_phase(gtk::PropagationPhase::Capture);
                let (weak, ui) = (Rc::downgrade(self), Rc::downgrade(u));
                target.connect_drop(move |_, v, _, _| {
                    let (Some(b), Some(u), Ok(s)) =
                        (weak.upgrade(), ui.upgrade(), v.get::<String>())
                    else {
                        return false;
                    };
                    let Some(i) = s
                        .strip_prefix(&b.token)
                        .and_then(|n| n.parse::<usize>().ok())
                    else {
                        return false;
                    };
                    b.change(&u, true, |c| {
                        if let Some(r) = c.records.get_mut(i) {
                            r.status = state
                        }
                    });
                    b.redraw(&u);
                    true
                });
                lane.add_controller(target);
                lanes.push(lane);
            }
        }
        for (i, r) in c.records.iter().enumerate() {
            let card = Row::new(if mode == 0 { Horizontal } else { Vertical }, 3);
            card.add_css_class("record");
            card.set_valign(gtk::Align::Start);
            let name = self.entry(u, i, 0, &r.name);
            let note = self.entry(u, i, 1, &r.note);
            let del = icon("edit-delete-symbolic", tr("Eliminar ficha"));
            let weak = Rc::downgrade(self);
            bind(&del, u, move |u| {
                if let Some(b) = weak.upgrade() {
                    b.change(u, true, |c| {
                        if i < c.records.len() {
                            c.records.remove(i);
                        }
                    });
                    b.redraw(u)
                }
            });
            let row = Row::new(Horizontal, 1);
            if mode == 2 {
                let grip = label("⠿", "subdued");
                grip.set_cursor_from_name(Some("grab"));
                grip.set_tooltip_text(Some(tr("Arrastrar a otra columna")));
                let drag = gtk::DragSource::new();
                drag.set_actions(gdk::DragAction::MOVE);
                let s = format!("{}{i}", self.token);
                drag.connect_prepare(move |_, _, _| {
                    Some(gdk::ContentProvider::for_value(&s.to_value()))
                });
                grip.add_controller(drag);
                row.append(&grip);
                lanes[r.status.min(2)].append(&card);
            } else if mode == 1 {
                grid.attach(&card, (i % 2) as i32, (i / 2) as i32, 1, 1)
            } else {
                grid.attach(&card, 0, i as i32, 1, 1)
            }
            row.append(&name);
            if mode == 0 {
                row.append(&note)
            }
            if mode != 2 {
                let dd = gtk::DropDown::from_strings(&STATES.map(tr));
                dd.set_selected(r.status.min(2) as u32);
                let (weak, ui) = (Rc::downgrade(self), Rc::downgrade(u));
                dd.connect_selected_notify(move |dd| {
                    if let (Some(b), Some(u)) = (weak.upgrade(), ui.upgrade()) {
                        b.change(&u, true, |c| {
                            if let Some(r) = c.records.get_mut(i) {
                                r.status = (dd.selected() as usize).min(2)
                            }
                        });
                    }
                });
                if mode == 0 {
                    row.append(&dd)
                } else {
                    card.append(&dd)
                }
            }
            row.append(&del);
            card.append(&row);
            if mode != 0 {
                card.append(&note)
            }
        }
        pane.set_min_content_height(grid.measure(Vertical, -1).1.clamp(46, 420));
    }
}
pub fn build(u: &Rc<Ui>, tools: &Row, body: &Row, d: &Data, mode: usize) {
    let board = Rc::new(Board {
        data: d.clone(),
        body: body.clone(),
        token: format!("helion-{}-", glib::monotonic_time()),
    });
    let dd = gtk::DropDown::from_strings(&[tr("Tabla"), tr("Galería"), "Kanban"]);
    dd.set_selected(mode.min(2) as u32);
    let b = board.clone();
    let weak = Rc::downgrade(u);
    dd.connect_selected_notify(move |dd| {
        if let Some(u) = weak.upgrade() {
            b.change(&u, true, |c| c.mode = (dd.selected() as usize).min(2));
            b.redraw(&u)
        }
    });
    tools.append(&dd);
    let add = Button::with_label(&format!("+ {}", tr("Ficha")));
    tools.append(&add);
    let b = board.clone();
    bind(&add, u, move |u| {
        b.change(u, true, |c| c.records.push(Record::default()));
        b.redraw(u);
    });
    board.redraw(u)
}
