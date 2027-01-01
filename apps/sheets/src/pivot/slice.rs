use super::*;

impl Ui {
    pub(crate) fn slice_dialog(self: &Rc<Self>) {
        let s = self.sheet.get();
        let m = self.book.borrow();
        let Some(p) = m.settings(s).and_then(|d| d.pivot.clone()) else {
            self.error("Selecciona una hoja de tabla dinámica");
            return;
        };
        let Ok(src) = p.sheet(&m) else {
            self.alert("No se encontró el origen");
            return;
        };
        let b = p.data;
        let names = (b.left..=b.right)
            .map(|c| tools::heading(&m, src, b.top, c))
            .collect::<Vec<_>>();
        let (dialog, body) = tools::dialog(self, "Segmentación");
        dialog.set_default_size(920, 600);
        dialog.set_resizable(true);
        let panel = Row::new(Horizontal, 16);
        panel.set_vexpand(true);
        body.append(&panel);
        let side = Row::new(Vertical, 8);
        side.set_width_request(245);
        panel.append(&side);
        let field = tools::dropdown(&names.iter().map(String::as_str).collect::<Vec<_>>());
        field.set_selected((p.slices.keys().next().copied().unwrap_or(p.row) - b.left) as u32);
        side.append(&field);
        let search = gtk::SearchEntry::new();
        side.append(&search);
        let clear = Button::with_label(tr("Todos"));
        let reset = Button::with_label(tr("Quitar filtros"));
        let actions = Row::new(Horizontal, 6);
        actions.set_homogeneous(true);
        actions.append(&clear);
        actions.append(&reset);
        side.append(&actions);
        let list = gtk::ScrolledWindow::builder().vexpand(true).build();
        side.append(&list);
        let right = Row::new(Vertical, 8);
        right.set_hexpand(true);
        panel.append(&right);
        let summary = label("");
        summary.set_wrap(true);
        summary.set_xalign(0.);
        right.append(&summary);
        let preview_area = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .build();
        right.append(&preview_area);
        let chart = m
            .settings(s)
            .unwrap()
            .charts
            .iter()
            .find(|c| c.pivot.is_some())
            .cloned();
        let connected = peers(&m, &p);
        let menu = gtk::MenuButton::builder()
            .label(tr("Conexiones de informe"))
            .build();
        menu.set_visible(connected.len() > 1 || !p.shared.is_empty());
        let pop = gtk::Popover::new();
        let rows = Row::new(Vertical, 6);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&rows)
            .min_content_width(220)
            .max_content_height(270)
            .propagate_natural_height(true)
            .build();
        pop.set_child(Some(&scroll));
        menu.set_popover(Some(&pop));
        side.append(&menu);
        let state = Rc::new(RefCell::new(p));
        let current = m.get_model().workbook.worksheets[s as usize].sheet_id;
        let all = Rc::new(
            connected
                .iter()
                .map(|&i| m.get_model().workbook.worksheets[i as usize].sheet_id)
                .collect::<Vec<_>>(),
        );
        for i in connected {
            let w = &m.get_model().workbook.worksheets[i as usize];
            let id = w.sheet_id;
            let btn = gtk::CheckButton::with_label(&w.name);
            rows.append(&btn);
            btn.set_sensitive(i != s);
            let read = state.clone();
            let sync = move |btn: &gtk::CheckButton, c| {
                btn.set_active(i == s || read.borrow().connected(c, id))
            };
            sync(&btn, b.left + field.selected() as i32);
            field.connect_selected_notify({
                let btn = btn.clone();
                move |f| sync(&btn, b.left + f.selected() as i32)
            });
            if i == s {
                continue;
            }
            let all = all.clone();
            let state = state.clone();
            let field = field.downgrade();
            btn.connect_toggled(move |btn| {
                let Some(f) = field.upgrade() else { return };
                let c = b.left + f.selected() as i32;
                if state.borrow().connected(c, id) == btn.is_active() {
                    return;
                }
                let mut draft = state.borrow_mut();
                let mut ids = all
                    .iter()
                    .copied()
                    .filter(|&k| draft.connected(c, k))
                    .collect::<BTreeSet<_>>();
                ids.insert(current);
                if btn.is_active() {
                    ids.insert(id);
                } else {
                    ids.remove(&id);
                }
                draft.set_connections(c, Some(ids));
            });
        }
        drop(m);
        let update = {
            let state = state.clone();
            let u = self.clone();
            Rc::new(move || {
                let p = state.borrow();
                let active = p
                    .slices
                    .iter()
                    .map(|(c, set)| format!("{} ({})", names[(c - b.left) as usize], set.len()))
                    .collect::<Vec<_>>()
                    .join("   ·   ");
                match summarize(&u.book.borrow(), &p) {
                    Ok(report) => {
                        summary.set_text(&format!(
                            "{}   {}   ·   {}",
                            report.records,
                            tr("Registros"),
                            active
                        ));
                        let result = Row::new(Vertical, 10);
                        if let Some(ch) = &chart {
                            let ch = ch.clone();
                            let idx = report.headings.len() - 2 - p.measures.len()
                                + ch.pivot.unwrap_or(0);
                            let points = report
                                .rows
                                .iter()
                                .take(report.rows.len() - usize::from(p.totals))
                                .enumerate()
                                .filter(|(i, _)| {
                                    report.layout.get(*i).is_none_or(|role| *role == -1)
                                })
                                .map(|(_, (name, v))| {
                                    (name.trim().to_owned(), v.get(idx).copied().flatten())
                                })
                                .collect::<Vec<_>>();
                            let draw = gtk::DrawingArea::builder()
                                .content_width(charts::W as i32)
                                .content_height(charts::H as i32)
                                .build();
                            charts::follow_theme(&draw);
                            draw.set_draw_func(move |_, c, _, _| {
                                charts::render(
                                    c,
                                    &ch,
                                    &points,
                                    adw::StyleManager::default().is_dark(),
                                )
                            });
                            result.append(&draw);
                        }
                        result.append(&preview(&report, &p));
                        preview_area.set_child(Some(&result));
                    }
                    Err(e) => {
                        summary.set_text(&active);
                        preview_area.set_child(Some(&label(&e)));
                    }
                }
            })
        };
        let rebuild = {
            let state = state.clone();
            let u = self.clone();
            let field = field.downgrade();
            let search = search.downgrade();
            let cache = RefCell::new((0, BTreeSet::new()));
            Rc::new(move || {
                let (Some(field), Some(search)) = (field.upgrade(), search.upgrade()) else {
                    return;
                };
                let col = b.left + field.selected() as i32;
                let query = search.text().to_lowercase();
                let mut cache = cache.borrow_mut();
                if cache.0 != col {
                    let m = u.book.borrow();
                    *cache = (
                        col,
                        (b.top + 1..=b.bottom)
                            .map(|r| value(&m, src, r, col))
                            .collect(),
                    );
                }
                let rows = Row::new(Vertical, 4);
                for (i, v) in cache
                    .1
                    .iter()
                    .filter(|v| group(v).to_lowercase().contains(&query))
                    .enumerate()
                {
                    if i >= 200 {
                        rows.append(&label(tr("Afina la búsqueda")));
                        break;
                    }
                    let btn = gtk::ToggleButton::with_label(group(v));
                    btn.set_tooltip_text(Some(group(v)));
                    btn.set_active(
                        state
                            .borrow()
                            .slices
                            .get(&col)
                            .is_some_and(|set| set.contains(v)),
                    );
                    let state = state.clone();
                    let v = v.clone();
                    let update = update.clone();
                    btn.connect_toggled(move |t| {
                        let mut p = state.borrow_mut();
                        let selected = p.slices.entry(col).or_default();
                        if t.is_active() {
                            selected.insert(v.clone());
                        } else {
                            selected.remove(&v);
                            if selected.is_empty() {
                                p.slices.remove(&col);
                            }
                        }
                        drop(p);
                        update();
                    });
                    rows.append(&btn);
                }
                list.set_child(Some(&rows));
                drop(cache);
                update();
            })
        };
        rebuild();
        field.connect_selected_notify({
            let f = rebuild.clone();
            let search = search.clone();
            move |_| {
                search.set_text("");
                f();
            }
        });
        search.connect_search_changed({
            let f = rebuild.clone();
            move |_| f()
        });
        clear.connect_clicked({
            let field = field.clone();
            let f = rebuild.clone();
            let state = state.clone();
            move |_| {
                state
                    .borrow_mut()
                    .slices
                    .remove(&(b.left + field.selected() as i32));
                f();
            }
        });
        reset.connect_clicked({
            let state = state.clone();
            move |_| {
                state.borrow_mut().slices.clear();
                state.borrow_mut().timeline.clear();
                rebuild();
            }
        });
        let u = self.clone();
        let pin = Button::with_label(tr("Fijar en la hoja"));
        side.append(&pin);
        pin.connect_clicked({
            let state = state.clone();
            let u = u.clone();
            let win = dialog.downgrade();
            move |_| {
                let mut p = state.borrow().clone();
                let c = b.left + field.selected() as i32;
                let count = p.floating.len() as i32;
                if count >= 6 && !p.floating.contains_key(&c) {
                    u.alert(tr("Máximo de seis paneles"));
                    return;
                }
                p.floating.entry(c).or_insert((
                    (u.grid.width() - 220 - 215 * (count % 3)).max(0),
                    36 + 240 * (count / 3),
                ));
                match u.publish_pivot(p, Some(s)) {
                    Ok(()) => {
                        if let Some(w) = win.upgrade() {
                            w.close()
                        }
                    }
                    Err(e) => u.alert(&e),
                }
            }
        });
        tools::apply(&dialog, &body, "Aplicar", move || {
            u.publish_pivot(state.borrow().clone(), Some(s))
        });
    }
}
