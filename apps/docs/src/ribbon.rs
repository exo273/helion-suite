use super::*;
pub fn theme(k: &str) {
    adw::StyleManager::default().set_color_scheme(match k {
        "Claro" => adw::ColorScheme::ForceLight,
        "Oscuro" => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    })
}
impl Ui {
    pub fn action(self: &Rc<Self>, key: &'static str, icon: &str) -> Button {
        let b = button(self, key, icon, move |u| u.command(key));
        b.set_widget_name(key);
        if let Some(shortcut) = shortcuts::hint(key) {
            b.set_tooltip_text(Some(&format!("{}  ·  {}", tr(key), shortcut)));
        }
        b
    }
    pub fn update_format(&self, e: &Editor) {
        let f = e.now.font();
        let p = &e.now.doc.paras[e.now.doc.index(e.now.pos)];
        let mut next = self.tools.first_child();
        while let Some(w) = next {
            next = w.next_sibling();
            let Ok(b) = w.downcast::<Button>() else {
                continue;
            };
            let active = match b.widget_name().as_str() {
                "Control de cambios" => e.now.doc.review.track,
                "Regla" => self.ruler.get(),
                "Marcas ¶" => self.marks.get(),
                "Negrita" => f.bold,
                "Cursiva" => f.italic,
                "Subrayado" => f.underline,
                "Tachado" => f.strike,
                "Viñetas" => p.list == 1,
                "Numeración" => p.list == 2,
                "Izquierda" => p.align == 0,
                "Centrar" => p.align == 1,
                "Derecha" => p.align == 2,
                "Justificar" => p.align == 3,
                "Fuente" => {
                    b.set_label(&format!("{}  ▾", f.family));
                    if let Some(l) = b.child().and_then(|c| c.downcast::<Label>().ok()) {
                        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                        l.set_width_chars(12);
                        l.set_max_width_chars(17)
                    }
                    false
                }
                "Tamaño" => {
                    b.set_label(&format!("{}  ▾", f.size));
                    false
                }
                "Papel" => {
                    b.set_label(&format!("{}  ▾", tr(e.now.section().paper.name())));
                    false
                }
                "Número de página" => e.now.section().normal.number,
                _ => false,
            };
            if active {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
        }
    }
    pub fn ribbon(self: &Rc<Self>, root: &Row) {
        const TABS: &[(&str, &[&str])] = &[
            (
                "Inicio",
                &[
                    "Pegar",
                    "Copiar",
                    "Cortar",
                    "|",
                    "Fuente",
                    "Tamaño",
                    "Aumentar fuente",
                    "Reducir fuente",
                    "Negrita",
                    "Cursiva",
                    "Subrayado",
                    "Tachado",
                    "Resaltado",
                    "Color",
                    "Limpiar formato",
                    "Enlace",
                    "|",
                    "Izquierda",
                    "Centrar",
                    "Derecha",
                    "Justificar",
                    "Viñetas",
                    "Numeración",
                    "|",
                    "Estilos",
                ],
            ),
            (
                "Insertar",
                &[
                    "Salto de página",
                    "Tabla",
                    "Imagen",
                    "Forma",
                    "Cuadro de texto",
                    "Gráfico",
                    "Editar objeto",
                    "Reemplazar",
                    "Pie de imagen",
                    "Enlace",
                    "|",
                    "Encabezado y pie",
                    "Número de página",
                    "Fecha",
                    "Símbolos",
                ],
            ),
            (
                "Formato",
                &[
                    "Estilos",
                    "Multinivel",
                    "Normal",
                    "Título 1",
                    "Título 2",
                    "Título 3",
                    "|",
                    "Fuente",
                    "Tamaño",
                    "Color",
                    "Resaltado",
                    "Quitar resaltado",
                    "Limpiar formato",
                ],
            ),
            (
                "Disposición",
                &[
                    "Sección",
                    "Columnas",
                    "Párrafo",
                    "|",
                    "Papel",
                    "Orientación",
                    "Márgenes",
                    "Personalizar",
                    "|",
                    "Salto de página",
                    "|",
                    "Menos sangría",
                    "Más sangría",
                    "Interlineado",
                ],
            ),
            (
                "Tabla",
                &[
                    "Tabla",
                    "Estilos de tabla",
                    "Opciones de fila",
                    "|",
                    "Filas",
                    "Columnas de tabla",
                    "|",
                    "Combinar",
                    "Dividir",
                    "Distribuir",
                    "|",
                    "Convertir en texto",
                ],
            ),
            (
                "Referencias",
                &[
                    "Esquema",
                    "Índice",
                    "Actualizar · F9",
                    "|",
                    "Marcador",
                    "Referencia cruzada",
                    "Numerar pie",
                    "|",
                    "Nota al pie",
                    "Nota al final",
                    "Cita",
                    "Bibliografía",
                    "Editar nota o cita",
                ],
            ),
            (
                "Revisar",
                &[
                    "Comentar",
                    "Comentarios",
                    "|",
                    "Control de cambios",
                    "Cambios",
                    "Comparar vistas",
                    "Autor",
                    "Versiones",
                    "|",
                    "Ortografía",
                    "Pegar sin formato",
                    "Recuento",
                    "Seleccionar todo",
                    "|",
                    "Deshacer",
                    "Rehacer",
                ],
            ),
            (
                "Vista",
                &[
                    "Regla",
                    "Marcas ¶",
                    "Páginas",
                    "Ajustar ancho",
                    "Página completa",
                    "100 %",
                    "Acercar",
                    "Alejar",
                    "|",
                    "Idioma de la interfaz",
                    "Claro",
                    "Oscuro",
                    "Sistema",
                ],
            ),
            (
                "Archivo",
                &[
                    "Nuevo",
                    "Plantillas",
                    "Guardar plantilla",
                    "Abrir",
                    "Guardar",
                    "Guardar como",
                    "Exportar PDF",
                    "ODF híbrido",
                    "ODF estricto · Solo imagen",
                    "Imprimir",
                    "|",
                    "Recuperar",
                    "Bienvenida",
                    "Ayuda",
                    "Cerrar",
                ],
            ),
        ];
        let tabs = self.tabs.clone();
        helion_core::styles::init();
        tabs.add_css_class("tabs");
        root.append(&helion_core::styles::arrows(&bar_scroll(&tabs)));
        self.tools.add_css_class("ribbon");
        let strip = bar_scroll(&self.tools);
        strip.add_css_class("toolstrip");
        let group = helion_core::styles::arrows(&strip);
        group.set_widget_name("command-strip");
        root.append(&group);
        let mut first = None;
        for &(name, actions) in TABS {
            let t = gtk::ToggleButton::with_label(tr(name));
            t.set_widget_name(name);
            t.add_css_class("flat");
            t.set_focus_on_click(false);
            t.set_group(first.as_ref());
            first.get_or_insert_with(|| t.clone());
            tabs.append(&t);
            let weak = Rc::downgrade(self);
            let scroll = strip.downgrade();
            t.connect_toggled(move |t| {
                if t.is_active()
                    && let Some(u) = weak.upgrade()
                {
                    while let Some(w) = u.tools.first_child() {
                        u.tools.remove(&w)
                    }
                    for &key in actions {
                        if key == "|" {
                            u.tools.append(&gtk::Separator::new(Vertical));
                            continue;
                        }
                        if matches!(key, "Color" | "Resaltado") {
                            u.tools.append(&format_bar::split(&u, key));
                            continue;
                        }
                        let icon = match key {
                            "Limpiar formato" => "edit-clear-all-symbolic",
                            "Enlace" => "insert-link-symbolic",
                            "Pegar" => "edit-paste-symbolic",
                            "Copiar" => "edit-copy-symbolic",
                            "Cortar" => "edit-cut-symbolic",
                            "Negrita" => "format-text-bold-symbolic",
                            "Cursiva" => "format-text-italic-symbolic",
                            "Subrayado" => "format-text-underline-symbolic",
                            "Tachado" => "format-text-strikethrough-symbolic",
                            "Izquierda" => "format-justify-left-symbolic",
                            "Derecha" => "format-justify-right-symbolic",
                            "Centrar" => "format-justify-center-symbolic",
                            "Justificar" => "format-justify-fill-symbolic",
                            "Viñetas" => "view-list-bullet-symbolic",
                            "Numeración" => "view-list-ordered-symbolic",
                            _ => "",
                        };
                        let b = u.action(key, icon);
                        format_bar::decorate(&b, key);
                        helion_core::styles::named(&b, key, tr(key));
                        u.tools.append(&b)
                    }
                    u.update_format(&u.e.borrow());
                    if let Some(s) = scroll.upgrade() {
                        s.hadjustment().set_value(0.)
                    }
                }
            });
            if name == "Inicio" {
                t.set_active(true)
            }
        }
    }
    pub fn dialog(&self, title: &str) -> (gtk::Window, Row) {
        let w = gtk::Window::builder()
            .title(tr(title))
            .transient_for(&self.win)
            .modal(true)
            .default_width(365)
            .build();
        let body = Row::new(Vertical, 10);
        body.add_css_class("options");
        w.set_child(Some(&body));
        let k = gtk::EventControllerKey::new();
        let weak = w.downgrade();
        k.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape
                && let Some(w) = weak.upgrade()
            {
                w.close();
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        w.add_controller(k);
        (w, body)
    }
    pub fn apply(
        self: &Rc<Self>,
        w: &gtk::Window,
        body: &Row,
        f: impl Fn(&Rc<Self>) -> bool + 'static,
    ) {
        let weak = w.downgrade();
        let b = button(self, "Aplicar", "", move |u| {
            if f(u)
                && let Some(w) = weak.upgrade()
            {
                w.close()
            }
        });
        b.remove_css_class("flat");
        b.add_css_class("suggested-action");
        body.append(&b);
        w.set_default_widget(Some(&b));
        w.present()
    }
    fn paper(self: &Rc<Self>, key: &str) {
        let (w, body) = self.dialog(key);
        let p = self.e.borrow().now.section().paper.clone();
        if key == "Papel" || key == "Márgenes" || key == "Orientación" {
            let grid = gtk::Grid::builder()
                .column_spacing(8)
                .row_spacing(8)
                .column_homogeneous(true)
                .build();
            let mut choices: Vec<(String, Paper)> = vec![];
            if key == "Papel" {
                for &(name, x, y) in PAPERS {
                    let mut v = p.clone();
                    (v.w, v.h) = if p.w > p.h {
                        (pt(y), pt(x))
                    } else {
                        (pt(x), pt(y))
                    };
                    choices.push((name.into(), v))
                }
            } else if key == "Márgenes" {
                for (n, m) in [
                    ("Normal", 25.4),
                    ("Estrecho", 12.7),
                    ("Moderado", 19.05),
                    ("Amplio", 32.),
                ] {
                    let mut v = p.clone();
                    v.margins = [pt(m); 4];
                    choices.push((format!("{n} · {m} mm"), v))
                }
            } else {
                for (n, land) in [("Vertical", false), ("Horizontal", true)] {
                    let mut v = p.clone();
                    if (v.w > v.h) != land {
                        std::mem::swap(&mut v.w, &mut v.h)
                    }
                    choices.push((n.into(), v))
                }
            }
            for (i, (name, v)) in choices.into_iter().enumerate() {
                let weak = w.downgrade();
                let paper = v.clone();
                let b = button(self, &name, "", move |u| {
                    if !paper.valid() {
                        u.error("Reduce los márgenes primero.");
                        return;
                    }
                    u.change(false, |s| s.section_mut().paper = paper.clone());
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                });
                let col = Row::new(Vertical, 4);
                let pic = DrawingArea::builder()
                    .content_width(128)
                    .content_height(86)
                    .build();
                let title = Label::new(Some(&name));
                title.add_css_class("heading");
                col.append(&pic);
                col.append(&title);
                if key != "Márgenes" {
                    let dim = Label::new(Some(&format!("{:.1} × {:.1} mm", mm(v.w), mm(v.h))));
                    dim.add_css_class("caption");
                    col.append(&dim)
                }
                if v.name() == p.name() && (v.w > v.h) == (p.w > p.h) && v.margins == p.margins {
                    b.add_css_class("chosen")
                }
                pic.set_draw_func(move |_, c, a, b| {
                    let k = 78. / v.w.max(v.h);
                    let (w, h) = (v.w * k, v.h * k);
                    c.translate((a as f64 - w) / 2., (b as f64 - h) / 2.);
                    c.set_source_rgb(1., 1., 1.);
                    c.rectangle(0., 0., w, h);
                    let _ = c.fill_preserve();
                    c.set_source_rgb(0.42, 0.58, 0.84);
                    c.set_line_width(1.);
                    let _ = c.stroke();
                    let [l, t, r, bot] = v.margins.map(|x| x * k);
                    c.set_source_rgb(0.83, 0.9, 1.);
                    c.rectangle(l, t, w - l - r, h - t - bot);
                    let _ = c.fill();
                    c.set_source_rgb(0.32, 0.5, 0.78);
                    for i in 0..((h - t - bot) / 5.) as i32 {
                        c.rectangle(l + 2., t + 2. + 5. * i as f64, (w - l - r - 4.).max(0.), 1.);
                        let _ = c.fill();
                    }
                });
                b.set_child(Some(&col));
                b.add_css_class("tile");
                let cols = if key == "Papel" { 3 } else { 2 };
                grid.attach(&b, i as i32 % cols, i as i32 / cols, 1, 1)
            }
            body.append(&grid);
            w.present();
            return;
        }
        let [l, t, r, b] = p.margins;
        let controls = [
            ("Ancho", p.w),
            ("Alto", p.h),
            ("Izquierdo", l),
            ("Superior", t),
            ("Derecho", r),
            ("Inferior", b),
        ]
        .map(|(name, x)| spin(&body, &format!("{name} (mm)"), mm(x), 0., 700., 0.1));
        self.apply(&w, &body, move |u| {
            let [w, h, l, t, r, b] = std::array::from_fn(|i| pt(controls[i].value()));
            let p = Paper {
                w,
                h,
                margins: [l, t, r, b],
            };
            if !p.valid() {
                u.error("Revisa el tamaño de la hoja y deja espacio para el texto.");
                return false;
            }
            u.change(false, |s| s.section_mut().paper = p);
            true
        })
    }
    pub fn apply_paint(self: &Rc<Self>, key: &'static str, value: Option<u32>) {
        if let Some(rgb) = value {
            self.palette.paint(key).set(rgb);
        }
        self.change(false, |s| {
            s.format(|f| {
                if key == "Resaltado" {
                    f.mark = value
                } else if let Some(rgb) = value {
                    f.ink = rgb
                }
            })
        })
    }
    fn font(self: &Rc<Self>) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let f = u.e.borrow().now.font();
            let mut desc = gtk::pango::FontDescription::new();
            desc.set_family(&f.family);
            if f.bold {
                desc.set_weight(gtk::pango::Weight::Bold)
            }
            if f.italic {
                desc.set_style(gtk::pango::Style::Italic)
            }
            desc.set_size((f.size * 1024.) as i32);
            if let Ok(v) = gtk::FontDialog::new()
                .choose_font_future(Some(&u.win), Some(&desc))
                .await
            {
                u.change(false, |s| {
                    s.format(|f| {
                        if let Some(family) = v.family() {
                            f.family = family.into()
                        }
                        f.size = (v.size() as f64 / 1024.).clamp(4., 180.);
                        f.bold = v.weight() >= gtk::pango::Weight::Bold;
                        f.italic = v.style() != gtk::pango::Style::Normal
                    })
                })
            }
        });
    }
    pub fn command(self: &Rc<Self>, key: &str) {
        const REPEAT: &[&str] = &[
            "Negrita",
            "Cursiva",
            "Subrayado",
            "Tachado",
            "Izquierda",
            "Centrar",
            "Derecha",
            "Justificar",
            "Más sangría",
            "Menos sangría",
            "Normal",
            "Título 1",
            "Título 2",
            "Título 3",
            "Sencillo",
            "Doble",
            "1,5 líneas",
            "1,15 líneas",
            "Viñetas",
            "Numeración",
            "Limpiar formato",
        ];
        if let Some(&name) = REPEAT.iter().find(|&&k| k == key) {
            self.last_format.set(Some(name))
        }
        match key {
            "Nuevo" => {
                build(&self.app(), Doc::default(), None);
            }
            "Bienvenida" => {
                build(&self.app(), sample::example(), None);
            }
            "Forma" | "Cuadro de texto" | "Gráfico" | "Editar objeto" | "Reemplazar"
            | "Pie de imagen" => self.object_command(key),
            "Abrir" | "Imagen" | "Recuperar" => self.open(key == "Imagen", key == "Recuperar"),
            "ODF estricto · Solo imagen" => self.visual_copy(false),
            "ODF híbrido" => self.visual_copy(true),
            "Guardar" | "Guardar como" | "Exportar PDF" => {
                self.save(key != "Guardar", key == "Exportar PDF", false)
            }
            "Cerrar" => self.page.close(),
            "Imprimir" => self.print(),
            "Buscar" => self.search(),
            "Deshacer" | "Rehacer" => {
                self.e.borrow_mut().history(key == "Rehacer");
                self.rev.set(self.rev.get() + 1);
                self.sync(true)
            }
            "Pegar sin formato" | "Pegar" | "Copiar" | "Cortar" => self.clipboard(key),
            "Seleccionar todo" => {
                let n = self.e.borrow().now.doc.text.len();
                self.go(0, false);
                self.go(n, true)
            }
            "Fuente" => self.font(),
            "+1 pt" | "−1 pt" | "Aumentar fuente" | "Reducir fuente" => self.change(false, |s| {
                s.format(|f| {
                    let sizes = [
                        4., 5., 6., 7., 8., 9., 10., 11., 12., 14., 16., 18., 20., 22., 24., 26.,
                        28., 36., 48., 72., 80., 90., 100., 110., 120., 130., 140., 150., 160.,
                        170., 180.,
                    ];
                    f.size = match key {
                        "+1 pt" => f.size + 1.,
                        "−1 pt" => f.size - 1.,
                        "Aumentar fuente" => {
                            sizes.into_iter().find(|n| *n > f.size).unwrap_or(180.)
                        }
                        _ => sizes.into_iter().rev().find(|n| *n < f.size).unwrap_or(4.),
                    }
                    .clamp(4., 180.)
                })
            }),
            "Color" => self.custom_paint("Color"),
            "Resaltado" => self.custom_paint("Resaltado"),
            "Tamaño" => {
                let (w, b) = self.dialog(key);
                let size = spin(&b, "Puntos", self.e.borrow().now.font().size, 4., 180., 0.5);
                picker::sizes(&b, &size);
                self.apply(&w, &b, move |u| {
                    u.change(false, |s| s.format(|f| f.size = size.value()));
                    true
                })
            }
            "Negrita" | "Cursiva" | "Subrayado" | "Tachado" | "Quitar resaltado"
            | "Limpiar formato" => self.change(false, |s| {
                let v = s.font();
                s.format(|f| match key {
                    "Negrita" => f.bold = !v.bold,
                    "Cursiva" => f.italic = !v.italic,
                    "Subrayado" => {
                        f.underline = !v.underline;
                        f.words_only = false;
                        f.double_line = false
                    }
                    "Tachado" => f.strike = !v.strike,
                    "Quitar resaltado" => f.mark = None,
                    _ => {
                        *f = Font {
                            field: f.field.clone(),
                            link: f.link.clone(),
                            ..Font::default()
                        }
                    }
                })
            }),
            "Viñetas" | "Numeración" => self.change(false, |s| {
                let k = if key == "Viñetas" { 1 } else { 2 };
                let n = if s.doc.paras[s.doc.index(s.pos)].list == k {
                    0
                } else {
                    k
                };
                let i = s.doc.index(s.selection().start);
                let series = if i > 0 && s.doc.paras[i - 1].list == 2 {
                    s.doc.paras[i - 1].series
                } else {
                    s.doc
                        .paras
                        .iter()
                        .map(|p| p.series)
                        .max()
                        .unwrap_or(0)
                        .saturating_add(1)
                };
                s.paras(|p| {
                    p.list = n;
                    p.series = series;
                    if n == 0 {
                        p.depth = 0;
                    }
                })
            }),
            "Izquierda" | "Centrar" | "Derecha" | "Justificar" => self.change(false, |s| {
                s.paras(|p| {
                    p.align = match key {
                        "Centrar" => 1,
                        "Derecha" => 2,
                        "Justificar" => 3,
                        _ => 0,
                    }
                })
            }),
            "Más sangría" | "Menos sangría" => self.change(false, |s| {
                s.paras(|p| {
                    p.indent =
                        (p.indent + if key == "Más sangría" { 18. } else { -18. }).clamp(0., 250.)
                })
            }),
            "Sencillo" | "1,5 líneas" | "Doble" | "1,15 líneas" => self.change(false, |s| {
                s.paras(|p| {
                    p.line = match key {
                        "Sencillo" => 1.,
                        "Doble" => 2.,
                        "1,5 líneas" => 1.5,
                        _ => 1.15,
                    }
                })
            }),
            "Estilos" => self.styles_dialog(),
            "Multinivel" => self.lists_dialog(),
            "Plantillas" => self.gallery(),
            "Guardar plantilla" => self.save_template(),
            "Interlineado" | "Símbolos" => {
                let (w, b) = self.dialog(key);
                let names: &[&str] = match key {
                    "Interlineado" => &["Sencillo", "1,15 líneas", "1,5 líneas", "Doble"],
                    _ => &[
                        "§", "¶", "©", "®", "™", "€", "£", "¥", "±", "≠", "≈", "≤", "≥", "→", "←",
                        "↔", "✓", "•", "…", "—", "«", "»", "°", "∞",
                    ],
                };
                let grid = gtk::Grid::builder()
                    .row_spacing(6)
                    .column_spacing(6)
                    .column_homogeneous(true)
                    .build();
                let cols = if key == "Símbolos" { 6 } else { 2 };
                for (i, &name) in names.iter().enumerate() {
                    let weak = w.downgrade();
                    let btn = button(self, name, "", move |u| {
                        if cols == 6 {
                            u.change(false, |s| s.replace(name))
                        } else {
                            u.command(name)
                        }
                        if let Some(w) = weak.upgrade() {
                            w.close()
                        }
                    });
                    if cols == 2 {
                        let e = self.e.borrow();
                        let line = e.now.doc.paras[e.now.doc.index(e.now.pos)].line;
                        let step = [1., 1.15, 1.5, 2.][i];
                        picker::card(&btn, name, (line - step).abs() < 0.001, move |c, w, _| {
                            for k in 0..5 {
                                picker::rect(
                                    c,
                                    w / 2. - 36.,
                                    25. + (k as f64 - 2.) * 6. * step,
                                    if k == 4 { 46. } else { 72. },
                                    3.,
                                    k == 0,
                                )
                            }
                        });
                    } else {
                        btn.add_css_class("tile");
                    }
                    grid.attach(&btn, i as i32 % cols, i as i32 / cols, 1, 1)
                }
                b.append(&grid);
                w.present()
            }
            "Normal" | "Título 1" | "Título 2" | "Título 3" => self.change(false, |s| {
                s.style(match key {
                    "Título 1" => 1,
                    "Título 2" => 2,
                    "Título 3" => 3,
                    _ => 0,
                })
            }),
            "Salto de página" => self.change(false, |s| s.enter(true)),
            "Fecha" => {
                if let Ok(dt) = glib::DateTime::now_local()
                    && let Ok(t) = dt.format("%d/%m/%Y")
                {
                    self.change(false, |s| s.replace(&t))
                }
            }
            "Encabezado y pie" => self.bands(),
            "Número de página" => self.change(false, |s| s.section_mut().normal.number ^= true),
            "Sección" => self.sections(),
            "Columnas" => self.columns(),
            "Párrafo" => self.paragraph_options(),
            "Regla" | "Marcas ¶" => {
                let flag = if key == "Regla" {
                    &self.ruler
                } else {
                    &self.marks
                };
                flag.set(!flag.get());
                self.sync(false);
            }
            "Tabla" => {
                let (w, b) = self.dialog("Insertar tabla");
                let weak = Rc::downgrade(self);
                picker::table(&w, &b, move |text| {
                    if let Some(u) = weak.upgrade() {
                        u.change(false, |s| s.insert_table(&text))
                    }
                })
            }
            "Estilos de tabla" | "Opciones de fila" | "Filas" | "Columnas de tabla"
            | "Combinar" | "Dividir" | "Distribuir" | "Convertir en texto" => {
                self.table_command(key)
            }
            "Papel" | "Márgenes" | "Orientación" | "Personalizar" => self.paper(key),
            "Páginas" if self.show_outline.get() => self.switch_outline(false),
            "Páginas" => self.side.set_visible(!self.side.is_visible()),
            "Esquema" | "Índice" | "Actualizar · F9" | "Marcador" | "Referencia cruzada"
            | "Numerar pie" | "Nota al pie" | "Nota al final" | "Cita" | "Bibliografía"
            | "Editar nota o cita" => self.reference_command(key),
            "Acercar" => self.zoom.set_value(self.zoom.value() + 10.),
            "Alejar" => self.zoom.set_value(self.zoom.value() - 10.),
            "100 %" => self.zoom.set_value(100.),
            "Ajustar ancho" | "Página completa" => {
                let p = self.e.borrow().now.section().paper.clone();
                let width = (self.scroll.width() as f64 - 2. * GAP) / p.w;
                let height = (self.scroll.height() as f64 - 2. * GAP) / p.h;
                self.zoom.set_value(
                    75. * if key == "Ajustar ancho" {
                        width
                    } else {
                        height.min(width)
                    },
                )
            }
            "Claro" | "Oscuro" | "Sistema" => {
                theme(key);
                let _ = fs::create_dir_all(data());
                let _ = fs::write(data().join("theme"), key);
            }
            "Idioma de la interfaz" => self.language_dialog(),
            "Ayuda" => self.shortcuts(),
            "Enlace" => self.link(),
            "Comentar" | "Comentarios" | "Control de cambios" | "Cambios" | "Comparar vistas"
            | "Autor" | "Versiones" => self.revisions(key),
            "Ortografía" => self.spell(),
            "Recuento" => {
                let e = self.e.borrow();
                let d = &e.now.doc;
                self.error(&format!(
                    "{} páginas\n{} párrafos\n{} palabras\n{} caracteres",
                    e.book.len(),
                    d.paras.len(),
                    d.words(),
                    d.text.chars().count()
                ))
            }
            _ => {}
        }
    }
}
pub(crate) fn spin(
    b: &Row,
    name: &str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
) -> gtk::SpinButton {
    let r = Row::new(Horizontal, 12);
    let l = label(name, "heading");
    l.set_hexpand(true);
    r.append(&l);
    let s = gtk::SpinButton::with_range(min, max, step);
    if step < 1. {
        s.set_digits(1);
    }
    s.set_value(value);
    r.append(&s);
    b.append(&r);
    s
}
impl Ui {
    fn sections(self: &Rc<Self>) {
        let (win, b) = self.dialog("Secciones");
        b.append(&label("Iniciar una sección en el cursor", "heading"));
        let cards = Row::new(Horizontal, 8);
        cards.set_homogeneous(true);
        b.append(&cards);
        for (name, continuous) in [("Página siguiente", false), ("Continua · misma hoja", true)] {
            let weak = win.downgrade();
            let action = button(self, name, "", move |u| {
                u.change(false, |s| s.split_section(continuous));
                if let Some(win) = weak.upgrade() {
                    win.close()
                }
            });
            picker::card(&action, name, false, move |c, w, _| {
                let x = w / 2. - if continuous { 17. } else { 37. };
                for i in 0..if continuous { 1 } else { 2 } {
                    c.set_source_rgb(0.96, 0.97, 1.);
                    c.rectangle(x + 40. * i as f64, 2., 34., 50.);
                    let _ = c.fill();
                    for j in 0..if continuous { 8 } else { 4 } {
                        picker::rect(
                            c,
                            x + 4. + 40. * i as f64,
                            8. + j as f64 * 5.,
                            26.,
                            2.5,
                            i == 1 || j >= 4,
                        )
                    }
                }
            });
            cards.append(&action);
        }
        let e = self.e.borrow();
        let d = &e.now.doc;
        let index = d.section_index(d.index(e.now.pos));
        if index > 0 {
            b.append(&gtk::Separator::new(Horizontal));
            b.append(&label("Sección actual", "heading"));
            let weak = win.downgrade();
            let join = button(
                self,
                "Usar la sección anterior y quitar el salto",
                "",
                move |u| {
                    u.change(false, |s| s.doc().paras[index].section = None);
                    if let Some(win) = weak.upgrade() {
                        win.close()
                    }
                },
            );
            b.append(&join);
        }
        let note = label(
            "Papel, márgenes y orientación se aplican a la sección activa. Si cambian o se reinicia la numeración, la sección empieza en otra hoja.",
            "dim-label",
        );
        note.set_wrap(true);
        note.set_max_width_chars(42);
        b.append(&note);
        win.present()
    }
    fn columns(self: &Rc<Self>) {
        let (win, b) = self.dialog("Columnas de la sección");
        let sec = self.e.borrow().now.section().clone();
        let row = Row::new(Horizontal, 8);
        b.append(&row);
        let n = spin(&b, "Columnas", sec.columns as f64, 1., 12., 1.);
        let gap = spin(&b, "Separación (mm)", mm(sec.gap), 0., 100., 0.5);
        gap.set_digits(1);
        for count in 1..=3 {
            let a = DrawingArea::builder()
                .content_width(80)
                .content_height(82)
                .build();
            a.set_draw_func(move |_, c, w, _| {
                let step = (w as f64 - 10.) / count as f64;
                c.set_source_rgb(0.28, 0.56, 0.93);
                for j in 0..count {
                    for k in 0..10 {
                        c.rectangle(7. + step * j as f64, 8. + 7. * k as f64, step - 4., 3.);
                    }
                }
                let _ = c.fill();
            });
            let pick = Button::builder()
                .child(&a)
                .hexpand(true)
                .tooltip_text(format!("{count} columnas"))
                .build();
            pick.add_css_class("visual-card");
            picker::track(&pick, &n, count);
            let n = n.clone();
            pick.connect_clicked(move |_| n.set_value(count as f64));
            row.append(&pick);
        }
        self.apply(&win, &b, move |u| {
            u.change(false, |s| {
                let sec = s.section_mut();
                sec.columns = n.value_as_int() as usize;
                sec.gap = pt(gap.value());
                sec.gap = sec.geometry().1;
            });
            true
        });
    }
    fn paragraph_options(self: &Rc<Self>) {
        let (win, b) = self.dialog("Párrafo y paginación");
        let p = {
            let e = self.e.borrow();
            e.now.doc.paras[e.now.doc.index(e.now.pos)].clone()
        };
        let indent = spin(&b, "Sangría izquierda (mm)", mm(p.indent), 0., 250., 0.5);
        let first = spin(&b, "Primera línea (mm)", mm(p.first), -250., 250., 0.5);
        indent.set_digits(1);
        first.set_digits(1);
        b.append(&label(
            "Usa un valor negativo para sangría francesa.",
            "dim-label",
        ));
        let before = spin(&b, "Espacio anterior (pt)", p.before, 0., 200., 1.);
        let after = spin(&b, "Espacio posterior (pt)", p.after, 0., 200., 1.);
        b.append(&label(
            "Tabuladores izquierdos en mm, separados por espacios",
            "heading",
        ));
        let tabs = gtk::Entry::builder()
            .text(
                p.tabs
                    .iter()
                    .map(|&x| format!("{:.2}", mm(x)))
                    .collect::<Vec<_>>()
                    .join(" "),
            )
            .placeholder_text("15  35  60")
            .build();
        b.append(&tabs);
        let checks = [
            ("Evitar líneas viudas y huérfanas", p.widow),
            ("Mantener las líneas juntas", p.together),
            ("Mantener con el párrafo siguiente", p.keep_next),
        ]
        .map(|(name, v)| {
            let c = gtk::CheckButton::with_label(tr(name));
            c.set_active(v);
            b.append(&c);
            c
        });
        let error = label("", "error");
        b.append(&error);
        self.apply(&win, &b, move |u| {
            let mut stops = vec![];
            for x in tabs.text().split_whitespace() {
                match x.replace(',', ".").parse::<f64>() {
                    Ok(v) if v > 0. && pt(v) < 2000. => stops.push(pt(v)),
                    _ => {
                        error.set_text(tr("Introduce distancias válidas en milímetros."));
                        return false;
                    }
                }
            }
            stops.sort_by(f64::total_cmp);
            stops.dedup();
            u.change(false, |s| {
                s.paras(|p| {
                    p.first = pt(first.value());
                    p.indent = pt(indent.value()).max(-p.first);
                    p.before = before.value();
                    p.after = after.value();
                    p.tabs = stops.clone();
                    p.widow = checks[0].is_active();
                    p.together = checks[1].is_active();
                    p.keep_next = checks[2].is_active();
                })
            });
            true
        });
    }
    fn bands(self: &Rc<Self>) {
        let (win, b) = self.dialog("Encabezado y pie de la sección");
        let sec = self.e.borrow().now.section().clone();
        let mut rows = vec![];
        for (idx, (name, band)) in [
            ("General · páginas impares", Some(&sec.normal)),
            ("Primera página distinta", sec.first.as_ref()),
            ("Páginas pares distintas", sec.even.as_ref()),
        ]
        .into_iter()
        .enumerate()
        {
            let check = gtk::CheckButton::with_label(tr(name));
            check.set_active(band.is_some());
            if idx == 0 {
                b.append(&label(name, "heading"))
            } else {
                b.append(&check)
            }
            let band = band.cloned().unwrap_or_default();
            let row = Row::new(Horizontal, 6);
            let header = gtk::Entry::builder()
                .text(band.header)
                .placeholder_text(tr("Encabezado"))
                .build();
            let footer = gtk::Entry::builder()
                .text(band.footer)
                .placeholder_text(tr("Pie de página"))
                .build();
            let num = gtk::CheckButton::with_label(tr("Número"));
            num.set_active(band.number);
            row.append(&header);
            row.append(&footer);
            row.append(&num);
            b.append(&row);
            check
                .bind_property("active", &row, "sensitive")
                .sync_create()
                .build();
            rows.push((check, header, footer, num));
        }
        let restart = spin(
            &b,
            "Iniciar en · 0 para continuar",
            sec.restart.unwrap_or(0) as f64,
            0.,
            99999.,
            1.,
        );
        self.apply(&win, &b, move |u| {
            let band = |i: usize| {
                let (check, h, f, n) = &rows[i];
                check.is_active().then(|| Band {
                    header: h.text().into(),
                    footer: f.text().into(),
                    number: n.is_active(),
                })
            };
            u.change(false, |s| {
                let sec = s.section_mut();
                sec.normal = band(0).unwrap();
                sec.first = band(1);
                sec.even = band(2);
                sec.restart = (restart.value_as_int() > 0).then(|| restart.value_as_int() as u32);
            });
            true
        });
    }
}
