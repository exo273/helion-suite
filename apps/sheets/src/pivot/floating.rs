use super::*;

fn position(panel: &Row, grid: &DrawingArea, x: i32, y: i32) {
    let (width, height) = if panel.has_css_class("sheet-timeline") {
        (372, 175)
    } else {
        (212, 234)
    };
    panel.set_margin_start(x.clamp(0, (grid.width() - width).max(0)));
    panel.set_margin_top(y.clamp(0, (grid.height() - height).max(0)));
}
impl Ui {
    pub(crate) fn position_slicers(&self) {
        let Ok(m) = self.book.try_borrow() else {
            return;
        };
        let Some(p) = m.settings(self.sheet.get()).and_then(|d| d.pivot.as_ref()) else {
            return;
        };
        let mut child = self.layer.first_child();
        while let Some(w) = child {
            child = w.next_sibling();
            if w.has_css_class("sheet-slicer")
                && let Some(panel) = w.downcast_ref::<Row>()
                && let Ok(c) = w.widget_name().parse::<i32>()
                && let Some((x, y)) = if w.has_css_class("sheet-timeline") {
                    p.time_panels.get(&c).map(|v| v.0)
                } else {
                    p.floating.get(&c).copied()
                }
            {
                position(panel, &self.grid, x, y);
            }
        }
    }
    pub(super) fn move_panel(self: &Rc<Self>, s: u32, c: i32, time: bool, pos: Option<Pos>) {
        if self.sheet.get() != s {
            return;
        }
        {
            let mut m = self.book.borrow_mut();
            let Some(p) = m.settings_mut(s).pivot.as_mut() else {
                return;
            };
            if time {
                if let Some(pos) = pos {
                    let Some(v) = p.time_panels.get_mut(&c) else {
                        return;
                    };
                    if v.0 == pos {
                        return;
                    }
                    v.0 = pos;
                } else {
                    p.time_panels.remove(&c);
                }
            } else if let Some(pos) = pos {
                if p.floating.insert(c, pos) == Some(pos) {
                    return;
                }
            } else {
                p.floating.remove(&c);
            }
        }
        self.changed(0);
        if pos.is_none() {
            self.rebuild_slicers();
        }
    }

    pub(super) fn attach_grip(
        self: &Rc<Self>,
        s: u32,
        c: i32,
        time: bool,
        grip: &Label,
        panel: &Row,
    ) {
        let drag = gtk::GestureDrag::new();
        let base = Rc::new(Cell::new((0, 0)));
        let w = panel.downgrade();
        drag.connect_drag_begin({
            let base = base.clone();
            move |_, _, _| {
                if let Some(panel) = w.upgrade() {
                    base.set((panel.margin_start(), panel.margin_top()));
                }
            }
        });
        let w = panel.downgrade();
        let weak = Rc::downgrade(self);
        drag.connect_drag_update(move |_, dx, dy| {
            if let (Some(panel), Some(u)) = (w.upgrade(), weak.upgrade()) {
                let (x, y) = base.get();
                position(&panel, &u.grid, x + dx as i32, y + dy as i32);
            }
        });
        let w = panel.downgrade();
        let weak = Rc::downgrade(self);
        drag.connect_drag_end(move |_, _, _| {
            if let (Some(panel), Some(u)) = (w.upgrade(), weak.upgrade()) {
                u.move_panel(s, c, time, Some((panel.margin_start(), panel.margin_top())));
            }
        });
        grip.add_controller(drag);
    }

    fn slice_click(self: &Rc<Self>, s: u32, c: i32, item: Option<&str>) {
        if self.sheet.get() != s || !self.commit() {
            self.rebuild_slicers();
            return;
        }
        let Some(mut p) = self.book.borrow().settings(s).and_then(|d| d.pivot.clone()) else {
            return;
        };
        if let Some(v) = item {
            let set = p.slices.entry(c).or_default();
            if !set.remove(v) {
                set.insert(v.into());
            }
            if set.is_empty() {
                p.slices.remove(&c);
            }
        } else {
            p.slices.remove(&c);
        }
        let result = publish(&mut self.book.borrow_mut(), p, Some(s));
        match result {
            Ok(_) => {
                self.modified();
                self.refresh();
            }
            Err(e) => self.alert(&e),
        }
        self.rebuild_slicers();
    }

    pub(crate) fn rebuild_slicers(self: &Rc<Self>) {
        let mut child = self.layer.first_child();
        while let Some(w) = child {
            child = w.next_sibling();
            if w.has_css_class("sheet-slicer") {
                self.layer.remove_overlay(&w);
            }
        }
        let s = self.sheet.get();
        let m = self.book.borrow();
        let Some(p) = m.settings(s).and_then(|d| d.pivot.as_ref()) else {
            return;
        };
        let Ok(src) = p.sheet(&m) else { return };
        for (&c, &((x, y), unit)) in &p.time_panels {
            let mode = p.timeline.get(&c).map_or(unit, |t| t.mode);
            let panel = self.time_panel(s, c, mode, tools::heading(&m, src, p.data.top, c), p);
            self.layer.add_overlay(&panel);
            self.layer.set_clip_overlay(&panel, true);
            position(&panel, &self.grid, x, y);
        }
        for (&c, &(x, y)) in &p.floating {
            let panel = Row::new(Vertical, 4);
            panel.add_css_class("card");
            panel.add_css_class("sheet-slicer");
            panel.set_widget_name(&c.to_string());
            panel.add_css_class("background");
            panel.set_halign(gtk::Align::Start);
            panel.set_valign(gtk::Align::Start);
            panel.set_width_request(200);
            let head = Row::new(Horizontal, 2);
            let grip = label(&format!("⠿  {}", tools::heading(&m, src, p.data.top, c)));
            grip.set_hexpand(true);
            grip.set_ellipsize(gtk::pango::EllipsizeMode::End);
            grip.set_max_width_chars(11);
            grip.add_css_class("heading");
            grip.set_cursor_from_name(Some("move"));
            head.append(&grip);
            let reset = button(tr("Todos"), "edit-clear-symbolic");
            reset.set_sensitive(p.slices.contains_key(&c));
            bind(&reset, self, move |u| u.slice_click(s, c, None));
            head.append(&reset);
            let close = button(tr("Quitar panel"), "window-close-symbolic");
            bind(&close, self, move |u| u.move_panel(s, c, false, None));
            head.append(&close);
            panel.append(&head);
            self.attach_grip(s, c, false, &grip, &panel);
            let items = (p.data.top + 1..=p.data.bottom)
                .map(|r| value(&m, src, r, c))
                .collect::<BTreeSet<_>>();
            let scroll = gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .min_content_height(142)
                .build();
            let search = gtk::SearchEntry::new();
            search.set_visible(items.len() > 5);
            panel.append(&search);
            panel.append(&scroll);
            let selected = p.slices.get(&c).cloned().unwrap_or_default();
            let weak = Rc::downgrade(self);
            let render = move |search: &gtk::SearchEntry| {
                let query = search.text().to_lowercase();
                let list = Row::new(Vertical, 3);
                for (i, v) in items
                    .iter()
                    .filter(|v| group(v).to_lowercase().contains(&query))
                    .enumerate()
                {
                    if i == 200 {
                        list.append(&label(tr("Afina la búsqueda")));
                        break;
                    }
                    let btn = gtk::ToggleButton::new();
                    let txt = label(group(v));
                    txt.set_ellipsize(gtk::pango::EllipsizeMode::End);
                    txt.set_max_width_chars(16);
                    btn.set_child(Some(&txt));
                    btn.set_tooltip_text(Some(group(v)));
                    btn.set_active(selected.contains(v));
                    if btn.is_active() {
                        btn.add_css_class("suggested-action");
                    }
                    let weak = weak.clone();
                    let v = v.clone();
                    btn.connect_toggled(move |_| {
                        if let Some(u) = weak.upgrade() {
                            u.slice_click(s, c, Some(&v));
                        }
                    });
                    list.append(&btn);
                }
                scroll.set_child(Some(&list));
            };
            render(&search);
            search.connect_search_changed(render);
            self.layer.add_overlay(&panel);
            self.layer.set_clip_overlay(&panel, true);
            position(&panel, &self.grid, x, y);
        }
    }
}
