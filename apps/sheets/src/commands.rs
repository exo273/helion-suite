use super::*;
use gtk::gdk::{Key as K, ModifierType as M};
const SHORTCUTS: &[(&str, &str)] = &[
    ("Atajos de teclado", "F1"),
    ("Editar celda", "F2"),
    ("Rellenar selección", "Ctrl+Enter"),
    ("Ir a", "Ctrl+G / F5"),
    ("Barra de fórmulas", "F6"),
    ("Menú contextual", "Shift+F10"),
    ("Cambiar de hoja", "Ctrl+PgUp / PgDn"),
    ("Nueva hoja", "Shift+F11"),
    ("Saltar al borde de los datos", "Ctrl+↔ / ↕"),
    ("Seleccionar fila", "Shift+Space"),
    ("Seleccionar columna", "Ctrl+Space"),
    ("Seleccionar todo", "Ctrl+A"),
    ("Copiar", "Ctrl+C"),
    ("Cortar", "Ctrl+X"),
    ("Pegar", "Ctrl+V"),
    ("Deshacer", "Ctrl+Z"),
    ("Rehacer", "Ctrl+Y"),
    ("Rellenar abajo", "Ctrl+D"),
    ("Rellenar derecha", "Ctrl+R"),
    ("Autosuma", "Alt+="),
    ("Filtro", "Ctrl+Shift+L"),
    ("Lista", "Alt+↓"),
    ("Recalcular", "F9 / Ctrl+Alt+F9"),
    ("Macros", "Alt+F8"),
    ("Formato", "Ctrl+1"),
    ("Negrita", "Ctrl+B / Ctrl+2"),
    ("Cursiva", "Ctrl+I / Ctrl+3"),
    ("Subrayado", "Ctrl+U / Ctrl+4"),
    ("Tachado", "Ctrl+5"),
    ("Número", "Ctrl+Shift+!"),
    ("Hora", "Ctrl+Shift+@"),
    ("Fecha", "Ctrl+Shift+#"),
    ("Moneda", "Ctrl+Shift+$"),
    ("%", "Ctrl+Shift+%"),
    ("Científico", "Ctrl+Shift+^"),
    ("General", "Ctrl+Shift+~"),
    ("Fecha actual", "Ctrl+;"),
    ("Hora actual", "Ctrl+Shift+:"),
    ("Mostrar fórmulas", "Ctrl+`"),
    ("Referencia absoluta o relativa", "F4"),
    ("Copiar fórmula superior", "Ctrl+'"),
    ("Funciones", "Shift+F3"),
    ("Gráfico", "Alt+F1"),
    ("Estilos de tabla", "Ctrl+T / Ctrl+L"),
    ("Insertar enlace", "Ctrl+K"),
    ("Insertar fila o columna", "Ctrl++"),
    ("Eliminar fila o columna", "Ctrl+−"),
    ("Zoom", "Ctrl+Alt+= / −"),
    ("Desplazamiento horizontal", "Alt+PgUp / PgDn"),
    ("Cinta", "Ctrl+F1"),
    ("Inicio / Insertar / Fórmulas", "Alt+H / N / M"),
    ("Datos / Vista / Archivo", "Alt+A / W / F"),
    ("Cerrar", "Ctrl+W / Ctrl+F4"),
    ("Estadísticas del libro", "Ctrl+Shift+G"),
    ("Región actual", "Ctrl+Shift+*"),
    ("Buscar", "Ctrl+F"),
    ("Nuevo", "Ctrl+N"),
    ("Abrir", "Ctrl+O / Ctrl+F12"),
    ("Guardar", "Ctrl+S / Shift+F12"),
    ("Guardar como", "F12 / Ctrl+Shift+S"),
    ("Imprimir", "Ctrl+P / Ctrl+Shift+F12"),
];
pub fn hint(name: &str) -> Option<&'static str> {
    SHORTCUTS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, keys)| *keys)
}
pub fn describe(m: &Book, a: &Area, pos: Pos) -> String {
    let (r, c) = pos;
    let v = value(m, a.sheet, r, c);
    let sheet = &m.get_model().workbook.worksheets[a.sheet as usize].name;
    let text = if v.is_empty() {
        tr("Vacía").to_owned()
    } else {
        v.chars().take(180).collect()
    };
    let mut line = format!("{sheet}, {} {}, {text}", tr("Celda"), addr(r, c));
    if a.height > 1 || a.width > 1 {
        line += &format!(
            ", {}, {} {}, {} {}",
            styles::range(a),
            a.height,
            tr("Filas"),
            a.width,
            tr("Columnas")
        )
    }
    if m.settings(a.sheet)
        .and_then(|d| d.filter.as_ref())
        .is_some_and(|f| r == f.block.top && f.block.contains(r, c))
    {
        line += &format!(", {}, Alt+↓", tr("Filtro"));
    } else if m.rule(a.sheet, r, c).is_some_and(records::Rule::is_list) {
        line += &format!(", {}, Alt+↓", tr("Lista"))
    }
    line
}
fn edge(m: &Book, s: u32, (r, c): Pos, vertical: bool, dir: i32) -> Pos {
    use ironcalc::base::types::Cell::EmptyCell;
    let ws = &m.get_model().workbook.worksheets[s as usize];
    let (start, max) = if vertical { (r, ROWS) } else { (c, COLS) };
    let point = |n| if vertical { (n, c) } else { (r, n) };
    let boundary = if dir == 1 { max } else { 1 };
    let visible = |n| !vertical || !m.hidden.contains(&n);
    let filled = |n| {
        let (y, x) = point(n);
        ws.cell(y, x)
            .is_some_and(|v| !matches!(v.as_ref(), EmptyCell { .. }))
    };
    let mut range = (1..=(boundary - start).abs())
        .map(|i| start + i * dir)
        .filter(|&n| visible(n));
    let Some(next) = range.next() else {
        return (r, c);
    };
    if filled(next) {
        if !filled(start) {
            return point(next);
        }
        return point(range.take_while(|&n| filled(n)).last().unwrap_or(next));
    }
    // Horizontal jumps need only the current row, even on million-row sheets.
    if !vertical {
        let cells = ws
            .sheet_data
            .cells_in_row_between(r, next.min(boundary), next.max(boundary));
        let mut occupied = cells
            .filter(|(_, v)| !matches!(v.as_ref(), EmptyCell { .. }))
            .map(|(col, _)| col);
        let target = if dir > 0 {
            occupied.next()
        } else {
            occupied.last()
        };
        return (r, target.unwrap_or(boundary));
    }
    // Search sparse cells instead of testing up to a million empty rows.
    let nearest = ws
        .sheet_data
        .cells()
        .filter_map(|(y, x, v)| {
            let n = if vertical { y } else { x };
            (point(n) == (y, x)
                && (n - start) * dir > 0
                && visible(n)
                && !matches!(v.as_ref(), EmptyCell { .. }))
            .then_some(n)
        })
        .min_by_key(|n| (start - n).abs());
    point(nearest.unwrap_or_else(|| {
        (0..=(boundary - start).abs())
            .map(|i| boundary - i * dir)
            .find(|&n| visible(n))
            .unwrap_or(start)
    }))
}
impl Ui {
    pub fn help_keys(&self) {
        let (w, body) = tools::dialog(self, "Atajos de teclado");
        let list = Row::new(Vertical, 6);
        for &(action, keys) in SHORTCUTS {
            let line = Row::new(Horizontal, 18);
            let l = Label::new(Some(tr(action)));
            l.set_hexpand(true);
            l.set_xalign(0.);
            line.append(&l);
            let k = Label::new(Some(keys));
            k.add_css_class("dim-label");
            line.append(&k);
            list.append(&line);
        }
        body.append(
            &gtk::ScrolledWindow::builder()
                .child(&list)
                .propagate_natural_width(true)
                .min_content_height(420)
                .build(),
        );
        w.present()
    }
    pub fn extra_key(self: &Rc<Self>, k: K, mods: M) -> bool {
        if mods.intersects(M::SUPER_MASK | M::META_MASK) {
            return false;
        }
        let ctrl = mods.contains(M::CONTROL_MASK);
        let shift = mods.contains(M::SHIFT_MASK);
        let alt = mods.contains(M::ALT_MASK);
        let s = self.sheet.get();
        let (r, c) = self.end.get();
        if ctrl
            && !alt
            && shift
            && let Some(fmt) = number_format(k)
        {
            self.style("num_fmt", fmt);
            return true;
        }
        let action = match k.to_lower() {
            K::F1 if alt && !ctrl && !shift => "Gráfico",
            K::F9 if ctrl && alt && !shift => "Recalcular",
            K::equal | K::plus | K::KP_Add | K::minus | K::KP_Subtract if ctrl && alt => {
                let amount = if matches!(k, K::minus | K::KP_Subtract) {
                    -5.
                } else {
                    5.
                };
                self.zoom_scale.set_value(self.zoom_scale.value() + amount);
                return true;
            }
            K::Page_Up | K::Page_Down if alt && !ctrl => {
                let n = (self.axes().0.len() as i32 - 1).max(1);
                self.select((r, if k == K::Page_Up { c - n } else { c + n }), shift);
                return true;
            }
            K::Down if alt && !ctrl => {
                let (x, y) = self.menu_pos();
                let (r, c) = self.anchor.get();
                let m = self.book.borrow();
                let filter = m
                    .settings(s)
                    .and_then(|d| d.filter.as_ref())
                    .is_some_and(|f| f.block.contains(r, c));
                let list = m.rule(s, r, c).is_some_and(records::Rule::is_list);
                drop(m);
                if list {
                    self.choices(r, c, x, y)
                } else if filter {
                    self.filter_pop(c, x, y)
                }
                return list || filter;
            }
            K::F8 if alt && !ctrl && !shift => "Macros",
            K::equal | K::plus if alt && !ctrl => "Autosuma",
            _ if alt => return false,
            K::Menu | K::F10 if k == K::Menu || shift => {
                let (x, y) = self.menu_pos();
                self.context(x, y);
                return true;
            }
            K::F1 if !ctrl && !shift => "Atajos de teclado",
            K::F3 if shift && !ctrl => "Funciones",
            K::F12 if ctrl && shift => "Imprimir",
            K::F12 if ctrl => "Abrir",
            K::F12 if shift => "Guardar",
            K::F4 | K::w if ctrl && !shift => {
                self.page.close();
                return true;
            }
            K::_2 if ctrl => "Negrita",
            K::_3 if ctrl => "Cursiva",
            K::_4 if ctrl => "Subrayado",
            K::_5 if ctrl => "Tachado",
            K::t | K::l if ctrl && !shift => "Estilos de tabla",
            K::g if ctrl && shift => {
                self.alert(&statistics(&self.book.borrow(), s));
                return true;
            }
            K::asterisk | K::KP_Multiply | K::_8 if ctrl && (shift || k != K::_8) => {
                let (start, end) = region(&self.book.borrow(), s, self.anchor.get());
                self.select(start, false);
                self.select(end, true);
                return true;
            }
            K::k if ctrl && !shift => {
                self.prompt("Insertar enlace", "", |u, target| {
                    if target.is_empty() {
                        return;
                    }
                    let (r, c) = u.anchor.get();
                    let label = value(&u.book.borrow(), u.sheet.get(), r, c);
                    let caption = if label.is_empty() { target } else { &label };
                    let quote = |v: &str| v.replace('"', "\"\"");
                    u.edit(Some(&format!(
                        r#"=HIPERVINCULO("{}";"{}")"#,
                        quote(target),
                        quote(caption)
                    )));
                });
                return true;
            }
            K::grave | K::dead_grave if ctrl && !shift => {
                self.show_formulas.set(!self.show_formulas.get());
                self.grid.queue_draw();
                return true;
            }
            K::apostrophe if ctrl && !shift => {
                let (r, c) = self.anchor.get();
                if r > 1 {
                    let v = self.book.borrow().get_cell_content(s, r - 1, c);
                    if let Ok(v) = v {
                        self.edit(Some(&v));
                    }
                }
                return true;
            }
            K::semicolon | K::colon if ctrl => {
                if let Ok(now) = glib::DateTime::now_local() {
                    let time = k == K::colon;
                    if let Ok(v) = now.format(if time { "%H:%M:%S" } else { "%d/%m/%Y" }) {
                        self.edit(Some(v.as_str()));
                    }
                }
                return true;
            }
            K::plus | K::KP_Add | K::minus | K::KP_Subtract if ctrl => {
                let (x, y) = self.menu_pos();
                self.menu(
                    &self.grid,
                    x,
                    y,
                    if matches!(k, K::plus | K::KP_Add) {
                        &["Insertar fila", "Insertar columna"]
                    } else {
                        &["Eliminar fila", "Eliminar columna"]
                    },
                );
                return true;
            }
            K::F5 => "Ir a",
            K::F11 if shift && !ctrl => "Nueva hoja",
            K::F12 => "Guardar como",
            K::d if ctrl && !shift => "Rellenar abajo",
            K::r if ctrl && !shift => "Rellenar derecha",
            K::_1 if ctrl && !shift => {
                let (x, y) = self.menu_pos();
                self.menu(
                    &self.grid,
                    x,
                    y,
                    &[
                        "General",
                        "Número",
                        "Moneda",
                        "%",
                        "Fecha",
                        "|",
                        "Negrita",
                        "Cursiva",
                        "Subrayado",
                        "Color de texto",
                        "Relleno",
                        "Borrar formato",
                    ],
                );
                return true;
            }
            K::Page_Up | K::Page_Down if ctrl => {
                let dir = if k == K::Page_Up { -1 } else { 1 };
                let sheets = self.book.borrow().get_worksheets_properties();
                let mut i = s as i32 + dir;
                while let Some(sheet) = sheets.get(i as usize) {
                    if sheet.state.eq_ignore_ascii_case("visible") {
                        self.switch(i as u32);
                        break;
                    }
                    i += dir;
                }
                return true;
            }
            K::space if ctrl && shift => "Seleccionar todo",
            K::space if ctrl || shift => {
                let (h, w) = dim(&self.book.borrow(), s);
                let a = self.area();
                if ctrl {
                    self.select((1, a.column), false);
                    self.select((h, a.column + a.width - 1), true)
                } else {
                    self.select((a.row, 1), false);
                    self.select((a.row + a.height - 1, w), true)
                }
                return true;
            }
            K::Up | K::Down | K::Left | K::Right if ctrl => {
                let p = edge(
                    &self.book.borrow(),
                    s,
                    (r, c),
                    matches!(k, K::Up | K::Down),
                    if matches!(k, K::Up | K::Left) { -1 } else { 1 },
                );
                self.select(p, shift);
                return true;
            }
            _ => return false,
        };
        self.action(action);
        true
    }
    pub fn context(self: &Rc<Self>, x: f64, y: f64) {
        let (r, c) = self.hit(x, y);
        let a = self.area();
        let mut items = vec!["Cortar", "Copiar", "Pegar", "|"];
        if r == 0 && c != 0 {
            items.extend([
                "Insertar columna",
                "Eliminar columna",
                "Ancho",
                "|",
                "Ordenar",
                "Filtro",
            ])
        } else if c == 0 && r != 0 {
            items.extend([
                "Insertar fila",
                "Eliminar fila",
                "Alto",
                "|",
                "Borrar",
                "Borrar formato",
            ])
        } else {
            if a.height == 1 && a.width == 1 {
                if self
                    .book
                    .borrow()
                    .get_model()
                    .effective_link(a.sheet, a.row, a.column)
                    .is_some()
                {
                    items.push("Abrir enlace")
                }
                items.push("Editar celda")
            } else {
                if a.height > 1 {
                    items.push("Rellenar abajo")
                }
                if a.width > 1 {
                    items.push("Rellenar derecha")
                }
                items.push("Área de impresión")
            }
            items.extend([
                "Borrar",
                "Borrar formato",
                "|",
                "Insertar fila",
                "Insertar columna",
                "Eliminar fila",
                "Eliminar columna",
                "|",
                "Formato",
                "Ordenar",
                "Filtro",
                "Validación",
            ]);
            if self
                .book
                .borrow()
                .settings(a.sheet)
                .and_then(|d| d.pivot.as_ref())
                .is_some()
            {
                items.push("Actualizar resumen")
            } else if a.width > 1 && a.height > 1 {
                items.push("Tabla dinámica")
            }
        }
        self.menu(&self.grid, x, y, &items);
    }
    fn menu(
        self: &Rc<Self>,
        anchor: &impl IsA<gtk::Widget>,
        x: f64,
        y: f64,
        items: &[&'static str],
    ) {
        let p = gtk::Popover::new();
        let list = Row::new(Vertical, 1);
        let mut first = None;
        for &k in items {
            if k == "|" {
                list.append(&gtk::Separator::new(Horizontal));
                continue;
            }
            let b = button(tr(k), "");
            b.add_css_class("menu-item");
            let row = Row::new(Horizontal, 10);
            let icon = match k {
                "Abrir enlace" => "insert-link-symbolic",
                "Editar celda" | "Renombrar hoja" => "document-edit-symbolic",
                "Insertar fila" | "Insertar columna" | "Nueva hoja" => "list-add-symbolic",
                "Eliminar fila" | "Eliminar columna" | "Eliminar hoja" => "list-remove-symbolic",
                "Duplicar hoja" => "edit-copy-symbolic",
                "Rellenar abajo" => "go-down-symbolic",
                "Rellenar derecha" => "go-next-symbolic",
                "Área de impresión" => "document-print-symbolic",
                "Ordenar" => "view-sort-ascending-symbolic",
                "Filtro" => "view-filter-symbolic",
                "Validación" => "object-select-symbolic",
                "Actualizar resumen" => "view-refresh-symbolic",
                "Tabla dinámica" => "view-grid-symbolic",
                "Borrar formato" => "edit-clear-symbolic",
                "Formato" | "Color de texto" | "Relleno" => "applications-graphics-symbolic",
                "Fecha" => "x-office-calendar-symbolic",
                "Ancho" => "go-next-symbolic",
                "Alto" => "go-up-symbolic",
                _ => ribbon::icon(k),
            };
            if !icon.is_empty() {
                row.append(&gtk::Image::from_icon_name(icon))
            }
            let l = Label::new(Some(tr(k)));
            l.set_hexpand(true);
            l.set_xalign(0.);
            row.append(&l);
            if let Some(keys) = hint(k) {
                let key = Label::new(Some(keys));
                key.add_css_class("dim-label");
                row.append(&key)
            }
            b.set_child(Some(&row));
            let pop = p.downgrade();
            bind(&b, self, move |u| {
                if let Some(pop) = pop.upgrade() {
                    pop.popdown()
                }
                u.grid.grab_focus();
                match k {
                    "Abrir enlace" => {
                        let (r, c) = u.anchor.get();
                        u.follow(r, c);
                    }
                    "Editar celda" => u.edit(None),
                    "Formato" => {
                        u.extra_key(K::_1, M::CONTROL_MASK);
                    }
                    _ => u.action(k),
                }
            });
            if first.is_none() {
                first = Some(b.clone())
            }
            list.append(&b);
        }
        let sc = gtk::ScrolledWindow::builder()
            .propagate_natural_width(true)
            .propagate_natural_height(true)
            .max_content_height((self.win.height() - 120).clamp(200, 610))
            .child(&list)
            .build();
        p.set_child(Some(&sc));
        p.set_parent(anchor);
        p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        p.connect_closed(|p| p.unparent());
        p.popup();
        if let Some(b) = first {
            b.grab_focus();
        }
    }
    pub fn sheet_menu(self: &Rc<Self>, btn: &Button, i: u32) {
        let open = {
            let weak = Rc::downgrade(self);
            move |x: f64, y: f64| {
                if let Some(u) = weak.upgrade()
                    && u.commit()
                {
                    if u.sheet.get() != i {
                        u.switch(i)
                    }
                    let mut child = u.sheets.first_child();
                    while let Some(w) = child {
                        if w.has_css_class("chosen") {
                            u.menu(
                                &w,
                                x,
                                y,
                                &[
                                    "Nueva hoja",
                                    "Renombrar hoja",
                                    "Duplicar hoja",
                                    "|",
                                    "Eliminar hoja",
                                ],
                            );
                            break;
                        }
                        child = w.next_sibling()
                    }
                }
            }
        };
        let keys = gtk::EventControllerKey::new();
        let by_key = open.clone();
        keys.connect_key_pressed(move |_, k, _, mods| {
            if k == K::Menu || k == K::F10 && mods.contains(M::SHIFT_MASK) {
                by_key(10., 10.);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        btn.add_controller(keys);
        let click = gtk::GestureClick::new();
        click.set_button(3);
        click.connect_pressed(move |g, _, x, y| {
            g.set_state(gtk::EventSequenceState::Claimed);
            open(x, y);
        });
        btn.add_controller(click);
    }
}

#[test]
fn jumps_and_descriptions() {
    let mut m = empty();
    paste(&mut m, 0, 2, 2, "A\t1\t2\t\t4\nB\t5\nC\t6", 9).unwrap();
    assert_eq!(edge(&m, 0, (2, 2), false, 1), (2, 4));
    assert_eq!(edge(&m, 0, (2, 4), false, 1), (2, 6));
    assert_eq!(edge(&m, 0, (2, 6), false, -1), (2, 4));
    assert_eq!(edge(&m, 0, (4, 2), true, 1), (ROWS, 2));
    assert_eq!(edge(&m, 0, (2, 6), false, 1), (2, COLS));
    assert_eq!(edge(&m, 0, (2, COLS), false, -1), (2, 6));
    m.hidden.insert(4);
    assert_eq!(edge(&m, 0, (ROWS, 2), true, -1), (3, 2));
    let v = describe(&m, &area(0, 2, 2, 2, 2), (3, 3));
    assert!(v.contains("B2:C3") && v.contains("C3, 5"));
}

pub(crate) fn tab_key(title: &str) -> Option<char> {
    Some(match title {
        "Inicio" => 'H',
        "Insertar" => 'N',
        "Fórmulas" => 'M',
        "Datos" => 'A',
        "Vista" => 'W',
        "Archivo" => 'F',
        _ => return None,
    })
}

// GTK reports the shifted symbol, which varies between Spanish and US keyboards.
fn number_format(k: K) -> Option<&'static str> {
    Some(match k {
        K::exclam | K::_1 => "#,##0.00",
        K::at | K::quotedbl | K::_2 => "h:mm AM/PM",
        K::numbersign | K::periodcentered | K::_3 => "dd-mmm-yy",
        K::dollar | K::_4 => r##""$"#,##0.00;("$"#,##0.00)"##,
        K::percent | K::_5 => "0%",
        K::asciicircum | K::ampersand | K::_6 => "0.00E+00",
        K::asciitilde | K::grave => "General",
        _ => return None,
    })
}

fn cycle_reference(text: &str, from: i32, to: i32) -> Option<(String, i32, i32)> {
    if !text.starts_with('=') {
        return None;
    }
    let re = regex::Regex::new(
        r#"(?i)"(?:[^"]|"")*"|'(?:[^']|'')*'|\[[^\]]*\]|\$?([a-z]{1,3})\$?([0-9]+)"#,
    )
    .ok()?;
    let word = |ch: char| ch.is_alphanumeric() || matches!(ch, '_' | '.' | '$');
    let mut out = String::new();
    let mut end = 0;
    let mut delta = 0;
    for cap in re.captures_iter(text) {
        let Some(col) = cap.get(1) else { continue };
        let hit = cap.get(0)?;
        let before = &text[..hit.start()];
        let after = &text[hit.end()..];
        let left = before.chars().count() as i32;
        let right = left + hit.len() as i32;
        if (if from == to {
            from < left || from > right
        } else {
            to <= left || from >= right
        }) || before.chars().next_back().is_some_and(word)
            || after
                .chars()
                .next()
                .is_some_and(|ch| word(ch) || matches!(ch, '!' | '(' | '['))
            || parse(&hit.as_str().replace('$', "")).is_none()
        {
            continue;
        }
        let col_abs = hit.as_str().starts_with('$');
        let row_abs = text.as_bytes()[col.end()] == b'$';
        let replacement = format!(
            "{}{}{}{}",
            if !col_abs { "$" } else { "" },
            col.as_str(),
            if col_abs == row_abs { "$" } else { "" },
            &cap[2]
        );
        out.push_str(&text[end..hit.start()]);
        out.push_str(&replacement);
        delta += replacement.len() as i32 - hit.len() as i32;
        end = hit.end();
        if from == to {
            out.push_str(after);
            return Some((out, right + delta, right + delta));
        }
    }
    if end == 0 {
        return None;
    }
    out.push_str(&text[end..]);
    Some((out, from, to + delta))
}

pub(crate) fn toggle_reference(entry: &Entry) -> bool {
    let pos = entry.position();
    let (a, b) = entry.selection_bounds().unwrap_or((pos, pos));
    let Some((text, start, end)) = cycle_reference(&entry.text(), a, b) else {
        return false;
    };
    entry.set_text(&text);
    entry.select_region(start, end);
    true
}

fn fill_entry(m: &mut Book, a: &Area, anchor: Pos, input: &str) -> Res<()> {
    use ironcalc::base::expressions::types::CellReferenceIndex;
    check(a)?;
    if m.get_merged_cells(a.sheet)?.iter().any(|g| {
        g.row < a.row + a.height
            && g.last_row() >= a.row
            && g.column < a.column + a.width
            && g.last_column() >= a.column
    }) {
        return Err("Hay celdas combinadas en la selección".into());
    }
    let source = CellReferenceIndex {
        sheet: a.sheet,
        row: anchor.0,
        column: anchor.1,
    };
    if input
        .len()
        .saturating_mul(a.height as usize)
        .saturating_mul(a.width as usize)
        > 64 * 1024 * 1024
    {
        return Err("Selección demasiado grande o fuera de la hoja".into());
    }
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .from_writer(Vec::new());
    for row in a.row..a.row + a.height {
        for column in a.column..a.column + a.width {
            let cell = CellReferenceIndex {
                sheet: a.sheet,
                row,
                column,
            };
            let entry = if (row, column) == anchor || !input.starts_with('=') {
                input.to_string()
            } else {
                m.translate_entry(input, &source, &cell)?
            };
            m.validate(a.sheet, row, column, &entry)?;
            writer.write_field(entry).map_err(|e| e.to_string())?;
        }
        writer
            .write_record(std::iter::empty::<&str>())
            .map_err(|e| e.to_string())?;
    }
    let bytes = writer.into_inner().map_err(|e| e.to_string())?;
    m.set_selected_sheet(a.sheet)?;
    m.set_selected_cell(anchor.0, anchor.1)?;
    m.paste_csv_string(a, std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
}
impl Ui {
    pub(crate) fn fill_entry(&self) {
        let a = self.area();
        if !self.editing.get() || (a.width == 1 && a.height == 1) {
            if self.commit() {
                self.grid.grab_focus();
            }
            return;
        }
        let mut m = self.book.borrow_mut();
        if let Err(e) = fill_entry(&mut m, &a, self.anchor.get(), &self.fx.text()) {
            self.error(&e);
            return;
        }
        m.record(1);
        drop(m);
        self.editing.set(false);
        self.grid.grab_focus();
        self.modified();
        self.refresh();
    }
}

#[test]
fn excel_references() {
    let mut text = "=A1".to_owned();
    for expected in ["=$A$1", "=A$1", "=$A1", "=A1"] {
        let end = text.len() as i32;
        text = cycle_reference(&text, end, end).unwrap().0;
        assert_eq!(text, expected);
    }
    assert_eq!(
        cycle_reference("=SUMA(B2:C9)", 6, 11).unwrap().0,
        "=SUMA($B$2:$C$9)"
    );
    assert_eq!(
        cycle_reference("='A2'!C3+LOG10(D4)+\"A1\"", 1, 24)
            .unwrap()
            .0,
        "='A2'!$C$3+LOG10($D$4)+\"A1\""
    );
    assert!(cycle_reference("=XFE1+Foo_A1", 0, 12).is_none());
    assert!(cycle_reference("A1", 2, 2).is_none());
}
#[test]
fn fill_shortcut() {
    let mut m = empty();
    let a = area(0, 2, 2, 2, 2);
    fill_entry(&mut m, &a, (2, 2), "=A2+$A$1").unwrap();
    assert_eq!(m.get_cell_content(0, 3, 3).unwrap(), "=B3+$A$1");
    m.undo().unwrap();
    assert!(m.get_cell_content(0, 3, 3).unwrap().is_empty());
    fill_entry(&mut m, &a, (3, 3), "texto").unwrap();
    assert_eq!(value(&m, 0, 2, 2), "texto");
    fill_entry(&mut m, &a, (3, 3), "").unwrap();
    assert_eq!(value(&m, 0, 2, 2), "");
}

fn statistics(m: &Book, s: u32) -> String {
    use ironcalc::base::types::Cell::EmptyCell;
    let sheets = &m.get_model().workbook.worksheets;
    let (mut count, mut formulas, mut pivots) = (0, 0, 0);
    let mut current = String::new();
    for (i, ws) in sheets.iter().enumerate() {
        let mut n = 0usize;
        let mut f = 0usize;
        for (_, _, cell) in ws.sheet_data.cells() {
            if !matches!(cell.as_ref(), EmptyCell { .. }) {
                n += 1;
            }
            if cell.get_formula().is_some() {
                f += 1;
            }
        }
        count += n;
        formulas += f;
        pivots += usize::from(m.settings(i as u32).is_some_and(|v| v.pivot.is_some()));
        if i == s as usize {
            let (r, c) = dim(m, s);
            current = format!(
                "{}   ·   {}\n{}   {n}\n{}   {f}",
                ws.name,
                addr(r, c),
                tr("Celdas con datos"),
                tr("Fórmulas")
            );
        }
    }
    format!(
        "{current}\n\n{}   {}\n{}   {count}\n{}   {formulas}\n{}   {pivots}",
        tr("Hojas"),
        sheets.len(),
        tr("Celdas con datos"),
        tr("Fórmulas"),
        tr("Tablas dinámicas")
    )
}

// Expand only across occupied borders. Stop at blank rows and columns.
fn region(m: &Book, s: u32, (r, c): Pos) -> (Pos, Pos) {
    let model = m.get_model();
    let occupied = |row, col| model.is_empty_cell(s, row, col) == Ok(false);
    let (mut top, mut bottom, mut left, mut right) = (r, r, c, c);
    loop {
        let old = (top, bottom, left, right);
        while top > 1 && (left..=right).any(|x| occupied(top - 1, x)) {
            top -= 1;
        }
        while bottom < ROWS && (left..=right).any(|x| occupied(bottom + 1, x)) {
            bottom += 1;
        }
        while left > 1 && (top..=bottom).any(|y| occupied(y, left - 1)) {
            left -= 1;
        }
        while right < COLS && (top..=bottom).any(|y| occupied(y, right + 1)) {
            right += 1;
        }
        if old == (top, bottom, left, right) {
            return ((top, left), (bottom, right));
        }
    }
}
#[test]
fn shortcut_region_and_stats() {
    let mut m = empty();
    paste(&mut m, 0, 2, 2, "a\tb\n1\t=B3+1", b'\t').unwrap();
    m.set_user_input(0, 5, 2, "z").unwrap();
    assert_eq!(region(&m, 0, (3, 3)), ((2, 2), (3, 3)));
    assert!(statistics(&m, 0).contains(&format!("{}   5", tr("Celdas con datos"))));
}
