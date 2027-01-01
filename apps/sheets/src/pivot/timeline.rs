use super::*;

// Store inclusive calendar boundaries rather than a set of currently visible
// cell labels. New dates inside a selected gap must match after an append.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Period {
    pub mode: usize,
    pub from: String,
    pub to: String,
}
impl Period {
    pub fn includes(&self, m: &Book, s: u32, r: i32, c: i32) -> bool {
        dates::period(m, s, r, c, self.mode).is_some_and(|key| self.from <= key && key <= self.to)
    }
}

#[derive(Default)]
struct Bins {
    keys: Vec<String>,
    counts: Vec<usize>,
    lo: usize,
    hi: usize,
}
pub(super) fn bounds(t: &Period) -> Option<(String, String)> {
    let begin = |k: &str| {
        Some(match t.mode {
            2 => format!("{k}-01-01"),
            3 => format!(
                "{}-{:02}-01",
                k.get(..4)?,
                k.get(6..)?
                    .parse::<i32>()
                    .ok()?
                    .checked_mul(3)?
                    .checked_sub(2)?
            ),
            4 => format!("{k}-01"),
            _ => k.to_owned(),
        })
    };
    let a = begin(&t.from)?;
    let b = begin(&next_period(&t.to, t.mode)?)?;
    if a.len() != 10 || b.len() != 10 || serial(&a)? >= serial(&b)? {
        return None;
    }
    Some((a, b))
}

pub(super) fn serial(v: &str) -> Option<i32> {
    use ironcalc::base::formatter::dates::date_to_serial_number;
    if !v.get(..10)?.bytes().enumerate().all(|(i, x)| {
        if i == 4 || i == 7 {
            x == b'-'
        } else {
            x.is_ascii_digit()
        }
    }) {
        return None;
    }
    let y = v.get(..4)?.parse().ok()?;
    let m = v.get(5..7)?.parse().ok()?;
    let d = v.get(8..10)?.parse().ok()?;
    date_to_serial_number(d, m, y).ok()
}

// Keep empty calendar periods visible, but avoid allocating millions of
// hourly bins when two observations are decades apart.
fn next_period(key: &str, mode: usize) -> Option<String> {
    use ironcalc::base::formatter::dates::{date_to_serial_number, from_excel_date};
    let year = key.get(..4)?.parse::<i32>().ok()?;
    if !(1900..=9999).contains(&year) {
        return None;
    }
    match mode {
        2 => Some((year + 1).to_string()),
        3 => {
            let q = key.get(6..)?.parse::<i32>().ok()?;
            Some(if q >= 4 {
                format!("{} T1", year + 1)
            } else {
                format!("{year} T{}", q + 1)
            })
        }
        4 => {
            let month = key.get(5..)?.parse::<i32>().ok()?;
            Some(if month >= 12 {
                format!("{}-01", year + 1)
            } else {
                format!("{year}-{:02}", month + 1)
            })
        }
        _ => {
            let day = key.get(..10)?;
            if mode == 6 {
                let h = key.get(11..13)?.parse::<u32>().ok()?;
                if h < 23 {
                    return Some(format!("{day} {:02}:00", h + 1));
                }
            }
            let serial = date_to_serial_number(
                day.get(8..)?.parse().ok()?,
                day.get(5..7)?.parse().ok()?,
                year,
            )
            .ok()?;
            let d = from_excel_date(serial as i64).ok()?.succ_opt()?;
            Some(if mode == 6 {
                format!("{d} 00:00")
            } else {
                d.to_string()
            })
        }
    }
}
impl Bins {
    fn new(m: &Book, p: &Spec, s: u32, c: i32, mode: usize) -> Self {
        let mut series = BTreeMap::new();
        let other = p.timeline.get(&c).filter(|v| v.mode != mode);
        let mut span: Option<Period> = None;
        for r in p.data.top + 1..=p.data.bottom {
            if let Some(k) = dates::period(m, s, r, c, mode) {
                if other.is_some_and(|v| v.includes(m, s, r, c)) {
                    let range = span.get_or_insert_with(|| Period {
                        mode,
                        from: k.clone(),
                        to: k.clone(),
                    });
                    if k < range.from {
                        range.from = k.clone();
                    }
                    if k > range.to {
                        range.to = k.clone();
                    }
                }
                *series.entry(k).or_insert(0usize) += 1;
            }
        }
        let prior = p
            .timeline
            .get(&c)
            .filter(|v| v.mode == mode)
            .or(span.as_ref());
        if let Some(v) = prior {
            series.entry(v.from.clone()).or_default();
            series.entry(v.to.clone()).or_default();
        }
        if let (Some((first, _)), Some((last, _))) =
            (series.first_key_value(), series.last_key_value())
        {
            let mut key = first.clone();
            let mut missing = vec![];
            while key < *last && missing.len() < 4096 {
                let Some(next) = next_period(&key, mode) else {
                    break;
                };
                if next <= key {
                    break;
                }
                if !series.contains_key(&next) {
                    missing.push(next.clone());
                }
                key = next;
            }
            if key == *last {
                for k in missing {
                    series.insert(k, 0);
                }
            }
        }
        let (keys, counts): (Vec<_>, Vec<_>) = series.into_iter().unzip();
        let (lo, hi) = prior.map_or((0, keys.len().saturating_sub(1)), |v| {
            (
                keys.binary_search(&v.from).unwrap(),
                keys.binary_search(&v.to).unwrap(),
            )
        });
        Self {
            keys,
            counts,
            lo,
            hi,
        }
    }
    fn idx(&self, x: f64, w: i32) -> usize {
        ((x / w.max(1) as f64 * self.keys.len() as f64) as usize)
            .min(self.keys.len().saturating_sub(1))
    }
    fn draw(&self, cr: &gtk::cairo::Context, w: i32, h: i32) {
        if self.keys.is_empty() {
            return;
        }
        let width = w.max(1) as usize;
        let n = self.keys.len();
        let peak = self.counts.iter().max().copied().unwrap_or(1).max(1);
        let step = width as f64 / n as f64;
        cr.set_source_rgba(0.12, 0.72, 0.48, 0.13);
        cr.rectangle(
            self.lo as f64 * step,
            0.,
            (self.hi + 1 - self.lo) as f64 * step,
            h as f64,
        );
        let _ = cr.fill();
        // Reduce dense series to at most one bar per display pixel.
        let chunk = n.div_ceil(width);
        for (i, values) in self.counts.chunks(chunk).enumerate() {
            let j = i * chunk;
            if values.iter().all(|&v| v == 0) {
                continue;
            }
            let bh = (*values.iter().max().unwrap() as f64 / peak as f64 * (h - 12) as f64).max(2.);
            if j <= self.hi && j + values.len() > self.lo {
                cr.set_source_rgb(0.10, 0.68, 0.44);
            } else {
                cr.set_source_rgba(0.5, 0.53, 0.57, 0.48);
            }
            let bar = (step * values.len() as f64 * 0.84).clamp(1., 68.);
            cr.rectangle(
                (j as f64 + values.len() as f64 / 2.) * step - bar / 2.,
                h as f64 - bh,
                bar,
                bh,
            );
            let _ = cr.fill();
        }
    }
}
impl Ui {
    pub(crate) fn timeline_dialog(self: &Rc<Self>) {
        let s = self.sheet.get();
        let book = self.book.borrow();
        let Some(p) = book.settings(s).and_then(|v| v.pivot.clone()) else {
            self.error("Selecciona una hoja de tabla dinámica");
            return;
        };
        let Ok(src) = p.sheet(&book) else { return };
        let b = p.data;
        let cols = (b.left..=b.right)
            .filter(|&c| {
                p.timeline.contains_key(&c)
                    || (b.top + 1..=b.bottom).any(|r| dates::timestamp(&book, src, r, c).is_some())
            })
            .collect::<Vec<_>>();
        if cols.is_empty() {
            self.alert(tr("El origen no contiene fechas"));
            return;
        }
        let names = cols
            .iter()
            .map(|&c| tools::heading(&book, src, b.top, c))
            .collect::<Vec<_>>();
        drop(book);
        let (dialog, body) = tools::dialog(self, "Escala de tiempo");
        dialog.set_default_size(720, 546);
        dialog.set_resizable(true);
        let line = Row::new(Horizontal, 8);
        let field = tools::dropdown(&names.iter().map(String::as_str).collect::<Vec<_>>());
        field.set_selected(
            cols.iter()
                .position(|c| p.timeline.contains_key(c))
                .unwrap_or(0) as u32,
        );
        let unit = tools::dropdown(&dates::MODES[2..].iter().map(|t| tr(t)).collect::<Vec<_>>());
        let initial = cols[field.selected() as usize];
        unit.set_selected(p.timeline.get(&initial).map_or(4, |v| v.mode) as u32 - 2);
        line.append(&field);
        line.append(&unit);
        let clear = Button::with_label(tr("Quitar filtro temporal"));
        line.append(&clear);
        body.append(&line);
        let title = label("");
        title.add_css_class("title-3");
        body.append(&title);
        let graph = DrawingArea::builder()
            .content_height(98)
            .hexpand(true)
            .build();
        graph.set_cursor_from_name(Some("crosshair"));
        graph.set_tooltip_text(Some(tr("Arrastra para seleccionar un intervalo")));
        body.append(&graph);
        let edge = Row::new(Horizontal, 6);
        let first = label("");
        let last = label("");
        first.set_hexpand(true);
        first.set_xalign(0.);
        edge.append(&first);
        edge.append(&last);
        body.append(&edge);
        let scales = ["Desde", "Hasta"].map(|caption| {
            let row = Row::new(Horizontal, 8);
            let name = label(tr(caption));
            name.set_width_chars(9);
            let scale = gtk::Scale::with_range(Horizontal, 0., 1., 1.);
            scale.set_hexpand(true);
            scale.set_draw_value(false);
            scale.update_property(&[gtk::accessible::Property::Label(tr(caption))]);
            row.append(&name);
            row.append(&scale);
            body.append(&row);
            scale
        });
        let pin = Button::with_label(tr("Fijar en la hoja"));
        body.append(&pin);
        let report = gtk::ScrolledWindow::builder()
            .min_content_height(130)
            .vexpand(true)
            .build();
        body.append(&report);
        let bins = Rc::new(RefCell::new(Bins::default()));
        graph.set_draw_func({
            let bins = bins.clone();
            move |_, cr, w, h| bins.borrow().draw(cr, w, h)
        });
        let hover = gtk::EventControllerMotion::new();
        hover.connect_motion({
            let bins = bins.clone();
            let graph = graph.downgrade();
            move |_, x, _| {
                if let Some(g) = graph.upgrade() {
                    let d = bins.borrow();
                    let i = d.idx(x, g.width());
                    if let Some(k) = d.keys.get(i) {
                        g.set_tooltip_text(Some(&format!(
                            "{}   ·   {} {}\n{}",
                            k,
                            d.counts[i],
                            tr("Registros"),
                            tr("Arrastra para seleccionar un intervalo")
                        )));
                    }
                }
            }
        });
        graph.add_controller(hover);
        let draft = Rc::new(RefCell::new(p));
        let busy = Rc::new(Cell::new(false));
        let pending = Rc::new(RefCell::new(None::<glib::SourceId>));
        let cols = Rc::new(cols);
        // The dialog owns this callback. Widgets keep only weak references.
        let update = Rc::new({
            let (bins, draft, u, busy, cols, field, unit, graph, scales) = (
                bins.clone(),
                draft.clone(),
                self.clone(),
                busy.clone(),
                cols.clone(),
                field.clone(),
                unit.clone(),
                graph.clone(),
                scales.clone(),
            );
            move |reload: bool, select: bool| {
                if busy.replace(true) {
                    return;
                }
                let c = cols[field.selected() as usize];
                let mode = unit.selected() as usize + 2;
                let mut data = bins.borrow_mut();
                if reload {
                    *data = Bins::new(&u.book.borrow(), &draft.borrow(), src, c, mode);
                    first.set_text(data.keys.first().map_or("", String::as_str));
                    last.set_text(data.keys.last().map_or("", String::as_str));
                    for scale in &scales {
                        scale.set_range(0., data.keys.len().saturating_sub(1).max(1) as f64);
                        scale.set_sensitive(data.keys.len() > 1);
                    }
                }
                if select && !data.keys.is_empty() {
                    draft.borrow_mut().timeline.insert(
                        c,
                        Period {
                            mode,
                            from: data.keys[data.lo].clone(),
                            to: data.keys[data.hi].clone(),
                        },
                    );
                }
                scales[0].set_value(data.lo as f64);
                scales[1].set_value(data.hi as f64);
                if let Some(t) = draft.borrow().timeline.get(&c) {
                    if t.from == t.to {
                        title.set_text(&t.from);
                    } else {
                        title.set_text(&format!("{}   —   {}", t.from, t.to));
                    }
                } else {
                    title.set_text(tr("Todos"));
                }
                graph.queue_draw();
                busy.set(false);
                if let Some(id) = pending.borrow_mut().take() {
                    id.remove();
                }
                let (timer, draft, u, report) =
                    (pending.clone(), draft.clone(), u.clone(), report.clone());
                let id =
                    glib::timeout_add_local_once(std::time::Duration::from_millis(90), move || {
                        timer.borrow_mut().take();
                        let p = draft.borrow();
                        match summarize(&u.book.borrow(), &p) {
                            Ok(r) => {
                                let content = Row::new(Vertical, 6);
                                content.append(&label(&format!(
                                    "{} {}",
                                    r.records,
                                    tr("Registros")
                                )));
                                content.append(&preview(&r, &p));
                                report.set_child(Some(&content));
                            }
                            Err(e) => report.set_child(Some(&label(&e))),
                        }
                    });
                *pending.borrow_mut() = Some(id);
            }
        });
        for (i, scale) in scales.iter().enumerate() {
            let (busy, bins, weak) = (busy.clone(), bins.clone(), Rc::downgrade(&update));
            scale.connect_value_changed(move |slider| {
                if busy.get() {
                    return;
                }
                let mut d = bins.borrow_mut();
                let k = (slider.value().round() as usize).min(d.keys.len().saturating_sub(1));
                if i == 0 {
                    d.lo = k;
                    d.hi = d.hi.max(k);
                } else {
                    d.hi = k;
                    d.lo = d.lo.min(k);
                }
                drop(d);
                if let Some(f) = weak.upgrade() {
                    f(false, true);
                }
            });
        }
        let drag = gtk::GestureDrag::new();
        let start = Rc::new(Cell::new(0.));
        let point = Rc::new({
            let weak = Rc::downgrade(&update);
            let graph = graph.downgrade();
            let start = start.clone();
            move |delta: f64| {
                let Some(g) = graph.upgrade() else { return };
                let mut d = bins.borrow_mut();
                let a = d.idx(start.get(), g.width());
                let b = d.idx(start.get() + delta, g.width());
                d.lo = a.min(b);
                d.hi = a.max(b);
                drop(d);
                if let Some(f) = weak.upgrade() {
                    f(false, true);
                }
            }
        });
        drag.connect_drag_begin({
            let point = point.clone();
            move |_, x, _| {
                start.set(x);
                point(0.);
            }
        });
        drag.connect_drag_update(move |_, dx, _| point(dx));
        graph.add_controller(drag);
        unit.connect_selected_notify({
            let weak = Rc::downgrade(&update);
            let busy = busy.clone();
            move |_| {
                if !busy.get()
                    && let Some(f) = weak.upgrade()
                {
                    f(true, false);
                }
            }
        });
        field.connect_selected_notify({
            let unit = unit.clone();
            let weak = Rc::downgrade(&update);
            let draft = draft.clone();
            let cols = cols.clone();
            move |field| {
                busy.set(true);
                let c = cols[field.selected() as usize];
                unit.set_selected(draft.borrow().timeline.get(&c).map_or(4, |v| v.mode) as u32 - 2);
                busy.set(false);
                if let Some(f) = weak.upgrade() {
                    f(true, false);
                }
            }
        });
        pin.connect_clicked({
            let (field, cols, unit, draft, u, win) = (
                field.clone(),
                cols.clone(),
                unit.clone(),
                draft.clone(),
                self.clone(),
                dialog.downgrade(),
            );
            move |_| {
                let mut p = draft.borrow().clone();
                let c = cols[field.selected() as usize];
                let n = p.time_panels.len() as i32;
                if n >= 6 && !p.time_panels.contains_key(&c) {
                    u.alert(tr("Máximo de seis paneles"));
                    return;
                }
                let pos = (
                    (u.grid.width() - 390 - 380 * (n / 3)).max(0),
                    36 + 182 * (n % 3),
                );
                p.time_panels.entry(c).or_insert((pos, 4)).1 = unit.selected() as usize + 2;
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
        clear.connect_clicked({
            let draft = draft.clone();
            let weak = Rc::downgrade(&update);
            move |_| {
                draft
                    .borrow_mut()
                    .timeline
                    .remove(&cols[field.selected() as usize]);
                if let Some(f) = weak.upgrade() {
                    f(true, false);
                }
            }
        });
        update(true, false);
        let u = self.clone();
        tools::apply(&dialog, &body, "Aplicar", move || {
            let _keep = &update;
            u.publish_pivot(draft.borrow().clone(), Some(s))
        });
    }
}

#[cfg(test)]
pub(crate) fn sample() -> Book {
    let mut m = crate::book::spanish_orders().unwrap();
    m.set_user_input(0, 1, 1, "Fecha").unwrap();
    for (i, month) in [1, 2, 2, 4, 4, 4, 6, 7].iter().enumerate() {
        m.set_user_input(
            0,
            i as i32 + 2,
            1,
            &format!("'2026-{month:02}-{:02} 12:30", i + 1),
        )
        .unwrap();
    }
    let mut p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    p.row = 2;
    p.timeline.insert(
        1,
        Period {
            mode: 4,
            from: "2026-02".into(),
            to: "2026-04".into(),
        },
    );
    publish(&mut m, p, None).unwrap();
    m
}

#[test]
fn calendar_range_survives_append_and_reload() {
    let mut m = sample();
    let before = Bins::new(&m, m.settings(1).unwrap().pivot.as_ref().unwrap(), 0, 1, 4);
    assert_eq!(before.counts, vec![1, 2, 0, 3, 0, 1, 1]);
    m.set_selected_sheet(0).unwrap();
    let report = |m: &Book| summarize(m, m.settings(1).unwrap().pivot.as_ref().unwrap()).unwrap();
    assert_eq!(report(&m).records, 5);
    paste(&mut m,0,10,1,"'2026-03-10 17:30\tSur\tSilla\t1\t50\t50\tEnviado\n'2026-05-15\tSur\tSilla\t1\t30\t30\tListo",9).unwrap();
    real_dates(&mut m, 11);
    m.record(12);
    assert_eq!(report(&m).records, 6);
    let data = encode(&m).unwrap();
    if let Some(path) = std::env::var_os("SHEETS_TIMELINE_SAMPLE") {
        std::fs::write(path, &data).unwrap();
    }
    let copy = decode(&data).unwrap();
    let p = copy.settings(1).unwrap().pivot.as_ref().unwrap();
    let d = Bins::new(&copy, p, 0, 1, 4);
    assert_eq!((d.lo, d.hi), (1, 3));
    assert_eq!(d.counts, vec![1, 2, 1, 3, 1, 1, 1]);
    assert_eq!(report(&copy).records, 6);
    let mut native = decode(&super::tests::native_only(data)).unwrap();
    assert_eq!(report(&native).records, 6);
    let p = native.settings(1).unwrap().pivot.as_ref().unwrap();
    assert_eq!(p.timeline[&1].to, "2026-04");
    assert_eq!(p.timeline[&1].from, "2026-02");
    assert_eq!(p.data.bottom, 11);
    native.set_selected_sheet(0).unwrap();
    paste(
        &mut native,
        0,
        12,
        1,
        "46100\tSur\tSilla\t1\t25\t25\tListo\n46250\tSur\tSilla\t1\t80\t80\tListo",
        9,
    )
    .unwrap();
    native
        .update_range_style(&area(0, 12, 1, 2, 1), "num_fmt", "yyyy-mm-dd")
        .unwrap();
    native.record(2);
    assert_eq!(
        native
            .settings(1)
            .unwrap()
            .pivot
            .as_ref()
            .unwrap()
            .data
            .bottom,
        13
    );
    assert_eq!(report(&native).records, 7);
    assert_eq!(
        report(&decode(&encode(&native).unwrap()).unwrap()).records,
        7
    );
    m.travel(true).unwrap();
    assert_eq!(report(&m).records, 5);
}

#[test]
fn dates_and_hours_are_inclusive() {
    let mut m = sample();
    let span = Period {
        mode: 6,
        from: "2026-01-01 12:00".into(),
        to: "2026-01-01 13:00".into(),
    };
    for (v, ok) in [
        ("'2026-01-01T11:59", false),
        ("'2026-01-01T12:00", true),
        ("'2026-01-01T13:59", true),
        ("'2026-01-01T14:00", false),
        ("Pendiente", false),
        ("", false),
    ] {
        m.set_user_input(0, 2, 1, v).unwrap();
        assert_eq!(span.includes(&m, 0, 2, 1), ok);
    }
}

#[test]
fn subset_of_projected_month() {
    let mut m = sample();
    let mut p = m.settings(1).unwrap().pivot.clone().unwrap();
    p.row = 1;
    p.date_mode = 4;
    p.timeline.insert(
        1,
        Period {
            mode: 5,
            from: "2026-04-05".into(),
            to: "2026-04-06".into(),
        },
    );
    publish(&mut m, p, Some(1)).unwrap();
    let bytes = encode(&m).unwrap();
    if let Some(path) = std::env::var_os("SHEETS_DAYS_SAMPLE") {
        std::fs::write(path, &bytes).unwrap();
    }
    let native = decode(&super::tests::native_only(bytes)).unwrap();
    let p = native.settings(1).unwrap().pivot.as_ref().unwrap();
    let report = summarize(&native, p).unwrap();
    assert_eq!(report.records, 2);
    assert_eq!(report.rows[0].1[0], Some(1088.));
}

#[test]
fn selected_reports_follow_the_same_period() {
    let mut m = sample();
    let mut other = m.settings(1).unwrap().pivot.clone().unwrap();
    other.row = 3;
    other.timeline.clear();
    let second = publish(&mut m, other, None).unwrap();
    let mut a = m.settings(1).unwrap().pivot.clone().unwrap();
    a.set_connections(1, Some([m.id(1), m.id(second)].into()));
    m.set_selected_sheet(1).unwrap();
    publish(&mut m, a, Some(1)).unwrap();
    let count = |m: &Book| {
        summarize(m, m.settings(second).unwrap().pivot.as_ref().unwrap())
            .unwrap()
            .records
    };
    assert_eq!(count(&m), 5);
    m.travel(true).unwrap();
    assert_eq!(count(&m), 8);
    m.travel(false).unwrap();
    m.set_selected_sheet(0).unwrap();
    paste(
        &mut m,
        0,
        10,
        1,
        "'2026-03-01\tSur\tBanco\t1\t50\t50\tListo",
        9,
    )
    .unwrap();
    m.record(1);
    assert_eq!(count(&m), 6);
    assert_eq!(count(&decode(&encode(&m).unwrap()).unwrap()), 6);
}

#[cfg(test)]
fn real_dates(m: &mut Book, last: i32) {
    for r in 2..=last {
        let (date, sec) = dates::timestamp(m, 0, r, 1).unwrap();
        let serial = ironcalc::base::formatter::dates::date_to_serial_number(
            date[8..].parse().unwrap(),
            date[5..7].parse().unwrap(),
            2026,
        )
        .unwrap();
        m.set_user_input(
            0,
            r,
            1,
            &(serial as f64 + sec as f64 / 86400.)
                .to_string()
                .replace('.', ","),
        )
        .unwrap();
    }
    m.update_range_style(&area(0, 2, 1, last - 1, 1), "num_fmt", "yyyy-mm-dd hh:mm")
        .unwrap();
}

#[test]
fn linked_excel_timelines() {
    let mut m = sample();
    real_dates(&mut m, 9);
    let mut first = m.settings(1).unwrap().pivot.clone().unwrap();
    first.time_panels.insert(1, ((410, 70), 4));
    let mut other = first.clone();
    other.row = 3;
    let second = publish(&mut m, other.clone(), None).unwrap();
    let third = publish(&mut m, other, None).unwrap();
    let ids = BTreeSet::from([m.id(1), m.id(second)]);
    first.set_connections(1, Some(ids.clone()));
    m.set_selected_sheet(1).unwrap();
    publish(&mut m, first, Some(1)).unwrap();
    let bytes = encode(&m).unwrap();
    if let Some(path) = std::env::var_os("SHEETS_LINKED_TIME") {
        std::fs::write(path, &bytes).unwrap();
    }
    // Compare table and direct-range refresh with the same three reports.
    for sheet in [1, second, third] {
        m.settings_mut(sheet).pivot.as_mut().unwrap().fixed_range = true;
    }
    let fixed = encode(&m).unwrap();
    if let Some(path) = std::env::var_os("SHEETS_LINKED_FIXED") {
        std::fs::write(path, &fixed).unwrap();
    }
    for (data, source) in [
        (bytes, r#"name="HelionData1" sheet="Pedidos""#),
        (fixed, r#"ref="A1:G9" sheet="Pedidos""#),
    ] {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&data)).unwrap();
        let mut count = 0;
        for i in 0..zip.len() {
            use std::io::Read;
            let mut file = zip.by_index(i).unwrap();
            if !file
                .name()
                .unwrap()
                .starts_with("xl/pivotCache/pivotCacheDefinition")
                || !file.name().unwrap().ends_with(".xml")
            {
                continue;
            }
            let mut xml = String::new();
            file.read_to_string(&mut xml).unwrap();
            assert!(xml.contains(&format!("<worksheetSource {source}/>")));
            assert!(xml.contains(r#"saveData="1" refreshOnLoad="0""#));
            count += 1;
        }
        assert_eq!(count, 2);
        drop(zip);
        verify_linked_reports(data, second, third, &ids);
    }
}

#[cfg(test)]
fn verify_linked_reports(bytes: Vec<u8>, second: u32, third: u32, ids: &BTreeSet<u32>) {
    let mut copy = decode(&super::tests::native_only(bytes)).unwrap();
    for s in [1, second] {
        let p = copy.settings(s).unwrap().pivot.as_ref().unwrap();
        assert_eq!(p.time_panels.get(&1), Some(&((410, 70), 4)));
        assert_eq!(p.connections.get(&1), Some(ids));
        assert_eq!(p.timeline[&1].mode, 4);
    }
    let mut p = copy.settings(1).unwrap().pivot.clone().unwrap();
    p.timeline.get_mut(&1).unwrap().to = "2026-02".into();
    copy.set_selected_sheet(1).unwrap();
    publish(&mut copy, p, Some(1)).unwrap();
    for (s, count) in [(1, 2), (second, 2), (third, 5)] {
        assert_eq!(
            summarize(&copy, copy.settings(s).unwrap().pivot.as_ref().unwrap())
                .unwrap()
                .records,
            count
        );
    }
}

impl Ui {
    fn apply_time(self: &Rc<Self>, s: u32, c: i32, period: Option<Period>) {
        if self.sheet.get() != s || !self.commit() {
            return;
        }
        let Some(mut p) = self.book.borrow().settings(s).and_then(|d| d.pivot.clone()) else {
            return;
        };
        if let Some(t) = period {
            if let Some(v) = p.time_panels.get_mut(&c) {
                v.1 = t.mode;
            }
            p.timeline.insert(c, t);
        } else {
            p.timeline.remove(&c);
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

    pub(super) fn time_panel(
        self: &Rc<Self>,
        s: u32,
        c: i32,
        mode: usize,
        name: String,
        p: &Spec,
    ) -> Row {
        let panel = Row::new(Vertical, 3);
        for class in ["card", "background", "sheet-slicer", "sheet-timeline"] {
            panel.add_css_class(class);
        }
        panel.set_widget_name(&c.to_string());
        panel.set_halign(gtk::Align::Start);
        panel.set_valign(gtk::Align::Start);
        panel.set_width_request(360);
        let head = Row::new(Horizontal, 3);
        let grip = label(&format!("⠿  {name}"));
        grip.set_hexpand(true);
        grip.set_max_width_chars(12);
        grip.add_css_class("heading");
        grip.set_cursor_from_name(Some("move"));
        self.attach_grip(s, c, true, &grip, &panel);
        head.append(&grip);
        let unit = tools::dropdown(&dates::MODES[2..].iter().map(|t| tr(t)).collect::<Vec<_>>());
        unit.set_selected((mode - 2) as u32);
        head.append(&unit);
        let reset = button(tr("Todos"), "edit-clear-symbolic");
        reset.set_sensitive(p.timeline.contains_key(&c));
        bind(&reset, self, move |u| u.apply_time(s, c, None));
        head.append(&reset);
        let close = button(tr("Quitar panel"), "window-close-symbolic");
        bind(&close, self, move |u| u.move_panel(s, c, true, None));
        head.append(&close);
        panel.append(&head);
        let caption = label("");
        caption.add_css_class("caption");
        panel.append(&caption);
        let graph = DrawingArea::builder()
            .content_height(64)
            .hexpand(true)
            .build();
        graph.set_cursor_from_name(Some("crosshair"));
        graph.set_tooltip_text(Some(tr("Arrastra para seleccionar un intervalo")));
        panel.append(&graph);
        let edge = Row::new(Horizontal, 4);
        let first = label("");
        let last = label("");
        first.set_hexpand(true);
        first.set_xalign(0.);
        edge.add_css_class("caption");
        edge.add_css_class("dim-label");
        edge.append(&first);
        edge.append(&last);
        panel.append(&edge);
        let bins = Rc::new(RefCell::new(Bins::default()));
        let reload = {
            let (weak, bins, g, caption) = (
                Rc::downgrade(self),
                bins.clone(),
                graph.downgrade(),
                caption.clone(),
            );
            move |mode| {
                let (Some(u), Some(graph)) = (weak.upgrade(), g.upgrade()) else {
                    return;
                };
                let m = u.book.borrow();
                let Some(p) = m.settings(s).and_then(|d| d.pivot.as_ref()) else {
                    return;
                };
                let Ok(src) = p.sheet(&m) else { return };
                let data = Bins::new(&m, p, src, c, mode);
                first.set_text(data.keys.first().map_or("", String::as_str));
                last.set_text(data.keys.last().map_or("", String::as_str));
                caption.set_text(&p.timeline.get(&c).map_or_else(
                    || tr("Todos").to_owned(),
                    |t| {
                        if t.from == t.to {
                            t.from.clone()
                        } else {
                            format!("{}   —   {}", t.from, t.to)
                        }
                    },
                ));
                *bins.borrow_mut() = data;
                graph.queue_draw();
            }
        };
        reload(mode);
        unit.connect_selected_notify(move |w| reload(w.selected() as usize + 2));
        graph.set_draw_func({
            let bins = bins.clone();
            move |_, cr, w, h| bins.borrow().draw(cr, w, h)
        });
        let drag = gtk::GestureDrag::new();
        let start = Rc::new(Cell::new(0.));
        let point = Rc::new({
            let (start, bins, g) = (start.clone(), bins.clone(), graph.downgrade());
            move |dx: f64| {
                let g = g.upgrade()?;
                let mut d = bins.borrow_mut();
                let a = d.idx(start.get(), g.width());
                let b = d.idx(start.get() + dx, g.width());
                d.lo = a.min(b);
                d.hi = a.max(b);
                let from = d.keys.get(d.lo)?.clone();
                let to = d.keys.get(d.hi)?.clone();
                caption.set_text(&format!("{from}   —   {to}"));
                g.queue_draw();
                Some(Period {
                    mode: unit.selected() as usize + 2,
                    from,
                    to,
                })
            }
        });
        drag.connect_drag_begin({
            let point = point.clone();
            move |_, x, _| {
                start.set(x);
                point(0.);
            }
        });
        drag.connect_drag_update({
            let point = point.clone();
            move |_, dx, _| {
                point(dx);
            }
        });
        let weak = Rc::downgrade(self);
        drag.connect_drag_end(move |_, dx, _| {
            if let (Some(u), Some(t)) = (weak.upgrade(), point(dx)) {
                u.apply_time(s, c, Some(t));
            }
        });
        graph.add_controller(drag);
        panel
    }
}

#[test]
fn clear_keeps_native_time_control() {
    let mut m = sample();
    real_dates(&mut m, 9);
    let mut p = m.settings(1).unwrap().pivot.clone().unwrap();
    p.timeline.clear();
    p.time_panels.insert(1, ((350, 46), 3));
    publish(&mut m, p, Some(1)).unwrap();
    let bytes = encode(&m).unwrap();
    for data in [&bytes, &super::tests::native_only(bytes.clone())] {
        let copy = decode(data).unwrap();
        let p = copy.settings(1).unwrap().pivot.as_ref().unwrap();
        assert_eq!(p.time_panels[&1], ((350, 46), 3));
        assert!(p.timeline.is_empty());
        assert_eq!(summarize(&copy, p).unwrap().records, 8);
    }
}
