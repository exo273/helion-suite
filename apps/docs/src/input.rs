use super::*;
use gdk::{Key as K, ModifierType as M};
use glib::Propagation::{Proceed, Stop};
use unicode_segmentation::UnicodeSegmentation;
thread_local! {static CLIP: RefCell<Option<(gdk::ContentProvider,State)>>=const{RefCell::new(None)};}
impl Ui {
    pub(crate) fn object_hit(&self, x: f64, y: f64) -> Option<(objects::Frame, Option<usize>)> {
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        let n = b.at_y(y, k);
        let x = (x - self.left(b.paper(n).w)) / k;
        let y = (y - b.origin(n, k)) / k;
        b.frames(n).find_map(|f| {
            let corner = f
                .corners()
                .iter()
                .position(|(a, b)| (a - x).abs() < 6. / k && (b - y).abs() < 6. / k);
            (corner.is_some() || (x >= f.x && x <= f.x + f.w && y >= f.y && y <= f.y + f.h))
                .then_some((f, corner))
        })
    }
    fn table_edge(&self, x: f64, y: f64) -> Option<layout::Edge> {
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        let n = b.at_y(y, k);
        b.edge(
            n,
            (x - self.left(b.paper(n).w)) / k,
            (y - b.origin(n, k)) / k,
        )
    }
    pub(crate) fn hit(&self, x: f64, y: f64) -> usize {
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        let n = b.at_y(y, k);
        b.hit(
            n,
            (x - self.left(b.paper(n).w)) / k,
            (y - b.origin(n, k)) / k,
        )
    }
    pub fn clipboard(self: &Rc<Self>, cmd: &str) {
        let cb = self.area.clipboard();
        if matches!(cmd, "Pegar" | "Pegar sin formato") {
            let rich = cmd == "Pegar";
            let copied = CLIP.with_borrow(|v| {
                v.as_ref()
                    .filter(|(p, _)| cb.content().as_ref() == Some(p))
                    .map(|(_, s)| s.clone())
            });
            if rich && let Some(s) = copied {
                self.change(false, |st| st.paste(&s));
                return;
            }
            let u = self.clone();
            let revision = u.rev.get();
            let selection = u.e.borrow().now.selection();
            glib::spawn_future_local(async move {
                let current = || {
                    u.rev.get() == revision
                        && u.e.borrow().now.selection() == selection
                        && u.win.is_sensitive()
                };
                if rich
                    && cb.formats().contain_mime_type("text/html")
                    && let Some(s) = paste::rich(&cb).await
                {
                    if current() {
                        u.change(false, |st| st.paste(&s));
                    }
                } else if let Ok(Some(s)) = cb.read_text_future().await {
                    let s = s.replace("\r\n", "\n").replace('\r', "\n");
                    if s.len() > 2_000_000 {
                        u.error("El texto es demasiado grande.");
                        return;
                    }
                    if current() {
                        u.change(false, |st| st.paste_text(&s))
                    }
                } else if rich && let Ok(Some(t)) = cb.read_texture_future().await {
                    let im = word::image(t.save_to_png_bytes().as_ref(), 380.);
                    if current()
                        && let Ok(im) = im
                    {
                        u.change(false, |s| s.insert_image(im))
                    }
                }
            });
            return;
        }
        let e = self.e.borrow();
        let r = e.now.selection();
        if r.is_empty() {
            return;
        }
        let owner = gdk::ContentProvider::for_value(&e.now.doc.text[r].to_value());
        if cb.set_content(Some(&owner)).is_err() {
            return;
        }
        CLIP.with_borrow_mut(|v| *v = Some((owner, e.now.clone())));
        drop(e);
        if cmd == "Cortar" {
            self.change(false, |s| s.replace(""))
        }
    }
    pub(crate) fn key(self: &Rc<Self>, k: K, m: M) -> bool {
        let shift = m.contains(M::SHIFT_MASK);
        let ctrl = m.contains(M::CONTROL_MASK);
        if m.intersects(M::SUPER_MASK | M::META_MASK | M::HYPER_MASK) {
            return false;
        }
        let alt = m.contains(M::ALT_MASK);
        if self.shortcut(k, m) {
            return true;
        }
        if !ctrl && !alt && (k == K::F6 || k == K::F10 && !shift) {
            if self.area.is_focus() {
                self.tabs.child_focus(if shift {
                    gtk::DirectionType::TabBackward
                } else {
                    gtk::DirectionType::TabForward
                });
            } else {
                self.area.grab_focus();
            }
            return true;
        }
        if k == K::Escape && self.extend.replace(false) {
            return true;
        }
        if k == K::F8 && !ctrl && !alt {
            let e = self.e.borrow();
            let s = &e.now;
            let r = s.selection();
            let at = s.anchor;
            let d = &s.doc;
            let par = d.paragraph(at);
            let word = d
                .text
                .unicode_word_indices()
                .find(|(i, t)| *i <= at && at <= *i + t.len())
                .map_or(at..d.next(at), |(i, t)| i..i + t.len());
            let sentence = d.text[par.clone()]
                .split_sentence_bound_indices()
                .map(|(i, t)| par.start + i..par.start + i + t.len())
                .find(|x| x.contains(&at))
                .unwrap_or(par.clone());
            let choices = [at..at, word, sentence, par, 0..d.text.len()];
            let next = if shift {
                choices
                    .into_iter()
                    .rev()
                    .find(|p| p.len() < r.len() && r.start <= p.start && p.end <= r.end)
            } else {
                choices
                    .into_iter()
                    .find(|p| p.len() > r.len() && p.start <= r.start && r.end <= p.end)
            };
            drop(e);
            self.extend.set(true);
            if let Some(p) = next {
                self.go(p.start, false);
                self.go(p.end, true)
            }
            return true;
        }
        if ctrl
            && !alt
            && !matches!(
                k,
                K::Left
                    | K::Right
                    | K::Up
                    | K::Down
                    | K::Home
                    | K::End
                    | K::Page_Up
                    | K::Page_Down
                    | K::Delete
                    | K::BackSpace
            )
        {
            return false;
        }
        let shift = shift || self.extend.get();
        let e = self.e.borrow();
        let s = &e.now;
        let d = &s.doc;
        let i = s.pos;
        let sel = s.selection();
        let b = &e.book;
        let idx = b.index(i);
        let l = &b.lines[idx];
        if alt {
            if ctrl && !shift && matches!(k, K::Page_Up | K::Page_Down) {
                let y = self.scroll.vadjustment().value()
                    + if k == K::Page_Up {
                        2.
                    } else {
                        self.scroll.height() as f64 - 2.
                    };
                drop(e);
                self.go(self.hit(self.area.width() as f64 / 2., y), false);
                return true;
            }
            if ctrl {
                return false;
            }
            let Some(g) = table::Grid::at(d, i) else {
                return false;
            };
            let last = g.rows.len() - 1;
            let (row, col) = match k {
                K::Home => (g.i, 0),
                K::End => (g.i, usize::MAX),
                K::Page_Up => (0, g.j),
                K::Page_Down => (last, g.j),
                K::KP_Begin | K::KP_5 => {
                    let first = g.rows[0].cells[0].start;
                    let end = g.rows[last].cells.last().unwrap().end;
                    drop(e);
                    self.go(first, false);
                    self.go(end, true);
                    return true;
                }
                _ => return false,
            };
            let cells = &g.rows[row].cells;
            let r = &cells[col.min(cells.len() - 1)];
            let target = if shift && matches!(k, K::End | K::Page_Down) {
                r.end
            } else {
                r.start
            };
            drop(e);
            self.go(target, shift);
            return true;
        }
        let pos = match k {
            K::Up if ctrl => {
                let start = d.paragraph(i).start;
                if start == i && i > 0 {
                    d.paragraph(d.prev(i)).start
                } else {
                    start
                }
            }
            K::Down if ctrl => d.next(d.paragraph(i).end),
            K::Left if !shift && !sel.is_empty() => sel.start,
            K::Right if !shift && !sel.is_empty() => sel.end,
            K::Left if ctrl => d.text[..i]
                .unicode_word_indices()
                .next_back()
                .map_or(0, |x| x.0),
            K::Right if ctrl => d.text[i..]
                .unicode_word_indices()
                .find(|x| x.0 > 0)
                .map_or(d.text.len(), |x| i + x.0),
            K::Left => d.prev(i),
            K::Right => d.next(i),
            K::Home if ctrl => 0,
            K::End if ctrl => d.text.len(),
            K::Home => l.start,
            K::End => {
                if b.lines.get(idx + 1).is_some_and(|n| n.start == l.end) {
                    d.prev(l.end)
                } else {
                    l.end
                }
            }
            K::Up | K::Down => {
                let j = if k == K::Up {
                    idx.saturating_sub(1)
                } else {
                    (idx + 1).min(b.lines.len() - 1)
                };
                let x = self.column.get().unwrap_or_else(|| l.cx(i));
                let target = b.vertical(d, j, x);
                drop(e);
                self.go(target, shift);
                self.column.set(Some(x));
                return true;
            }
            K::Page_Up => b.start(e.page().saturating_sub(1)),
            K::Page_Down => b.start((e.page() + 1).min(b.len() - 1)),
            K::Escape => i,
            K::BackSpace | K::Delete => {
                let r = if !sel.is_empty() {
                    sel
                } else if ctrl && k == K::BackSpace {
                    let left = d.text[..i].rsplit(['\n', '\t']).next().unwrap();
                    i - left.len() + left.unicode_word_indices().next_back().map_or(0, |x| x.0)..i
                } else if ctrl {
                    let right = d.text[i..].split(['\n', '\t']).next().unwrap();
                    i..i + right
                        .unicode_word_indices()
                        .find(|x| x.0 > 0)
                        .map_or(right.len(), |x| x.0)
                } else if k == K::BackSpace {
                    d.prev(i)..i
                } else {
                    i..d.next(i)
                };
                if sel_is_boundary(d, i, &r) {
                    return true;
                }
                if r.is_empty() {
                    return true;
                }
                drop(e);
                self.change(true, |s| {
                    s.anchor = r.start;
                    s.pos = r.end;
                    s.pending = None;
                    s.replace("")
                });
                return true;
            }
            K::Return | K::KP_Enter => {
                drop(e);
                self.change(false, |s| {
                    if shift {
                        s.replace("\u{2028}")
                    } else {
                        s.enter(false)
                    }
                });
                return true;
            }
            K::Tab | K::ISO_Left_Tab if d.paras[d.index(i)].table.is_some() => {
                drop(e);
                self.change(false, |s| s.table_tab(shift));
                return true;
            }
            K::Tab | K::ISO_Left_Tab if d.paras[d.index(i)].list != 0 => {
                drop(e);
                self.change(false, |s| s.list_depth(!shift));
                return true;
            }
            K::Tab => {
                drop(e);
                self.change(false, |s| s.replace("\t"));
                return true;
            }
            _ => return false,
        };
        drop(e);
        self.go(pos, shift);
        true
    }
    pub fn input(self: &Rc<Self>) {
        self.im.set_client_widget(Some(&self.area));
        self.im.set_use_preedit(false);
        let weak = Rc::downgrade(self);
        self.im.connect_commit(move |_, s| {
            if let Some(u) = weak.upgrade()
                && !s.is_empty()
            {
                u.change(true, |st| st.replace(s))
            }
        });
        let weak = Rc::downgrade(self);
        self.area.connect_has_focus_notify(move |area| {
            if let Some(u) = weak.upgrade() {
                if area.has_focus() {
                    u.im.focus_in()
                } else {
                    u.compose.set(None);
                    u.im.focus_out()
                }
                area.queue_draw()
            }
        });
        let weak = Rc::downgrade(self);
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |c, k, _, m| {
            let Some(u) = weak.upgrade() else {
                return Proceed;
            };
            if gtk::prelude::GtkWindowExt::focus(&u.win).is_some_and(|v| {
                v.ancestor(gtk::Popover::static_type()).is_some()
                    || v.is::<gtk::Text>()
                    || v.is::<gtk::TextView>()
            }) {
                return Proceed;
            }
            if k == K::Escape && !u.area.has_focus() {
                u.area.grab_focus();
                return Stop;
            }
            if !u.area.has_focus()
                && k != K::F6
                && !m.contains(M::CONTROL_MASK)
                && !matches!(k, K::F1 | K::F7 | K::F10)
                && !m.contains(M::ALT_MASK)
            {
                return Proceed;
            }
            if u.key(k, m) {
                return Stop;
            }
            if u.area.has_focus()
                && let Some(event) = c.current_event()
                && u.im.filter_keypress(event)
            {
                return Stop;
            }
            Proceed
        });
        self.page.add_controller(keys);
        let click = gtk::GestureClick::new();
        let right = gtk::GestureClick::new();
        right.set_button(3);
        let weak = Rc::downgrade(self);
        right.connect_pressed(move |_, _, x, y| {
            if let Some(u) = weak.upgrade() {
                u.context(Some((x, y)))
            }
        });
        self.area.add_controller(right);
        click.set_button(1);
        let weak = Rc::downgrade(self);
        click.connect_pressed(move |g, count, x, y| {
            if let Some(u) = weak.upgrade() {
                u.extend.set(false);
                u.area.grab_focus();
                if let Some((f, _)) = u.object_hit(x, y) {
                    u.go(f.at, false);
                    u.go(f.at + 3, true);
                    if count == 2 {
                        u.object_command("Editar objeto")
                    }
                    return;
                }
                let i = u.hit(x, y);
                if g.current_event_state().contains(M::CONTROL_MASK) && u.follow_link(i) {
                    return;
                }
                if count == 1 {
                    u.go(i, g.current_event_state().contains(M::SHIFT_MASK))
                } else {
                    let e = u.e.borrow();
                    let d = &e.now.doc;
                    let r = if count == 2 {
                        d.text
                            .unicode_word_indices()
                            .find(|(a, t)| *a <= i && *a + t.len() >= i)
                            .map_or(i..d.next(i), |(a, t)| a..a + t.len())
                    } else {
                        d.paragraph(i)
                    };
                    drop(e);
                    u.go(r.start, false);
                    u.go(r.end, true)
                }
            }
        });
        self.area.add_controller(click);
        let hover = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(self);
        hover.connect_motion(move |_, x, y| {
            if let Some(u) = weak.upgrade() {
                if let Some((_, corner)) = u.object_hit(x, y) {
                    u.area.set_cursor_from_name(Some(match corner {
                        Some(0 | 3) => "nwse-resize",
                        Some(_) => "nesw-resize",
                        None => "grab",
                    }));
                    return;
                }
                u.area.set_cursor_from_name(Some(match u.table_edge(x, y) {
                    Some(e) if e.col == 0 => "row-resize",
                    Some(_) => "col-resize",
                    None => "text",
                }))
            }
        });
        self.area.add_controller(hover);
        let drag = gtk::GestureDrag::new();
        let pointer = Rc::new(Cell::new(None::<(f64, f64)>));
        let pos = pointer.clone();
        let weak = Rc::downgrade(self);
        drag.connect_drag_update(move |g, dx, dy| {
            if let Some(u) = weak.upgrade()
                && let Some((x, y)) = g.start_point()
            {
                if let Some((frame, corner)) = u.object_hit(x, y) {
                    let e = u.e.borrow();
                    let k = u.scale();
                    let n = e.book.at_y(y, k);
                    let mut a = u.left(e.book.paper(n).w) + frame.x * k;
                    let mut b = e.book.origin(n, k) + frame.y * k;
                    let mut w = frame.w * k;
                    let mut h = frame.h * k;
                    if let Some(c) = corner {
                        let ratio = frame.drag_scale(c, dx / k, dy / k);
                        if c % 2 == 0 {
                            a += w * (1. - ratio)
                        }
                        if c < 2 {
                            b += h * (1. - ratio)
                        }
                        w *= ratio;
                        h *= ratio;
                    } else {
                        a += dx;
                        b += dy
                    }
                    u.object_guide.set(Some((a, b, w, h)));
                    u.area.queue_draw();
                    return;
                }
                if let Some(edge) = u.table_edge(x, y) {
                    u.table_guide.set(Some((
                        edge.col > 0,
                        if edge.col > 0 { x + dx } else { y + dy },
                    )));
                    u.area.queue_draw();
                    return;
                }
                let adj = u.scroll.vadjustment();
                pos.set(Some((x + dx, y + dy - adj.value())));
                u.go(u.hit(x + dx, y + dy), true);
            }
        });
        let pos = pointer.clone();
        let weak = Rc::downgrade(self);
        drag.connect_drag_end(move |gesture, dx, dy| {
            pos.set(None);
            let Some(u) = weak.upgrade() else { return };
            u.table_guide.set(None);
            u.object_guide.set(None);
            u.area.queue_draw();
            if let Some((x, y)) = gesture.start_point()
                && let Some((frame, corner)) = u.object_hit(x, y)
                && dx.abs() + dy.abs() > 2.
            {
                let k = u.scale();
                if let Some(c) = corner {
                    let w = frame.w * frame.drag_scale(c, dx / k, dy / k);
                    u.change(false, |s| {
                        s.doc().images.get_mut(&frame.at).unwrap().resize(w)
                    })
                } else {
                    let to = u.hit(x + dx, y + dy);
                    let right = x + dx > u.area.width() as f64 * 0.5;
                    u.change(false, |s| s.move_image(frame.at, to, right))
                }
                return;
            }
            if let Some((x, y)) = gesture.start_point()
                && let Some(edge) = u.table_edge(x, y)
                && dx.abs() + dy.abs() > 1.
            {
                let k = u.scale();
                u.change(false, |s| s.resize_table(edge, dx / k, dy / k))
            }
        });
        let pos = pointer.clone();
        let weak = Rc::downgrade(self);
        drag.connect_cancel(move |_, _| {
            pos.set(None);
            if let Some(u) = weak.upgrade() {
                u.table_guide.set(None);
                u.object_guide.set(None);
                u.area.queue_draw()
            }
        });
        self.area.add_controller(drag);
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(35), move || {
            let Some(u) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if let Some((x, y)) = pointer.get() {
                let adj = u.scroll.vadjustment();
                let h = adj.page_size();
                if h > 48. && (y < 20. || y > h - 20.) {
                    let step = if y < 20. { -16. } else { 16. };
                    adj.set_value(adj.value() + step);
                    u.go(u.hit(x, adj.value() + y.clamp(0., h)), true);
                }
            }
            glib::ControlFlow::Continue
        });
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let z = self.zoom.clone();
        wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
        wheel.connect_scroll(move |g, _, dy| {
            if g.current_event_state().contains(M::CONTROL_MASK) {
                z.set_value(z.value() - dy * 6.);
                Stop
            } else {
                Proceed
            }
        });
        self.scroll.add_controller(wheel);
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(545), move || {
            let Some(u) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if u.area.has_focus() {
                u.blink.set(!u.blink.get());
                u.area.queue_draw()
            }
            glib::ControlFlow::Continue
        });
    }
}

fn sel_is_boundary(d: &Doc, i: usize, r: &std::ops::Range<usize>) -> bool {
    r.len() == 1
        && (d.paras[d.index(i)].table.is_some()
            || d.paras[d.index(r.end)].table.is_some()
            || d.paras[d.index(r.start)].table.is_some())
        && matches!(&d.text[r.clone()], "\t" | "\n")
}
