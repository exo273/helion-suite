use super::*;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
pub(crate) fn atomic(path: &Path, b: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or("Ruta inválida")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!(".helion-{}", glib::uuid_string_random()));
    let write = || -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(b)?;
        f.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        let _ = fs::remove_file(tmp);
        e.to_string()
    })
}
fn is_draft(p: &Path) -> bool {
    p.parent() == Some(data().join("recovery").as_path())
        && p.extension().is_some_and(|s| s == "docx")
        && p.file_stem()
            .and_then(|v| v.to_str())
            .is_some_and(glib::uuid_string_is_valid)
}
pub fn pending_drafts() -> bool {
    fs::read_dir(data().join("recovery"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|f| {
            is_draft(&f.path()) && !OPEN.with_borrow(|v| v.iter().any(|u| u.backup == f.path()))
        })
}
pub fn load(app: &adw::Application, p: PathBuf) {
    if OPEN.with_borrow(|v| {
        v.iter().any(|u| {
            if u.original.as_ref() == Some(&p) || u.path.borrow().as_ref() == Some(&p) {
                u.page.present();
                true
            } else {
                false
            }
        })
    }) {
        return;
    }
    if is_draft(&p) {
        recover(app, p);
        return;
    }
    match word::open(&p) {
        Ok(d) => {
            helion_core::home::remember("Helion Docs", &p);
            let source = save_format::extension(&p, &["ott"]).is_none().then_some(p);
            build(app, d, source);
        }
        Err(err) => {
            let u = build(app, Doc::default(), None);
            u.error(&format!("{} {}", tr("No se pudo leer el documento."), tr(&err)))
        }
    }
}
impl Ui {
    pub fn app(&self) -> adw::Application {
        self.win.application().unwrap().downcast().unwrap()
    }
    pub fn open(self: &Rc<Self>, image: bool, recovery: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let dialog = gtk::FileDialog::builder()
                .title(if image {
                    tr("Insertar imagen")
                } else if recovery {
                    tr("Recuperar borrador")
                } else {
                    tr("Abrir")
                })
                .build();
            let filter = gtk::FileFilter::new();
            if image {
                filter.add_mime_type("image/png");
                filter.add_mime_type("image/jpeg");
                filter.set_name(Some(tr("PNG y JPEG")))
            } else {
                filter.add_suffix("docx");
                filter.add_suffix("odt");
                filter.add_suffix("ott");
                filter.set_name(Some("Word · DOCX / OpenDocument · ODT, OTT"))
            }
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            dialog.set_filters(Some(&filters));
            if recovery {
                let dir = data().join("recovery");
                let _ = fs::create_dir_all(&dir);
                dialog.set_initial_folder(Some(&gio::File::for_path(dir)))
            }
            if let Ok(f) = dialog.open_future(Some(&u.win)).await
                && let Some(p) = f.path()
            {
                if image {
                    let w = {
                        let e = u.e.borrow();
                        let p = &e.now.section().paper;
                        p.w - p.margins[0] - p.margins[2]
                    };
                    let im = fs::read(p)
                        .map_err(|e| e.to_string())
                        .and_then(|b| word::image(&b, w));
                    match im {
                        Ok(im) => u.change(false, |s| s.insert_image(im)),
                        Err(e) => u.error(&e),
                    }
                } else {
                    load(&u.app(), p)
                }
            }
        });
    }
    pub fn visual_copy(self: &Rc<Self>, hybrid: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let chooser = gtk::FileDialog::builder()
                .title(tr(if hybrid {
                    "ODF híbrido"
                } else {
                    "ODF estricto · Solo imagen"
                }))
                .initial_name(if hybrid {
                    "Helion.hybrid.odt"
                } else {
                    "Helion.visual.odt"
                })
                .build();
            let file = match chooser.save_future(Some(&u.win)).await {
                Ok(f) => f,
                Err(e) if e.matches(gtk::DialogError::Dismissed) => return,
                Err(e) => return u.error(&e.to_string()),
            };
            let Some(mut path) = file.path() else {
                return u.error(tr("Elige una carpeta local"));
            };
            if !path
                .extension()
                .is_some_and(|v| v.eq_ignore_ascii_case("odt"))
            {
                path.as_mut_os_string().push(".odt");
            }
            if path.exists() {
                return u.error(tr("Elige un nombre nuevo"));
            }
            let result = {
                let e = u.e.borrow();
                if hybrid {
                    crate::odt::hybrid(&e.now.doc)
                } else {
                    visual(&e.book, &e.now.doc)
                }
            };
            if let Err(err) = result.and_then(|b| checked_write(&path, &b, None)) {
                u.error(&err)
            }
        });
    }
    pub fn save(self: &Rc<Self>, ask: bool, pdf: bool, exit: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            if !pdf
                && (u.e.borrow().dirty() || u.recovered.get())
                && let Err(err) = u.write_draft(&u.e.borrow().now.doc)
            {
                u.hint
                    .set_text(&format!("{} · {err}", tr("Error al crear el borrador")));
            }
            let current = u.path.borrow().clone();
            let path = if let Some(path) = current.as_ref().filter(|_| !ask && !pdf) {
                path.clone()
            } else {
                let name = current
                    .as_ref()
                    .or(u.original.as_ref())
                    .and_then(|p| p.file_stem())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Documento");
                let ext = if pdf {
                    "pdf"
                } else {
                    let Some(ext) = save_format::choose(
                        &u.win,
                        &[("docx", "Microsoft Word"), ("odt", "OpenDocument · Writer")],
                        current.as_deref().or(u.original.as_deref()),
                    )
                    .await
                    else {
                        return;
                    };
                    ext
                };
                let suffix = if !pdf && u.original.is_some() && current.is_none() {
                    " - copia"
                } else {
                    ""
                };
                let chooser = gtk::FileDialog::builder()
                    .title(if pdf {
                        tr("Exportar PDF")
                    } else {
                        tr("Guardar como")
                    })
                    .initial_name(format!("{name}{suffix}.{ext}"))
                    .build();
                let Ok(file) = chooser.save_future(Some(&u.win)).await else {
                    return;
                };
                let Some(mut p) = file.path() else { return };
                if (if pdf {
                    save_format::extension(&p, &["pdf"])
                } else {
                    save_format::extension(&p, &["docx", "odt"])
                })
                .is_none()
                {
                    p.as_mut_os_string().push(format!(".{ext}"));
                    if p.exists() {
                        u.error("Ese nombre ya existe. Elige otro archivo.");
                        return;
                    }
                }
                p
            };
            if path
                .parent()
                .is_some_and(|p| same_file(p, &data().join("recovery")))
            {
                u.error("Elige una carpeta fuera de la zona de recuperación.");
                return;
            }
            if u.original.as_ref().is_some_and(|p| {
                same_file(p, &path)
                    || p.canonicalize()
                        .is_ok_and(|s| Some(s) == path.canonicalize().ok())
            }) {
                u.error(tr(
                    "Guarda una copia con otro nombre para proteger el original.",
                ));
                return;
            }
            if OPEN.with_borrow(|v| {
                v.iter().any(|other| {
                    !Rc::ptr_eq(other, &u)
                        && other
                            .original
                            .iter()
                            .chain(other.path.borrow().iter())
                            .any(|p| same_file(p, &path))
                })
            }) {
                u.error(
                    "El archivo está abierto en otra ventana. Guarda la copia con otro nombre.",
                );
                return;
            }
            let same = current.as_ref().is_some_and(|p| same_file(p, &path));
            let expected = if same {
                u.stamp.borrow().clone()
            } else {
                stamp(&path)
            };
            if same && (expected.is_none() || stamp(&path) != expected) {
                let alert=gtk::AlertDialog::builder().message(tr("El archivo cambió fuera de esta ventana"))
                    .detail(tr("Puedes abrir la versión del disco en otra ventana y conservar aquí tus cambios."))
                    .buttons([tr("Cancelar"),tr("Recargar en otra ventana"),tr("Guardar otra copia")]).cancel_button(0).default_button(2).build();
                match alert.choose_future(Some(&u.win)).await {
                    Ok(1) => match word::open(&path) {
                        Ok(d) => {
                            build(&u.app(), d, Some(path));
                        }
                        Err(err) => u.error(&err),
                    },
                    Ok(2) => u.save(true, pdf, exit),
                    _ => {}
                }
                return;
            }
            let odt = !pdf && save_format::extension(&path, &["odt"]).is_some();
            let mut warnings = u.e.borrow().now.doc.warnings.clone();
            if odt && !warnings.iter().any(|msg| msg == tr(odt::WARNING)) {
                warnings.push(tr(odt::WARNING).to_string());
            }
            if !warnings.is_empty() && (odt || pdf || ask || current.is_none() || !same) {
                let alert = gtk::AlertDialog::builder()
                    .message(if pdf {
                        tr("Exportar PDF")
                    } else {
                        tr("Guardar como")
                    })
                    .detail(warnings.iter().map(|s| tr(s)).collect::<Vec<_>>().join("\n\n"))
                    .buttons([tr("Cancelar"), tr("Guardar")])
                    .cancel_button(0)
                    .default_button(0)
                    .build();
                if alert.choose_future(Some(&u.win)).await != Ok(1) {
                    return;
                }
            }
            let result = {
                let e = u.e.borrow();
                if pdf {
                    e.book.pdf(&e.now.doc)
                } else {
                    if odt {
                        odt::encode(&e.now.doc)
                    } else {
                        word::checked_docx(&e.now.doc)
                    }
                }
            }
            .and_then(|b| {
                if same && !pdf {
                    save_versioned(&path, &b, expected.as_deref())
                } else {
                    checked_write(&path, &b, expected.as_deref())
                }
            });
            if let Err(e) = result {
                u.error(&e);
                return;
            }
            if pdf {
                u.hint.set_text(tr("PDF exportado"))
            } else {
                let mut e = u.e.borrow_mut();
                e.saved = e.now.doc.clone();
                drop(e);
                u.stamp.replace(result.unwrap());
                helion_core::home::remember("Helion Docs", &path);
                u.path.replace(Some(path));
                u.recovered.set(false);
                u.clear_draft();
                u.sync(false);
                u.hint.set_text(tr("Guardado"));
                if exit {
                    u.page.close()
                }
            }
        });
    }
    pub fn print(&self) {
        let e = self.e.borrow();
        let paper = e.book.paper(0);
        let setup = gtk::PageSetup::new();
        let size =
            gtk::PaperSize::new_custom("helion", paper.name(), paper.w, paper.h, gtk::Unit::Points);
        setup.set_paper_size(&size);
        let op = gtk::PrintOperation::new();
        helion_core::home::prepare_print(&op);
        op.set_use_full_page(true);
        op.set_default_page_setup(Some(&setup));
        op.set_current_page(e.page() as i32);
        op.set_n_pages(e.book.len() as i32);
        let doc = e.now.doc.clone();
        drop(e);
        let book = layout::Book::new(&doc);
        let papers: Vec<_> = (0..book.len()).map(|i| book.paper(i).clone()).collect();
        op.connect_request_page_setup(move |_, _, i, setup| {
            if let Some(p) = papers.get(i as usize) {
                setup.set_paper_size(&gtk::PaperSize::new_custom(
                    "helion",
                    p.name(),
                    p.w,
                    p.h,
                    gtk::Unit::Points,
                ));
            }
        });
        op.connect_draw_page(move |_, ctx, n| {
            let c = ctx.cairo_context();
            let k = (ctx.width() / book.paper(n as usize).w)
                .min(ctx.height() / book.paper(n as usize).h);
            c.scale(k, k);
            book.paint(&c, &doc, n as usize, 0..0, None)
        });
        if let Err(e) = op.run(gtk::PrintOperationAction::PrintDialog, Some(&self.win)) {
            self.error(&e.to_string())
        }
    }
    pub fn protect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let mut last = 0;
        glib::timeout_add_local(Duration::from_secs(8), move || {
            let Some(u) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if u.rev.get() != last {
                let e = u.e.borrow();
                if e.dirty() || u.recovered.get() {
                    match u.write_draft(&e.now.doc) {
                        Ok(_) => last = u.rev.get(),
                        Err(_) => u
                            .hint
                            .set_text(tr("No se pudo guardar la copia de recuperación")),
                    }
                } else {
                    u.clear_draft();
                    last = u.rev.get()
                }
            }
            glib::ControlFlow::Continue
        });
        let weak = Rc::downgrade(self);
        self.page.on_close(move || {
            if let Some(u) = weak.upgrade() {
                if u.e.borrow().dirty() || u.recovered.get() {
                    let dialog = gtk::AlertDialog::builder()
                        .message(tr("¿Guardar los cambios antes de cerrar?"))
                        .buttons([tr("Cancelar"), tr("Descartar"), tr("Guardar")])
                        .default_button(2)
                        .cancel_button(0)
                        .build();
                    glib::spawn_future_local(async move {
                        match dialog.choose_future(Some(&u.win)).await {
                            Ok(1) => {
                                let mut e = u.e.borrow_mut();
                                e.saved = e.now.doc.clone();
                                drop(e);
                                u.recovered.set(false);
                                u.page.close()
                            }
                            Ok(2) => u.save(false, false, true),
                            _ => {}
                        }
                    });
                    return glib::Propagation::Stop;
                }
                u.clear_draft();
                u.im.set_client_widget(None::<&gtk::Widget>);
                OPEN.with_borrow_mut(|v| v.retain(|other| !Rc::ptr_eq(other, &u)));
            }
            glib::Propagation::Proceed
        });
    }
}
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    a == b
        || matches!((a.metadata(),b.metadata()),(Ok(x),Ok(y)) if x.dev()==y.dev() && x.ino()==y.ino())
}
fn stamp(p: &Path) -> Option<String> {
    gio::File::for_path(p)
        .query_info(
            "etag::value",
            gio::FileQueryInfoFlags::NONE,
            gio::Cancellable::NONE,
        )
        .ok()?
        .etag()
        .map(|x| x.to_string())
}
fn save_versioned(p: &Path, b: &[u8], expected: Option<&str>) -> Result<Option<String>> {
    if expected.is_none() || stamp(p).as_deref() != expected {
        return Err("El archivo cambió en disco.".into());
    }
    let old = fs::read(p).map_err(|e| e.to_string())?;
    if old != b {
        crate::revisions::snapshot(p, &old)?;
    }
    checked_write(p, b, expected)
}
pub(crate) fn checked_write(p: &Path, b: &[u8], expected: Option<&str>) -> Result<Option<String>> {
    if expected.is_none() {
        let tmp = p.with_file_name(format!(".helion-{}", glib::uuid_string_random()));
        atomic(&tmp, b)?;
        let r = helion_core::publish::staged_new(&tmp, p);
        let _ = fs::remove_file(tmp);
        r.map_err(|e| e.to_string())?;
        return Ok(stamp(p));
    }
    gio::File::for_path(p)
        .replace_contents(
            b,
            expected,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        )
        .map(|x| x.map(|s| s.to_string()))
        .map_err(|e| e.to_string())
}
fn recover(app: &adw::Application, path: PathBuf) {
    if OPEN.with_borrow(|v| {
        v.iter().any(|u| {
            if u.backup == path {
                u.page.present();
                true
            } else {
                false
            }
        })
    }) {
        return;
    }
    match word::open(&path) {
        Ok(mut d) => {
            let details = fs::read_to_string(path.with_extension("info")).unwrap_or_default();
            let mut lines = details.lines();
            let source = lines.next().filter(|s| !s.is_empty()).map(PathBuf::from);
            d.warnings.extend(lines.map(str::to_owned));
            let u = build_with_backup(app, d, source, Some(path));
            u.hint.set_text(tr("Borrador recuperado · Guarda una copia"));
        }
        Err(e) => {
            if let Some(w) = app.active_window() {
                gtk::AlertDialog::builder()
                    .message(tr("No se pudo recuperar el borrador"))
                    .detail(tr(&e))
                    .build()
                    .show(Some(&w))
            }
        }
    }
}
impl Ui {
    fn clear_draft(&self) {
        let _ = fs::remove_file(&self.backup);
        let _ = fs::remove_file(self.backup.with_extension("info"));
    }
    fn write_draft(&self, d: &Doc) -> Result<()> {
        let path = self.path.borrow();
        let name = path
            .as_ref()
            .or(self.original.as_ref())
            .map(|p| p.to_string_lossy().replace('\n', " "))
            .unwrap_or_default();
        atomic(
            &self.backup.with_extension("info"),
            format!("{name}\n{}", d.warnings.join("\n")).as_bytes(),
        )?;
        atomic(&self.backup, &word::encode(d)?)
    }
    pub fn notice(&self) {
        let w = self.e.borrow().now.doc.warnings.iter().map(|s| tr(s)).collect::<Vec<_>>().join("\n• ");
        if !w.is_empty() {
            self.error(&format!("{}\n\n• {w}", tr("El original está protegido. Estos elementos pueden cambiar o perderse al guardar una copia.")))
        }
    }
    pub fn drafts(self: &Rc<Self>) {
        let mut files = fs::read_dir(data().join("recovery"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| is_draft(p) && !OPEN.with_borrow(|v| v.iter().any(|u| u.backup == *p)))
            .collect::<Vec<_>>();
        if files.is_empty() {
            return;
        }
        files.sort_by_cached_key(|p| {
            std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok())
        });
        let (win, body) = self.dialog("Recuperar borradores");
        body.append(&label("Documentos pendientes de guardar", "heading"));
        let list = Row::new(Vertical, 6);
        body.append(
            &ScrolledWindow::builder()
                .min_content_width(430)
                .max_content_height(350)
                .propagate_natural_height(true)
                .child(&list)
                .build(),
        );
        for p in files {
            let meta = fs::read_to_string(p.with_extension("info")).unwrap_or_default();
            let title = meta
                .lines()
                .next()
                .and_then(|s| Path::new(s).file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("Sin título");
            use std::os::unix::fs::MetadataExt;
            let time = p
                .metadata()
                .ok()
                .and_then(|m| glib::DateTime::from_unix_local(m.mtime()).ok())
                .and_then(|t| t.format("%d/%m/%Y · %H:%M").ok())
                .unwrap_or_default();
            let preview = word::open(&p)
                .map(|d| {
                    d.text
                        .chars()
                        .take(110)
                        .collect::<String>()
                        .replace(['\n', '\t'], " ")
                })
                .unwrap_or_else(|_| "No se pudo leer".into());
            let row = Row::new(Vertical, 4);
            for (s, c) in [
                (format!("{title}  ·  {time}"), "heading"),
                (preview, "dim-label"),
            ] {
                let l = label(&s, c);
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                l.set_max_width_chars(48);
                row.append(&l);
            }
            let weak = win.downgrade();
            let b = button(self, "Recuperar", "", move |u| {
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
                recover(&u.app(), p.clone())
            });
            b.set_child(Some(&row));
            list.append(&b);
        }
        win.present()
    }
}
#[test]
fn external_change() {
    let p = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    let tag = checked_write(&p, b"one", None).unwrap().unwrap();
    assert!(checked_write(&p, b"two", None).is_err());
    std::thread::sleep(Duration::from_millis(15));
    atomic(&p, b"external").unwrap();
    assert!(checked_write(&p, b"overwrite", Some(&tag)).is_err());
    assert_eq!(fs::read(&p).unwrap(), b"external");
    fs::remove_file(p).unwrap();
}

#[test]
#[ignore = "requires an isolated GTK display and XDG_DATA_HOME"]
fn gtk_recovery() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.DocsTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let source = data().join(format!("{}.docx", glib::uuid_string_random()));
    fs::create_dir_all(data()).unwrap();
    let bytes = word::encode(&sample::example()).unwrap();
    fs::write(&source, &bytes).unwrap();
    let u = build(&app, word::open(&source).unwrap(), Some(source.clone()));
    u.change(false, |s| {
        s.replace("Edición ");
        s.doc().warnings.push("Comentarios".into());
        for _ in 0..2 {
            let pic = cairo::ImageSurface::create(cairo::Format::ARgb32, 60, 40).unwrap();
            let mut png = vec![];
            pic.write_to_png(&mut png).unwrap();
            let pos = s.pos;
            s.replace("\u{fffc}");
            s.doc().images.insert(pos, word::image(&png, 200.).unwrap());
        }
    });
    u.write_draft(&u.e.borrow().now.doc).unwrap();
    let backup = u.backup.clone();
    OPEN.with_borrow_mut(|v| v.clear());
    drop(u);
    recover(&app, backup.clone());
    let u = OPEN.with_borrow(|v| v[0].clone());
    assert!(is_draft(&backup));
    assert!(u.recovered.get());
    assert!(u.e.borrow().now.doc.text.starts_with("Edición "));
    assert_eq!(u.e.borrow().now.doc.images.len(), 2);
    assert!(
        u.e.borrow()
            .now
            .doc
            .warnings
            .contains(&"Comentarios".into())
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);
    fs::remove_file(source).unwrap();
    assert!(backup.exists());
    u.win.set_default_size(920, 690);
    for cmd in [
        "Buscar",
        "Enlace",
        "Ayuda",
        "Ortografía",
        "Sección",
        "Columnas",
        "Párrafo",
        "Encabezado y pie",
        "Regla",
        "Marcas ¶",
        "Estilos",
        "Multinivel",
        "Plantillas",
        "Guardar plantilla",
    ] {
        u.command(cmd);
    }
    u.edit_style(Some("Heading1".into()), false);
    u.edit_style(None, true);
    let cb = u.area.clipboard();
    let html = glib::Bytes::from_static(
        "<b>Edición</b> <a href='https://example.org'>sitio</a>".as_bytes(),
    );
    cb.set_content(Some(&gdk::ContentProvider::for_bytes("text/html", &html)))
        .unwrap();
    let ctx = glib::MainContext::default();
    let rich = ctx.block_on(paste::rich(&cb)).unwrap();
    assert!(rich.doc.font(1).bold);
    assert_eq!(
        rich.doc.font(11).link.as_deref(),
        Some("https://example.org")
    );
    u.change(false, |s| s.paste(&rich));
    let d = u.e.borrow().now.doc.clone();
    let saved = data().join(format!("{}.docx", glib::uuid_string_random()));
    checked_write(&saved, &word::encode(&d).unwrap(), None).unwrap();
    let reopened = word::open(&saved).unwrap();
    assert_eq!(reopened.text, d.text);
    assert_eq!(reopened.images.len(), 2);
    assert!(
        reopened
            .spans
            .iter()
            .any(|s| s.style.link.as_deref() == Some("https://example.org"))
    );
    fs::remove_file(saved).unwrap();
    for _ in 0..40 {
        ctx.iteration(false);
    }
    let at = *u.e.borrow().now.doc.images.keys().next().unwrap();
    u.go(at, false);
    for cmd in [
        "Forma",
        "Gráfico",
        "Editar objeto",
        "Cuadro de texto",
        "Pie de imagen",
    ] {
        u.command(cmd)
    }
    for _ in 0..100 {
        ctx.iteration(false);
    }
    u.change(false, |s| s.insert_table("Uno\tDos\nTres\tCuatro"));
    for cmd in [
        "Estilos de tabla",
        "Opciones de fila",
        "Filas",
        "Columnas de tabla",
        "Distribuir",
    ] {
        u.table_command(cmd);
    }
    for _ in 0..50 {
        ctx.iteration(false);
    }
    u.command("Esquema");
    assert!(u.show_outline.get());
    u.command("Esquema");
    u.go(0, false);
    u.command("Índice");
    u.command("Actualizar · F9");
    for cmd in [
        "Marcador",
        "Nota al pie",
        "Nota al final",
        "Cita",
        "Referencia cruzada",
        "Numerar pie",
    ] {
        u.command(cmd)
    }
    for _ in 0..80 {
        ctx.iteration(false);
    }
    u.go(0, false);
    u.change(false, |s| {
        s.doc().review.track = true;
        s.replace("Edición ");
        s.doc().review.comments.push(crate::revisions::Thread {
            range: 0..8,
            posts: vec![crate::revisions::Post {
                by: crate::revisions::By::now(),
                text: "Revisar".into(),
            }],
            resolved: false,
        });
    });
    for cmd in [
        "Comentarios",
        "Cambios",
        "Comparar vistas",
        "Autor",
        "Comentar",
    ] {
        u.command(cmd)
    }
    for _ in 0..100 {
        ctx.iteration(false);
    }
    u.clear_draft();
}

#[test]
fn version_roundtrip() {
    let path = std::env::temp_dir().join(format!("{}.docx", glib::uuid_string_random()));
    let mut s = State::default();
    s.replace("Antes");
    let original = word::encode(&s.doc).unwrap();
    let tag = checked_write(&path, &original, None).unwrap();
    s.replace(" y después");
    let next = word::encode(&s.doc).unwrap();
    save_versioned(&path, &next, tag.as_deref()).unwrap();
    let dir = crate::revisions::version_dir(&path);
    let list = fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(list.len(), 1);
    assert_eq!(word::open(&list[0]).unwrap().text, "Antes");
    assert_eq!(fs::read(&path).unwrap(), next);
    assert!(save_versioned(&path, &original, Some("stale")).is_err());
    assert_eq!(fs::read(&path).unwrap(), next);
    fs::remove_file(path).unwrap();
    fs::remove_file(&list[0]).unwrap();
    fs::remove_dir(dir).unwrap();
}

pub(crate) fn visual(book: &crate::layout::Book, d: &Doc) -> Result<Vec<u8>> {
    use helion_core::visual_odf::*;
    let mut copy = CopyBook::new(Format::Text)?;
    for n in 0..book.len() {
        let p = book.paper(n);
        copy.page(p.w, p.h, |c| book.paint(c, d, n, 0..0, None))?;
    }
    copy.finish()
}

#[test]
fn new_docx_no_clobber() {
    // A portal grant can name one file rather than an entire directory.
    let path = std::env::var_os("HELION_TEST_NEW_DOCX")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("{}.docx", glib::uuid_string_random()))
        });
    let bytes = word::encode(&Doc::default()).unwrap();
    checked_write(&path, &bytes, None).unwrap();
    word::open(&path).unwrap();
    assert!(checked_write(&path, b"replacement", None).is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    if std::env::var_os("HELION_TEST_NEW_DOCX").is_none() {
        fs::remove_file(path).unwrap();
    }
}
