use super::*;
pub fn dialog(u: &Rc<Ui>, title: &str) -> (gtk::Window, Row) {
    let win = gtk::Window::builder()
        .title(tr(title))
        .transient_for(&u.win)
        .modal(true)
        .default_width(420)
        .build();
    let col = Row::new(Vertical, 10);
    col.add_css_class("connections");
    win.set_child(Some(&col));
    let keys = gtk::EventControllerKey::new();
    let weak = win.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape
            && let Some(w) = weak.upgrade()
        {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    win.add_controller(keys);
    (win, col)
}
pub fn apply(u: &Rc<Ui>, w: &gtk::Window, col: &Row, f: impl Fn(&Rc<Ui>) + 'static) {
    let weak = w.downgrade();
    let go = btn(u, "Aplicar", move |u| {
        f(u);
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    go.set_css_classes(&["suggested-action"]);
    col.append(&go);
    w.set_default_widget(Some(&go));
    w.present()
}
pub fn export_choices(
    u: &Rc<Ui>,
    name: &str,
    items: &[&str],
    f: impl Fn(&Rc<Ui>, usize) + 'static,
) {
    let (w, col) = dialog(u, name);
    let f = Rc::new(f);
    w.set_default_size(620, -1);
    let rows = [0, 1, 2, 3].map(|_| {
        let row = Row::new(Horizontal, 8);
        row.set_homogeneous(true);
        col.append(&row);
        row
    });
    for (i, item) in items.iter().enumerate() {
        let f = f.clone();
        let win = w.downgrade();
        let b = btn(u, item, move |u| {
            if let Some(w) = win.upgrade() {
                w.close()
            }
            f(u, i)
        });
        picker::card(&b, item, false, move |c, w, h| {
            gallery::export_icon(c, w, h, i)
        });
        rows[match i {
            0 | 1 | 12 => 0,
            2..=4 => 1,
            5 | 6 | 13 => 2,
            _ => 3,
        }]
        .append(&b)
    }
    w.present()
}
pub fn size_dialog(u: &Rc<Ui>, s: f64, f: impl Fn(&Rc<Ui>, f64) + 'static) {
    let (w, col) = dialog(u, "Tamaño");
    let spin = gtk::SpinButton::with_range(6., 400., 1.);
    spin.set_value(s);
    picker::sizes(&col, &spin);
    let row = Row::new(Horizontal, 8);
    row.append(&label(tr("Tamaño"), "heading"));
    spin.set_hexpand(true);
    row.append(&spin);
    col.append(&row);
    apply(u, &w, &col, move |u| {
        spin.update();
        f(u, spin.value())
    })
}
pub fn prompt(u: &Rc<Ui>, title: &str, value: &str, f: impl Fn(&Rc<Ui>, String) + 'static) {
    let (w, col) = dialog(u, title);
    let e = gtk::Entry::builder()
        .text(value)
        .activates_default(true)
        .build();
    col.append(&e);
    apply(u, &w, &col, move |u| f(u, e.text().to_string()))
}
pub fn fields(
    u: &Rc<Ui>,
    title: &str,
    items: &[(&str, f64, f64, f64)],
    f: impl Fn(&Rc<Ui>, Vec<f64>) + 'static,
) {
    let (w, col) = dialog(u, title);
    let mut fields = vec![];
    for &(name, value, min, max) in items {
        let row = Row::new(Horizontal, 8);
        let title = label(tr(name), "heading");
        title.set_hexpand(true);
        row.append(&title);
        let spin = gtk::SpinButton::with_range(min, max, if max <= 10. { 0.05 } else { 1. });
        spin.set_value(value);
        row.append(&spin);
        col.append(&row);
        fields.push(spin)
    }
    apply(u, &w, &col, move |u| {
        f(u, fields.iter().map(|s| s.value()).collect())
    })
}
pub fn selected(u: &Ui) -> Option<(usize, Obj)> {
    let j = *u.sel.borrow().last()?;
    Some((
        j,
        u.deck.borrow().slides[u.index.get()]
            .objects
            .get(j)?
            .clone(),
    ))
}
fn string_editor(u: &Rc<Ui>, title: &str, v: &str, f: impl Fn(&Rc<Ui>, String) + 'static) {
    let (w, col) = dialog(u, title);
    let head = gtk::HeaderBar::new();
    w.set_titlebar(Some(&head));
    let view = TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .build();
    let status = label("", "dim-label");
    spell::attach(&view, &head, &status, None);
    view.buffer().set_text(v);
    let p = scroll(&view);
    p.set_size_request(500, 220);
    col.append(&p);
    col.append(&status);
    let b = view.buffer();
    b.select_range(&b.start_iter(), &b.end_iter());
    apply(u, &w, &col, move |u| {
        f(u, b.text(&b.start_iter(), &b.end_iter(), true).into())
    })
}
pub fn edit(u: &Rc<Ui>) {
    let Some((j, o)) = selected(u) else { return };
    match o.kind.as_str() {
        "text" => editor::start(u, Some(j), None, None),
        "table" | "column" | "bar" | "plot" | "pie" => sheet::edit(u, j, o),
        "Mermaid" | "TeX" | "Pizarrón" => studio::launch(u, &o.kind, &o.text, Some(j)),
        "placeholder" => files::picture(u, "Imagen", Some(j)),
        "image" => pictures::crop(u),
        "media" => media::options(u, Some(j), o),
        _ => string_editor(u, "Editar texto", &o.text, move |u, s| {
            u.change(|d, i| d.slides[i].objects[j].text = s)
        }),
    }
}
pub fn hex(c: gdk::RGBA) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (c.red() * 255.).round() as u8,
        (c.green() * 255.).round() as u8,
        (c.blue() * 255.).round() as u8
    )
}
pub fn paint(u: &Rc<Ui>, key: &'static str) {
    if matches!(key, "Color" | "Resaltado" | "Relleno") {
        u.custom_paint(key);
        return;
    }
    let dialog = gtk::ColorDialog::builder()
        .with_alpha(false)
        .title(tr(key))
        .build();
    let weak = Rc::downgrade(u);
    dialog.choose_rgba(Some(&u.win), None, gio::Cancellable::NONE, move |v| {
        let (Ok(c), Some(u)) = (v, weak.upgrade()) else {
            return;
        };
        let s = hex(c);
        match key {
            "Fondo" => u.change(|d, i| {
                d.slides[i].bg = s;
                d.slides[i].bg_opacity = None;
            }),
            "Acento" => u.change(|d, _| d.palette[2] = s),
            _ => u.objects(|o| match key {
                "Borde" => o.border = s.clone(),
                "Degradado" => {
                    if o.fill.is_empty() {
                        o.fill = "accent".into()
                    }
                    o.surface = surface::Finish {
                        rounding: o.surface.rounding,
                        transparency: o.surface.transparency,
                        ..Default::default()
                    };
                    o.gradient = s.clone()
                }
                _ => {
                    o.fill = s.clone();
                    o.gradient.clear()
                }
            }),
        }
    })
}
pub fn font(u: &Rc<Ui>, master: bool) {
    let weak = Rc::downgrade(u);
    gtk::FontDialog::new().choose_font(Some(&u.win), None, gio::Cancellable::NONE, move |res| {
        if let Ok(desc) = res
            && let Some(name) = desc.family()
            && let Some(u) = weak.upgrade()
        {
            if !master && editor::active(&u) {
                editor::format(&u, "Fuente", name.as_str());
                return;
            }
            if master {
                u.change(|d, _| d.font = name.into())
            } else {
                u.objects(|o| {
                    o.font = name.to_string();
                    for r in &mut o.runs {
                        r.style.font = None
                    }
                })
            }
        }
    })
}
fn arrange(u: &Rc<Ui>, key: &str) {
    let ids = u.sel.borrow().clone();
    if ids.is_empty() {
        return;
    }
    u.change(|d, i| {
        let s = &mut d.slides[i];
        let objs = &mut s.objects;
        match key {
            "Eliminar" | "Al frente" | "Al fondo" => {
                let mut all: Vec<_> = (0..objs.len()).collect();
                if key == "Eliminar" {
                    all.retain(|j| !ids.contains(j));
                    u.sel.take();
                } else {
                    all.sort_by_key(|j| ids.contains(j) == (key == "Al frente"));
                    u.sel.replace(
                        ids.iter()
                            .filter_map(|j| all.iter().position(|k| k == j))
                            .collect(),
                    );
                }
                s.remap(&all)
            }
            "Agrupar" | "Desagrupar" => {
                let group = if key == "Agrupar" {
                    objs.iter()
                        .map(|o| o.group)
                        .max()
                        .unwrap_or(0)
                        .saturating_add(1)
                } else {
                    0
                };
                for j in ids {
                    objs[j].group = group
                }
            }
            "Conector" if ids.len() == 2 => {
                let mut o = Obj::new("line", 0., 0., 1., 1.);
                o.connector = Some((ids[0], ids[1]));
                o.stroke = 3.;
                objs.push(o)
            }
            _ => {}
        }
    })
}
impl Ui {
    pub fn apply_paint(self: &Rc<Self>, key: &'static str, value: Option<u32>) {
        if let Some(rgb) = value {
            self.palette.paint(key).set(rgb);
        }
        let color = value.map_or_else(String::new, |rgb| format!("#{rgb:06x}"));
        if editor::active(self) && key != "Relleno" {
            editor::format(self, key, &color);
            return;
        }
        self.objects(|o| {
            if o.locked {
                return;
            }
            match key {
                "Color" => {
                    o.ink = color.clone();
                    for r in &mut o.runs {
                        r.style.ink = None;
                    }
                }
                "Resaltado" if o.kind == "text" => {
                    o.format_range(0, o.text.chars().count(), |style| {
                        style.highlight = color.clone()
                    })
                }
                "Relleno" => {
                    o.fill = color.clone();
                    o.gradient.clear();
                }
                _ => {}
            }
        })
    }
}
pub fn command(u: &Rc<Ui>, key: &'static str) {
    if key == "Aumentar fuente" || key == "Reducir fuente" {
        let delta = if key == "Aumentar fuente" { 2. } else { -2. };
        if editor::active(u) {
            editor::format(u, key, "")
        } else {
            u.objects(|o| {
                if !o.locked {
                    o.size = (o.size + delta).clamp(6., 400.);
                    for run in &mut o.runs {
                        if let Some(v) = &mut run.style.size {
                            *v = (*v + delta).clamp(6., 400.)
                        }
                    }
                }
            })
        }
        return;
    }

    if editor::command(u, key) {
        return;
    }
    if matches!(key, "Resaltado" | "Enlace" | "Quitar resaltado") {
        if let Some((j, o)) = selected(u)
            && o.kind == "text"
        {
            editor::start(u, Some(j), None, None);
            let b = u.editor.view.buffer();
            b.select_range(&b.start_iter(), &b.end_iter());
            editor::command(u, key);
        }
        return;
    }
    match key {
        "Materiales y 3D" => surface::open(u),
        "Bloquear" => {
            let lock = u
                .sel
                .borrow()
                .iter()
                .any(|&j| !u.deck.borrow().slides[u.index.get()].objects[j].locked);
            u.objects(|o| o.locked = lock)
        }
        "Capas" => layers::toggle(u),
        "Subir" | "Bajar" => layers::step(u, key == "Subir"),
        "Alinear" => layers::align_dialog(u),
        "Recortar" => pictures::crop(u),
        "Distribuir H" | "Distribuir V" => {
            layers::arrange(u, (key == "Distribuir V") as usize, None, false)
        }
        "Atajos de teclado" => shortcuts::help(&u.win, false),
        "Recientes" => library::list(u, 0),
        "Historial" => library::list(u, 1),
        "Recuperar" => library::list(u, 2),
        "Buscar y reemplazar" => search::show(u),
        "Guardar como" => files::save(u, true),
        "Exportar" => files::export(u),
        "Plantilla" => files::save_template(u),
        "Abrir plantilla" => gallery::open(u, "Abrir plantilla"),
        "Nueva diapositiva" => gallery::open(u, "Nueva diapositiva"),
        "Duplicar diapositiva" => u.add(None),
        "Sección" => {
            let s = u.deck.borrow().slides[u.index.get()].section.clone();
            prompt(u, key, &s, |u, v| u.change(|d, i| d.slides[i].section = v))
        }
        "Editar" => edit(u),
        "Pausar / reanudar" => {
            if let Some((j, o)) = selected(u)
                && o.kind == "media"
            {
                u.players.toggle(j, &o, &[&u.canvas])
            }
        }
        "Copiar" | "Cortar" | "Duplicar" => {
            let mut ids = u.sel.borrow().clone();
            ids.sort();
            let mut s = u.deck.borrow().slides[u.index.get()].clone();
            s.remap(&ids);
            if s.objects.is_empty() {
                return;
            }
            if key == "Duplicar" {
                paste_objects(u, &s.objects);
                return;
            }
            let text = s
                .objects
                .iter()
                .map(|o| o.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            let provider = gdk::ContentProvider::for_value(&text.to_value());
            let cb = gtk::prelude::WidgetExt::clipboard(&u.win);
            if cb.set_content(Some(&provider)).is_ok() {
                u.clip.replace(Some((provider, s.objects)));
                if key == "Cortar" {
                    arrange(u, "Eliminar")
                }
            }
        }
        "Pegar" => {
            let cb = gtk::prelude::WidgetExt::clipboard(&u.win);
            if let Some((owner, objects)) = u.clip.borrow().as_ref()
                && cb.content().as_ref() == Some(owner)
            {
                paste_objects(u, objects);
                return;
            }
            let weak = Rc::downgrade(u);
            if sheet::paste_selected(u, &cb) {
                return;
            }
            if pictures::paste(u, &cb) {
                return;
            }
            cb.read_text_async(gio::Cancellable::NONE, move |v| {
                if let Ok(Some(s)) = v
                    && !s.is_empty()
                    && let Some(u) = weak.upgrade()
                {
                    u.insert(Obj::text(&s, 120., 120., 600., 240., 32., false))
                }
            });
        }
        "Fuente" => font(u, false),
        "Fuente maestra" => font(u, true),
        "Tamaño" => {
            let s = selected(u).map_or(32., |v| v.1.size);
            size_dialog(u, s, |u, value| {
                u.objects(|o| {
                    o.size = value;
                    for r in &mut o.runs {
                        r.style.size = None
                    }
                })
            })
        }
        "Degradado" => gallery::gradients(u),
        "Color" | "Relleno" | "Borde" | "Fondo" | "Acento" => paint(u, key),
        "Paleta" => {
            let (w, col) = dialog(u, key);
            let mut colors = vec![];
            let grid = picker::grid();
            col.append(&grid);
            for (k, s) in u.deck.borrow().palette.iter().enumerate() {
                let b = gtk::ColorDialogButton::new(Some(
                    gtk::ColorDialog::builder().with_alpha(false).build(),
                ));
                b.set_rgba(&gdk::RGBA::parse(s).unwrap_or(gdk::RGBA::BLACK));
                let row = Row::new(Vertical, 6);
                b.set_height_request(60);
                row.append(&b);
                row.append(&label(
                    tr(["Fondo", "Texto", "Acento", "Color"][k]),
                    "heading",
                ));
                grid.attach(&row, k as i32 % 2, k as i32 / 2, 1, 1);
                colors.push(b)
            }
            apply(u, &w, &col, move |u| {
                u.change(|d, _| {
                    for (i, b) in colors.iter().enumerate() {
                        d.palette[i] = hex(b.rgba())
                    }
                })
            })
        }
        "Estilos" | "Gráfico" => gallery::samples(u, key),
        "Comprimir imágenes" => u.objects(|o| {
            if o.kind == "image"
                && let Some(p) = render::pix(&o.data)
            {
                let f = (1600. / p.width().max(p.height()) as f64).min(1.);
                if let Some(scaled) = p.scale_simple(
                    (p.width() as f64 * f).max(1.) as i32,
                    (p.height() as f64 * f).max(1.) as i32,
                    gtk::gdk_pixbuf::InterpType::Bilinear,
                ) && let Ok(b) = scaled.save_to_bufferv("png", &[])
                {
                    let v = glib::base64_encode(&b).to_string();
                    if v.len() < o.data.len() {
                        o.data = Arc::new(v)
                    }
                }
            }
        }),
        "Propiedades" => {
            if let Some((_, o)) = selected(u) {
                fields(
                    u,
                    key,
                    &[
                        ("Rotación", o.angle, -360., 360.),
                        ("Opacidad", o.opacity, 0., 1.),
                        ("Borde", o.stroke, 0., 30.),
                        ("Recorte", o.crop, 1., o.crop.max(5.)),
                        ("Interlineado", o.spacing, 0.5, 4.),
                        ("Párrafos", o.gap, 0., 64.),
                        ("Columnas", o.columns as f64, 1., 4.),
                    ],
                    |u, v| {
                        u.objects(|o| {
                            if !o.locked {
                                o.angle = v[0];
                            }
                            o.opacity = v[1];
                            o.stroke = v[2];
                            o.crop = v[3];
                            o.spacing = v[4];
                            o.gap = v[5];
                            o.columns = v[6] as usize
                        })
                    },
                )
            }
        }
        "Texto" => editor::start(u, None, None, None),
        "Forma" => shapes::open(u),
        "Imagen" | "Logo" | "Audio y vídeo" => files::media(u, key),
        "Mermaid" | "TeX" | "Pizarrón" => studio::launch(u, key, "", None),
        "Número" => u.insert(Obj::new("number", 1100., 610., 100., 65.)),
        "Tabla" => {
            let (w, b) = dialog(u, "Insertar tabla");
            let weak = Rc::downgrade(u);
            picker::table(&w, &b, move |text| {
                if let Some(u) = weak.upgrade() {
                    let mut o = Obj::new("table", 180., 180., 800., 320.);
                    o.size = 23.;
                    o.text = text;
                    u.insert(o)
                }
            })
        }
        "Celda" => edit(u),
        "+ Fila" | "− Fila" | "+ Columna" | "− Columna" => u.objects(|o| {
            if sheet::supported(o)
                && let Err(e) = sheet::resize(o, key)
            {
                u.error(&e)
            }
        }),
        "Temas" => gallery::open(u, "Temas"),
        "Patrón" => design::master(u),
        "Cambiar diseño" => gallery::open(u, "Cambiar diseño"),
        "Restablecer diseño" => {
            if u.deck.borrow().slides[u.index.get()].layout_id.is_none() {
                gallery::open(u, "Cambiar diseño");
                return;
            }
            u.sel.take();
            u.change(|d, i| {
                if let Some(n) = d.slides[i].layout_id {
                    d.relayout(i, n, true)
                }
            })
        }
        "Independiente" => u.change(Deck::toggle_local),
        "Clasificador" => sorter::open(u),
        "16∶9" | "16∶10" | "4∶3" => u.change(|d, _| {
            d.size(
                1280.,
                match key {
                    "16∶9" => 720.,
                    "16∶10" => 800.,
                    _ => 960.,
                },
            )
        }),
        "Personalizado" => fields(
            u,
            key,
            &[("Ancho", 1280., 320., 4096.), ("Alto", 720., 240., 4096.)],
            |u, v| u.change(|d, _| d.size(v[0], v[1])),
        ),
        "Pie de página" => {
            let s = u.deck.borrow().footer.clone();
            prompt(u, key, &s, |u, v| u.change(|d, _| d.footer = v))
        }
        "Numeración" => u.change(|d, _| d.numbers ^= true),
        "Ninguna" | "Desvanecer" | "Deslizar" | "Empujar" => u.change(|d, i| {
            d.slides[i].transition = ["Ninguna", "Desvanecer", "Deslizar", "Empujar"]
                .iter()
                .position(|k| *k == key)
                .unwrap()
        }),
        "Duración" => fields(u, key, &[("Segundos", 0.45, 0.05, 5.)], |u, v| {
            u.change(|d, i| d.slides[i].duration = v[0])
        }),
        "Aplicar a todas" => u.change(|d, i| {
            let (t, h) = (d.slides[i].transition, d.slides[i].duration);
            for s in &mut d.slides {
                s.transition = t;
                s.duration = h
            }
        }),
        "Orden" | "Panel de animación" => animation::panel(u, false),
        "Vista previa" => animation::panel(u, true),
        "Sin efecto"
        | "Aparecer"
        | "Fundido"
        | "Entrar"
        | "Salir"
        | "Énfasis"
        | "Al hacer clic"
        | "Con la anterior"
        | "Después de la anterior" => animation::quick(u, key),
        "Ensayar tiempos" => show::rehearse(u),
        "Pantallas" => show::choose(u),
        "Desde el principio" => show::start(u, 0, false),
        "Desde aquí" => show::start(u, u.index.get(), false),
        "Vista del presentador" => show::start(u, u.index.get(), true),
        "Ocultar" => u.change(|d, i| d.slides[i].hidden ^= true),
        "Comentario" => {
            let s = u.deck.borrow().slides[u.index.get()].comment.clone();
            string_editor(u, key, &s, |u, v| u.change(|d, i| d.slides[i].comment = v))
        }
        "Cuadrícula" | "Reglas" | "Guías" => {
            let b = match key {
                "Reglas" => &u.rulers,
                "Guías" => &u.snap,
                _ => &u.grid,
            };
            b.set(!b.get());
            u.canvas.queue_draw();
            u.status
                .set_text(&format!("{}  {}", tr(key), if b.get() { "✓" } else { "—" }))
        }
        "Claro" | "Oscuro" | "Sistema" => {
            scheme(key);
            if let Err(e) = atomic(&data().join("theme"), key.as_bytes()) {
                u.error(&e.to_string())
            }
        }
        "Eliminar" | "Al frente" | "Al fondo" | "Agrupar" | "Desagrupar" | "Conector" => {
            arrange(u, key)
        }
        _ => u.objects(|o| match key {
            "Negrita" => {
                o.bold ^= true;
                for r in &mut o.runs {
                    r.style.bold = None
                }
            }
            "Cursiva" => {
                o.italic ^= true;
                for r in &mut o.runs {
                    r.style.italic = None
                }
            }
            "Subrayado" => {
                o.underline ^= true;
                for r in &mut o.runs {
                    r.style.underline = None
                }
            }
            "Tachado" => o.strike ^= true,
            "Autoajuste" => o.fit ^= true,
            "Superíndice" => o.script = if o.script == 1 { 0 } else { 1 },
            "Subíndice" => o.script = if o.script == 2 { 0 } else { 2 },
            "Izquierda" => o.align = 0,
            "Centro" => o.align = 1,
            "Derecha" => o.align = 2,
            "Viñetas" => {
                o.list = if o.para(0).list == 1 { 0 } else { 1 };
                for p in &mut o.paras {
                    p.list = o.list
                }
            }
            "Lista numerada" => {
                o.list = if o.para(0).list == 2 { 0 } else { 2 };
                for p in &mut o.paras {
                    p.list = o.list
                }
            }

            "Punteado" => o.dashed ^= true,
            "Sombra" => o.shadow ^= true,
            "Recorte circular" => o.oval ^= true,
            "Sin relleno" => o.fill.clear(),
            _ => {}
        }),
    }
}
const TABS: &[(&str, &[&str])] = &[
    (
        "Inicio",
        &[
            "Nueva diapositiva",
            "|",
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
            "Resaltado",
            "Color",
            "Enlace",
            "|",
            "Izquierda",
            "Centro",
            "Derecha",
            "Viñetas",
            "Lista numerada",
            "|",
            "Forma",
            "Relleno",
            "Estilos",
            "Editar",
        ],
    ),
    (
        "Insertar",
        &[
            "Texto",
            "Imagen",
            "Forma",
            "Conector",
            "|",
            "Tabla",
            "Gráfico",
            "Mermaid",
            "Pizarrón",
            "TeX",
            "|",
            "Audio y vídeo",
            "Número",
        ],
    ),
    (
        "Formato",
        &[
            "Materiales y 3D",
            "Propiedades",
            "Relleno",
            "Sin relleno",
            "Degradado",
            "Borde",
            "Punteado",
            "Sombra",
            "Recortar",
            "Recorte circular",
            "Comprimir imágenes",
            "|",
            "Quitar resaltado",
            "Tachado",
            "Superíndice",
            "Subíndice",
            "Autoajuste",
        ],
    ),
    (
        "Organizar",
        &[
            "Capas",
            "Subir",
            "Bajar",
            "Al frente",
            "Al fondo",
            "Bloquear",
            "Agrupar",
            "Desagrupar",
            "|",
            "Alinear",
            "Distribuir H",
            "Distribuir V",
        ],
    ),
    (
        "Diseño",
        &[
            "Patrón",
            "Cambiar diseño",
            "Restablecer diseño",
            "Independiente",
            "|",
            "Temas",
            "Abrir plantilla",
            "Atajos de teclado",
            "Paleta",
            "Acento",
            "Fondo",
            "|",
            "16∶9",
            "16∶10",
            "4∶3",
            "Personalizado",
            "|",
            "Logo",
            "Pie de página",
            "Fuente maestra",
            "Numeración",
        ],
    ),
    (
        "Transiciones",
        &[
            "Ninguna",
            "Desvanecer",
            "Deslizar",
            "Empujar",
            "|",
            "Duración",
            "Aplicar a todas",
            "Desde aquí",
        ],
    ),
    (
        "Animaciones",
        &[
            "Panel de animación",
            "Vista previa",
            "|",
            "Sin efecto",
            "Aparecer",
            "Fundido",
            "Entrar",
            "Énfasis",
            "Salir",
            "|",
            "Al hacer clic",
            "Con la anterior",
            "Después de la anterior",
        ],
    ),
    (
        "Presentación",
        &[
            "Desde el principio",
            "Desde aquí",
            "Vista del presentador",
            "Pantallas",
            "|",
            "Pausar / reanudar",
            "Ensayar tiempos",
            "|",
            "Ocultar",
            "Sección",
            "Duplicar diapositiva",
        ],
    ),
    (
        "Revisar y vista",
        &[
            "Clasificador",
            "Comentario",
            "Reglas",
            "Cuadrícula",
            "Guías",
            "|",
            "Sistema",
            "Claro",
            "Oscuro",
        ],
    ),
    (
        "Tabla",
        &[
            "Editar",
            "Celda",
            "+ Fila",
            "− Fila",
            "+ Columna",
            "− Columna",
            "Borde",
            "Propiedades",
        ],
    ),
    (
        "Archivo",
        &[
            "Recientes",
            "Guardar como",
            "Historial",
            "Recuperar",
            "Buscar y reemplazar",
            "Exportar",
            "Plantilla",
            "Abrir plantilla",
            "Atajos de teclado",
        ],
    ),
];
fn action(u: &Rc<Ui>, key: &'static str) -> Button {
    let sym = match key {
        "Enlace" => "insert-link-symbolic",
        "Editar" => "document-edit-symbolic",

        "Negrita" => "format-text-bold-symbolic",
        "Cursiva" => "format-text-italic-symbolic",
        "Subrayado" => "format-text-underline-symbolic",
        "Copiar" => "edit-copy-symbolic",
        "Cortar" => "edit-cut-symbolic",
        "Pegar" => "edit-paste-symbolic",
        "Izquierda" => "format-justify-left-symbolic",
        "Centro" => "format-justify-center-symbolic",
        "Derecha" => "format-justify-right-symbolic",
        "Viñetas" => "view-list-bullet-symbolic",
        "Lista numerada" => "view-list-ordered-symbolic",
        _ => "",
    };
    let f = move |u: &Rc<Ui>| command(u, key);
    if !sym.is_empty() {
        let button = icon(u, sym, key, f);
        button.set_focus_on_click(false);
        format_bar::decorate(&button, key);
        u.editor.buttons.borrow_mut().push((key, button.clone()));
        return button;
    }
    let b = btn(u, key, f);
    if matches!(key, "Aumentar fuente" | "Reducir fuente" | "Tachado") {
        b.set_focus_on_click(false);
        b.update_property(&[gtk::accessible::Property::Label(tr(key))]);
        format_bar::decorate(&b, key);
    }
    if shortcuts::tip(key) != tr(key) {
        b.set_tooltip_text(Some(&shortcuts::tip(key)))
    }
    gallery::motion_tile(&b, key);
    if matches!(key, "Tamaño" | "Fuente") {
        b.set_tooltip_text(Some(tr(key)));
        b.set_width_request(if key == "Tamaño" { 78 } else { 96 });
        b.set_focus_on_click(false);
    }
    u.editor.buttons.borrow_mut().push((key, b.clone()));
    if key == "Nueva diapositiva" {
        b.set_label(&format!("＋  {}  ▾", tr(key)));
        b.add_css_class("heading")
    }
    b
}
// Pack whole buttons only, moving excess commands into a keyboard-accessible menu.
fn fit_actions(widths: &[i32], available: i32) -> usize {
    let mut used = 0;
    widths
        .iter()
        .take_while(|&&w| {
            used += w + 2;
            used <= available
        })
        .count()
}
fn arrange_ribbon(
    row: &Row,
    more: &gtk::MenuButton,
    items: &'static [&'static str],
    u: &Rc<Ui>,
    width: i32,
) {
    if width <= 0 {
        return;
    }
    let mut buttons = vec![];
    let mut child = row.first_child();
    while let Some(w) = child {
        child = w.next_sibling();
        buttons.push(w)
    }
    if buttons.len() != items.len() {
        return;
    }
    let widths: Vec<_> = buttons
        .iter()
        .map(|w| {
            // A hidden GTK button reports a zero requisition. Measure before hiding overflow.
            w.set_visible(true);
            w.measure(Horizontal, -1).1
        })
        .collect();
    let mut n = fit_actions(&widths, width - 24);
    if n < items.len() {
        n = fit_actions(&widths, width - 76);
        while n > 0 && items[n - 1] == "|" {
            n -= 1
        }
    }
    for (j, w) in buttons.iter().enumerate() {
        w.set_visible(j < n)
    }
    more.set_visible(n < items.len());
    if n == items.len() {
        more.set_popover(gtk::Popover::NONE);
        return;
    }
    let pop = gtk::Popover::new();
    pop.set_halign(gtk::Align::End);
    let list = Row::new(Vertical, 2);
    let mut first = true;
    for (&key, source) in items[n..].iter().zip(&buttons[n..]) {
        if key == "|" {
            if !first {
                list.append(&gtk::Separator::new(Horizontal))
            }
            continue;
        }
        first = false;
        let weak = pop.downgrade();
        let button = btn(u, key, move |u| {
            if let Some(pop) = weak.upgrade() {
                pop.popdown()
            }
            command(u, key)
        });
        if let Some(l) = button.child().and_downcast::<Label>() {
            l.set_xalign(0.)
        }
        source
            .bind_property("sensitive", &button, "sensitive")
            .sync_create()
            .build();
        helion_core::styles::menu_icon(&button, key);
        list.append(&button);
    }
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(380)
        .min_content_width(200)
        .child(&list)
        .build();
    pop.set_child(Some(&scroll));
    more.set_popover(Some(&pop));
}
pub fn ribbon(u: &Rc<Ui>, root: &Row) {
    let tabs = Row::new(Horizontal, 3);
    helion_core::styles::init();
    tabs.add_css_class("tabs");
    let tab_scroll = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .hexpand(true)
        .propagate_natural_height(true)
        .child(&tabs)
        .build();
    root.append(&helion_core::styles::arrows(&tab_scroll));
    let tools = Row::new(Horizontal, 2);
    tools.add_css_class("ribbon");
    let wrap = u.ribbon.clone();
    wrap.add_css_class("toolstrip");
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hexpand(true)
        .propagate_natural_height(true)
        .child(&tools)
        .build();
    let more = gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text(tr("Más opciones"))
        .valign(gtk::Align::Center)
        .margin_end(8)
        .visible(false)
        .build();
    more.add_css_class("flat");
    wrap.append(&scroll);
    wrap.append(&more);
    root.append(&wrap);
    let selected = Rc::new(Cell::new(TABS[0].1));
    let dirty = Rc::new(Cell::new(false));

    let reflow = {
        let u = Rc::downgrade(u);
        let row = tools.downgrade();
        let more = more.downgrade();
        let strip = wrap.downgrade();
        let selected = selected.clone();
        Rc::new(move || {
            if dirty.replace(true) {
                return;
            }
            let (u, row, more, strip, selected, dirty) = (
                u.clone(),
                row.clone(),
                more.clone(),
                strip.clone(),
                selected.clone(),
                dirty.clone(),
            );
            glib::idle_add_local_once(move || {
                dirty.set(false);
                if let (Some(u), Some(row), Some(more), Some(strip)) =
                    (u.upgrade(), row.upgrade(), more.upgrade(), strip.upgrade())
                {
                    arrange_ribbon(&row, &more, selected.get(), &u, strip.width())
                }
            });
        })
    };
    let f = reflow.clone();
    scroll.hadjustment().connect_page_size_notify(move |_| f());
    let mut group = None;
    for &(name, items) in TABS {
        let t = gtk::ToggleButton::with_label(tr(name));
        t.add_css_class("flat");
        t.set_group(group.as_ref());
        group.get_or_insert_with(|| t.clone());
        tabs.append(&t);
        let row = tools.clone();
        let weak = Rc::downgrade(u);
        let selected = selected.clone();
        let reflow = reflow.clone();
        t.connect_toggled(move |b| {
            if b.is_active()
                && let Some(u) = weak.upgrade()
            {
                selected.set(items);
                u.editor.buttons.borrow_mut().clear();
                while let Some(c) = row.first_child() {
                    row.remove(&c)
                }
                for &key in items {
                    if key == "|" {
                        row.append(&gtk::Separator::new(Vertical))
                    } else if matches!(key, "Color" | "Resaltado" | "Relleno") {
                        row.append(&format_bar::split(&u, key))
                    } else {
                        let b = action(&u, key);
                        helion_core::styles::named(&b, key, tr(key));
                        let on_style = reflow.clone();
                        b.connect_notify_local(Some("child"), move |_, _| on_style());
                        row.append(&b)
                    }
                }
                editor::sync(&u);
                reflow();
            }
        });
        if name == "Inicio" {
            t.set_active(true)
        }
    }
}
#[test]
fn ribbon_wraps_at_button_boundaries() {
    assert_eq!(fit_actions(&[60, 60, 50], 123), 1);
    assert_eq!(fit_actions(&[60, 60, 50], 124), 2);
    assert_eq!(fit_actions(&[60], 12), 0)
}
pub fn scheme(key: &str) {
    adw::StyleManager::default().set_color_scheme(match key {
        "Claro" => adw::ColorScheme::ForceLight,
        "Oscuro" => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    })
}

fn paste_objects(u: &Rc<Ui>, items: &[Obj]) {
    u.change(|d, i| {
        let objects = &mut d.slides[i].objects;
        let start = objects.len();
        append_copy(objects, items);
        u.sel.replace((start..objects.len()).collect());
    })
}
fn append_copy(objects: &mut Vec<Obj>, items: &[Obj]) {
    let start = objects.len();
    let mut groups = std::collections::HashMap::new();
    let mut next = 1;
    for mut o in items.iter().cloned() {
        o.slot.clear();
        o.x += 20.;
        o.y += 20.;
        if o.group != 0 {
            o.group = *groups.entry(o.group).or_insert_with(|| {
                while objects.iter().any(|o| o.group == next) {
                    next += 1
                }
                next
            });
        }
        o.connector = o.connector.map(|(a, b)| (a + start, b + start));
        objects.push(o)
    }
}
#[test]
fn copied_groups_are_independent() {
    let mut objs: Vec<_> = [1, 1, 3, 3, 0]
        .into_iter()
        .map(|group| Obj {
            group,
            ..Obj::default()
        })
        .collect();
    objs[4].connector = Some((0, 2));
    let items = objs.clone();
    append_copy(&mut objs, &items);
    assert_eq!(objs[9].connector, Some((5, 7)));
    assert_eq!(objs[5].group, objs[6].group);
    assert_eq!(objs[7].group, objs[8].group);
    assert_ne!(objs[5].group, objs[7].group);
    assert!(![0, 1, 3].contains(&objs[5].group));
}
