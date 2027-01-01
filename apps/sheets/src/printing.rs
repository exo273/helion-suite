use super::*;
use records::Block;
const NAME: &str = "_xlnm.Print_Area";
fn defined(m: &Book, s: u32) -> Option<String> {
    m.get_defined_name_list()
        .into_iter()
        .find(|(name, i, _)| *i == Some(s) && name.eq_ignore_ascii_case(NAME))
        .map(|x| x.2)
}
fn parse_area(t: &str, s: u32) -> Option<Area> {
    if t.matches('!').count() > 1 {
        return None;
    }
    let t = t.rsplit('!').next()?.replace('$', "");
    let (a, b) = t.split_once(':').unwrap_or((&t, &t));
    let (r, c) = parse(a)?;
    let (x, y) = parse(b)?;
    (x >= r && y >= c).then(|| area(s, r, c, x - r + 1, y - c + 1))
}
fn set_area(m: &mut Book, a: &Area, clear: bool) -> Res<()> {
    let s = a.sheet;
    let scope = Some(s);
    if clear {
        return m.delete_defined_name(NAME, scope);
    }
    let name = m.get_model().workbook.worksheets[s as usize]
        .name
        .replace(char::from(39), "''");
    let range = format!(
        "'{name}'!${}${}:${}${}",
        col(a.column),
        a.row,
        col(a.column + a.width - 1),
        a.row + a.height - 1
    );
    if defined(m, s).is_some() {
        m.update_defined_name(NAME, scope, NAME, scope, &range)
    } else {
        m.new_defined_name(NAME, scope, &range)
    }
}

#[test]
fn print_range() {
    let mut m = overview().unwrap();
    let a = area(0, 2, 1, 8, 5);
    set_area(&mut m, &a, false).unwrap();
    let mut m = decode(&encode(&m).unwrap()).unwrap();
    let t = defined(&m, 0).unwrap();
    eprintln!("área {t}");
    assert_eq!(Block::from(&parse_area(&t, 0).unwrap()), Block::from(&a));
    set_area(&mut m, &area(0, 1, 1, 2, 2), false).unwrap();
    set_area(&mut m, &a, true).unwrap();
    assert!(defined(&m, 0).is_none());
}

use grid::Axis;
use gtk::cairo::Context;
const MM: f64 = 72. / 25.4;
const PAPER: [(&str, f64, f64); 6] = [
    ("A4", 210., 297.),
    ("Carta", 215.9, 279.4),
    ("Legal", 215.9, 355.6),
    ("Oficio", 215.9, 330.2),
    ("A3", 297., 420.),
    ("A5", 148., 210.),
];
#[derive(Default, Clone, Copy)]
struct Options {
    paper: usize,
    landscape: bool,
    margin: f64,
    fit: u32,
    lines: bool,
    repeat: bool,
    numbers: bool,
    charts: bool,
}
struct Band {
    origin: f64,
    len: f64,
    cells: Axis,
}
fn bands(cells: Axis, total: f64, limit: f64) -> Vec<Band> {
    let mut out = vec![];
    let mut origin = 0.;
    let mut current = vec![];
    for (i, start, size) in cells {
        if start + size - origin > limit + 0.0001 && !current.is_empty() {
            out.push(Band {
                origin,
                len: start - origin,
                cells: std::mem::take(&mut current),
            });
            origin = start;
        }
        current.push((i, start - origin, size));
    }
    while total - origin > limit + 0.0001 {
        out.push(Band {
            origin,
            len: limit,
            cells: std::mem::take(&mut current),
        });
        origin += limit;
    }
    if total > origin {
        out.push(Band {
            origin,
            len: total - origin,
            cells: current,
        });
    }
    out
}
fn dimensions(from: i32, to: i32, dim: impl Fn(i32) -> f64) -> (Axis, f64) {
    let mut cells = vec![];
    let mut pos = 0.;
    for i in from..=to {
        let size = dim(i).round();
        if size > 0. && size.is_finite() {
            cells.push((i, pos, size));
            pos += size;
        }
    }
    (cells, pos)
}
fn offset(axis: &Axis, n: i32) -> Option<f64> {
    axis.get(axis.partition_point(|x| x.0 < n)).map(|x| x.1)
}
struct Plan {
    opt: Options,
    w: f64,
    h: f64,
    k: f64,
    x: Vec<Band>,
    y: Vec<Band>,
    header: Option<(i32, f64, f64)>,
    objects: Vec<(usize, f64, f64)>,
    shapes: Vec<(usize, [f64; 4])>,
}
impl Plan {
    fn new(m: &Book, a: &Area, auto: bool, opt: Options) -> Res<Self> {
        let s = a.sheet;
        let mut b = Block::from(a);
        let charts = m
            .settings(s)
            .filter(|_| opt.charts)
            .map(|d| d.charts.as_slice())
            .unwrap_or_default();
        let anchored = m
            .settings(s)
            .map(|v| v.odf_shapes.as_slice())
            .unwrap_or_default();
        if auto {
            for shape in anchored {
                b.right = b.right.max(shape.cells.right);
                b.bottom = b.bottom.max(shape.cells.bottom);
            }
            for ch in charts {
                b.right = b.right.max(ch.anchor.1);
                b.bottom = b.bottom.max(ch.anchor.0);
            }
        }
        if i64::from(b.bottom - b.top + 1) * i64::from(b.right - b.left + 1) > 2_000_000 {
            return Err("Elige un área de hasta dos millones de celdas.".into());
        }
        let (cols, mut width) =
            dimensions(b.left, b.right, |i| m.get_column_width(s, i).unwrap_or(90.));
        let (mut rows, mut height) = dimensions(b.top, b.bottom, |i| {
            if m.hidden.contains(&i) {
                0.
            } else {
                m.get_row_height(s, i).unwrap_or(25.)
            }
        });
        if rows.is_empty() || cols.is_empty() {
            return Err("No hay celdas visibles.".into());
        }
        let shapes = anchored
            .iter()
            .enumerate()
            .filter_map(|(i, shape)| {
                let a = shape.cells;
                if !b.contains(a.top, a.left) {
                    return None;
                }
                Some((
                    i,
                    [
                        offset(&cols, a.left)?,
                        offset(&rows, a.top)?,
                        offset(&cols, a.right).unwrap_or(width),
                        offset(&rows, a.bottom).unwrap_or(height),
                    ],
                ))
            })
            .collect();
        let mut objects = vec![];
        for (i, ch) in charts.iter().enumerate() {
            let (r, c) = ch.anchor;
            if b.contains(r, c)
                && let (Some(x), Some(y)) = (offset(&cols, c), offset(&rows, r))
            {
                objects.push((i, x + 6., y + 6.));
                if auto {
                    width = width.max(x + charts::W + 12.);
                    height = height.max(y + charts::H + 12.);
                }
            }
        }
        let (_, mut w, mut h) = PAPER[opt.paper];
        if opt.landscape {
            std::mem::swap(&mut w, &mut h);
        }
        w *= MM;
        h *= MM;
        let pw = w - 2. * opt.margin;
        let ph = h - 2. * opt.margin - if opt.numbers { 18. } else { 0. };
        let header = (opt.repeat && rows.len() > 1).then(|| rows.remove(0));
        let head = header.map_or(0., |x| x.2);
        for row in &mut rows {
            row.1 -= head;
        }
        let max_size = |v: &Axis| v.iter().map(|t| t.2).fold(1., f64::max);
        let mut k = 0.75_f64
            .min(pw / max_size(&cols))
            .min(ph / (head + max_size(&rows)));
        if opt.fit != 1 {
            k = k.min(pw / width)
        }
        if opt.fit == 2 {
            k = k.min(ph / height)
        }
        if !k.is_finite()
            || k <= 0.
            || pw / k < 1.
            || ph / k - head < 1.
            || (width * k / pw).ceil().max(1.) * ((height - head) / (ph / k - head)).ceil() > 2004.
        {
            return Err("Demasiadas páginas. Reduce el área o ajusta la escala.".into());
        }
        let x = bands(cols, width, pw / k);
        let y = bands(rows, height - head, ph / k - head);
        if x.is_empty() || y.is_empty() || x.len() * y.len() > 2000 {
            return Err("Ajusta el área para imprimir entre 1 y 2000 páginas.".into());
        }
        Ok(Self {
            opt,
            w,
            h,
            k,
            x,
            y,
            header,
            shapes,
            objects,
        })
    }
    fn count(&self) -> usize {
        self.x.len() * self.y.len()
    }
    fn draw(&self, u: &Ui, c: &Context, n: usize) {
        self.draw_book(&u.book.borrow(), u.sheet.get(), c, n)
    }
    fn draw_book(&self, m: &Book, s: u32, c: &Context, n: usize) {
        let x = &self.x[n / self.y.len()];
        let y = &self.y[n % self.y.len()];
        let _ = c.save();
        c.rectangle(0., 0., self.w, self.h);
        c.clip();
        c.set_source_rgb(1., 1., 1.);
        let _ = c.paint();
        if self.opt.numbers {
            let l = pangocairo::functions::create_layout(c);
            l.set_font_description(Some(&gtk::pango::FontDescription::from_string("Sans 10px")));
            l.set_text(&format!("{}   /   {}", n + 1, self.count()));
            grid::color(c, "#53616a");
            c.move_to(
                (self.w - l.pixel_size().0 as f64) / 2.,
                self.h - self.opt.margin - 10.,
            );
            pangocairo::functions::show_layout(c, &l);
        }
        c.translate(self.opt.margin, self.opt.margin);
        c.scale(self.k, self.k);
        let head = self.header.map_or(0., |v| v.2);
        let mut rows: Axis = self.header.into_iter().collect();
        rows.extend(y.cells.iter().map(|&(i, pos, h)| (i, pos + head, h)));
        if !rows.is_empty() && !x.cells.is_empty() {
            Ui::draw_cells(None, m, s, c, x.cells.clone(), rows, Some(self.opt.lines));
        }
        let start = if n.is_multiple_of(self.y.len()) {
            0.
        } else {
            head
        };
        c.rectangle(0., start, x.len, y.len + head - start);
        c.clip();

        if let Some(d) = m.settings(s) {
            for &(i, [left, top, right, bottom]) in &self.shapes {
                if let Some(shape) = d.odf_shapes.get(i) {
                    shape.paint(
                        c,
                        left - x.origin,
                        top - y.origin,
                        Some(right - x.origin),
                        Some(bottom - y.origin),
                        1.,
                    );
                }
            }
            for &(i, left, top) in &self.objects {
                let dx = left - x.origin;
                let dy = top - y.origin;
                if dx < x.len
                    && dy < y.len + head
                    && dx + charts::W > 0.
                    && dy + charts::H > start
                    && let Some(ch) = d.charts.get(i)
                {
                    let _ = c.save();
                    c.translate(dx, dy);
                    charts::render(c, ch, &ch.points(&m, s, true), false);
                    let _ = c.restore();
                }
            }
        }
        let _ = c.restore();
    }
    fn visual(&self, u: &Ui) -> Res<Vec<u8>> {
        use helion_core::visual_odf::*;
        let mut copy = CopyBook::new(Format::Spreadsheet)?;
        for n in 0..self.count() {
            copy.page(self.w, self.h, |c| self.draw(u, c, n))?;
        }
        copy.finish()
    }
    async fn pdf(&self, u: &Ui, window: Option<&gtk::Window>) -> Res<Vec<u8>> {
        let err = |e: gtk::cairo::Error| e.to_string();
        let surface =
            gtk::cairo::PdfSurface::for_stream(self.w, self.h, Vec::<u8>::new()).map_err(err)?;
        let c = Context::new(&surface).map_err(err)?;
        for n in 0..self.count() {
            if let Some(w) = window {
                w.set_title(Some(&format!(
                    "{}   ·   {} / {}", tr("Exportando PDF"),
                    n + 1,
                    self.count()
                )));
                glib::timeout_future(std::time::Duration::from_millis(1)).await;
                if !w.is_visible() {
                    return Err("Exportación cancelada".into());
                }
            }
            self.draw(u, &c, n);
            c.show_page().map_err(err)?;
        }
        drop(c);
        let data = surface.finish_output_stream().map_err(|e| e.to_string())?;
        Ok(*data
            .downcast::<Vec<u8>>()
            .map_err(|_| "No se pudo crear el PDF")?)
    }
}

#[allow(deprecated)]
fn operation(u: &Rc<Ui>, plan: Rc<Plan>, current: usize) -> gtk::PrintOperation {
    let setup = gtk::PageSetup::new();
    let (name, w, h) = PAPER[plan.opt.paper];
    setup.set_paper_size(&gtk::PaperSize::new_custom(
        "helion",
        name,
        w,
        h,
        gtk::Unit::Mm,
    ));
    if plan.opt.landscape {
        setup.set_orientation(gtk::PageOrientation::Landscape)
    }
    let op = gtk::PrintOperation::new();
    op.set_default_page_setup(Some(&setup));
    op.set_use_full_page(true);
    op.set_unit(gtk::Unit::Points);
    op.set_n_pages(plan.count() as i32);
    op.set_current_page(current as i32);
    let ui = u.clone();
    op.connect_draw_page(move |_, ctx, i| {
        let c = ctx.cairo_context();
        let k = (ctx.width() / plan.w).min(ctx.height() / plan.h);
        c.scale(k, k);
        plan.draw(&ui, &c, i as usize)
    });
    op
}
#[allow(deprecated)]
fn send_print(u: &Rc<Ui>, parent: &gtk::Window, plan: Rc<Plan>, current: usize) {
    let op = operation(u, plan, current);
    helion_core::home::prepare_print(&op);
    match op.run(gtk::PrintOperationAction::PrintDialog, Some(parent)) {
        Ok(gtk::PrintOperationResult::Apply) => parent.close(),
        Err(e) => gtk::AlertDialog::builder()
            .message(tr("No se pudo imprimir"))
            .detail(e.to_string())
            .build()
            .show(Some(parent)),
        _ => {}
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Output {
    Pdf,
    Visual,
    Hybrid,
    Calc,
}
async fn export(u: Rc<Ui>, window: gtk::Window, plan: Rc<Plan>, format: Output) -> Res<()> {
    let visual = format != Output::Pdf;
    let hybrid = format == Output::Hybrid;
    let ext = if visual { "ods" } else { "pdf" };
    let filter = gtk::FileFilter::new();
    filter.add_suffix(ext);
    let name = u.book.borrow().get_worksheets_properties()[u.sheet.get() as usize]
        .name
        .clone();
    let chooser = gtk::FileDialog::builder()
        .title(tr(if format == Output::Calc {
            "LibreOffice · ODS"
        } else if hybrid {
            "ODF híbrido"
        } else if visual {
            "ODF estricto · Solo imagen"
        } else {
            "Exportar PDF"
        }))
        .initial_name(if format == Output::Calc {
            format!("{name}.calc.ods")
        } else if hybrid {
            format!("{name}.hybrid.ods")
        } else if visual {
            format!("{name}.visual.ods")
        } else {
            format!("{name}.pdf")
        })
        .default_filter(&filter)
        .build();
    let file = match chooser.save_future(Some(&window)).await {
        Ok(f) => f,
        Err(e) if e.matches(gtk::DialogError::Dismissed) => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let mut p = file.path().ok_or("Elige una carpeta local")?;
    if visual {
        if !p.extension().is_some_and(|v| v.eq_ignore_ascii_case("ods")) {
            p.as_mut_os_string().push(".ods");
        }
        if p.exists() {
            return Err(tr("Elige un nombre nuevo").into());
        }
        let bytes = if format == Output::Calc {
            crate::ods::calc_hybrid(&u.book.borrow())?
        } else if hybrid {
            crate::ods::hybrid(&u.book.borrow())?
        } else {
            plan.visual(&u)?
        };
        std::fs::File::create_new(p)
            .and_then(|mut f| std::io::Write::write_all(&mut f, &bytes))
            .map_err(|e| e.to_string())?;
        window.close();
        return Ok(());
    }
    if !p.extension().is_some_and(|v| v.eq_ignore_ascii_case("pdf")) {
        p.as_mut_os_string().push(".pdf");
        if p.exists() {
            return Err("Ya existe ese PDF. Elige otro nombre.".into());
        }
    }
    let child = window.child().ok_or("Vista previa cerrada")?;
    child.set_sensitive(false);
    let result = plan.pdf(&u, Some(&window)).await;
    if !window.is_visible() {
        return Ok(());
    }
    window.set_title(Some("Vista previa de impresión"));
    child.set_sensitive(true);
    let bytes = result?;
    gio::File::for_path(p)
        .replace_contents_future(bytes, None, false, gio::FileCreateFlags::PRIVATE)
        .await
        .map_err(|(_, e)| e.to_string())?;
    u.error(&format!("{}   ·   {} {}", tr("PDF exportado"), plan.count(), tr("pág.")));
    window.close();
    Ok(())
}

impl Ui {
    pub fn set_print_area(&self, clear: bool) {
        let a = self.area();
        let mut m = self.book.borrow_mut();
        if clear && defined(&m, a.sheet).is_none() {
            self.error("La hoja no tiene área de impresión");
            return;
        }
        if let Err(e) = set_area(&mut m, &a, clear) {
            self.alert(&e);
            return;
        }
        drop(m);
        self.changed(1);
        if clear {
            self.error("Área de impresión eliminada")
        } else {
            self.error(&format!("{}   ·   {}", tr("Área de impresión"), range(&a)))
        }
    }
    pub fn print_preview(self: &Rc<Self>, pdf: bool) {
        let s = self.sheet.get();
        let a = self.area();
        let (h, w) = dim(&self.book.borrow(), s);
        let saved = defined(&self.book.borrow(), s);
        let stored = saved.as_ref().and_then(|t| parse_area(t, s));
        let (window, body) = tools::dialog(self, "Vista previa de impresión");
        window.set_resizable(true);
        window.set_default_size(900, 666);
        let row = Row::new(Horizontal, 18);
        body.append(&row);
        let side = Row::new(Vertical, 8);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&side)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .hexpand(false)
            .width_request(258)
            .vexpand(true)
            .build();
        row.append(&scroll);
        let option = |name: &str, items: &[&str]| {
            let l = label(tr(name));
            l.set_xalign(0.);
            l.add_css_class("heading");
            side.append(&l);
            let v = tools::dropdown(&items.iter().map(|s| tr(s)).collect::<Vec<_>>());
            v.update_property(&[gtk::accessible::Property::Label(tr(name))]);
            side.append(&v);
            v
        };
        let mut choices = vec![
            "Hoja activa".to_string(),
            format!("{} · {}", tr("Selección"), range(&a)),
        ];
        if let Some(v) = &stored {
            choices.push(format!("{} · {}", tr("Área"), range(v)))
        }
        let scope = option(
            "Imprimir",
            &choices.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        if stored.is_some() {
            scope.set_selected(2)
        } else if saved.is_some() {
            side.append(&Label::new(Some(tr("Área múltiple no compatible"))));
        }
        let paper = option("Papel", &PAPER.map(|(n, _, _)| n));
        let orient = option("Orientación", &["Vertical", "Horizontal"]);
        let fit = option("Escala", &["Ajustar al ancho", "Tamaño real", "Una página"]);
        let margin = option(
            "Márgenes",
            &["Normales · 15 mm", "Estrechos · 7 mm", "Amplios · 25 mm"],
        );
        let toggle = |text: &str, on| {
            let v = gtk::CheckButton::with_label(tr(text));
            v.set_active(on);
            side.append(&v);
            v
        };
        let lines = toggle("Líneas de cuadrícula", false);
        let repeat = toggle("Repetir primera fila", false);
        let numbers = toggle("Numerar páginas", true);
        let charts = toggle("Incluir gráficos", true);
        let view = Row::new(Vertical, 8);
        row.append(&view);
        let canvas = DrawingArea::builder()
            .hexpand(true)
            .vexpand(true)
            .content_width(275)
            .content_height(290)
            .build();
        view.append(&canvas);
        let nav = Row::new(Horizontal, 12);
        nav.set_halign(gtk::Align::Center);
        view.append(&nav);
        let prev = button(tr("Página anterior"), "go-previous-symbolic");
        let next = button(tr("Página siguiente"), "go-next-symbolic");
        let counter = label("");
        nav.append(&prev);
        nav.append(&counter);
        nav.append(&next);
        let foot = Row::new(Horizontal, 8);
        body.append(&foot);
        let info = label("");
        info.set_hexpand(true);
        info.set_xalign(0.);
        foot.append(&info);
        let save = Button::with_label(tr("Exportar PDF"));
        let print = Button::with_label(tr("Imprimir"));
        if pdf {
            save.add_css_class("suggested-action")
        } else {
            print.add_css_class("suggested-action")
        }
        let visual = Button::with_label(tr("ODF estricto · Solo imagen"));
        save.bind_property("sensitive", &visual, "sensitive")
            .sync_create()
            .build();
        let hybrid = Button::with_label(tr("ODF híbrido"));
        let calc = Button::with_label("LibreOffice · ODS");
        for button in [&calc, &hybrid] {
            save.bind_property("sensitive", button, "sensitive")
                .sync_create()
                .build();
        }
        foot.append(&calc);
        foot.append(&hybrid);
        foot.append(&visual);
        foot.append(&save);
        foot.append(&print);
        let page = Rc::new(Cell::new(0usize));
        let state = Rc::new(RefCell::new(None::<Rc<Plan>>));
        let refresh = {
            let state = state.clone();
            let page = page.clone();
            let canvas = canvas.clone();
            let next = next.clone();
            let prev = prev.clone();
            let save = save.clone();
            let print = print.clone();
            Rc::new(move || {
                let count = state.borrow().as_ref().map_or(0, |p| p.count());
                let i = page.get();
                counter.set_text(&format!("{}   /   {}", (i + 1).min(count), count));
                prev.set_sensitive(i > 0);
                next.set_sensitive(i + 1 < count);
                save.set_sensitive(count > 0);
                print.set_sensitive(count > 0);
                canvas.queue_draw()
            })
        };
        for (btn, delta) in [(prev, -1isize), (next, 1)] {
            let weak = Rc::downgrade(&refresh);
            let page = page.clone();
            btn.connect_clicked(move |_| {
                if let Some(f) = weak.upgrade() {
                    page.set(page.get().saturating_add_signed(delta));
                    f()
                }
            });
        }
        let drops = [
            scope.clone(),
            paper.clone(),
            orient.clone(),
            fit.clone(),
            margin.clone(),
        ];
        let checks = [
            lines.clone(),
            repeat.clone(),
            numbers.clone(),
            charts.clone(),
        ];
        let update = {
            let u = self.clone();
            let state = state.clone();
            let page = page.clone();
            Rc::new(move || {
                let opt = Options {
                    paper: paper.selected() as usize,
                    landscape: orient.selected() == 1,
                    fit: fit.selected(),
                    margin: [15., 7., 25.][margin.selected() as usize] * MM,
                    lines: lines.is_active(),
                    repeat: repeat.is_active(),
                    numbers: numbers.is_active(),
                    charts: charts.is_active(),
                };
                let used = area(s, 1, 1, h, w);
                let target = match scope.selected() {
                    1 => &a,
                    2 => stored.as_ref().unwrap_or(&used),
                    _ => &used,
                };
                let p = Plan::new(&u.book.borrow(), target, scope.selected() == 0, opt);
                let msg = match &p {
                    Ok(p) => format!(
                        "{}   ·   {:.0} × {:.0} mm   ·   {:.1} %",
                        range(target),
                        p.w / MM,
                        p.h / MM,
                        p.k / 0.0075
                    ),
                    Err(e) => tr(e).to_owned(),
                };
                info.set_text(&msg);
                info.set_tooltip_text(Some(&msg));
                state.replace(p.ok().map(Rc::new));
                page.set(0);
                refresh();
            })
        };
        for d in drops {
            let weak = Rc::downgrade(&update);
            d.connect_selected_notify(move |_| {
                if let Some(f) = weak.upgrade() {
                    f()
                }
            });
        }
        for t in checks {
            let weak = Rc::downgrade(&update);
            t.connect_toggled(move |_| {
                if let Some(f) = weak.upgrade() {
                    f()
                }
            });
        }
        window.connect_map(move |_| update());
        let ui = self.clone();
        let plan = state.clone();
        let n = page.clone();
        canvas.set_draw_func(move |_, c, w, h| {
            grid::color(c, "#373b40");
            let _ = c.paint();
            if let Some(p) = plan.borrow().as_ref() {
                let k = ((w as f64 - 32.) / p.w).min((h as f64 - 32.) / p.h);
                c.translate((w as f64 - p.w * k) / 2., (h as f64 - p.h * k) / 2.);
                c.scale(k, k);
                p.draw(&ui, c, n.get());
            }
        });
        let weak = window.downgrade();
        let ui = self.clone();
        let plan = state.clone();
        print.connect_clicked(move |_| {
            if let (Some(w), Some(p)) = (weak.upgrade(), plan.borrow().clone()) {
                send_print(&ui, &w, p, page.get())
            }
        });
        for (button, format) in [
            (save, Output::Pdf),
            (visual, Output::Visual),
            (hybrid, Output::Hybrid),
            (calc, Output::Calc),
        ] {
            let state = state.clone();
            let weak = window.downgrade();
            let ui = self.clone();
            button.connect_clicked(move |_| {
                if let (Some(w), Some(p)) = (weak.upgrade(), state.borrow().clone()) {
                    let u = ui.clone();
                    glib::spawn_future_local(async move {
                        if let Err(e) = export(u, w.clone(), p, format).await {
                            gtk::AlertDialog::builder()
                                .message(tr("No se pudo exportar"))
                                .detail(tr(&e))
                                .build()
                                .show(Some(&w))
                        }
                    });
                }
            });
        }
        window.present()
    }
}
fn range(a: &Area) -> String {
    format!(
        "{}:{}",
        addr(a.row, a.column),
        addr(a.row + a.height - 1, a.column + a.width - 1)
    )
}

#[cfg(test)]
#[allow(deprecated)]
pub fn smoke(u: &Rc<Ui>) {
    let opt = Options {
        landscape: true,
        margin: 15. * MM,
        charts: true,
        numbers: true,
        ..Default::default()
    };
    let a = area(0, 1, 1, 9, 7);
    let plan = Plan::new(&u.book.borrow(), &a, true, opt).unwrap();
    assert_eq!(plan.count(), 1);
    assert_eq!(plan.objects.len(), 2);
    let bytes = glib::MainContext::default()
        .block_on(plan.pdf(u, None))
        .unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    if let Some(dir) = std::env::var_os("SHEETS_PRINT_TEST") {
        let path = PathBuf::from(dir);
        fs::write(path.join("Ventas.pdf"), bytes).unwrap();
        let op = operation(u, Rc::new(plan), 0);
        op.set_export_filename(path.join("gtk-test.pdf"));
        op.run(gtk::PrintOperationAction::Export, Some(&u.win))
            .unwrap();
        let pages = Plan::new(
            &u.book.borrow(),
            &area(0, 1, 1, 65, 7),
            false,
            Options {
                repeat: true,
                lines: true,
                paper: 1,
                charts: false,
                ..opt
            },
        )
        .unwrap();
        assert!(pages.count() > 1);
        fs::write(
            path.join("Carta.pdf"),
            glib::MainContext::default()
                .block_on(pages.pdf(u, None))
                .unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn pagination() {
    let mut m = overview().unwrap();
    m.hidden.insert(3);
    let a = area(0, 1, 1, 150, 15);
    for paper in 0..PAPER.len() {
        let opt = Options {
            paper,
            margin: 15. * MM,
            repeat: true,
            numbers: true,
            ..Default::default()
        };
        let p = Plan::new(&m, &a, false, opt).unwrap();
        assert_eq!(p.x.len(), 1);
        assert_eq!(p.header.unwrap().0, 1);
        let ids =
            p.y.iter()
                .flat_map(|v| v.cells.iter().map(|c| c.0))
                .collect::<Vec<_>>();
        assert_eq!(ids, (2..=150).filter(|&r| r != 3).collect::<Vec<_>>());
        let p = Plan::new(&m, &a, false, Options { fit: 2, ..opt }).unwrap();
        assert_eq!(p.count(), 1);
        let p = Plan::new(&m, &a, false, Options { fit: 1, ..opt }).unwrap();
        assert!(p.x.len() > 1 && p.y.len() > 1);
        for band in p.y {
            assert!((band.len + p.header.unwrap().2) * p.k <= p.h - 2. * opt.margin - 18. + 0.001);
        }
    }
    assert!(Plan::new(&m, &area(0, 3, 1, 1, 3), false, Options::default()).is_err());
}

#[test]
fn anchored_print_area() {
    let body = r#"<table:table table:name="A"><table:table-row><table:table-cell><draw:rect table:end-cell-address="A.C4" table:end-x="2pt" table:end-y="3pt" svg:width="120pt" svg:height="60pt"/></table:table-cell></table:table-row></table:table>"#;
    let data = crate::odf::package(
        "spreadsheet",
        crate::odf::content("spreadsheet", "", body),
        "",
        &[],
    )
    .unwrap();
    let b = crate::ods::read(&data, &|_| Ok(())).unwrap();
    let plan = Plan::new(&b, &area(0, 1, 1, 1, 1), true, Options::default()).unwrap();
    let [(0, [x, y, right, bottom])] = plan.shapes[..] else {
        panic!()
    };
    assert!(right > x && bottom > y);
    let surface = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 512, 512).unwrap();
    let cr = Context::new(&surface).unwrap();
    b.settings(0).unwrap().odf_shapes[0].paint(&cr, x, y, Some(right), Some(bottom), 1.);
    assert!(cr.status().is_ok());
    surface
        .with_data(|data| assert!(data.iter().any(|v| *v != 0)))
        .unwrap();
}

#[test]
#[ignore = "requires GTK display, HELION_INPUT and HELION_VISUAL output directory"]
fn audit_visual_sheet() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let path = std::path::PathBuf::from(std::env::var_os("HELION_INPUT").unwrap());
    let output = std::path::PathBuf::from(std::env::var_os("HELION_VISUAL").unwrap())
        .join(path.file_name().unwrap());
    let book = crate::ods::read(&std::fs::read(path).unwrap(), &|_| Ok(())).unwrap();
    let u = build(&app, book, None);
    let s = u.sheet.get();
    let (h, w) = dim(&u.book.borrow(), s);
    let plan = Plan::new(
        &u.book.borrow(),
        &area(s, 1, 1, h, w),
        true,
        Options {
            charts: true,
            fit: 2,
            margin: 15. * MM,
            ..Default::default()
        },
    )
    .unwrap();
    let data = plan.visual(&u).unwrap();
    assert!(!data.is_empty());
    std::io::Write::write_all(&mut std::fs::File::create_new(output).unwrap(), &data).unwrap();
}

pub(crate) fn headless(m: &Book, count: usize, j: &helion_core::cli::Job) -> Res<Vec<u8>> {
    let mut plans = vec![];
    let mut pages = vec![];
    if j.index.is_some_and(|i| i >= count) {
        return Err("Sheet not found".into());
    }
    for i in 0..count {
        if j.index.is_some_and(|chosen| chosen != i) {
            continue;
        }
        let s = i as u32;
        let (h, w) = dim(m, s);
        let print = defined(m, s);
        let a = match &print {
            Some(t) => {
                parse_area(t, s).ok_or_else(|| tr("Área múltiple no compatible").to_string())?
            }
            None => area(s, 1, 1, h.max(1), w.max(1)),
        };
        let plan = Plan::new(
            m,
            &a,
            print.is_none(),
            Options {
                charts: true,
                fit: 0,
                margin: 15. * MM,
                ..Default::default()
            },
        )?;
        pages.extend((0..plan.count()).map(|n| (plans.len(), n)));
        plans.push((s, plan));
    }
    j.render(
        pages.len(),
        |i| {
            let p = &plans[pages[i].0].1;
            (p.w, p.h)
        },
        |c, i| {
            let (k, n) = pages[i];
            let (s, p) = &plans[k];
            p.draw_book(m, *s, c, n)
        },
    )
}
