use super::*;

const FONTS: [&str; 3] = ["normal", "serif", "mono"];
impl Ui {
    pub fn leave_table(&self) {
        if self.panels.visible_child_name().as_deref() == Some("Celda") {
            self.panels.set_visible_child_name(tr("Formato"));
        }
    }
    pub fn decorate(&self, p: &Page) {
        self.design.apply(p);
        let (inside, below) = match p.leading {
            1 => (1, 2),
            2 => (9, 12),
            _ => (4, 5),
        };
        self.view.set_pixels_inside_wrap(inside);
        self.view.set_pixels_below_lines(below);
        let choices = FONTS;
        let idx = p.font;
        {
            for (i, c) in choices.iter().enumerate() {
                if i == idx {
                    self.paper.add_css_class(c)
                } else {
                    self.paper.remove_css_class(c)
                }
            }
        }
        self.clamp.set_maximum_size(if p.wide { 1800 } else { 848 });
        let updated = if p.modified == 0 {
            tr("Sin fecha").to_owned()
        } else {
            glib::DateTime::from_unix_local(p.modified / 1_000_000)
                .unwrap()
                .format("%d/%m/%Y · %H:%M")
                .unwrap()
                .to_string()
        };
        self.stats.set_text(&format!(
            "{} {}   ·   {} {}\n{} {}   ·   {} {}\n\n{}\n{}",
            p.text.split_whitespace().count(),
            tr("palabras"),
            p.text.chars().count(),
            tr("caracteres"),
            p.text.matches('☐').count(),
            tr("tareas abiertas"),
            p.text.matches('☑').count(),
            tr("completas"),
            tr("Último cambio"),
            updated
        ));
    }
}
fn strip(parent: &Row) -> Row {
    let r = Row::new(Horizontal, 4);
    r.set_homogeneous(true);
    parent.append(&r);
    r
}
fn tool(row: &Row, text: &str, hint: &str) -> Button {
    let b = Button::builder()
        .tooltip_text(hint)
        .focus_on_click(false)
        .css_classes(["tool"])
        .build();
    let l = Label::new(None);
    l.set_markup(text);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(16);
    b.set_child(Some(&l));
    row.append(&b);
    b
}
fn group(parent: &Row, name: &str) {
    parent.append(&label(name, "section"));
}
fn action(parent: &Row, sym: &str, title: &str) -> Button {
    let btn = item(sym, title);
    btn.add_css_class("insert");
    parent.append(&btn);
    btn
}
fn tools(parent: &Row, u: &Rc<Ui>, keys: Vec<(&str, &'static str, &str)>) {
    let line = strip(parent);
    for (text, key, hint) in keys {
        let icon = text.ends_with("symbolic");
        let b = tool(&line, if icon { "" } else { text }, hint);
        if icon {
            b.set_icon_name(text)
        }
        bind(&b, u, move |u| u.format(key));
    }
}
pub fn build(u: &Rc<Ui>, parent: &Row) -> Row {
    let stack = u.panels.clone();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    let cells = Row::new(Vertical, 6);
    stack.add_named(&cells, Some("Celda"));
    cells.append(&u.cell_label);
    for (title, commands) in [
        (
            tr("Número"),
            vec![(tr("Texto"), "plain"), ("0,00", "num"), ("%", "pct")],
        ),
        (
            tr("Alineación"),
            vec![
                (tr("Izquierda"), "al"),
                (tr("Centro"), "ac"),
                (tr("Derecha"), "ar"),
            ],
        ),
        (
            tr("Texto"),
            vec![(
                &format!("<b>{}</b>", glib::markup_escape_text(tr("Negrita"))),
                "bold",
            )],
        ),
        (
            tr("Ordenar columna"),
            vec![(tr("Ascendente"), "asc"), (tr("Descendente"), "desc")],
        ),
        (
            tr("Fila"),
            vec![
                (tr("+ Fila"), "+f"),
                ("↑", "up"),
                ("↓", "down"),
                (tr("Quitar"), "-f"),
            ],
        ),
        (
            tr("Columna"),
            vec![
                (tr("+ Col."), "+c"),
                ("←", "left"),
                ("→", "right"),
                (tr("Quitar"), "-c"),
            ],
        ),
    ] {
        group(&cells, title);
        let row = strip(&cells);
        for (name, cmd) in commands {
            bind(&tool(&row, name, name), u, move |u| {
                let t = u.active_table.borrow().upgrade();
                if let Some(t) = t {
                    t.modify(u, cmd)
                }
            })
        }
    }
    let hint = label(
        tr(
            "Pega celdas con Ctrl+V. La primera fila es el encabezado. Selecciona una celda para editar el valor original.",
        ),
        "subdued",
    );
    hint.set_wrap(true);
    hint.set_max_width_chars(30);
    cells.append(&hint);
    for w in [
        u.view.clone().upcast::<gtk::Widget>(),
        u.title.clone().upcast(),
    ] {
        let weak = Rc::downgrade(u);
        w.connect_has_focus_notify(move |w| {
            if w.has_focus()
                && let Some(u) = weak.upgrade()
            {
                u.leave_table()
            }
        });
    }
    let tabs = Row::new(Horizontal, 2);
    helion_core::styles::init();
        tabs.add_css_class("tabs");
    tabs.add_css_class("helion-notes-tabs");
    parent.append(&tabs);
    parent.append(&gtk::Separator::new(Horizontal));
    parent.append(&stack);
    let [ins, fmt, style, info] =
        ["Insertar", "Formato", "Estilo", "Info"].map(|key| {
            let name = tr(key);
            let v = Row::new(Vertical, 6);
            stack.add_named(&v, Some(name));
            let btn = Button::builder()
                .label(name)
                .focus_on_click(false)
                .hexpand(true)
                .css_classes(["flat"])
                .build();
            helion_core::styles::named(&btn, key, tr(key));
            tabs.append(&btn);
            let st = stack.clone();
            btn.connect_clicked(move |_| st.set_visible_child_name(name));
            let weak = btn.downgrade();
            stack.connect_visible_child_name_notify(move |st| {
                if let Some(b) = weak.upgrade() {
                    if st.visible_child_name().as_deref() == Some(name) {
                        b.add_css_class("selected-tab")
                    } else {
                        b.remove_css_class("selected-tab")
                    }
                }
            });
            v
        });
    stack.set_visible_child_name(
        if cfg!(debug_assertions) && std::env::var_os("HELION_BLOCKS").is_some() {
            tr("Insertar")
        } else if cfg!(debug_assertions) && std::env::var_os("HELION_STYLE").is_some() {
            tr("Estilo")
        } else {
            tr("Formato")
        },
    );
    {
        let pane = &ins;
        group(pane, tr("Dentro de esta página"));
        let line = strip(pane);
        for (name, card) in [(tr("Página"), false), (tr("Tarjeta"), true)] {
            let b = tool(&line, name, tr("Crear una subpágina"));
            b.add_css_class("nested");
            bind(&b, u, move |u| u.create_child(card));
        }
    }
    let kind = action(&info, "view-grid-symbolic", tr("Página o tarjeta"));
    bind(&kind, u, |u| {
        if u.current().parent.is_some() {
            u.change(|p| p.card = !p.card);
            u.save();
            u.ascend()
        } else {
            u.status.set_text(tr("Solo para subpáginas"))
        }
    });
    let detach = action(&info, "go-up-symbolic", tr("Hacer independiente"));
    bind(&detach, u, |u| {
        u.change(|p| p.parent = None);
        u.save();
        u.refresh()
    });
    group(&fmt, tr("Texto"));
    for keys in [
        vec![
            (
                format!("<b>{}</b>", glib::markup_escape_text(tr("Título"))).as_str(),
                "h1",
                tr("Título"),
            ),
            (
                &format!("<b>{}</b>", glib::markup_escape_text(tr("Subtítulo"))),
                "h2",
                tr("Subtítulo"),
            ),
            (tr("Cuerpo"), "body", tr("Texto normal")),
        ],
        vec![
            ("<b>B</b>", "bold", tr("Negrita")),
            ("<i>I</i>", "italic", tr("Cursiva")),
            ("<u>U</u>", "underline", tr("Subrayado")),
            ("<s>S</s>", "strike", tr("Tachado")),
            ("&lt;/&gt;", "code", tr("Código")),
        ],
        vec![
            (format!("☑  {}", tr("Tarea")).as_str(), "task", tr("Tarea")),
            (&format!("•  {}", tr("Lista")), "bullet", tr("Viñetas")),
            (&format!("1.  {}", tr("Lista")), "number", tr("Numeración")),
        ],
    ] {
        tools(&fmt, u, keys);
    }
    let decoration = gtk::ToggleButton::new();
    decor::panel(u, &fmt, &decoration);
    group(&fmt, tr("Color"));
    let switch = strip(&fmt);
    let palettes = gtk::Stack::new();
    let mut previous = None;
    let provider = gtk::CssProvider::new();
    let mut css = String::new();
    let translucent = gtk::CheckButton::with_label(tr("Resaltado translúcido · 40 %"));
    translucent.set_active(true);
    let mut deco_swatches = Vec::new();
    for (idx, name) in [tr("Texto"), tr("Resaltado"), tr("Decoración")]
        .into_iter()
        .enumerate()
    {
        let bg = idx == 1;
        let deco = idx == 2;
        let toggle = if deco {
            decoration.clone()
        } else {
            gtk::ToggleButton::new()
        };
        toggle.set_label(name);
        toggle.set_focus_on_click(false);
        toggle.add_css_class("paint-mode");
        toggle.set_group(previous.as_ref());
        switch.append(&toggle);
        let panel = Row::new(Vertical, 7);
        palettes.add_named(&panel, Some(name));
        let st = palettes.clone();
        toggle.connect_toggled(move |b| {
            if b.is_active() {
                st.set_visible_child_name(name)
            }
        });
        toggle.set_active(
            idx == 0 || bg && cfg!(debug_assertions) && std::env::var_os("HELION_MARK").is_some(),
        );
        previous = Some(toggle);
        let prefix = if deco {
            "deco:color:"
        } else if bg {
            "bg"
        } else {
            "fg"
        };
        let order = [
            4, 3, 2, 5, 1, 0, 6, 11, 16, 8, 12, 23, 19, 15, 18, 10, 20, 14, 21, 9, 22, 13, 7, 17,
        ];
        for r in 0..4 {
            let row = strip(&panel);
            for (j, &index) in order.iter().enumerate().skip(r * 6).take(6) {
                let (key, c) = if bg {
                    let c = editor::MARKS[j];
                    (format!("bg{c}"), c)
                } else {
                    let (k, c) = editor::COLORS[index];
                    (k.to_string(), c)
                };
                let class = format!("chip{}{j}", if deco { "deco" } else { prefix });
                let b = Button::builder()
                    .halign(gtk::Align::Center)
                    .focus_on_click(false)
                    .tooltip_text(format!("{name} · {c}"))
                    .css_classes(["swatch", &class])
                    .build();
                css += &format!(".inspector button.{class}{{background:{c};}}");
                if deco {
                    b.set_widget_name(&format!("decoration-color-{j}"));
                    deco_swatches.push((b.downgrade(), c));
                }
                row.append(&b);
                let alpha = translucent.downgrade();
                bind(&b, u, move |u| {
                    if deco {
                        u.format(&format!("deco:color:{c}"))
                    } else if bg && alpha.upgrade().is_some_and(|a| a.is_active()) {
                        u.format(&format!("hl{c}"))
                    } else {
                        u.format(&key)
                    }
                });
            }
        }
        let row = strip(&panel);
        let custom = tool(
            &row,
            &format!("＋ {}", tr("Personalizado")),
            tr("Elegir cualquier color"),
        );
        if bg {
            panel.append(&translucent)
        }
        let alpha = translucent.downgrade();
        bind(&custom, u, move |u| {
            let prefix = if bg && alpha.upgrade().is_some_and(|a| a.is_active()) {
                "hl"
            } else {
                prefix
            };
            let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
                return;
            };
            let b = u.view.buffer();
            let at = b
                .selection_bounds()
                .map(|s| s.0)
                .unwrap_or_else(|| b.iter_at_offset(b.cursor_position()));
            let current = if deco {
                decor::selected(&b).and_then(|s| gdk::RGBA::parse(decor::parse(&s)?.1).ok())
            } else {
                at.tags().iter().find_map(|tag| {
                    let key = tag.name()?;
                    let (mark, c) = editor::paint(&key)?;
                    if mark == bg {
                        gdk::RGBA::parse(c).ok()
                    } else {
                        None
                    }
                })
            }
            .unwrap_or_else(|| gdk::RGBA::parse(if bg { "#ffe097" } else { "#8755db" }).unwrap());
            let weak = Rc::downgrade(u);
            let page = u.lib.borrow().current;
            gtk::ColorDialog::builder()
                .title(if deco {
                    tr("Color de la decoración")
                } else if bg {
                    tr("Color del resaltado")
                } else {
                    tr("Color del texto")
                })
                .modal(true)
                .with_alpha(false)
                .build()
                .choose_rgba(
                    Some(&win),
                    Some(&current),
                    gio::Cancellable::NONE,
                    move |answer| {
                        if let (Some(u), Ok(c)) = (weak.upgrade(), answer)
                            && u.lib.borrow().current == page
                        {
                            let byte = |v: f32| (v * 255.).round() as u8;
                            u.format(&format!(
                                "{prefix}#{:02x}{:02x}{:02x}",
                                byte(c.red()),
                                byte(c.green()),
                                byte(c.blue())
                            ));
                        }
                    },
                );
        });
        bind(
            &tool(
                &row,
                if bg {
                    tr("Sin resaltado")
                } else {
                    tr("Automático")
                },
                tr("Restablecer solo este color"),
            ),
            u,
            move |u| {
                u.format(if deco {
                    "deco:color:default"
                } else if bg {
                    "reset-mark"
                } else {
                    "reset-ink"
                })
            },
        );
    }
    let deco_mode = decoration.downgrade();
    let text_mode = switch
        .first_child()
        .and_downcast::<gtk::ToggleButton>()
        .unwrap()
        .downgrade();
    let refresh = Rc::new(move |b: &gtk::TextBuffer| {
        let Some(mode) = deco_mode.upgrade() else {
            return;
        };
        let style = decor::selected(b);
        let color = style.as_deref().and_then(decor::parse).map(|(_, c)| c);
        mode.set_sensitive(color.is_some());
        if color.is_none()
            && mode.is_active()
            && let Some(text) = text_mode.upgrade()
        {
            text.set_active(true)
        }
        for (weak, c) in &deco_swatches {
            if let Some(btn) = weak.upgrade() {
                if color.is_some_and(|value| value.eq_ignore_ascii_case(c)) {
                    btn.add_css_class("current-deco")
                } else {
                    btn.remove_css_class("current-deco")
                }
            }
        }
    });
    let buffer = u.view.buffer();
    refresh(&buffer);
    let update = refresh.clone();
    buffer.connect_cursor_position_notify(move |b| update(b));
    let scheduled = Rc::new(Cell::new(false));
    for signal in ["apply-tag", "remove-tag", "changed"] {
        let update = refresh.clone();
        let scheduled = scheduled.clone();
        buffer.connect_local(signal, true, move |args| {
            if !scheduled.replace(true) {
                let b = args[0].get::<gtk::TextBuffer>().unwrap();
                let update = update.clone();
                let scheduled = scheduled.clone();
                glib::idle_add_local_once(move || {
                    scheduled.set(false);
                    update(&b)
                });
            }
            None
        });
    }
    provider.load_from_string(&css);
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
    );
    fmt.append(&palettes);
    fmt.append(&gtk::Separator::new(Horizontal));
    let extra = Row::new(Vertical, 6);
    let arrow = gtk::Expander::builder()
        .label(tr("Más opciones"))
        .expanded(cfg!(debug_assertions) && std::env::var_os("HELION_MORE").is_some())
        .child(&extra)
        .build();
    fmt.append(&arrow);
    group(&extra, tr("Convertir párrafo en"));
    let r = strip(&extra);
    for (k, card) in [(tr("Página"), false), (tr("Tarjeta"), true)] {
        bind(&tool(&r, k, k), u, move |u| u.convert(card))
    }
    group(&extra, tr("Párrafo"));
    tools(
        &extra,
        u,
        vec![
            (tr("Encab."), "h3", tr("Encabezado")),
            (tr("Fuerte"), "strong", tr("Fuerte")),
            (tr("Leyenda"), "caption", tr("Leyenda")),
            (tr("Cita"), "quote", tr("Cita")),
        ],
    );
    tools(
        &extra,
        u,
        vec![
            ("⇤", "outdent", tr("Reducir sangría")),
            ("⇥", "indent", tr("Aumentar sangría")),
            ("format-justify-left-symbolic", "left", tr("Izquierda")),
            ("format-justify-center-symbolic", "center", tr("Centro")),
            ("format-justify-right-symbolic", "right", tr("Derecha")),
        ],
    );
    group(&extra, tr("Fuente de la página"));
    let fonts = strip(&extra);
    for (i, s) in ["Sans", "Serif", "Mono"].into_iter().enumerate() {
        bind(&tool(&fonts, s, s), u, move |u| {
            u.change(|p| p.font = i);
            u.sync()
        });
    }
    tools(
        &extra,
        u,
        vec![(
            tr("Limpiar formato"),
            "clear",
            tr("Quitar todo el formato de la selección"),
        )],
    );
    group(&ins, tr("Bloques"));
    let row = strip(&ins);
    for k in ["Mermaid", "TeX", "Pizarrón"] {
        bind(&tool(&row, tr(k), tr(k)), u, move |u| studio::insert(u, k));
    }
    bind(
        &action(&ins, "text-x-generic-symbolic", tr("Bloque de código")),
        u,
        |u| u.insert_block(blocks::Block::Code("rust".into(), String::new())),
    );
    bind(
        &action(
            &ins,
            "document-open-symbolic",
            tr("Imagen o archivo fuente"),
        ),
        u,
        studio::import,
    );
    group(&ins, tr("Colección vinculada"));
    let r = strip(&ins);
    for (mode, name) in [tr("Tabla"), tr("Galería"), "Kanban"]
        .into_iter()
        .enumerate()
    {
        bind(
            &tool(&r, name, tr("Nueva colección con tres vistas")),
            u,
            move |u| {
                u.insert_block(blocks::Block::Collection(collection::Collection {
                    mode,
                    ..Default::default()
                }))
            },
        )
    }
    group(&ins, tr("Tablas y diagramas"));
    let line = strip(&ins);
    bind(
        &tool(&line, tr("Tabla"), tr("Insertar tabla editable")),
        u,
        |u| u.insert_block(blocks::Block::table()),
    );
    bind(
        &tool(&line, tr("Diagrama"), tr("Insertar un diagrama de flujo")),
        u,
        |u| u.insert_block(blocks::Block::Diagram(diagram::FLOW.into())),
    );
    bind(
        &action(&ins, "edit-paste-symbolic", tr("Pegar tabla TSV")),
        u,
        |u| {
            let weak = Rc::downgrade(u);
            let index = u.lib.borrow().current;
            u.view
                .clipboard()
                .read_text_async(gio::Cancellable::NONE, move |res| {
                    if let Some(u) = weak.upgrade() {
                        if u.lib.borrow().current != index || !u.view.is_visible() {
                            return;
                        }
                        if let Ok(Some(s)) = res
                            && let Some(rows) = table::parse(&s)
                        {
                            u.insert_block(blocks::Block::Table(rows))
                        } else {
                            u.status.set_text(tr("Revisa la tabla (200 × 24 máx.)"))
                        }
                    }
                })
        },
    );
    group(&ins, tr("Listas"));
    let line = strip(&ins);
    for (name, k) in [
        (tr("Viñetas"), "bullet"),
        (tr("Números"), "number"),
        (tr("Tareas"), "task"),
    ] {
        bind(&tool(&line, name, name), u, move |u| u.format(k))
    }
    group(&ins, tr("Insertar en el cursor"));
    for (name, text, key) in [
        (tr("Texto"), tr("Texto"), "body"),
        (tr("Encabezado"), tr("Encabezado"), "h2"),
        (tr("Cita"), tr("Cita"), "quote"),
        (tr("Fecha de hoy"), "", "body"),
        (tr("Separador"), "────────────", "body"),
        (tr("Puntos"), "·   ·   ·", "center"),
    ] {
        let b = action(&ins, "list-add-symbolic", name);
        bind(&b, u, move |u| {
            let b = u.view.buffer();
            let mut at = b.iter_at_offset(b.cursor_position());
            let content = if text.is_empty() {
                glib::DateTime::now_local()
                    .unwrap()
                    .format("%d/%m/%Y")
                    .unwrap()
                    .to_string()
            } else {
                text.into()
            };
            b.begin_user_action();
            if !at.starts_line() {
                b.insert(&mut at, "\n")
            }
            let start = at.offset();
            b.insert(&mut at, &content);
            let end = at.offset();
            if !at.ends_line() {
                b.insert(&mut at, "\n")
            }
            let (a, z) = (b.iter_at_offset(start), b.iter_at_offset(end));
            b.remove_all_tags(&a, &z);
            if key != "body" {
                b.apply_tag_by_name(key, &a, &z);
            }
            if text == name {
                b.select_range(&z, &a)
            } else {
                b.place_cursor(&z)
            }
            b.end_user_action();
            u.view.grab_focus();
        });
    }
    group(&ins, tr("Documentos"));
    bind(
        &action(&ins, "document-new-symbolic", tr("Nueva página")),
        u,
        |u| u.create(),
    );
    u.design.controls(u, &style);
    bind(
        &action(
            &style,
            "view-fullscreen-symbolic",
            tr("Alternar página ancha"),
        ),
        u,
        |u| {
            u.change(|p| p.wide = !p.wide);
            u.sync()
        },
    );
    group(&style, tr("Portada · arrastra para encuadrar"));
    cover::controls(u, &style);
    for j in 0..2 {
        let r = strip(&style);
        for i in j * 2..j * 2 + 2 {
            let picture = gtk::Picture::for_paintable(&library::art(&Page {
                landscape: i,
                ..Default::default()
            }));
            picture.set_content_fit(gtk::ContentFit::Cover);
            picture.set_height_request(58);
            let b = Button::builder()
                .child(&picture)
                .css_classes(["art"])
                .tooltip_text([tr("Lila"), tr("Bosque"), tr("Ocaso"), tr("Aurora")][i])
                .build();
            b.set_overflow(gtk::Overflow::Hidden);
            r.append(&b);
            bind(&b, u, move |u| {
                u.change(|p| {
                    p.landscape = i;
                    p.crop = Default::default();
                    p.image = None;
                    p.cover = true
                });
                u.cover.load(&u.current());
                u.sync()
            });
        }
    }
    let pin = Button::builder()
        .label(tr("Usar como portada del cuaderno"))
        .css_classes(["insert"])
        .build();
    style.append(&pin);
    bind(&pin, u, |u| {
        if !u.save() {
            return;
        }
        let page = u.current();
        if page.folder.is_empty() {
            u.status.set_text(tr("Asigna un cuaderno en Info"));
            return;
        }
        {
            let mut lib = u.lib.borrow_mut();
            for p in &mut lib.pages {
                if p.space == page.space && p.folder == page.folder {
                    p.pinned_cover = false
                }
            }
        }
        u.change(|p| {
            p.cover = true;
            p.pinned_cover = true
        });
        if u.save() {
            u.status.set_text(tr("Portada del cuaderno guardada"))
        }
    });
    group(&info, tr("Ubicación"));
    info.append(&u.move_to);
    group(&info, tr("Nombre del cuaderno"));
    info.append(&u.folder);
    group(&info, tr("Estadísticas"));
    info.append(&u.stats);
    group(&info, tr("Versiones"));
    bind(
        &action(
            &info,
            "document-open-recent-symbolic",
            tr("Historial de versiones"),
        ),
        u,
        versions::dialog,
    );
    bind(
        &action(&info, "document-save-symbolic", tr("Guardar versión")),
        u,
        versions::manual,
    );
    group(&info, tr("Acciones"));
    bind(
        &action(&info, "edit-copy-symbolic", tr("Duplicar página")),
        u,
        |u| {
            if !u.save() {
                return;
            }
            let mut p = u.current();
            p.title = format!("{} · {}", p.name(), tr("Copia"));
            p.trash = false;
            p.pinned_cover = false;
            p.modified = glib::real_time();
            {
                let mut l = u.lib.borrow_mut();
                l.current = l.pages.len();
                l.pages.push(p)
            }
            u.mode.set(0);
            u.query.set_text("");
            u.load()
        },
    );
    bind(
        &action(&info, "starred-symbolic", tr("Alternar favorito")),
        u,
        |u| u.star.emit_clicked(),
    );
    bind(
        &action(&info, "x-office-document-symbolic", tr("Exportar PDF")),
        u,
        |u| export::choose(u, true),
    );
    bind(
        &action(&info, "document-save-as-symbolic", tr("Exportar HTML")),
        u,
        |u| export::choose(u, false),
    );
    style
}
