use super::*;
use records::{Block, Filter, Rule};
use std::collections::BTreeSet;

fn stack() -> Row {
    let b = Row::new(Vertical, 10);
    b.set_margin_start(16);
    b.set_margin_end(16);
    b.set_margin_top(14);
    b.set_margin_bottom(14);
    b
}
pub(crate) fn dropdown(items: &[&str]) -> gtk::DropDown {
    let d = gtk::DropDown::from_strings(items);
    d.set_hexpand(true);
    d
}
pub(crate) fn dialog(u: &Ui, title: &str) -> (gtk::Window, Row) {
    let b = stack();
    let d = gtk::Window::builder()
        .title(tr(title))
        .modal(true)
        .transient_for(&u.win)
        .default_width(430)
        .resizable(false)
        .child(&b)
        .build();
    (d, b)
}
pub(crate) fn apply(d: &gtk::Window, b: &Row, title: &str, f: impl Fn() -> Res<()> + 'static) {
    let error = label("");
    error.add_css_class("error");
    error.set_visible(false);
    b.append(&error);
    let btn = Button::with_label(tr(title));
    btn.add_css_class("suggested-action");
    b.append(&btn);
    let w = d.downgrade();
    btn.connect_clicked(move |_| match f() {
        Ok(()) => {
            if let Some(d) = w.upgrade() {
                d.close()
            }
        }
        Err(e) => {
            error.set_text(tr(&e));
            error.set_visible(true)
        }
    });
    d.present()
}
pub(crate) fn heading(m: &Book, s: u32, r: i32, c: i32) -> String {
    let t = book::shown(m, s, r, c);
    let short: String = t.chars().take(20).collect();
    if short.is_empty() {
        col(c)
    } else {
        format!("{}   ·   {}", col(c), short)
    }
}
fn pop(u: &Ui, b: &Row, x: f64, y: f64) -> gtk::Popover {
    let p = gtk::Popover::new();
    p.set_parent(&u.grid);
    p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    p.set_child(Some(b));
    p.connect_closed(|p| p.unparent());
    p
}
fn scroll(b: &Row) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .min_content_width(245)
        .max_content_height(280)
        .propagate_natural_height(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(b)
        .build()
}
impl Ui {
    pub fn freeze(&self, k: &str) {
        let (r, c) = self.anchor.get();
        let (rows, cols) = match k {
            "Primera fila" => (1, 0),
            "Primera columna" => (0, 1),
            "Inmovilizar" => (r - 1, c - 1),
            _ => (0, 0),
        };
        if k == "Inmovilizar" && rows + cols == 0 {
            self.error("Selecciona la celda debajo y a la derecha del área que quieres fijar");
            return;
        }
        let s = self.sheet.get();
        let m = self.book.borrow();
        let z = self.zoom.get();
        if (1..=rows)
            .map(|r| m.get_row_height(s, r).unwrap_or(25.) * z)
            .sum::<f64>()
            > self.grid.height() as f64 - 64.
            || (1..=cols)
                .map(|c| m.get_column_width(s, c).unwrap_or(90.) * z)
                .sum::<f64>()
                > self.grid.width() as f64 - 150.
        {
            self.error("Deja espacio para desplazar la hoja");
            return;
        }
        drop(m);
        self.modify(2, |m, _| {
            m.set_frozen_rows_count(s, rows)?;
            m.set_frozen_columns_count(s, cols)
        });
        self.h.set_value(1.);
        self.v.set_value(1.);
    }
    pub(crate) fn table(&self) -> Option<Block> {
        let a = self.area();
        let m = self.book.borrow();
        let (r, c) = dim(&m, a.sheet);
        let mut b = Block::from(&a);
        if a.height == 1 && a.width == 1 {
            if let Some(f) = m.settings(a.sheet).and_then(|d| d.filter.as_ref())
                && f.block.contains(a.row, a.column)
            {
                return Some(f.block);
            }
            b = Block {
                top: 1,
                left: 1,
                bottom: r,
                right: c,
            };
            if matches!(
                value(&m, a.sheet, r, 1).trim().to_lowercase().as_str(),
                "total" | "totales" | "total general"
            ) {
                b.bottom -= 1
            }
            if let Ok(merges) = m.get_merged_cells(a.sheet) {
                for g in merges {
                    if g.row == 1 && g.width > 1 {
                        b.top = g.last_row() + 1;
                        break;
                    }
                }
            }
        }
        if b.bottom <= b.top || check(&b.range(a.sheet)).is_err() {
            self.error("Selecciona un rango con al menos dos filas");
            return None;
        }
        Some(b)
    }
    pub fn sort_window(self: &Rc<Self>) {
        let Some(b) = self.table() else { return };
        let s = self.sheet.get();
        let m = self.book.borrow();
        let names: Vec<_> = (b.left..=b.right)
            .map(|c| heading(&m, s, b.top, c))
            .collect();
        let (window, body) = dialog(self, "Ordenar filas");
        body.append(&label(&format!(
            "{} – {}   ·   {} filas",
            addr(b.top, b.left),
            addr(b.bottom, b.right),
            b.bottom - b.top + 1
        )));
        let headers = gtk::CheckButton::with_label(tr("La primera fila contiene encabezados"));
        headers.set_active(b.bottom - b.top > 1);
        body.append(&headers);
        if !m.hidden.is_empty() {
            body.append(&label(tr("La ordenación incluye las filas ocultas.")));
        }
        let mut levels = vec![];
        for i in 0..names.len().min(3) {
            let row = Row::new(Horizontal, 6);
            let mut items: Vec<&str> = names.iter().map(String::as_str).collect();
            if i > 0 {
                items.insert(0, tr("Sin otro criterio"))
            }
            let key = dropdown(&items);
            key.update_property(&[gtk::accessible::Property::Label(tr("Columnas"))]);
            if i == 0 {
                key.set_selected((self.anchor.get().1.clamp(b.left, b.right) - b.left) as u32)
            }
            let order = dropdown(&["↑  Ascendente", "↓  Descendente"].map(tr));
            order.update_property(&[gtk::accessible::Property::Label(tr("Ordenar"))]);
            row.append(&key);
            row.append(&order);
            body.append(&row);
            levels.push((key, order));
        }
        let u = self.clone();
        apply(&window, &body, "Ordenar", move || {
            let mut keys = vec![];
            for (i, (key, order)) in levels.iter().enumerate() {
                let c = key.selected() as i32 - i32::from(i > 0);
                if c < 0 {
                    continue;
                }
                if keys.iter().any(|&(v, _)| v == b.left + c) {
                    return Err("Elige columnas diferentes".into());
                }
                keys.push((b.left + c, order.selected() == 1))
            }
            let mut a = b.range(s);
            if headers.is_active() {
                a.row += 1;
                a.height -= 1
            }
            let mut m = u.book.borrow_mut();
            records::sort(&mut m, &a, &keys)?;
            m.record(1);
            drop(m);
            u.modified();
            u.refresh();
            Ok(())
        })
    }
    pub fn filter_window(self: &Rc<Self>) {
        let Some(block) = self.table() else { return };
        let s = self.sheet.get();
        let c = self.anchor.get().1.clamp(block.left, block.right);
        if !self
            .book
            .borrow()
            .settings(s)
            .and_then(|d| d.filter.as_ref())
            .is_some_and(|f| f.block == block)
        {
            self.modify(0, |m, a| {
                m.settings_mut(a.sheet).filter = Some(Filter {
                    block,
                    keep: Default::default(),
                });
                Ok(())
            })
        }
        self.filter_pop(c, self.grid.width() as f64 / 2., 24.);
    }
    pub fn filter_pop(self: &Rc<Self>, c: i32, x: f64, y: f64) {
        let m = self.book.borrow();
        let s = self.sheet.get();
        let Some(f) = m.settings(s).and_then(|d| d.filter.as_ref()) else {
            return;
        };
        let top = f.block.top;
        let body = stack();
        let p = pop(self, &body, x, y);
        let title = label(&heading(&m, s, f.block.top, c));
        title.add_css_class("heading");
        body.append(&title);
        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some("Buscar valores"));
        body.append(&search);
        let all = Row::new(Horizontal, 6);
        let yes = Button::with_label(tr("Todos"));
        let no = Button::with_label(tr("Ninguno"));
        all.append(&yes);
        all.append(&no);
        body.append(&all);
        // Filters persist engine keys. A literal and an error can share a key.
        let mut labels = std::collections::BTreeMap::<String, BTreeSet<String>>::new();
        for r in f.block.top + 1..=f.block.bottom {
            let raw = value(&m, s, r, c);
            let display = if raw.starts_with('#') {
                book::shown(&m, s, r, c)
            } else {
                raw.clone()
            };
            labels.entry(raw).or_default().insert(display);
        }
        let values: BTreeSet<_> = labels.keys().cloned().collect();
        let labels = Rc::new(labels.into_iter().map(|(key, names)| {
            (key, names.into_iter().collect::<Vec<_>>().join(" / "))
        }).collect::<std::collections::BTreeMap<_, _>>());
        let choices = Rc::new(RefCell::new(
            f.keep.get(&c).cloned().unwrap_or_else(|| values.clone()),
        ));
        let values = Rc::new(values);
        let rows = Row::new(Vertical, 3);
        body.append(&scroll(&rows));
        let count = label("");
        body.append(&count);
        let render = Rc::new({
            let values = values.clone();
            let labels = labels.clone();
            let choices = choices.clone();
            move |q: &str| {
                while let Some(w) = rows.first_child() {
                    rows.remove(&w)
                }
                let q = q.to_lowercase();
                let matched = values
                    .iter()
                    .filter(|v| labels[*v].to_lowercase().contains(&q))
                    .collect::<Vec<_>>();
                count.set_text(&format!(
                    "{} {} {} {}",
                    matched.len().min(250), tr("de"),
                    matched.len(), tr("valores")
                ));
                for v in matched.into_iter().take(250) {
                    let item =
                        gtk::CheckButton::with_label(if v.is_empty() { tr("(Vacías)") } else { &labels[v] });
                    item.set_active(choices.borrow().contains(v));
                    let key = v.clone();
                    let set = choices.clone();
                    item.connect_toggled(move |b| {
                        if b.is_active() {
                            set.borrow_mut().insert(key.clone());
                        } else {
                            set.borrow_mut().remove(&key);
                        }
                    });
                    rows.append(&item);
                }
            }
        });
        render("");
        let draw = render.clone();
        search.connect_search_changed(move |e| draw(&e.text()));
        for (button, on) in [(yes, true), (no, false)] {
            let choices = choices.clone();
            let values = values.clone();
            let labels = labels.clone();
            let render = render.clone();
            let search = search.clone();
            button.connect_clicked(move |_| {
                let q = search.text().to_lowercase();
                for v in values.iter().filter(|v| labels[*v].to_lowercase().contains(&q)) {
                    if on {
                        choices.borrow_mut().insert(v.clone());
                    } else {
                        choices.borrow_mut().remove(v);
                    }
                }
                render(&q)
            });
        }
        let ok = Button::with_label(tr("Aplicar filtro"));
        ok.add_css_class("suggested-action");
        body.append(&ok);
        let weak = p.downgrade();
        bind(&ok, self, move |u| {
            if choices.borrow().is_empty() {
                u.error("Selecciona al menos un valor");
                return;
            }
            if let Some(p) = weak.upgrade() {
                p.popdown()
            }
            u.modify(0, |m, _| {
                let f = m
                    .settings_mut(s)
                    .filter
                    .as_mut()
                    .ok_or("Filtro no disponible")?;
                if *choices.borrow() == *values {
                    f.keep.remove(&c);
                } else {
                    f.keep.insert(c, choices.borrow().clone());
                }
                Ok(())
            });
            u.select((top, c), false)
        });
        p.popup()
    }
    pub fn validation_window(self: &Rc<Self>, list: bool) {
        let a = self.area();
        let (d, b) = dialog(self, "Validación de datos");
        let kind = dropdown(
            &[
                "Lista desplegable",
                "Número entero",
                "Decimal",
                "Quitar validación",
            ]
            .map(tr),
        );
        let items = Entry::builder()
            .placeholder_text(tr("Pendiente; En curso; Listo"))
            .build();
        let low = Entry::builder().placeholder_text(tr("Mínimo")).build();
        let high = Entry::builder().placeholder_text(tr("Máximo")).build();
        let limits = Row::new(Horizontal, 6);
        limits.append(&low);
        limits.append(&high);
        let hint = label(tr("Usa punto y coma o un rango como =A1:A20"));
        b.append(&kind);
        b.append(&hint);
        b.append(&items);
        b.append(&limits);
        let field = items.clone();
        let sync = move |k: &gtk::DropDown| {
            field.set_visible(k.selected() == 0);
            hint.set_visible(k.selected() == 0);
            limits.set_visible(matches!(k.selected(), 1 | 2));
        };
        sync(&kind);
        kind.connect_selected_notify(sync);
        match self.book.borrow().rule(a.sheet, a.row, a.column) {
            Some(Rule::Range(id, b)) => {
                if let Some(f) = validation::reference(&self.book.borrow(), a.sheet, *id, *b) {
                    items.set_text(&format!("={f}"))
                }
            }
            Some(Rule::List(v)) => items.set_text(&v.join("; ")),
            Some(Rule::Between(whole, l, h)) if !list => {
                kind.set_selected(if *whole { 1 } else { 2 });
                low.set_text(&l.to_string());
                high.set_text(&h.to_string())
            }
            _ => {}
        }
        let u = self.clone();
        apply(&d, &b, "Aplicar al rango", move || {
            let rule = match kind.selected() {
                0 if items.text().starts_with('=') => Some(
                    validation::source(&u.book.borrow(), a.sheet, &items.text())
                        .ok_or("Usa una fila o una columna de una hoja existente")?,
                ),
                0 => {
                    let v = items
                        .text()
                        .split(';')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect::<Vec<_>>();
                    if v.is_empty()
                        || v.join(",").encode_utf16().count() > 255
                        || v.iter().any(|s| s.contains([',', '"']))
                    {
                        return Err("Usa hasta 255 caracteres sin comas ni comillas".into());
                    }
                    Some(Rule::List(v))
                }
                k @ (1 | 2) => {
                    let number = |e: &Entry| {
                        e.text()
                            .trim()
                            .replace(',', ".")
                            .parse::<f64>()
                            .ok()
                            .filter(|v| v.is_finite() && (k != 1 || v.fract() == 0.))
                            .ok_or("Revisa los límites")
                    };
                    let l = number(&low)?;
                    let h = number(&high)?;
                    if l > h {
                        return Err("El mínimo supera al máximo".into());
                    }
                    Some(Rule::Between(k == 1, l, h))
                }
                _ => None,
            };
            u.modify(0, |m, a| {
                m.set_rule(a, rule);
                Ok(())
            });
            Ok(())
        })
    }
    pub fn choices(self: &Rc<Self>, r: i32, c: i32, x: f64, y: f64) {
        self.select((r, c), false);
        let m = self.book.borrow();

        let Some(rule) = m.rule(self.sheet.get(), r, c) else {
            return;
        };
        let options = rule.options(&m);
        drop(m);
        let container = Row::new(Vertical, 4);
        let p = pop(self, &container, x, y);
        self.pick(&p, &container, options, move |u, _, t| {
            u.edit(Some(t));
            u.select((r, c), false)
        })
    }
    pub fn sheet_picker(self: &Rc<Self>, btn: &Button) {
        if !self.commit() {
            return;
        }
        let sheets: Vec<_> = self
            .book
            .borrow()
            .get_worksheets_properties()
            .into_iter()
            .enumerate()
            .filter(|(_, s)| s.state.eq_ignore_ascii_case("visible"))
            .collect();
        let container = Row::new(Vertical, 4);
        let p = gtk::Popover::new();
        p.set_parent(btn);
        p.set_child(Some(&container));
        p.connect_closed(|p| p.unparent());
        let names = sheets.iter().map(|(_, s)| s.name.clone()).collect();
        self.pick(&p, &container, names, move |u, i, _| {
            u.switch(sheets[i].0 as u32)
        })
    }
    fn pick(
        self: &Rc<Self>,
        p: &gtk::Popover,
        container: &Row,
        options: Vec<String>,
        choose: impl Fn(&Rc<Self>, usize, &str) + 'static,
    ) {
        let search = Entry::builder().placeholder_text(tr("Buscar…")).build();
        let body = Row::new(Vertical, 2);
        let viewport = scroll(&body);
        container.append(&search);
        container.append(&viewport);
        let choose = Rc::new(choose);
        let weak = p.downgrade();
        let ui = Rc::downgrade(self);
        let rows = body.clone();
        let render = move |e: &Entry| {
            while let Some(w) = body.first_child() {
                body.remove(&w)
            }
            let Some(u) = ui.upgrade() else { return };
            let q = e.text().to_lowercase();
            let mut count = 0;
            for (i, t) in options
                .iter()
                .enumerate()
                .filter(|(_, s)| s.to_lowercase().contains(&q))
            {
                if count == 300 {
                    body.append(&label(tr("Escribe más para filtrar")));
                    break;
                }
                count += 1;
                let btn = Button::with_label(t);
                if let Some(title) = btn.child().and_downcast::<Label>() {
                    title.set_max_width_chars(32);
                    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
                    title.set_xalign(0.);
                }
                btn.set_tooltip_text(Some(t));
                btn.add_css_class("flat");
                let w = weak.clone();
                let f = choose.clone();
                let t = t.clone();
                bind(&btn, &u, move |u| {
                    if let Some(p) = w.upgrade() {
                        p.popdown()
                    }
                    f(u, i, &t);
                });
                body.append(&btn);
            }
            if count == 0 {
                body.append(&label(tr("Sin resultados")))
            }
            viewport.vadjustment().set_value(0.);
        };
        render(&search);
        search.connect_changed(render);
        search.connect_activate(move |_| {
            if let Some(b) = rows.first_child().and_downcast::<Button>() {
                b.emit_clicked()
            }
        });
        p.popup();
        search.grab_focus();
    }
}
