use super::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;
const NAMES: [&str; 6] = [
    "Sin efecto",
    "Aparecer",
    "Fundido",
    "Entrar",
    "Salir",
    "Énfasis",
];
const STARTS: [&str; 3] = ["Al hacer clic", "Con la anterior", "Después de la anterior"];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Effect {
    pub kind: usize,
    pub order: usize,
    pub trigger: usize,
    pub duration: f64,
    pub delay: f64,
}
impl Effect {
    pub fn valid(&self) -> bool {
        (1..=5).contains(&self.kind)
            && self.trigger <= 2
            && (0.01..=60.).contains(&self.duration)
            && (0.0..=60.).contains(&self.delay)
    }
}
type Item = (usize, Effect);
pub(crate) fn sequence(s: &Slide) -> Vec<Item> {
    let mut rows = vec![];
    for (i, o) in s.objects.iter().enumerate() {
        if o.effects.is_empty() && o.effect > 0 {
            rows.push((
                i,
                Effect {
                    kind: o.effect,
                    order: o.order,
                    trigger: o.trigger,
                    duration: s.duration.clamp(0.05, 60.),
                    delay: 0.,
                },
            ))
        } else {
            rows.extend(o.effects.iter().cloned().map(|e| (i, e)))
        }
    }
    rows.sort_by_key(|(_, e)| e.order);
    // Pre-0.6 objects with equal order were triggered by the same click.
    for j in (1..rows.len()).rev() {
        if rows[j].1.order == rows[j - 1].1.order && rows[j].1.trigger == 0 {
            rows[j].1.trigger = 1
        }
    }
    rows
}
fn commit(s: &mut Slide, rows: &[Item]) {
    for o in &mut s.objects {
        o.effects.clear();
        o.effect = 0
    }
    for (k, (i, e)) in rows.iter().enumerate() {
        s.objects[*i].effects.push(Effect {
            order: k + 1,
            ..e.clone()
        })
    }
}
pub fn quick(u: &Rc<Ui>, key: &str) {
    let ids = u.sel.borrow().clone();
    if ids.is_empty() {
        u.status.set_text(tr("Selecciona un objeto"));
        return;
    }
    u.change(|d, i| {
        let s = &mut d.slides[i];
        let mut rows = sequence(s);
        if let Some(kind) = NAMES.iter().position(|n| *n == key) {
            if kind == 0 {
                rows.retain(|(id, _)| !ids.contains(id))
            } else {
                for (k, &id) in ids.iter().enumerate() {
                    rows.push((
                        id,
                        Effect {
                            kind,
                            order: 0,
                            trigger: if k == 0 { s.objects[id].trigger } else { 1 },
                            duration: 0.5,
                            delay: 0.,
                        },
                    ));
                    s.objects[id].trigger = 0;
                }
            }
        } else if let Some(t) = STARTS.iter().position(|n| *n == key) {
            for id in ids {
                if let Some((_, e)) = rows.iter_mut().rev().find(|(j, _)| *j == id) {
                    e.trigger = t
                } else {
                    s.objects[id].trigger = t
                }
            }
        }
        commit(s, &rows)
    })
}
#[derive(Clone, Debug)]
struct Cue {
    id: usize,
    kind: usize,
    step: usize,
    start: f64,
    end: f64,
}
#[derive(Default)]
pub struct Timeline {
    cues: Vec<Cue>,
    ends: Vec<f64>,
    initial: Vec<Pose>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub alpha: f64,
    pub offset: f64,
    pub zoom: f64,
}
impl Pose {
    pub fn apply(self, o: &Obj, width: f64) -> std::borrow::Cow<'_, Obj> {
        if self.alpha == 1. && self.offset == 0. && self.zoom == 1. {
            return std::borrow::Cow::Borrowed(o);
        }
        let mut v = o.clone();
        v.opacity *= self.alpha;
        v.x += self.offset * width + (1. - self.zoom) * o.w / 2.;
        v.y += (1. - self.zoom) * o.h / 2.;
        v.w *= self.zoom;
        v.h *= self.zoom;
        std::borrow::Cow::Owned(v)
    }
}
impl Timeline {
    pub fn new(s: &Slide) -> Self {
        Self::build(s, &sequence(s))
    }
    fn build(s: &Slide, rows: &[Item]) -> Self {
        let mut t = Self {
            cues: vec![],
            ends: vec![0.],
            initial: vec![
                Pose {
                    alpha: 1.,
                    offset: 0.,
                    zoom: 1.
                };
                s.objects.len()
            ],
        };
        let mut seen = vec![false; s.objects.len()];
        let (mut start, mut end) = (0., 0.);
        for (id, e) in rows {
            if !s.visible(&s.objects[*id]) {
                continue;
            }
            if !seen[*id] {
                if e.kind <= 3 {
                    t.initial[*id].alpha = 0.
                }
                seen[*id] = true;
            }
            match e.trigger {
                0 => {
                    t.ends.push(0.);
                    start = 0.
                }
                2 => start = end,
                _ => {}
            }
            start += e.delay;
            end = start + e.duration;
            let step = t.ends.len() - 1;
            t.ends[step] = t.ends[step].max(end);
            t.cues.push(Cue {
                id: *id,
                kind: e.kind,
                step,
                start,
                end,
            })
        }
        t
    }
    pub fn steps(&self) -> usize {
        self.ends.len() - 1
    }
    pub fn duration(&self, step: usize) -> f64 {
        self.ends[step]
    }
    pub fn frame(&self, step: usize, elapsed: f64) -> Vec<Pose> {
        let mut state = self.initial.clone();
        for c in &self.cues {
            if c.step > step {
                break;
            }
            if c.step == step && elapsed < c.start {
                continue;
            }
            let f = if c.step < step {
                1.
            } else {
                ((elapsed - c.start) / (c.end - c.start)).clamp(0., 1.)
            };
            let f = f * f * (3. - 2. * f);
            let v = &mut state[c.id];
            match c.kind {
                1 => v.alpha = 1.,
                2 => v.alpha = f,
                3 => {
                    v.alpha = 1.;
                    v.offset = f - 1.
                }
                4 => v.alpha = 1. - f,
                5 => v.zoom = 1. + (std::f64::consts::PI * f).sin() * 0.08,
                _ => {}
            }
        }
        state
    }
    fn preview(&self, mut elapsed: f64) -> Option<Vec<Pose>> {
        for (step, dur) in self.ends.iter().enumerate() {
            if elapsed < dur + 0.45 {
                return Some(self.frame(step, elapsed));
            }
            elapsed -= dur + 0.45
        }
        None
    }
}

struct Panel {
    deck: Deck,
    index: usize,
    rows: RefCell<Vec<Item>>,
    list: Row,
    area: DrawingArea,
    play: RefCell<Option<(Instant, Timeline)>>,
    focus: Cell<usize>,
    object: gtk::DropDown,
    ids: Vec<usize>,
}
impl Panel {
    fn stop(&self) {
        self.play.take();
        self.area.queue_draw()
    }
    fn preview(&self) {
        self.play.replace(Some((
            Instant::now(),
            Timeline::build(&self.deck.slides[self.index], &self.rows.borrow()),
        )));
        self.area.queue_draw()
    }
    fn reorder(self: &Rc<Self>, from: usize, to: usize) {
        let mut rows = self.rows.borrow_mut();
        if from >= rows.len() || to >= rows.len() {
            return;
        }
        let item = rows.remove(from);
        rows.insert(to, item);
        drop(rows);
        self.rebuild()
    }
    fn rebuild(self: &Rc<Self>) {
        self.stop();
        while let Some(c) = self.list.first_child() {
            self.list.remove(&c)
        }
        let rows = self.rows.borrow();
        if rows.is_empty() {
            self.list.append(&label(tr("Sin efecto"), "dim-label"))
        }
        let columns: Vec<_> = (0..9)
            .map(|_| gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal))
            .collect();
        if !rows.is_empty() {
            let head = Row::new(Horizontal, 6);
            for (i, name) in [
                "Orden",
                "Objeto",
                "Efecto",
                "Inicio",
                "Duración",
                "Retraso",
                "",
                "",
                "",
            ]
            .iter()
            .enumerate()
            {
                let text = if i == 4 || i == 5 {
                    format!("{} (s)", tr(name))
                } else {
                    tr(name).to_owned()
                };
                let l = label(&text, "dim-label");
                l.set_hexpand(i == 1);
                columns[i].add_widget(&l);
                head.append(&l)
            }
            self.list.append(&head)
        }
        for (j, (id, e)) in rows.iter().enumerate() {
            let row = Row::new(Horizontal, 6);
            let handle = Button::with_label(&format!("⠿  {}", j + 1));
            handle.set_cursor_from_name(Some("grab"));
            handle.add_css_class("flat");
            let drag = gtk::DragSource::builder()
                .actions(gdk::DragAction::MOVE)
                .build();
            drag.connect_prepare(move |_, _, _| {
                Some(gdk::ContentProvider::for_value(&(j as u32).to_value()))
            });
            handle.add_controller(drag);
            let target = gtk::DropTarget::new(u32::static_type(), gdk::DragAction::MOVE);
            let weak = Rc::downgrade(self);
            target.connect_drop(move |_, v, _, _| {
                if let (Some(p), Ok(from)) = (weak.upgrade(), v.get::<u32>()) {
                    p.reorder(from as usize, j);
                    true
                } else {
                    false
                }
            });
            row.add_controller(target);
            row.append(&handle);
            let name = layers::title(&self.deck.slides[self.index].objects[*id], *id);
            let title = label(&name, "heading");
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title.set_max_width_chars(17);
            title.set_hexpand(true);
            title.set_tooltip_text(Some(&name));
            row.append(&title);
            let weak = Rc::downgrade(self);
            let id = *id;
            handle.connect_clicked(move |_| {
                if let Some(p) = weak.upgrade() {
                    if let Some(k) = p.ids.iter().position(|v| *v == id) {
                        p.object.set_selected(k as u32)
                    }
                    p.stop()
                }
            });
            for (kind, names, index) in [
                (true, &NAMES[1..], e.kind - 1),
                (false, &STARTS[..], e.trigger),
            ] {
                let items = names.iter().map(|v| tr(v)).collect::<Vec<_>>();
                let menu = gtk::DropDown::from_strings(&items);
                menu.set_selected(index as u32);
                let weak = Rc::downgrade(self);
                menu.connect_selected_notify(move |m| {
                    if let Some(p) = weak.upgrade() {
                        let n = m.selected() as usize;
                        let mut rows = p.rows.borrow_mut();
                        let e = &mut rows[j].1;
                        if kind {
                            e.kind = n + 1
                        } else {
                            e.trigger = n
                        }
                        if let Some(k) = p.ids.iter().position(|v| *v == id) {
                            p.object.set_selected(k as u32)
                        }
                        p.stop()
                    }
                });
                row.append(&picker::menu(&menu, names, 3, |b, i| {
                    if kind {
                        gallery::motion_tile(b, NAMES[i + 1])
                    } else {
                        picker::card(b, names[i], false, move |c, w, _| {
                            let x = w / 2. - 36.;
                            c.set_source_rgba(0.55, 0.59, 0.65, 0.75);
                            c.rectangle(x, 10., 34., 11.);
                            let _ = c.fill();
                            c.set_source_rgb(0.96, 0.4, 0.2);
                            c.rectangle(x + [18., 0., 38.][i], 29., 34., 11.);
                            let _ = c.fill();
                            if i == 0 {
                                c.move_to(x + 18., 18.);
                                c.line_to(x + 18., 47.);
                                c.line_to(x + 30., 36.);
                                c.set_source_rgb(0.5, 0.56, 0.7);
                                let _ = c.fill();
                            }
                        })
                    }
                }))
            }
            for (dur, name, value) in [(true, "Duración", e.duration), (false, "Retraso", e.delay)]
            {
                let field = gtk::SpinButton::with_range(if dur { 0.01 } else { 0. }, 60., 0.05);
                field.set_digits(2);
                field.set_width_chars(4);
                field.set_value(value);
                field.set_tooltip_text(Some(tr(name)));
                let weak = Rc::downgrade(self);
                field.connect_value_changed(move |f| {
                    if let Some(p) = weak.upgrade() {
                        let mut rows = p.rows.borrow_mut();
                        let e = &mut rows[j].1;
                        if dur {
                            e.duration = f.value()
                        } else {
                            e.delay = f.value()
                        }
                        p.stop()
                    }
                });
                row.append(&field)
            }
            for (sym, tip, delta) in [
                ("go-up-symbolic", "Subir", -1),
                ("go-down-symbolic", "Bajar", 1),
                ("user-trash-symbolic", "Eliminar", 0),
            ] {
                let b = Button::from_icon_name(sym);
                b.add_css_class("flat");
                b.set_tooltip_text(Some(tr(tip)));
                b.set_sensitive(!(j == 0 && delta < 0 || j + 1 == rows.len() && delta > 0));
                let weak = Rc::downgrade(self);
                b.connect_clicked(move |_| {
                    if let Some(p) = weak.upgrade() {
                        if delta == 0 {
                            p.rows.borrow_mut().remove(j);
                            p.rebuild()
                        } else {
                            p.reorder(j, j.saturating_add_signed(delta))
                        }
                    }
                });
                row.append(&b)
            }
            let mut child = row.first_child();
            for group in &columns {
                if let Some(c) = child {
                    group.add_widget(&c);
                    child = c.next_sibling()
                }
            }
            self.list.append(&row)
        }
    }
}
pub fn panel(u: &Rc<Ui>, auto: bool) {
    let number = u.index.get();
    let mut deck = u.deck.borrow().style_only();
    deck.slides.push(u.deck.borrow().slides[number].clone());
    let index = 0;
    let slide = &deck.slides[index];
    let names: Vec<_> = slide
        .objects
        .iter()
        .enumerate()
        .map(|(j, o)| layers::title(o, j))
        .collect();
    let ids: Vec<_> = slide
        .objects
        .iter()
        .enumerate()
        .filter_map(|(j, o)| slide.visible(o).then_some(j))
        .collect();
    if ids.is_empty() {
        u.error(tr("Selecciona un objeto"));
        return;
    }
    let current = u
        .sel
        .borrow()
        .last()
        .and_then(|j| ids.iter().position(|v| v == j))
        .unwrap_or(0);
    let (w, col) = tools::dialog(u, "Panel de animación");
    w.set_default_size(1010, 690);
    let p = Rc::new(Panel {
        object: gtk::DropDown::from_strings(
            &ids.iter().map(|&j| names[j].as_str()).collect::<Vec<_>>(),
        ),
        ids: ids.clone(),
        rows: RefCell::new(sequence(slide)),
        deck,
        index,
        list: Row::new(Vertical, 6),
        area: DrawingArea::builder()
            .height_request(230)
            .vexpand(true)
            .build(),
        play: Default::default(),
        focus: Cell::new(ids[current]),
    });
    let top = Row::new(Horizontal, 16);
    col.append(&top);
    p.area.set_hexpand(true);
    top.append(&p.area);
    let side = Row::new(Vertical, 8);
    side.set_width_request(250);
    top.append(&side);
    let object = p.object.clone();
    object.set_selected(current as u32);
    let weak = Rc::downgrade(&p);
    object.connect_selected_notify(move |m| {
        if let Some(p) = weak.upgrade() {
            p.focus.set(ids[m.selected() as usize]);
            p.stop()
        }
    });
    side.append(&object);
    let kind = gtk::DropDown::from_strings(&NAMES.map(tr)[1..]);
    kind.set_selected(1);
    side.append(&picker::menu(&kind, &NAMES[1..], 3, |b, i| {
        gallery::motion_tile(b, NAMES[i + 1])
    }));
    let weak = Rc::downgrade(&p);
    let add = btn(u, "Añadir efecto", move |_| {
        if let Some(p) = weak.upgrade() {
            p.rows.borrow_mut().push((
                p.focus.get(),
                Effect {
                    kind: kind.selected() as usize + 1,
                    trigger: 0,
                    duration: 0.5,
                    delay: 0.,
                    order: 0,
                },
            ));
            p.rebuild()
        }
    });
    add.set_css_classes(&["raised"]);
    side.append(&add);
    let weak = Rc::downgrade(&p);
    side.append(&btn(u, "Vista previa", move |_| {
        if let Some(p) = weak.upgrade() {
            p.preview()
        }
    }));
    let weak = Rc::downgrade(&p);
    side.append(&btn(u, "Detener", move |_| {
        if let Some(p) = weak.upgrade() {
            p.stop()
        }
    }));
    let weak = Rc::downgrade(&p);
    p.area.set_draw_func(move |_, c, w, h| {
        if let Some(p) = weak.upgrade() {
            let z = canvas::fit(c, &p.deck, w, h, 10.);
            let frame = p
                .play
                .borrow()
                .as_ref()
                .and_then(|(t, line)| line.preview(t.elapsed().as_secs_f64()));
            render::numbered_scene(c, &p.deck, index, number, frame.as_deref());
            if frame.is_none() {
                p.deck.slides[index].objects[p.focus.get()].outline(c, z, false)
            }
        }
    });
    let weak = Rc::downgrade(&p);
    p.area.add_tick_callback(move |_, _| {
        let Some(p) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let done = p.play.borrow().as_ref().map(|(t, line)| {
            t.elapsed().as_secs_f64()
                > line.ends.iter().sum::<f64>() + 0.45 * line.ends.len() as f64
        });
        if let Some(done) = done {
            if done { p.stop() } else { p.area.queue_draw() }
        }
        glib::ControlFlow::Continue
    });
    let click = gtk::GestureClick::new();
    let weak = Rc::downgrade(&p);
    click.connect_pressed(move |_, _, x, y| {
        let Some(p) = weak.upgrade() else { return };
        let (l, t, z) = canvas::transform(&p.deck, p.area.width(), p.area.height(), 10.);
        if let Some(k) = p
            .ids
            .iter()
            .rposition(|&id| p.deck.slides[p.index].objects[id].hit((x - l) / z, (y - t) / z))
        {
            p.object.set_selected(k as u32);
            p.stop()
        }
    });
    p.area.add_controller(click);
    col.append(&gtk::Separator::new(Horizontal));
    let sc = scroll(&p.list);
    sc.set_min_content_height(145);
    sc.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    col.append(&sc);
    p.rebuild();
    if auto {
        p.preview()
    }
    tools::apply(u, &w, &col, move |u| {
        u.change(|d, i| commit(&mut d.slides[i], &p.rows.borrow()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cue(id: usize, kind: usize, trigger: usize, delay: f64, duration: f64) -> Item {
        (
            id,
            Effect {
                kind,
                trigger,
                delay,
                duration,
                order: 0,
            },
        )
    }
    #[test]
    fn synchronized_and_reversible() {
        let mut s = Slide::layout(2);
        let rows = [
            cue(0, 2, 0, 0., 1.),
            cue(1, 3, 1, 0.25, 0.5),
            cue(0, 4, 2, 0.5, 1.),
            cue(0, 1, 0, 0., 0.1),
        ];
        commit(&mut s, &rows);
        let t = Timeline::new(&s);
        assert_eq!(t.steps(), 2);
        assert_eq!(t.duration(1), 2.25);
        let start = t.frame(0, 90.);
        assert_eq!(start[0].alpha, 0.);
        assert_eq!(start[1].alpha, 0.);
        let half = t.frame(1, 0.5);
        assert_eq!(half[0].alpha, 0.5);
        assert_eq!(half[1].offset, -0.5);
        assert_eq!(t.frame(1, 1.75)[0].alpha, 0.5);
        assert_eq!(t.frame(2, 0.)[0].alpha, 1.);
        assert_eq!(t.frame(1, 99.)[0].alpha, 0.);
        s.duration = 5.;
        assert_eq!(Timeline::new(&s).frame(1, 0.5), half);
        s.remap(&[1, 0, 2]);
        assert_eq!(Timeline::new(&s).frame(1, 0.5)[1], half[0]);
    }
    #[test]
    fn automatic_entry_and_hidden_layers() {
        let mut s = Slide::layout(1);
        s.objects[1].hidden = true;
        commit(&mut s, &[cue(0, 1, 1, 0.2, 0.4), cue(1, 2, 0, 0., 0.5)]);
        let t = Timeline::new(&s);
        assert_eq!(t.steps(), 0);
        assert_eq!(t.frame(0, 0.1)[0].alpha, 0.);
        assert_eq!(t.frame(0, 0.3)[0].alpha, 1.);
    }
    #[test]
    fn legacy_and_native_roundtrip() {
        let mut d = Deck::default();
        let s = &mut d.slides[0];
        s.objects[0].effect = 2;
        s.objects[1].effect = 3;
        assert_eq!(Timeline::new(s).steps(), 1);
        let mut rows = sequence(s);
        rows.push(cue(0, 4, 0, 0.3, 2.));
        commit(s, &rows);
        s.rehearsal = Some(20.5);
        let path = std::env::temp_dir().join(format!("{}.mslide", glib::uuid_string_random()));
        fs::write(&path, files::native(&d).unwrap()).unwrap();
        let read = office::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(read, d);
        assert_eq!(Timeline::new(&read.slides[0]).steps(), 2);
        d.slides[0].objects[0].effects[0].duration = 0.;
        assert!(d.validate().is_err())
    }
}
