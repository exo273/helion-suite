use super::*;
pub(crate) const TABS: &[(&str, &[&str])] = &[
    (
        "Inicio",
        &[
            "Pegar",
            "Copiar",
            "Cortar",
            "|",
            "Tamaño",
            "Negrita",
            "Cursiva",
            "Subrayado",
            "Color de texto",
            "Relleno",
            "|",
            "Izquierda",
            "Centrar",
            "Derecha",
            "Combinar",
            "Condicional",
            "|",
            "Número",
            "%",
            "Moneda",
            "|",
            "Autosuma",
            "Funciones",
        ],
    ),
    (
        "Insertar",
        &[
            "Tabla dinámica",
            "Gráfico",
            "Estilos de tabla",
            "|",
            "Nueva hoja",
            "Duplicar hoja",
            "|",
            "Insertar fila",
            "Insertar columna",
            "|",
            "Funciones",
            "Fecha",
        ],
    ),
    (
        "Fórmulas",
        &[
            "Autosuma",
            "Promedio",
            "Contar",
            "Máximo",
            "Mínimo",
            "|",
            "Funciones",
            "Recalcular",
            "Revisar cálculos",
            "Separadores",
            "Macros",
        ],
    ),
    (
        "Datos",
        &[
            "Tabla dinámica",
            "Actualizar resumen",
            "Segmentación",
            "Escala de tiempo",
            "Gráfico dinámico",
            "|",
            "Ordenar",
            "Filtro",
            "Quitar filtros",
            "|",
            "Validación",
            "Lista",
            "|",
            "Rellenar abajo",
            "Rellenar derecha",
            "|",
            "Borrar",
            "Borrar formato",
            "Seleccionar todo",
        ],
    ),
    (
        "Formato",
        &[
            "Estilos de tabla",
            "Condicional",
            "|",
            "Tamaño",
            "Negrita",
            "Cursiva",
            "Subrayado",
            "Color de texto",
            "Relleno",
            "|",
            "General",
            "Número",
            "%",
            "Moneda",
            "Fecha",
            "|",
            "Ancho",
            "Alto",
            "Separar",
        ],
    ),
    (
        "Vista",
        &[
            "Cuadrícula",
            "Inmovilizar",
            "Primera fila",
            "Primera columna",
            "Liberar",
            "Ir a",
            "Buscar",
            "|",
            "Nueva hoja",
            "Renombrar hoja",
            "Duplicar hoja",
            "Eliminar hoja",
            "|",
            "Idioma",
            "Atajos de teclado",
            "Claro",
            "Oscuro",
            "Sistema",
        ],
    ),
    (
        "Archivo",
        &[
            "Nuevo",
            "Abrir",
            "Guardar",
            "Guardar como",
            "Exportar CSV",
            "Imprimir",
            "Exportar PDF",
            "Área de impresión",
            "Quitar área",
            "Recuperar",
            "Compatibilidad",
            "|",
            "Presupuesto de ejemplo",
            "Pedidos de ejemplo",
            "Panel de ventas",
        ],
    ),
];
pub(crate) fn icon(t: &str) -> &'static str {
    match t {
        "Imprimir" => "document-print-symbolic",
        "Nuevo" => "document-new-symbolic",
        "Guardar" => "document-save-symbolic",
        "Abrir" => "document-open-symbolic",
        "Deshacer" => "edit-undo-symbolic",
        "Rehacer" => "edit-redo-symbolic",
        "Buscar" => "system-search-symbolic",
        "Copiar" => "edit-copy-symbolic",
        "Cortar" => "edit-cut-symbolic",
        "Pegar" => "edit-paste-symbolic",
        "Negrita" => "format-text-bold-symbolic",
        "Cursiva" => "format-text-italic-symbolic",
        "Subrayado" => "format-text-underline-symbolic",
        "Izquierda" => "format-justify-left-symbolic",
        "Centrar" => "format-justify-center-symbolic",
        "Derecha" => "format-justify-right-symbolic",
        "Borrar" => "edit-delete-symbolic",
        _ => "",
    }
}
impl Ui {
    pub fn number_dialog(self: &Rc<Self>, warning: Option<String>) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let current = u.book.borrow().us_text_numbers();
            let comma = tr("Coma decimal");
            let point = tr("Punto decimal");
            let label = if current { point } else { comma };
            let detail = tr("Recalcula números y fechas a partir de texto en todo el libro.");
            let imported = warning.is_some();
            let notice = warning
                .map(|text| format!("{text}\n\n"))
                .unwrap_or_default();
            let prompt = gtk::AlertDialog::builder()
                .message(format!("{} · {label}", tr("Separadores")))
                .detail(format!(
                    "{notice}{detail}\n\n{comma}   1,000 → 1      ·   03/04/2025 → 2025-04-03\n{point}   1,000 → 1000   ·   03/04/2025 → 2025-03-04"
                ))
                .buttons([tr("Cancelar"), comma, point])
                .default_button(if current { 2 } else { 1 })
                .cancel_button(0)
                .build();
            if let Ok(i @ (1 | 2)) = prompt.choose_future(Some(&u.win)).await
                && (i == 2) != current
            {
                u.modify(0, move |m, _| {
                    m.set_us_text_numbers(i == 2);
                    Ok(())
                });
            }
            if imported && u.win.is_visible() {
                recovery::offer(&u);
            }
        });
    }

    fn tool(self: &Rc<Self>, key: &'static str) -> Button {
        let b = button(tr(key), icon(key));
        if let Some(keys) = commands::hint(key) {
            b.set_tooltip_text(Some(&format!("{}   ·   {keys}", tr(key))))
        }
        match key {
            "Color de texto" | "Relleno" => {
                let t = if key == "Relleno" { "▰" } else { "A" };
                let col = if key == "Relleno" {
                    "#ffca47"
                } else {
                    "#ef5350"
                };
                let l = Label::new(None);
                l.set_markup(&format!(
                    "<b><span underline=\"double\" underline_color=\"{col}\">{t}</span></b>  ▾"
                ));
                b.set_child(Some(&l))
            }
            "Funciones" => b.set_label("ƒx"),
            "Autosuma" => b.set_label(&format!("Σ  {}", tr(key))),
            "Moneda" => b.set_label("$"),
            _ => {}
        }
        bind(&b, self, move |u| u.action(key));
        b
    }
    pub fn ribbon(self: &Rc<Self>, bar: &gtk::HeaderBar, root: &Row) {
        for k in ["Nuevo", "Abrir", "Guardar", "Deshacer", "Rehacer"] {
            bar.pack_start(&self.tool(k))
        }
        let save = self.tool("Guardar como");
        save.remove_css_class("flat");
        save.add_css_class("suggested-action");
        bar.pack_end(&save);
        bar.pack_end(&self.tool("Buscar"));
        let tabs = Row::new(Horizontal, 1);
        helion_core::styles::init();
        tabs.add_css_class("tabs");
        let tab_scroll = gtk::ScrolledWindow::builder()
            .child(&tabs)
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(true)
            .propagate_natural_height(true)
            .build();
        root.append(&helion_core::styles::arrows(&tab_scroll));
        let strip = Row::new(Horizontal, 2);
        strip.add_css_class("ribbon");
        let frame = gtk::ScrolledWindow::builder()
            .child(&strip)
            .hscrollbar_policy(gtk::PolicyType::External)
            .hexpand(true)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .build();
        root.append(&helion_core::styles::arrows(&frame));
        let mut first = None;
        let mut shortcuts = Vec::new();
        for &(title, items) in TABS {
            let b = gtk::ToggleButton::with_label(tr(title));
            b.add_css_class("flat");
            b.set_group(first.as_ref());
            b.set_focus_on_click(false);
            tabs.append(&b);
            if let Some(key) = commands::tab_key(title) {
                b.set_tooltip_text(Some(&format!("Alt+{key}")));
                shortcuts.push((key, b.downgrade()));
            }
            let w = Rc::downgrade(self);
            let row = strip.clone();
            let scroll = frame.clone();
            b.connect_toggled(move |b| {
                if b.is_active()
                    && let Some(u) = w.upgrade()
                {
                    while let Some(c) = row.first_child() {
                        row.remove(&c)
                    }
                    u.active.borrow_mut().clear();
                    for &key in items {
                        if key == "|" {
                            row.append(&gtk::Separator::new(Vertical));
                            continue;
                        }
                        let t = u.tool(key);
                        helion_core::styles::named(&t, key, tr(key));
                        row.append(&t);
                        u.active.borrow_mut().push((key, t));
                    }
                    scroll.hadjustment().set_value(0.);
                    u.refresh();
                }
            });
            if first.is_none() {
                first = Some(b.clone());
                b.set_active(true)
            }
        }
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let frame = frame.downgrade();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, k, _, mods| {
            use gdk::{Key as K, ModifierType as M};
            use glib::Propagation::*;
            let Some(u) = weak.upgrade() else {
                return Proceed;
            };
            let Some(frame) = frame.upgrade() else {
                return Proceed;
            };
            let mods = mods
                & (M::ALT_MASK | M::SHIFT_MASK | M::CONTROL_MASK | M::SUPER_MASK | M::META_MASK);
            if k == K::Escape
                && mods.is_empty()
                && !u.editing.get()
                && !u.grid.has_focus()
                && shortcuts
                    .iter()
                    .filter_map(|(_, tab)| tab.upgrade())
                    .any(|tab| tab.has_focus())
            {
                u.grid.grab_focus();
                return Stop;
            }
            if k == K::F1 && mods == M::CONTROL_MASK {
                frame.set_visible(!frame.is_visible());
                if !frame.is_visible() && !u.editing.get() {
                    u.grid.grab_focus();
                }
                return Stop;
            }
            if mods == M::ALT_MASK
                && let Some(ch) = k.to_unicode()
                && let Some(tab) = shortcuts
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(&ch))
                    .and_then(|(_, w)| w.upgrade())
            {
                if u.commit() {
                    frame.set_visible(true);
                    tab.set_active(true);
                    tab.grab_focus();
                }
                return Stop;
            }
            Proceed
        });
        self.win.add_controller(keys);
    }
    #[allow(deprecated)]
    pub(crate) fn prompt(
        self: &Rc<Self>,
        title: &str,
        default: &str,
        apply: impl Fn(&Rc<Ui>, &str) + 'static,
    ) {
        let d = gtk::Dialog::builder()
            .title(tr(title))
            .modal(true)
            .transient_for(&self.win)
            .default_width(350)
            .build();
        let e = Entry::builder()
            .text(default)
            .activates_default(true)
            .margin_top(16)
            .margin_bottom(16)
            .margin_start(16)
            .margin_end(16)
            .build();
        d.content_area().append(&e);
        d.add_button(tr("Cancelar"), gtk::ResponseType::Cancel);
        d.add_button(tr("Aceptar"), gtk::ResponseType::Accept);
        d.set_default_response(gtk::ResponseType::Accept);
        let w = Rc::downgrade(self);
        d.connect_response(move |d, res| {
            if res == gtk::ResponseType::Accept
                && let Some(u) = w.upgrade()
            {
                apply(&u, e.text().trim())
            }
            d.close()
        });
        d.present()
    }
    pub(crate) fn style(&self, k: &str, v: &str) {
        self.change(|m, a| m.update_range_style(a, k, v))
    }
    fn copy(&self, cut: bool) -> Res<()> {
        let a = self.area();
        check(&a)?;
        let mut m = self.book.borrow_mut();
        m.set_selected_cell(a.row, a.column)?;
        m.set_selected_range(
            a.row,
            a.column,
            a.row + a.height - 1,
            a.column + a.width - 1,
        )?;
        let obj = serde_json::to_value(m.copy_to_clipboard()?).map_err(|e| e.to_string())?;
        let t = obj["csv"].as_str().ok_or("No se pudo copiar")?.to_string();
        self.grid.clipboard().set_text(&t);
        self.clip.replace(Some((t, obj)));
        if cut {
            drop(m);
            self.change(|m, a| m.range_clear_contents(a))
        }
        Ok(())
    }
    fn clipboard(self: &Rc<Self>) {
        let u = self.clone();
        let pos = u.anchor.get();
        let s = u.sheet.get();
        glib::spawn_future_local(async move {
            let Ok(Some(t)) = u.grid.clipboard().read_text_future().await else {
                u.error("No hay texto en el portapapeles");
                return;
            };
            if pos != u.anchor.get() || s != u.sheet.get() {
                return;
            }
            if let Some((old, v)) = u.clip.borrow().as_ref()
                && old == &t
            {
                u.change(|m, _| {
                    let from = v["sheet"].as_u64().ok_or("Origen inválido")? as u32;
                    let range: (i32, i32, i32, i32) =
                        serde_json::from_value(v["range"].clone()).map_err(|e| e.to_string())?;
                    let data =
                        serde_json::from_value(v["data"].clone()).map_err(|e| e.to_string())?;
                    check(&area(
                        s,
                        pos.0,
                        pos.1,
                        range.2 - range.0 + 1,
                        range.3 - range.1 + 1,
                    ))?;
                    for r in range.0..=range.2 {
                        for c in range.1..=range.3 {
                            if let Some(text) =
                                v["data"][r.to_string()][c.to_string()]["text"].as_str()
                            {
                                m.validate(s, pos.0 + r - range.0, pos.1 + c - range.1, text)?;
                            }
                        }
                    }
                    m.set_selected_cell(pos.0, pos.1)?;
                    m.paste_from_clipboard(from, range, &data, false)
                })
            } else {
                u.paste(&t)
            }
        });
    }
    fn function(&self, k: &str) {
        let a = self.area();
        let last = a.row + a.height - 1;
        let col = a.column + a.width - 1;
        let (start, stop, target) = if a.height > 1 {
            ((a.row, a.column), (last, col), (last + 1, a.column))
        } else if a.width > 1 {
            ((a.row, a.column), (last, col), (last, col + 1))
        } else {
            let m = self.book.borrow();
            let mut r = a.row;
            while r > 1 && !value(&m, a.sheet, r - 1, col).is_empty() {
                r -= 1
            }
            if r == a.row {
                drop(m);
                self.edit(Some(&format!("={k}(")));
                return;
            }
            ((r, col), (a.row - 1, col), (a.row, col))
        };
        if target.0 > ROWS || target.1 > COLS {
            return;
        }
        self.select(target, false);
        self.edit(Some(&format!(
            "={k}({}:{})",
            addr(start.0, start.1),
            addr(stop.0, stop.1)
        )));
    }
    #[allow(deprecated)]
    pub fn action(self: &Rc<Self>, k: &str) {
        if k == "Cancelar" {
            self.editing.set(false);
            self.grid.grab_focus();
            self.refresh();
            return;
        }
        if !self.commit() {
            return;
        }
        match k {
            "Estilos de tabla" => self.table_gallery(),
            "Condicional" => self.conditional(),
            "Gráfico" => self.chart_dialog(None),
            "Tabla dinámica" => self.pivot_dialog(),
            "Escala de tiempo" => self.timeline_dialog(),
            "Segmentación" => self.slice_dialog(),
            "Gráfico dinámico" => self.pivot_chart(),
            "Actualizar resumen" => self.refresh_pivot(),
            "Ordenar" => self.sort_window(),
            "Filtro" => self.filter_window(),
            "Quitar filtros"
                if self
                    .book
                    .borrow()
                    .settings(self.sheet.get())
                    .is_none_or(|d| d.filter.is_none() && d.odf_filtered.is_empty()) =>
            {
                self.error("No hay filtros activos")
            }
            "Quitar filtros" => self.modify(0, |m, a| {
                m.settings_mut(a.sheet).filter = None;
                m.settings_mut(a.sheet).odf_filtered.clear();
                Ok(())
            }),
            "Lista" | "Validación" => self.validation_window(k == "Lista"),
            "Inmovilizar" | "Primera fila" | "Primera columna" | "Liberar" => self.freeze(k),
            "Aceptar" => {
                let (r, c) = self.anchor.get();
                self.select((r + 1, c), false)
            }
            "Ir a" => {
                self.name.grab_focus();
                self.name.select_region(0, -1);
            }
            "Nuevo" => {
                build(&self.app(), blank(), None);
            }
            "Panel de ventas" => match overview() {
                Ok(m) => {
                    build(&self.app(), m, None);
                }
                Err(e) => self.alert(&e),
            },
            "Pedidos de ejemplo" => match orders() {
                Ok(m) => {
                    build(&self.app(), m, None);
                }
                Err(e) => self.alert(&e),
            },
            "Presupuesto de ejemplo" => match sample() {
                Ok(m) => {
                    build(&self.app(), m, None);
                }
                Err(e) => self.alert(&e),
            },
            "Abrir" => self.open(),
            "Guardar" | "Guardar como" | "Exportar CSV" => {
                self.save(k != "Guardar", k == "Exportar CSV", false)
            }
            "Copiar" | "Cortar" => {
                if let Err(e) = self.copy(k == "Cortar") {
                    self.error(&e)
                }
            }
            "Pegar" => self.clipboard(),
            "Borrar" => self.change(|m, a| m.range_clear_contents(a)),
            "Borrar formato" => self.change(|m, a| m.range_clear_formatting(a)),
            "Seleccionar todo" => {
                let p = dim(&self.book.borrow(), self.sheet.get());
                self.select((1, 1), false);
                self.end.set(p);
                self.refresh()
            }
            "Cuadrícula" => {
                self.gridlines.set(!self.gridlines.get());
                self.refresh()
            }
            "Claro" | "Oscuro" | "Sistema" => {
                adw::StyleManager::default().set_color_scheme(match k {
                    "Claro" => adw::ColorScheme::ForceLight,
                    "Oscuro" => adw::ColorScheme::ForceDark,
                    _ => adw::ColorScheme::Default,
                })
            }
            "Renombrar hoja" => self.prompt(
                k,
                &self.book.borrow().get_worksheets_properties()[self.sheet.get() as usize].name,
                |u, v| {
                    u.change(|m, a| m.rename_sheet(a.sheet, v));
                    u.tabs()
                },
            ),
            "Deshacer" | "Rehacer" | "Nueva hoja" | "Duplicar hoja" | "Eliminar hoja" => {
                let mut m = self.book.borrow_mut();
                let s = self.sheet.get();
                let old_id = m.id(s);
                let mut renamed = false;
                let res = match k {
                    "Deshacer" if m.has_step(true) => m.travel(true),
                    "Rehacer" if m.has_step(false) => m.travel(false),
                    "Nueva hoja" => {
                        let name = sheet_name(&m);
                        m.new_sheet().and_then(|()| {
                            let s = m.get_selected_sheet();
                            let old = m.get_worksheets_properties()[s as usize].name.clone();
                            renamed = old != name;
                            m.rename_sheet(s, &name)
                        })
                    }
                    "Duplicar hoja" => m.duplicate_sheet(s),
                    "Eliminar hoja"
                        if m.get_worksheets_properties()
                            .iter()
                            .filter(|v| v.state.eq_ignore_ascii_case("visible"))
                            .count()
                            > 1 =>
                    {
                        m.delete_sheet(s)
                    }
                    _ => return,
                };
                if let Err(e) = res {
                    self.error(&e);
                    return;
                }
                if k.ends_with("hoja") {
                    let selected = m.get_selected_sheet();
                    if k == "Duplicar hoja" {
                        let copy = m.settings(s).cloned().unwrap_or_default();
                        *m.settings_mut(selected) = copy;
                    }
                    if k == "Eliminar hoja" {
                        m.forget(old_id);
                    }
                    m.record(1 + usize::from(renamed))
                } else {
                    m.flush_send_queue();
                }
                let next = m
                    .get_selected_sheet()
                    .min(m.get_worksheets_properties().len() as u32 - 1);
                drop(m);
                self.clip.take();
                self.modified();
                if next != s || k.ends_with("hoja") {
                    self.switch(next)
                } else {
                    self.tabs();
                    self.refresh()
                }
            }
            "Insertar fila" => self.change(|m, a| m.restructure(a, true, true)),
            "Insertar columna" => self.change(|m, a| m.restructure(a, false, true)),
            "Eliminar fila" => self.change(|m, a| m.restructure(a, true, false)),
            "Eliminar columna" => self.change(|m, a| m.restructure(a, false, false)),
            "Combinar" => self.change(|m, a| m.merge_cells_center(a)),
            "Separar" => self.change(|m, a| m.unmerge_cells(a)),
            "Rellenar abajo" => self.change(|m, a| {
                let from = a.row - i32::from(a.height == 1);
                if from < 1 {
                    return Err("Selecciona una celda con datos encima".into());
                }
                m.auto_fill_rows(
                    &area(a.sheet, from, a.column, 1, a.width),
                    a.row + a.height - 1,
                )
            }),
            "Rellenar derecha" => self.change(|m, a| {
                let from = a.column - i32::from(a.width == 1);
                if from < 1 {
                    return Err("Selecciona una celda con datos a la izquierda".into());
                }
                m.auto_fill_columns(
                    &area(a.sheet, a.row, from, a.height, 1),
                    a.column + a.width - 1,
                )
            }),
            "Negrita" | "Cursiva" | "Subrayado" | "Tachado" => self.change(|m, a| {
                let f = m.get_cell_style(a.sheet, a.row, a.column)?.font;
                let (prop, b) = match k {
                    "Negrita" => ("font.b", f.b),
                    "Cursiva" => ("font.i", f.i),
                    "Tachado" => ("font.strike", f.strike),
                    _ => ("font.u", f.u),
                };
                m.update_range_style(a, prop, if b { "false" } else { "true" })
            }),
            "Izquierda" | "Centrar" | "Derecha" => self.style(
                "alignment.horizontal",
                match k {
                    "Izquierda" => "left",
                    "Centrar" => "center",
                    _ => "right",
                },
            ),
            "Número" | "Moneda" | "%" | "Fecha" | "General" => self.style(
                "num_fmt",
                match k {
                    "Número" => "#,##0.00",
                    "Moneda" => "\"$\" #,##0.00",
                    "%" => "0.00%",
                    "Fecha" => "dd/mm/yyyy",
                    _ => "General",
                },
            ),
            "Color de texto" | "Relleno" => {
                let prop = if k == "Relleno" {
                    "fill.color"
                } else {
                    "font.color"
                };
                let u = self.clone();
                let d = gtk::ColorDialog::builder()
                    .with_alpha(false)
                    .title(k)
                    .build();
                glib::spawn_future_local(async move {
                    if let Ok(v) = d.choose_rgba_future(Some(&u.win), None).await {
                        u.style(
                            prop,
                            &format!(
                                "#{:02X}{:02X}{:02X}",
                                (v.red() * 255.).round() as u8,
                                (v.green() * 255.).round() as u8,
                                (v.blue() * 255.).round() as u8
                            ),
                        )
                    }
                });
            }
            "Tamaño" | "Ancho" | "Alto" => {
                let kind = k.to_string();
                self.prompt(
                    k,
                    match k {
                        "Ancho" => "120",
                        "Alto" => "32",
                        _ => "12",
                    },
                    move |u, v| {
                        u.change(|m, a| {
                            let n = v
                                .parse::<i32>()
                                .ok()
                                .filter(|n| (6..=1000).contains(n))
                                .ok_or("Dimensión no válida")?;
                            match kind.as_str() {
                                "Ancho" => m.set_columns_width(
                                    a.sheet,
                                    a.column,
                                    a.column + a.width - 1,
                                    n as f64,
                                ),
                                "Alto" => m.set_rows_height(
                                    a.sheet,
                                    a.row,
                                    a.row + a.height - 1,
                                    n as f64,
                                ),
                                _ => m.update_range_style(a, "font.size", v),
                            }
                        })
                    },
                )
            }
            "Funciones" => {
                let (d, box_) = tools::dialog(self, "Insertar función");
                let grid = gtk::Grid::builder()
                    .margin_top(14)
                    .margin_bottom(14)
                    .margin_start(14)
                    .margin_end(14)
                    .row_spacing(5)
                    .column_spacing(5)
                    .build();
                box_.append(&grid);
                for (i, n) in [
                    "SUMA",
                    "PROMEDIO",
                    "CONTAR",
                    "MAX",
                    "MIN",
                    "CONTARA",
                    "SI",
                    "REDONDEAR",
                    "BUSCARV",
                ]
                .into_iter()
                .enumerate()
                {
                    let b = Button::with_label(n);
                    let weak = d.downgrade();
                    bind(&b, self, move |u| {
                        if let Some(d) = weak.upgrade() {
                            d.close()
                        }
                        if i < 6 {
                            u.function(n)
                        } else {
                            u.edit(Some(&format!("={n}(")))
                        }
                    });
                    grid.attach(&b, i as i32 % 3, i as i32 / 3, 1, 1)
                }
                formulas::browser(self, &d, &box_);
                d.present()
            }
            "Autosuma" | "Promedio" | "Contar" | "Máximo" | "Mínimo" => self.function(match k {
                "Autosuma" => "SUMA",
                "Promedio" => "PROMEDIO",
                "Contar" => "CONTAR",
                "Máximo" => "MAX",
                _ => "MIN",
            }),
            "Idioma" => self.language_dialog(),
            "Atajos de teclado" => self.help_keys(),
            "Recuperar" => recovery::show(self),
            "Imprimir" | "Exportar PDF" => self.print_preview(k == "Exportar PDF"),
            "Área de impresión" | "Quitar área" => self.set_print_area(k == "Quitar área"),
            "Macros" => macros::show(self),
            "Compatibilidad" => self.compatibility_report(),
            "Revisar cálculos" => self.inspect(),
            "Separadores" => self.number_dialog(None),
            "Recalcular" => {
                let now = std::time::Instant::now();
                let mut m = self.book.borrow_mut();
                m.evaluate();
                let elapsed = now.elapsed();
                m.refilter();
                drop(m);
                self.refresh();
                self.error(&format!(
                    "{}   ·   {:.2} ms", tr("Recálculo"),
                    elapsed.as_secs_f64() * 1000.
                ))
            }
            "Buscar" => self.prompt("Buscar en la hoja", "", |u, q| {
                let m = u.book.borrow();
                let s = u.sheet.get();
                let q = q.to_lowercase();
                let p = u.anchor.get();
                let found = m
                    .get_model()
                    .get_all_cells()
                    .into_iter()
                    .filter(|i| {
                        i.index == s && value(&m, s, i.row, i.column).to_lowercase().contains(&q)
                    })
                    .map(|i| (i.row, i.column))
                    .min_by_key(|v| (*v <= p, *v));
                drop(m);
                if let Some(p) = found {
                    u.select(p, false)
                } else {
                    u.error("Sin coincidencias")
                }
            }),
            _ => {}
        }
    }
}
