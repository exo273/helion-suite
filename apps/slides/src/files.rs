use super::*;
pub fn native(d: &Deck) -> Res<Vec<u8>> {
    use std::io::{Cursor, Write};
    let mut out = zip::ZipWriter::new(Cursor::new(vec![]));
    let json = serde_json::to_vec(d).map_err(msg)?;
    if json.len() > 256_000_000 {
        return Err(tr("Presentación demasiado grande").into());
    }
    // Large decks mostly contain already-compressed pictures. Keep the 0.8 schema.
    let options = zip::write::SimpleFileOptions::default();
    let options = if json.len() >= 1_048_576 {
        options.compression_method(zip::CompressionMethod::Stored)
    } else {
        options
    };
    out.start_file("presentation.json", options).map_err(msg)?;
    out.write_all(&json).map_err(msg)?;
    drop(json);
    for (i, s) in d.slides.iter().enumerate() {
        for (j, o) in s.objects.iter().enumerate() {
            if o.embedded && o.kind == "media" {
                if o.payload.is_empty() || o.payload.len() as u64 > media::LIMIT {
                    return Err(tr("Archivo no válido").into());
                }
                out.start_file(
                    format!("media/{i}-{j}"),
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored),
                )
                .map_err(msg)?;
                out.write_all(&o.payload).map_err(msg)?;
            }
        }
    }
    Ok(out.finish().map_err(msg)?.into_inner())
}
pub fn msg(e: impl ToString) -> String {
    e.to_string()
}
pub fn load(u: &Rc<Ui>, d: Deck, path: Option<PathBuf>, dirty: bool) {
    u.protected_odp.take();
    u.confirmed_format.set(false);
    u.deck.replace(d);
    u.sel.take();
    u.index.set(0);
    u.path.replace(path);
    if let Some(reset) = u.reset_core.borrow().as_ref() {
        reset()
    }
    u.undo.take();
    u.redo.take();
    u.collapsed.take();
    u.dirty.set(dirty);
    u.autosave.set(dirty);
    u.refresh();
    if !dirty {
        library::clear(u);
    }
}
fn ask(u: &Rc<Ui>, ok: impl FnOnce(&Rc<Ui>) + 'static) {
    editor::finish(u, false);
    if !u.dirty.get() {
        ok(u);
        return;
    }
    let u = u.clone();
    glib::spawn_future_local(async move {
        let alert = gtk::AlertDialog::builder()
            .message(tr("Hay cambios sin guardar"))
            .buttons([tr("Cancelar"), tr("Descartar"), tr("Guardar")])
            .default_button(2)
            .cancel_button(0)
            .build();
        match alert.choose_future(Some(&u.win)).await {
            Ok(1) => ok(&u),
            Ok(2) => {
                if save_as(&u, false).await {
                    ok(&u)
                }
            }
            _ => {}
        }
    });
}
pub fn new(u: &Rc<Ui>) {
    library::window(u);
}
pub fn open(u: &Rc<Ui>) {
    let u = u.clone();
    glib::spawn_future_local(async move {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(
            "Helion · MSLIDE / PowerPoint · PPTX / OpenDocument · ODP, OTP",
        ));
        filter.add_suffix("otp");
        for ext in PRESENTATIONS {
            filter.add_suffix(ext)
        }
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        if let Ok(files) = gtk::FileDialog::builder()
            .filters(&filters)
            .build()
            .open_multiple_future(Some(&u.win))
            .await
        {
            for file in files.iter::<gio::File>().flatten() {
                if let Some(path) = file.path() {
                    library::open(&library::app(&u), &path)
                }
            }
        }
    });
}
fn protected(u: &Ui, target: &Path) -> bool {
    if u.protected_odp
        .borrow()
        .as_ref()
        .is_some_and(|p| save_format::same_file(p, target))
    {
        u.error(tr(
            "Guarda una copia con otro nombre para proteger el original.",
        ));
        return true;
    }
    false
}
async fn destination(u: &Ui, name: &str, ext: &str, allow_choice: bool) -> Option<PathBuf> {
    let f = gtk::FileDialog::builder()
        .initial_name(format!("{name}.{ext}"))
        .build()
        .save_future(Some(&u.win))
        .await
        .ok()?;
    let mut p = f.path()?;
    if allow_choice && save_format::extension(&p, PRESENTATIONS).is_some() {
        return Some(p);
    }
    if p.extension().is_none_or(|v| !v.eq_ignore_ascii_case(ext)) {
        p.set_extension(ext);
        if p.exists()
            && !matches!(
                gtk::AlertDialog::builder()
                    .message(tr("¿Reemplazar el archivo?"))
                    .buttons([tr("Cancelar"), tr("Reemplazar")])
                    .cancel_button(0)
                    .build()
                    .choose_future(Some(&u.win))
                    .await,
                Ok(1)
            )
        {
            return None;
        }
    }
    Some(p)
}
const PRESENTATIONS: &[&str] = &["mslide", "pptx", "odp"];
fn presentation_bytes(d: &Deck, path: &Path) -> Res<Vec<u8>> {
    match save_format::extension(path, PRESENTATIONS) {
        Some("mslide") => native(d),
        Some("pptx") => office::encode(d, false),
        Some("odp") => office::encode(d, true),
        _ => Err(tr("Archivo no válido").into()),
    }
}
async fn save_as(u: &Rc<Ui>, force: bool) -> bool {
    editor::finish(u, false);
    let path = u.path.borrow().clone().filter(|_| !force);
    let path = match path {
        Some(p) => p,
        None => {
            let current = u.path.borrow().clone();
            let original = u.protected_odp.borrow().clone();
            let Some(ext) = save_format::choose(
                &u.win,
                &[
                    ("mslide", "Helion Slides"),
                    ("pptx", "Microsoft PowerPoint"),
                    ("odp", "OpenDocument · Impress"),
                ],
                current.as_deref().or(original.as_deref()),
            )
            .await
            else {
                return false;
            };
            let name = current
                .as_deref()
                .or(original.as_deref())
                .and_then(Path::file_stem)
                .and_then(|v| v.to_str())
                .unwrap_or(tr("Presentación"));
            let suggestion = if current.is_none() && original.is_some() {
                format!("{name} (Helion)")
            } else {
                name.to_owned()
            };
            let Some(p) = destination(u, &suggestion, ext, true).await else {
                return false;
            };
            p
        }
    };
    if protected(u, &path) {
        return false;
    }
    if library::other(u, &path) {
        u.error(tr("El archivo ya está abierto"));
        return false;
    }
    if save_format::extension(&path, PRESENTATIONS) != Some("mslide")
        && (save_format::extension(&path, &["odp"]).is_some()
            || force
            || path.exists() && u.path.borrow().as_ref() != Some(&path)
            || !u.confirmed_format.get())
    {
        let answer=gtk::AlertDialog::builder().message(tr("Guardar como"))
            .detail(tr("PPTX y ODP pueden cambiar efectos y objetos. Guarda una copia MSLIDE para conservar la edición completa."))
            .buttons([tr("Cancelar"),tr("Guardar")]).cancel_button(0).default_button(0).build()
            .choose_future(Some(&u.win)).await;
        if answer != Ok(1) {
            return false;
        }
    }
    let d = u.deck.borrow().clone();
    let target = path.clone();
    let (dialog, col) = tools::dialog(u, "Guardar");
    let spinner = gtk::Spinner::new();
    spinner.start();
    col.append(&spinner);
    col.append(&label(tr("Guardando…"), "heading"));
    dialog.connect_close_request(|_| glib::Propagation::Stop);
    let weak = dialog.downgrade();
    let timeout = glib::timeout_add_local_once(Duration::from_millis(180), move || {
        if let Some(w) = weak.upgrade() {
            w.present()
        }
    });
    u.win.set_sensitive(false);
    let result = gio::spawn_blocking(move || {
        let bytes = presentation_bytes(&d, &target)?;
        if target.exists() {
            library::backup(&target)?
        }
        model::atomic(&target, &bytes).map_err(msg)
    })
    .await
    .unwrap_or_else(|_| Err(tr("Archivo no válido").into()));
    if !dialog.is_visible() {
        timeout.remove()
    }
    dialog.destroy();
    u.win.set_sensitive(true);
    if let Err(e) = result {
        u.error(&e);
        return false;
    }
    library::record(u, &path);
    u.path.replace(Some(path));
    u.confirmed_format.set(true);
    u.dirty.set(false);
    u.autosave.set(false);
    library::clear(u);
    u.caption();
    u.status.set_text(tr("Guardado"));
    true
}
pub fn save(u: &Rc<Ui>, force: bool) {
    let u = u.clone();
    glib::spawn_future_local(async move {
        save_as(&u, force).await;
    });
}
pub fn import(u: &Rc<Ui>, path: PathBuf) {
    let mut report = office::Report::default();
    match office::import(&path, &mut report) {
        Ok(d) => {
            library::record(u, &path);
            let native = path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("mslide"));
            load(
                u,
                d,
                save_format::extension(&path, &["pptx", "mslide"]).map(|_| path.clone()),
                false,
            );
            if save_format::extension(&path, &["odp", "otp"]).is_some() {
                u.protected_odp.replace(Some(path));
            }
            if !native {
                report.show(u)
            }
        }
        Err(e) => u.error(&e),
    }
}
pub fn watch(u: &Rc<Ui>) {
    let weak = Rc::downgrade(u);
    glib::timeout_add_local(Duration::from_secs(5), move || {
        let Some(u) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        library::autosave(&u);
        glib::ControlFlow::Continue
    });
    let weak = Rc::downgrade(u);
    u.page.on_close(move || {
        let Some(u) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        if !u.win.is_sensitive() {
            return glib::Propagation::Stop;
        }
        if u.dirty.get() {
            ask(&u, |u| {
                u.dirty.set(false);
                library::clear(u);
                u.page.close()
            });
            return glib::Propagation::Stop;
        }
        WINDOWS.with_borrow_mut(|v| v.retain(|other| !Rc::ptr_eq(other, &u)));
        glib::Propagation::Proceed
    });
}
pub fn save_template(u: &Rc<Ui>) {
    tools::prompt(u, "Plantilla", "", |u, name| {
        let name = name.trim();
        if name.is_empty() || name.contains('/') {
            return;
        }
        let path = data().join("templates").join(format!("{name}.mslide"));
        if path.exists() {
            u.error(tr("Ese nombre ya está en uso."));
            return;
        }
        if let Err(e) = native(&u.deck.borrow()).and_then(|b| model::atomic(&path, &b).map_err(msg))
        {
            u.error(&e)
        } else {
            u.status.set_text(tr("Guardado"))
        }
    })
}
pub fn use_template(u: &Rc<Ui>, d: Deck) {
    load(&library::window(u), d, None, true)
}
pub fn media(u: &Rc<Ui>, key: &str) {
    picture(u, key, None)
}
pub fn picture(u: &Rc<Ui>, key: &str, slot: Option<usize>) {
    let key = key.to_owned();
    let u = u.clone();
    glib::spawn_future_local(async move {
        if let Ok(f) = gtk::FileDialog::new().open_future(Some(&u.win)).await
            && let Some(path) = f.path()
        {
            if key == "Audio y vídeo" {
                let mut o = Obj::new("media", 140., 160., 670., 360.);
                o.text = path.to_string_lossy().into();
                o.fill = "accent".into();
                o.ink = "paper".into();
                media::options(&u, None, o);
                return;
            }
            let Ok(bytes) = fs::read(path) else {
                u.error(tr("No se pudo abrir"));
                return;
            };
            let data = Arc::new(glib::base64_encode(&bytes).to_string());
            let Some(p) = render::pix(&data) else {
                u.error(tr("Imagen no válida"));
                return;
            };
            if let Some(j) = slot {
                u.change(|d, i| {
                    let o = &mut d.slides[i].objects[j];
                    o.kind = "image".into();
                    o.text.clear();
                    o.fill.clear();
                    o.data = data;
                    o.framed = true
                });
                return;
            }
            if key == "Logo" {
                u.change(|d, _| d.logo = data);
                return;
            }
            let scale = (760. / p.width() as f64).min(450. / p.height() as f64);
            u.insert(Obj {
                data,
                ..Obj::new(
                    "image",
                    140.,
                    130.,
                    p.width() as f64 * scale,
                    p.height() as f64 * scale,
                )
            })
        }
    });
}
pub fn pdf(d: &Deck, path: &Path, n: usize) -> Res<()> {
    let (w, h) = if n == 0 {
        (d.w * 0.75, d.h * 0.75)
    } else {
        (595., 842.)
    };
    let surface = cairo::PdfSurface::new(w, h, path).map_err(msg)?;
    draw_pdf(d,n,w,h,&surface)
}
pub fn pdf_bytes(d:&Deck)->Res<Vec<u8>>{
 let (w,h)=(d.w*0.75,d.h*0.75);
 let surface=cairo::PdfSurface::for_stream(w,h,Vec::<u8>::new()).map_err(msg)?;
 draw_pdf(d,0,w,h,&surface)?;
 surface.finish_output_stream().map_err(msg)?.downcast::<Vec<u8>>().map(|b|*b).map_err(|_|"PDF stream".into())
}
fn draw_pdf(d:&Deck,n:usize,w:f64,h:f64,surface:&cairo::PdfSurface)->Res<()>{
    let c=cairo::Context::new(surface).map_err(msg)?;
    let count = n.max(1);
    for first in (0..d.slides.len()).step_by(count) {
        export::step(first)?;
        for i in first..(first + count).min(d.slides.len()) {
            let cell = h / count as f64;
            let y = (i - first) as f64 * cell;
            let (sw, sh) = match n {
                0 => (w, h),
                1 => (w - 56., h * 0.55),
                _ => (w * 0.55, cell - 24.),
            };
            let z = (sw / d.w).min(sh / d.h);
            c.save().map_err(msg)?;
            c.translate(
                if n == 0 { 0. } else { 28. },
                y + if n == 1 { 28. } else { (cell - z * d.h) / 2. },
            );
            c.scale(z, z);
            render::scene(&c, d, i, None);
            c.restore().map_err(msg)?;
            if n == 1 {
                let mut t = Obj::text(
                    &d.slides[i].notes,
                    28.,
                    56. + z * d.h,
                    w - 56.,
                    h - 90. - z * d.h,
                    14.,
                    false,
                );
                t.ink = "#161620".into();
                t.bold = d.slides[i].note_style == 1;
                t.italic = d.slides[i].note_style == 2;
                render::draw(&c, d, &t, i)
            }
            if n >= 2 {
                c.set_source_rgb(0.7, 0.7, 0.7);
                c.set_line_width(0.6);
                for j in 1..=5 {
                    let line = y + cell * j as f64 / 6.;
                    c.move_to(w * 0.63, line);
                    c.line_to(w - 25., line);
                    c.stroke().map_err(msg)?;
                }
            }
        }
        c.show_page().map_err(msg)?
    }
    surface.finish();
    surface.status().map_err(msg)
}
pub fn image(d: &Deck, i: usize, path: &Path, ext: &str) -> Res<()> {
    if ext == "svg" {
        let s = cairo::SvgSurface::new(d.w, d.h, Some(path)).map_err(msg)?;
        let c = cairo::Context::new(&s).map_err(msg)?;
        render::scene(&c, d, i, None);
        s.finish();
        return s.status().map_err(msg);
    }
    let bytes = render::bitmap(d, i)
        .save_to_bufferv(if ext == "jpg" { "jpeg" } else { "png" }, &[])
        .map_err(msg)?;
    model::atomic(path, &bytes).map_err(msg)
}
pub fn export(u: &Rc<Ui>) {
    editor::finish(u, false);
    tools::export_choices(
        u,
        "Exportar",
        &[
            "PowerPoint · PPTX",
            "Impress · ODP",
            "PDF",
            "PDF · Notas",
            "PDF · 2",
            "PDF · 4",
            "PDF · 6",
            "PNG",
            "JPG",
            "SVG",
            "ODF estricto · Solo imagen",
            "ODF híbrido",
            "LibreOffice · ODP",
            "ODP · Impresión",
        ],
        |u, n| {
            let ext = [
                "pptx", "odp", "pdf", "pdf", "pdf", "pdf", "pdf", "png", "jpg", "svg", "odp",
                "odp", "odp", "odp",
            ][n];
            let u = u.clone();
            glib::spawn_future_local(async move {
                let all = (7..10).contains(&n)
                    && matches!(
                        gtk::AlertDialog::builder()
                            .message(tr("Diapositivas"))
                            .buttons([tr("Actual"), tr("Todas")])
                            .build()
                            .choose_future(Some(&u.win))
                            .await,
                        Ok(1)
                    );
                let count = u.deck.borrow().slides.iter().filter(|s| s.hidden).count();
                let exclude = if count > 0 && (all || n >= 10 || (2..=6).contains(&n)) {
                    match gtk::AlertDialog::builder()
                        .message(format!("{} ({count})", tr("Diapositivas ocultas")))
                        .buttons([tr("Cancelar"), tr("Excluir"), tr("Incluir")])
                        .cancel_button(0)
                        .default_button(1)
                        .build()
                        .choose_future(Some(&u.win))
                        .await
                    {
                        Ok(1) => true,
                        Ok(2) => false,
                        _ => return,
                    }
                } else {
                    false
                };
                let d = match export_deck(&u.deck.borrow(), exclude) {
                    Ok(d) => d,
                    Err(err) => {
                        u.error(&err);
                        return;
                    }
                };
                let Some(path) = destination(
                    &u,
                    if n == 13 {
                        "Helion.print"
                    } else if n == 12 {
                        "Helion.impress"
                    } else if n == 11 {
                        "Helion.hybrid"
                    } else if n == 10 {
                        "Helion.visual"
                    } else {
                        tr("Presentación")
                    },
                    ext,
                    false,
                )
                .await
                else {
                    return;
                };

                if protected(&u, &path) {
                    return;
                }
                if n >= 10 && path.exists() {
                    return u.error(tr("Elige un nombre nuevo"));
                }
                export::start(&u, d, path, n, ext, all);
            });
        },
    )
}

#[test]
fn sample_exports() {
    let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    fs::create_dir_all(&dir).unwrap();
    let d = office::read(Path::new("assets/Bienvenida.mslide")).unwrap();
    assert_eq!(d.slides.len(), 4);
    for mode in [0, 1, 2, 4, 6] {
        let p = dir.join(format!("test{mode}.pdf"));
        pdf(&d, &p, mode).unwrap();
        assert!(fs::read(p).unwrap().starts_with(b"%PDF"));
    }
    for ext in ["png", "jpg", "svg"] {
        let p = dir.join(format!("image.{ext}"));
        image(&d, 2, &p, ext).unwrap();
        assert!(p.metadata().unwrap().len() > 500);
    }
    fs::remove_dir_all(dir).unwrap();
}

fn export_deck(deck: &Deck, exclude: bool) -> Res<Deck> {
    let mut d = deck.clone();
    if exclude {
        d.slides.retain(|s| !s.hidden)
    }
    if d.slides.is_empty() {
        return Err(tr("No hay diapositivas visibles").into());
    }
    Ok(d)
}
#[test]
fn hidden_export_preserves_original() {
    let mut deck = office::read(Path::new("assets/Bienvenida.mslide")).unwrap();
    deck.slides[0].hidden = true;
    deck.slides[2].hidden = true;
    let filtered = export_deck(&deck, true).unwrap();
    assert_eq!(
        filtered.slides,
        vec![deck.slides[1].clone(), deck.slides[3].clone()]
    );
    assert_eq!(export_deck(&deck, false).unwrap(), deck);
    for s in &mut deck.slides {
        s.hidden = true
    }
    assert!(export_deck(&deck, true).is_err())
}

#[test]
fn format_exchange() {
    let deck = office::read(Path::new("assets/Datos.mslide")).unwrap();
    assert!(presentation_bytes(&deck, Path::new("test.pdf")).is_err());
    for (ext, part) in [
        ("mslide", "presentation.json"),
        ("PPTX", "ppt/presentation.xml"),
        ("odp", "content.xml"),
    ] {
        let path = std::env::temp_dir().join(format!("{}.{ext}", glib::uuid_string_random()));
        let bytes = presentation_bytes(&deck, &path).unwrap();
        assert!(
            zip::ZipArchive::new(std::io::Cursor::new(&bytes))
                .unwrap()
                .by_name(part)
                .is_ok()
        );
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(office::read(&path).unwrap().slides.len(), deck.slides.len());
        std::fs::remove_file(path).unwrap();
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            let dir = PathBuf::from(dir);
            let name = format!("test.{}", ext.to_lowercase());
            std::fs::write(dir.join(&name), &bytes).unwrap();
            let mut names = vec![name];
            if ext == "odp" {
                names.push("test.otp".into());
            }
            for name in names {
                let external = dir.join("external").join(name);
                if external.exists() {
                    let copy = office::read(&external).unwrap();
                    assert_eq!(copy.slides.len(), deck.slides.len());
                    if ext == "odp" {
                        for (a, b) in deck.slides.iter().zip(&copy.slides) {
                            assert_eq!(a.notes.trim(), b.notes.trim());
                        }
                        assert!(
                            copy.slides
                                .iter()
                                .flat_map(|s| &s.objects)
                                .any(|o| o.kind == "table")
                        );
                    }
                }
            }
        }
    }
}

pub(crate) fn visual(d: &Deck) -> Res<Vec<u8>> {
    use helion_core::visual_odf::*;
    let mut copy = CopyBook::new(Format::Presentation)?;
    for i in 0..d.slides.len() {
        export::step(i)?;
        copy.page(d.w * 0.75, d.h * 0.75, |c| {
            c.scale(0.75, 0.75);
            render::scene(c, d, i, None);
        })?;
    }
    copy.finish()
}
