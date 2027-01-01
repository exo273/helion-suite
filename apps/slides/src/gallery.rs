use super::*;
pub fn thumb(d: Rc<Deck>, i: usize, width: i32) -> DrawingArea {
    let a = DrawingArea::builder()
        .content_width(width)
        .content_height(width * 9 / 16)
        .build();
    a.set_draw_func(move |_, c, w, h| {
        canvas::fit(c, &d, w, h, 1.);
        render::scene(c, &d, i, None)
    });
    a
}
fn variant(d: &mut Deck, k: u32) {
    match k {
        1 => d.palette.swap(2, 3),
        2 => d.palette.swap(0, 1),
        _ => {}
    }
}
pub fn open(u: &Rc<Ui>, key: &'static str) {
    let i = u.index.get();
    let mut d = u.deck.borrow().style_only();
    let mut index = i;
    if key == "Temas" && u.deck.borrow().slides[i].local.is_some() {
        index = u
            .deck
            .borrow()
            .slides
            .iter()
            .position(|s| s.local.is_none())
            .unwrap_or(i);
    }
    d.slides.push(u.deck.borrow().slides[index].clone());
    if key == "Nueva diapositiva" {
        index += 1
    }
    let mut items = vec![];
    let mut selected = 0;
    match key {
        "Temas" => {
            d.slides[0].local = None;
            for (j, (name, p)) in THEMES.iter().enumerate() {
                let mut t = d.clone();
                t.palette = p.map(String::from);
                if t.palette == d.palette {
                    selected = j
                }
                items.push((name.to_string(), Rc::new(t)))
            }
        }
        "Abrir plantilla" => {
            for (j, layouts) in [(0, [0, 1, 2, 6]), (1, [0, 3, 7, 4]), (5, [0, 7, 2, 6])] {
                let (name, p) = THEMES[j];
                let t = Deck {
                    palette: p.map(String::from),
                    slides: layouts.map(Slide::layout).to_vec(),
                    ..Default::default()
                };
                items.push((name.into(), Rc::new(t)))
            }
            for (i, name) in collections::NAMES.iter().enumerate() {
                items.push((tr(name).to_string(), Rc::new(collections::deck(i))))
            }
            let mut paths = fs::read_dir(data().join("templates"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|v| v == "mslide"))
                .collect::<Vec<_>>();
            paths.sort();
            for p in paths {
                match office::read(&p) {
                    Ok(t) => items.push((
                        p.file_stem().unwrap_or_default().to_string_lossy().into(),
                        Rc::new(t),
                    )),
                    Err(e) => u.error(&e),
                }
            }
        }
        _ => {
            if key == "Cambiar diseño" {
                selected = d.slides[0].layout_id.unwrap_or(1)
            }
            for (j, name) in LAYOUTS.iter().enumerate() {
                let mut t = d.clone();
                if key == "Cambiar diseño" {
                    t.relayout(0, j, false)
                } else {
                    t.slides[0] = t.layout(j)
                }
                items.push((tr(name).to_owned(), Rc::new(t)))
            }
        }
    }
    let (w, col) = tools::dialog(u, key);
    w.set_default_size(940, 600);
    let body = Row::new(Horizontal, 18);
    let grid = gtk::Grid::builder()
        .column_spacing(6)
        .row_spacing(6)
        .build();
    let left = scroll(&grid);
    left.set_width_request(402);
    body.append(&left);
    let right = Row::new(Vertical, 10);
    right.set_hexpand(true);
    body.append(&right);
    col.append(&body);
    let title = label("", "title-3");
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    right.append(&title);
    let area = DrawingArea::builder().vexpand(true).build();
    right.append(&area);
    let bar = Row::new(Horizontal, 6);
    right.append(&bar);
    let variants = gtk::DropDown::from_strings(&[tr("Original"), tr("Acento"), tr("Invertir")]);
    let items = Rc::new(items);
    let current = Rc::new(Cell::new(selected));
    let page = Rc::new(Cell::new(0usize));
    if matches!(key, "Temas" | "Abrir plantilla") {
        let names = ["Original", "Acento", "Invertir"];
        let menu = picker::menu(&variants, &names, 3, |b, i| {
            let current = current.clone();
            let items = items.clone();
            picker::card(b, names[i], false, move |c, w, _| {
                let mut d = items[current.get()].1.style_only();
                variant(&mut d, i as u32);
                for (k, s) in d.palette.iter().enumerate() {
                    let color = gdk::RGBA::parse(s).unwrap_or(gdk::RGBA::BLACK);
                    c.set_source_rgb(
                        color.red() as f64,
                        color.green() as f64,
                        color.blue() as f64,
                    );
                    c.rectangle(w / 2. - 38. + 19. * k as f64, 7., 19., 40.);
                    let _ = c.fill();
                }
            });
        });
        bar.append(&menu);
    }
    let count = label("", "dim-label");
    count.set_hexpand(true);
    let update = Rc::new({
        let items = items.clone();
        let current = current.clone();
        let page = page.clone();
        let area = area.clone();
        let count = count.clone();
        move || {
            let (name, t) = &items[current.get()];
            title.set_text(name);
            count.set_text(&format!("{} / {}", page.get() + 1, t.slides.len()));
            area.queue_draw()
        }
    });
    if key == "Abrir plantilla" {
        bar.append(&count);
        for (sym, step) in [("go-previous-symbolic", -1isize), ("go-next-symbolic", 1)] {
            let items = items.clone();
            let current = current.clone();
            let page = page.clone();
            let update = update.clone();
            bar.append(&icon(u, sym, key, move |_| {
                let len = items[current.get()].1.slides.len();
                page.set((page.get() as isize + step).rem_euclid(len as isize) as usize);
                update()
            }))
        }
    }
    {
        let items = items.clone();
        let current = current.clone();
        let variants = variants.downgrade();
        let page = page.clone();
        area.set_draw_func(move |_, c, w, h| {
            let t = &items[current.get()].1;
            let mut d = t.style_only();
            d.slides.push(t.slides[page.get()].clone());
            variant(&mut d, variants.upgrade().map_or(0, |v| v.selected()));
            canvas::fit(c, &d, w, h, 2.);
            render::numbered_scene(
                c,
                &d,
                0,
                if key == "Abrir plantilla" {
                    page.get()
                } else {
                    index
                },
                None,
            )
        });
    }
    variants.connect_selected_notify(move |_| area.queue_draw());
    let mut first = None;
    for (j, (name, t)) in items.iter().enumerate() {
        let b = gtk::ToggleButton::new();
        b.set_group(first.as_ref());
        if j == 0 {
            first = Some(b.clone())
        }
        let cell = Row::new(Vertical, 6);
        cell.append(&thumb(t.clone(), 0, 158));
        let l = label(name, "heading");
        l.set_max_width_chars(18);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        cell.append(&l);
        b.set_child(Some(&cell));
        b.set_tooltip_text(Some(name));
        let current = current.clone();
        let update = update.clone();
        let page = page.clone();
        b.connect_toggled(move |b| {
            if b.is_active() {
                current.set(j);
                page.set(0);
                update()
            }
        });
        b.set_active(j == selected);
        grid.attach(&b, j as i32 % 2, j as i32 / 2, 1, 1)
    }
    update();
    tools::apply(u, &w, &col, move |u| {
        let n = current.get();
        let mut t = items[n].1.as_ref().clone();
        variant(&mut t, variants.selected());
        match key {
            "Temas" => u.change(|d, _| d.palette = t.palette),
            "Abrir plantilla" => files::use_template(u, t),
            "Cambiar diseño" => {
                u.sel.take();
                u.change(|d, i| d.relayout(i, n, false))
            }
            _ => u.add(Some(n)),
        }
    })
}

fn chart_sample(n: usize) -> Obj {
    let mut o = Obj::new(
        ["column", "bar", "plot", "pie", "column", "pie"][n],
        0.,
        0.,
        720.,
        360.,
    );
    o.size = 20.;
    o.sheet.axes = true;
    o.sheet.legend = true;
    o.text = "A\t25\nB\t50\nC\t40\nD\t70".into();
    if n >= 4 {
        o.surface = surface::Finish {
            material: surface::Material::Frosted,
            rounding: Some(16),
            depth: 72,
            angle: 77,
            shade: true,
            palette: 1,
            ring: n == 5,
            ..Default::default()
        };
        o.sheet.axes = false;
        o.sheet.legend = false;
        o.text = "Q1\t34\nQ2\t52\nQ3\t78\nQ4\t95".into();
    }
    o
}
fn apply_style(o: &mut Obj, k: usize) {
    o.size = [60., 42., 30., 32., 32.][k];
    o.bold = k == 0 || k == 3;
    o.shadow = k == 4;
    o.ink = if k == 3 { "paper" } else { "ink" }.into();
    o.fill = if k == 3 { "accent" } else { "" }.into();
}
pub fn samples(u: &Rc<Ui>, key: &str) {
    let chart = key == "Gráfico";
    let names: &[&str] = if chart {
        &[
            "Columnas",
            "Barras",
            "Líneas",
            "Circular",
            "Columnas 3D",
            "Anillo 3D",
        ]
    } else {
        &["Título", "Subtítulo", "Texto", "Acento", "Sombra"]
    };
    let (win, col) = tools::dialog(u, key);
    win.set_default_width(if chart { 476 } else { 512 });
    let d = u.deck.borrow();
    let style = Rc::new(
        d.local_style(u.index.get())
            .unwrap_or_else(|| d.style_only()),
    );
    drop(d);
    let grid = gtk::Grid::builder()
        .column_spacing(10)
        .row_spacing(10)
        .column_homogeneous(true)
        .build();
    col.append(&grid);
    let cols = if chart { 2 } else { 3 };
    for (i, name) in names.iter().enumerate() {
        let weak = win.downgrade();
        let b = btn(u, name, move |u| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            if chart {
                let mut o = chart_sample(i);
                let d = u.deck.borrow();
                let scale = (d.w / 1280.).min(d.h / 720.);
                o.w *= scale;
                o.h *= scale;
                o.size *= scale;
                o.x = (d.w - o.w) / 2.;
                o.y = (d.h - o.h) / 2.;
                drop(d);
                u.insert(o);
                tools::edit(u)
            } else {
                u.objects(|o| apply_style(o, i))
            }
        });
        b.update_property(&[gtk::accessible::Property::Label(tr(name))]);
        b.add_css_class("sample-tile");
        let tile = Row::new(Vertical, 6);
        let a = DrawingArea::builder()
            .content_width(if chart { 160 } else { 110 })
            .content_height(if chart { 108 } else { 74 })
            .build();
        let d = style.clone();
        let mut sample = if chart {
            chart_sample(i)
        } else {
            let mut o = Obj::text("Aa", 0., 0., 160., 90., 30., false);
            apply_style(&mut o, i);
            o.align = 1;
            o
        };
        if !chart {
            sample.h = sample.size * 1.4;
        }
        a.set_draw_func(move |_, c, w, h| {
            let (w, h) = (w as f64, h as f64);
            shapes::path(c, "roundRect", w, h);
            render::color(c, d.color("paper"));
            c.fill().unwrap();
            let scale = if chart {
                ((w - 10.) / sample.w).min((h - 8.) / sample.h)
            } else {
                (w / 205.).min(h / 102.)
            };
            c.translate((w - scale * sample.w) / 2., (h - scale * sample.h) / 2.);
            c.scale(scale, scale);
            render::draw(c, &d, &sample, 0);
        });
        tile.append(&a);
        tile.append(&Label::new(Some(tr(name))));
        b.set_child(Some(&tile));
        grid.attach(&b, i as i32 % cols, i as i32 / cols, 1, 1);
    }
    win.present()
}

// Keep commands in place while illustrating the effect on hover.
pub fn motion_tile(b: &Button, key: &'static str) {
    let slides = matches!(key, "Ninguna" | "Desvanecer" | "Deslizar" | "Empujar");
    if !slides
        && !matches!(
            key,
            "Sin efecto" | "Aparecer" | "Fundido" | "Entrar" | "Énfasis" | "Salir"
        )
    {
        return;
    }
    let a = DrawingArea::builder()
        .content_width(60)
        .content_height(30)
        .build();
    let t = Rc::new(Cell::new(0.55f64));
    let p = t.clone();
    a.set_draw_func(move |_, c, w, _| {
        let t = p.get();
        c.translate((w as f64 - 46.) / 2., 2.);
        shapes::path(c, "roundRect", 46., 26.);
        c.clip();
        c.set_source_rgb(0.19, 0.2, 0.31);
        c.paint().unwrap();
        if slides {
            let old = if key == "Empujar" { -46. * t } else { 0. };
            c.set_source_rgb(0.98, 0.72, 0.39);
            c.arc(old + 13., 13., 7., 0., std::f64::consts::TAU);
            c.fill().unwrap();
            if key != "Ninguna" {
                c.translate(
                    if key == "Desvanecer" {
                        0.
                    } else {
                        46. * (1. - t)
                    },
                    0.,
                );
                c.set_source_rgba(0.89, 0.32, 0.21, if key == "Desvanecer" { t } else { 1. });
                c.rectangle(0., 0., 46., 26.);
                c.fill().unwrap();
                c.set_source_rgba(1., 1., 1., if key == "Desvanecer" { t } else { 1. });
                c.rectangle(9., 7., 12., 12.);
                c.fill().unwrap()
            }
        } else {
            let alpha = match key {
                "Aparecer" => {
                    if t < 0.45 {
                        0.
                    } else {
                        1.
                    }
                }
                "Fundido" => t,
                "Salir" => 1. - t,
                _ => 1.,
            };
            let x = match key {
                "Entrar" => -8. + 31. * t,
                "Salir" => 23. + 21. * t,
                _ => 23.,
            };
            let r = if key == "Énfasis" {
                6. + 5. * (t * std::f64::consts::PI).sin()
            } else {
                7.
            };
            c.set_source_rgba(1., 0.69, 0.34, alpha);
            c.arc(x, 13., r, 0., std::f64::consts::TAU);
            c.fill().unwrap();
        }
    });
    if !matches!(key, "Ninguna" | "Sin efecto") {
        let motion = gtk::EventControllerMotion::new();
        let weak = a.downgrade();
        let run = Rc::new(Cell::new(0u64));
        let generation = run.clone();
        let p = t.clone();
        motion.connect_enter(move |_, _, _| {
            let Some(a) = weak.upgrade() else { return };
            let start = std::time::Instant::now();
            let p = t.clone();
            let run = generation.clone();
            let n = run.get() + 1;
            run.set(n);
            a.add_tick_callback(move |a, _| {
                if run.get() != n {
                    return glib::ControlFlow::Break;
                }
                let time = start.elapsed().as_secs_f64() / 0.8;
                p.set(time.min(1.));
                a.queue_draw();
                if time >= 1. {
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        });
        let weak = a.downgrade();
        motion.connect_leave(move |_| {
            run.set(run.get() + 1);
            p.set(0.55);
            if let Some(a) = weak.upgrade() {
                a.queue_draw()
            }
        });
        b.add_controller(motion);
    }
    illustrate(b, key, &a);
}
pub fn illustrate(b: &Button, name: &str, a: &DrawingArea) {
    let col = Row::new(Vertical, 2);
    col.append(a);
    let l = Label::new(Some(tr(name)));
    l.add_css_class("caption");
    col.append(&l);
    b.set_child(Some(&col));
    b.update_property(&[gtk::accessible::Property::Label(tr(name))])
}
pub fn alignment(b: &Button, name: &str, axis: usize, mode: Option<usize>) {
    let a = DrawingArea::builder()
        .content_width(66)
        .content_height(48)
        .build();
    a.set_draw_func(move |_, c, w, _| {
        c.translate(w as f64 / 2. - 21., 3.);
        if axis == 1 {
            c.transform(cairo::Matrix::new(0., 1., 1., 0., 0., 0.))
        }
        if let Some(m) = mode {
            let x = 2. + 19. * m as f64;
            c.set_source_rgb(0.94, 0.36, 0.24);
            c.rectangle(x - 1., 0., 2., 42.);
            c.fill().unwrap();
            for (i, width) in [25., 15., 32.].iter().enumerate() {
                c.set_source_rgb(0.38, 0.54, 0.82);
                c.rectangle(x - *width * m as f64 / 2., 4. + 13. * i as f64, *width, 8.);
                c.fill().unwrap();
            }
        } else {
            for i in 0..3 {
                c.set_source_rgb(0.38, 0.54, 0.82);
                c.rectangle(i as f64 * 17., 7., 8., 28.);
                c.fill().unwrap()
            }
        }
    });
    illustrate(b, name, &a)
}

#[test]
fn materials_and_editable_charts() {
    let temp = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    let dir = std::env::var_os("SLIDES_FINISH_TEST")
        .map(PathBuf::from)
        .unwrap_or_else(|| temp.clone());
    fs::create_dir_all(&dir).unwrap();
    let mut d = Deck::default();
    let mut title = Obj::text("Evolución trimestral", 78., 68., 1050., 80., 46., true);
    title.ink = "ink".into();
    let mut col = chart_sample(4);
    col.x = 68.;
    col.y = 206.;
    col.w = 560.;
    col.h = 338.;
    col.sheet.unit = "%".into();
    let mut ring = chart_sample(5);
    ring.x = 702.;
    ring.y = 208.;
    ring.w = 524.;
    ring.h = 328.;
    ring.sheet.unit = "%".into();
    ring.text = "Q1\t15\nQ2\t22\nQ3\t28\nQ4\t35".into();
    d.slides[0].objects = vec![title, col, ring];
    let mut swatches = Slide::default();
    for (name, x) in [
        ("Cumplimiento de metas", 78.),
        ("Participación en las ventas", 698.),
    ] {
        swatches
            .objects
            .push(Obj::text(name, x, 148., 500., 47., 24., false));
    }
    use surface::Material::*;
    for (i, mat) in [Flat, Matte, Glass, Metal, Pearl, Gloss]
        .into_iter()
        .enumerate()
    {
        let mut o = Obj::new("roundRect", 90. + i as f64 * 191., 592., 134., 73.);
        o.fill = "accent".into();
        o.surface = surface::Finish {
            material: mat,
            depth: 55,
            shade: true,
            ..Default::default()
        };
        swatches.objects.push(o);
    }
    d.slides[0].objects.extend(swatches.objects);
    let path = dir.join("Materiales.mslide");
    atomic(&path, &files::native(&d).unwrap()).unwrap();
    assert_eq!(office::read(&path).unwrap(), d);
    files::image(&d, 0, &dir.join("Materiales.png"), "png").unwrap();
    files::pdf(&d, &dir.join("Materiales.pdf"), 0).unwrap();
    for od in [false, true] {
        let p = dir.join(if od {
            "Materiales.odp"
        } else {
            "Materiales.pptx"
        });
        office::write(&d, &p, od).unwrap();
        let a = office::read(&p).unwrap();
        let o = &a.slides[0].objects[2];
        assert_eq!(o.kind, "pie");
        assert!(o.surface.ring);
        assert_eq!(sheet::chart(o).unwrap().values[3][0], 35.);
    }
    if dir == temp {
        fs::remove_dir_all(temp).unwrap()
    }
}

pub fn gradients(u: &Rc<Ui>) {
    let (win, col) = tools::dialog(u, "Degradado");
    let grid = gtk::Grid::builder()
        .column_spacing(6)
        .row_spacing(6)
        .column_homogeneous(true)
        .build();
    col.append(&grid);
    let d = u.deck.borrow();
    let style = d
        .local_style(u.index.get())
        .unwrap_or_else(|| d.style_only());
    drop(d);
    for (i, (x, y)) in [
        ("accent", "gold"),
        ("accent", "paper"),
        ("accent", "ink"),
        ("#6552d9", "#fa89ae"),
        ("#024f88", "#62ead5"),
        ("#ff7b47", "#ffd278"),
        ("#14223c", "#8063ed"),
        ("#197564", "#bae48a"),
        ("#353349", "#e9dcdf"),
    ]
    .into_iter()
    .enumerate()
    {
        let a = DrawingArea::builder()
            .content_width(100)
            .content_height(55)
            .build();
        let start = render::rgb(style.color(x));
        let end = render::rgb(style.color(y));
        a.set_draw_func(move |_, c, w, h| {
            let (w, h) = (w as f64, h as f64);
            let g = cairo::LinearGradient::new(0., 0., w, h);
            for (k, (r, b, z)) in [(0., start), (1., end)] {
                g.add_color_stop_rgb(k, r, b, z)
            }
            c.set_source(&g).unwrap();
            shapes::path(c, "roundRect", w, h);
            c.fill().unwrap()
        });
        let weak = win.downgrade();
        let b = btn(u, "Degradado", move |u| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            u.objects(|o| {
                if !o.locked {
                    o.fill = x.into();
                    o.gradient = y.into();
                    o.surface = surface::Finish {
                        rounding: o.surface.rounding,
                        transparency: o.surface.transparency,
                        ..Default::default()
                    }
                }
            });
        });
        let name = format!("{} → {}", style.color(x), style.color(y));
        b.set_tooltip_text(Some(&name));
        b.update_property(&[gtk::accessible::Property::Label(&name)]);
        b.set_child(Some(&a));
        b.add_css_class("sample-tile");
        grid.attach(&b, i as i32 % 3, i as i32 / 3, 1, 1);
    }
    let weak = win.downgrade();
    let custom = btn(u, "Personalizado", move |u| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
        tools::paint(u, "Degradado")
    });
    col.append(&custom);
    win.present();
}

pub fn export_icon(c: &gtk::cairo::Context, w: f64, h: f64, i: usize) {
    let rect = |x: f64, y: f64, width: f64, height: f64| {
        c.rectangle(x, y, width, height);
        let _ = c.fill();
    };
    c.translate(w / 2., h / 2.);
    if (3..=6).contains(&i) {
        c.set_source_rgb(0.99, 0.98, 0.95);
        rect(-19., -27., 38., 54.);
        let n = [1, 2, 4, 6][i - 3];
        let step = 48. / n as f64;
        for j in 0..n {
            let y = -24. + step * j as f64;
            c.set_source_rgb(0.91, 0.35, 0.22);
            if n == 1 {
                rect(-16., y, 32., 18.)
            } else {
                rect(-16., y, 17., (step - 2.).min(12.))
            }
            c.set_source_rgb(0.56, 0.54, 0.52);
            for k in 0..if n == 1 { 5 } else { 2 } {
                if n == 1 {
                    rect(-16., y + 23. + k as f64 * 5., 30., 1.)
                } else {
                    rect(4., y + 1. + k as f64 * 3., 12., 1.)
                }
            }
        }
    } else {
        let (r, g, b) = match i {
            0 => (0.84, 0.27, 0.12),
            1 | 12 => (0.98, 0.59, 0.1),
            2 => (0.9, 0.19, 0.24),
            7 => (0.20, 0.55, 0.87),
            8 => (0.18, 0.65, 0.51),
            _ => (0.56, 0.43, 0.88),
        };
        c.set_source_rgb(r, g, b);
        rect(-37., -21., 74., 42.);
        c.set_source_rgb(1., 1., 1.);
        if i < 3 || i == 12 {
            rect(-30., -10., 30., 4.);
            rect(-30., -1., 24., 2.);
            rect(-30., 5., 20., 2.);
            c.arc(18., 0., 11., 0., std::f64::consts::TAU);
            let _ = c.fill();
        } else {
            c.arc(18., -9., 5., 0., std::f64::consts::TAU);
            let _ = c.fill();
            c.move_to(-32., 16.);
            c.line_to(-12., -10.);
            c.line_to(4., 9.);
            c.line_to(13., 0.);
            c.line_to(30., 16.);
            let _ = c.fill();
        }
    }
}
