use super::*;
use std::{
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

pub fn compatibility<'a>(
    names: impl Iterator<Item = std::borrow::Cow<'a, str>>,
) -> Vec<&'static str> {
    let mut items = std::collections::BTreeSet::new();
    for name in names {
        let lower = name.to_ascii_lowercase();
        for (prefix, feature) in [
            ("xl/externallinks/", "Vínculos a otros libros"),
            ("xl/macrosheets/", "Hojas de macros de Excel 4.0"),
            ("xl/pivottables/", "Tablas dinámicas nativas de Excel"),
            ("xl/slicers/", "Segmentaciones de datos"),
            ("xl/activex/", "Controles ActiveX"),
            ("xl/connections.xml", "Conexiones de datos"),
            ("xl/embeddings/", "Objetos incrustados"),
            ("xl/media/", "Imágenes o multimedia"),
            ("xl/threadedcomments/", "Comentarios en conversación"),
            ("_xmlsignatures/", "Firmas digitales"),
        ] {
            if lower.starts_with(prefix) {
                items.insert(feature);
            }
        }
    }
    items.into_iter().collect()
}
pub(crate) fn import(path: &Path, stage: &Progress<'_>) -> Res<Book> {
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "xlsx" | "xlsm" | "ods" | "ots" | "csv" | "tsv"
    ) {
        return Err("Elige un archivo XLSX, XLSM, ODS, OTS, CSV o TSV.".into());
    }
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = vec![0; 512 * 1024];
    loop {
        stage("Leyendo el archivo…")?;
        let n = file.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
    if matches!(ext.as_str(), "ods" | "ots") {
        ods::read(&bytes, stage)
    } else if ext == "xlsx" || ext == "xlsm" {
        read_xlsx(&bytes, stage)
    } else {
        csv_book(&bytes, ext == "tsv", stage)
    }
}
// Capture the version before reading, never after parsing or waiting for GTK.
// A missing version means we can only offer Save As for the imported book.
fn open_versioned(path: &Path, stage: &Progress<'_>) -> Res<(Book, Option<String>)> {
    let stamp = gio::File::for_path(path)
        .query_info(
            gio::FILE_ATTRIBUTE_ETAG_VALUE,
            gio::FileQueryInfoFlags::NONE,
            gio::Cancellable::NONE,
        )
        .ok()
        .and_then(|info| info.etag())
        .map(|v| v.to_string());
    Ok((import(path, stage)?, stamp))
}

pub fn open(app: &adw::Application, path: PathBuf) {
    if let Some(u) = OPEN.with_borrow(|v| {
        v.iter()
            .find(|u| u.path.borrow().as_ref() == Some(&path))
            .cloned()
    }) {
        u.page.present();
        return;
    }
    start(app, path, None);
}

pub fn start(
    app: &adw::Application,
    path: PathBuf,
    draft: Option<recovery::Draft>,
) -> ApplicationWindow {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let panel = Row::new(Vertical, 12);
    for setter in [
        Row::set_margin_bottom,
        Row::set_margin_start,
        Row::set_margin_end,
        Row::set_margin_top,
    ] {
        setter(&panel, 22)
    }
    let title = label(&name);
    title.add_css_class("title-3");
    title.set_max_width_chars(38);
    panel.append(&title);
    let spinner = gtk::Spinner::new();
    spinner.start();
    panel.append(&spinner);
    let status = label(tr("Abriendo libro…"));
    panel.append(&status);
    let cancel = Button::with_label(tr("Cancelar"));
    panel.append(&cancel);
    let window = ApplicationWindow::builder()
        .application(app)
        .title(tr("Abrir libro"))
        .default_width(360)
        .resizable(false)
        .child(&panel)
        .build();
    let weak = window.downgrade();
    cancel.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    let (send, recv) = std::sync::mpsc::channel();
    let now = Instant::now();
    let file = path.clone();
    let task = gio::spawn_blocking(move || {
        open_versioned(&file, &|s| {
            send.send(s).map_err(|_| "Cancelado".to_string())
        })
    });
    // Dropping the receiver stops the worker at the next phase boundary.
    let w = window.clone();
    let app = app.clone();
    window.present();
    glib::spawn_future_local(async move {
        let result = task
            .await
            .unwrap_or_else(|_| Err("No se pudo interpretar este libro".into()));
        if !w.is_visible() || draft.as_ref().is_some_and(|d| !d.available()) {
            w.close();
            return;
        }
        match result {
            Ok((m, etag)) => {
                // Sheets writes XLSX and ODS, so Save writes those files in place.
                // Other formats and recovered drafts keep the save-a-copy flow.
                let in_place = draft.is_none()
                    && etag.is_some()
                    && m.macros.is_none()
                    && save_format::extension(&path, &["xlsx", "ods"]).is_some();
                let source = match &draft {
                    Some(d) => d.source(),
                    None => {
                        helion_core::home::remember("Helion Sheets", &path);
                        save_format::extension(&path, &["ots"])
                            .is_none()
                            .then_some(path.clone())
                    }
                };
                let u = build(&app, m, source.filter(|_| !in_place));
                if in_place {
                    u.stamp.replace(etag);
                    u.path.replace(Some(path));
                    u.caption();
                }
                if let Some(d) = draft {
                    u.recovery.adopt(d);
                    u.dirty.set(true);
                    u.caption();
                    u.error("Libro recuperado   ·   Guarda una copia para conservarlo");
                } else {
                    let book = u.book.borrow();
                    let note = if diagnostics::needs_review(&book) {
                        "Fórmulas → Revisar cálculos"
                    } else if book.macros.is_some() {
                        "VBA · Alt+F8 para leer macros · Copias y recuperación sin código"
                    } else if !book.compatibility.is_empty() {
                        "Revisa Archivo → Compatibilidad antes de guardar"
                    } else if in_place {
                        "Listo"
                    } else {
                        "Guarda una copia"
                    };
                    u.error(&format!(
                        "{} {:.2} s   ·   {}",
                        tr("Importado en"), now.elapsed().as_secs_f64(), tr(note)
                    ));
                    drop(book);
                    let warning = u.book.borrow_mut().number_warning.take();
                    if warning.is_some() {
                        u.number_dialog(warning)
                    } else {
                        recovery::offer(&u);
                    }
                }
            }
            Err(e) => {
                let u = OPEN
                    .with_borrow(|v| v.last().cloned())
                    .unwrap_or_else(|| build(&app, blank(), None));
                u.alert(&e)
            }
        }
        w.close();
    });
    let weak = window.downgrade();
    glib::timeout_add_local(Duration::from_millis(60), move || {
        if !weak.upgrade().is_some_and(|w| w.is_visible()) {
            return glib::ControlFlow::Break;
        }
        if let Some(s) = recv.try_iter().last() {
            status.set_text(tr(s))
        }
        glib::ControlFlow::Continue
    });
    window
}
impl Ui {
    pub fn app(&self) -> adw::Application {
        self.win.application().unwrap().downcast().unwrap()
    }
    pub fn alert(&self, msg: &str) {
        gtk::AlertDialog::builder()
            .message(tr("Helion Sheets"))
            .detail(tr(msg))
            .build()
            .show(Some(&self.win))
    }
    fn compatibility_summary(&self) -> String {
        let book = self.book.borrow();
        if book.macros.is_none() && book.compatibility.first() == Some(&tr(ods::WARNING)) {
            let mut detail = tr(ods::WARNING).to_string();
            if book.compatibility.len() > 1 {
                detail.push_str(&format!(
                    "\n\n{}\n• {}",
                    tr("Puede perderse al guardar"),
                    book.compatibility[1..].iter().map(|s| tr(s)).collect::<Vec<_>>().join("\n• ")
                ));
            }
            return detail;
        }
        let mut lines = Vec::new();
        match &book.macros{
            Some(Ok(ms))=>lines.push(format!("VBA · {} (Alt+F8)\n{}",ms.len(),tr("Las copias y la recuperación no incluyen macros."))),
            Some(Err(e))=>lines.push(format!("VBA · {e}\n{}",tr("Las copias y la recuperación no incluyen macros."))),
            None=>()
        }
        if book
            .compatibility
            .contains(&"Tablas dinámicas nativas de Excel")
        {
            let sheets = book
                .get_worksheets_properties()
                .into_iter()
                .enumerate()
                .filter_map(|(s, w)| {
                    book.settings(s as u32)?
                        .pivot
                        .as_ref()
                        .map(|p| format!("{}!{}", w.name, addr(p.offset.0 + 1, p.offset.1 + 1)))
                })
                .collect::<Vec<_>>();
            if !sheets.is_empty() {
                lines.push(format!("{} → {} · {}", tr("Datos"), tr("Actualizar resumen"), sheets.join(", ")));
            }
            lines.push(tr("XLSX reconstruye las tablas compatibles y sus cachés con datos locales. Las demás solo conservan las celdas visibles. Usa encabezados únicos y completos.").into());
        }
        if !book.compatibility.is_empty() {
            let features = book.compatibility.iter().map(|key| tr(key)).collect::<Vec<_>>();
            lines.push(format!("{}\n\n• {}", tr("Puede perderse al guardar"), features.join("\n• ")));
        }
        if diagnostics::needs_review(&book) {
            lines.push(format!("{} → {}", tr("Fórmulas"), tr("Revisar cálculos")));
        }
        if lines.is_empty() {
            lines.push(
                tr("No se detectaron elementos de riesgo conocidos. La comprobación es parcial.")
                    .into(),
            )
        }
        lines.push(tr("Conserva el archivo original para usar todas las funciones de Excel.").into());
        lines.join("\n\n")
    }
    pub fn compatibility_report(&self) {
        self.alert(&self.compatibility_summary())
    }
    pub fn open(self: &Rc<Self>) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let f = gtk::FileFilter::new();
            f.set_name(Some("Excel · OpenDocument · CSV · TSV"));
            for ext in ["xlsx", "xlsm", "ods", "ots", "csv", "tsv"] {
                f.add_suffix(ext)
            }
            let d = gtk::FileDialog::builder()
                .title(tr("Abrir libro"))
                .default_filter(&f)
                .build();
            if let Ok(file) = d.open_future(Some(&u.win)).await
                && let Some(p) = file.path()
            {
                open(&u.app(), p)
            }
        });
    }
    async fn save_inner(&self, ask: bool, csv: bool) -> Res<bool> {
        if !self.commit() {
            return Ok(false);
        }
        let path = self.path.borrow().clone().filter(|_| !ask && !csv);

        let path = if let Some(p) = path {
            p
        } else {
            let current = self.path.borrow().clone();
            let ext = if csv {
                "csv"
            } else {
                let Some(ext) = save_format::choose(
                    &self.win,
                    &[("xlsx", "Microsoft Excel"), ("ods", "OpenDocument · Calc")],
                    current.as_deref().or(self.original.as_deref()),
                )
                .await
                else {
                    return Ok(false);
                };
                ext
            };
            let name = current
                .as_ref()
                .or(self.original.as_ref())
                .as_deref()
                .and_then(|p| p.file_stem()?.to_str())
                .map(|v| format!("{v} - {}", tr("Copia")))
                .unwrap_or_else(|| "Libro".into());
            let dialog = gtk::FileDialog::builder()
                .title(tr(if csv {
                    "Exportar hoja activa"
                } else {
                    "Guardar libro"
                }))
                .initial_name(format!("{name}.{ext}"))
                .build();
            let Ok(file) = dialog.save_future(Some(&self.win)).await else {
                return Ok(false);
            };
            let mut p = file.path().ok_or("Elige una carpeta local")?;
            if (if csv {
                save_format::extension(&p, &["csv"])
            } else {
                save_format::extension(&p, &["xlsx", "ods"])
            })
            .is_none()
            {
                p.as_mut_os_string().push(format!(".{ext}"));
                if p.exists() {
                    return Err("Ese nombre ya existe. Elige otro.".into());
                }
            }
            p
        };
        if self
            .original
            .as_ref()
            .is_some_and(|p| save_format::same_file(p, &path))
        {
            return Err(tr("Guarda una copia con otro nombre para proteger el original.").into());
        }
        let file = gio::File::for_path(&path);
        let expected = if self.path.borrow().as_ref() == Some(&path) {
            Some(self.stamp.borrow().clone().ok_or_else(|| {
                tr("Guarda una copia con otro nombre para proteger el original.").to_string()
            })?)
        } else {
            None
        };
        let ods = !csv && save_format::extension(&path, &["ods"]).is_some();
        let macros = self.book.borrow().macros.is_some();
        let risks = macros || !self.book.borrow().compatibility.is_empty();
        // Warn once per file: on Save As, on export, and on the first save to a path.
        if (ods || risks) && (ask || csv || !self.confirmed.get()) {
            let mut detail = if risks {
                self.compatibility_summary()
            } else {
                String::new()
            };
            if ods && !detail.contains(tr(ods::WARNING)) {
                if !detail.is_empty() {
                    detail.push_str("\n\n")
                }
                detail.push_str(tr(ods::WARNING));
            }
            let confirm = gtk::AlertDialog::builder()
                .message(if macros {
                    tr("Guardar una copia sin macros")
                } else if ask || csv || self.path.borrow().as_ref() != Some(&path) {
                    tr("Guardar como")
                } else {
                    tr("Guardar")
                })
                .detail(detail)
                .buttons([
                    tr("Cancelar"),
                    if macros {
                        tr("Guardar sin macros")
                    } else {
                        tr("Guardar")
                    },
                ])
                .cancel_button(0)
                .default_button(0)
                .build();
            if !matches!(confirm.choose_future(Some(&self.win)).await, Ok(1)) {
                return Ok(false);
            }
        }
        let bytes = if csv {
            let m = self.book.borrow();
            let s = self.sheet.get();
            let (r, c) = dim(&m, s);
            delimited(&m, &area(s, 1, 1, r, c), b';')?
        } else {
            if ods {
                ods::encode(&self.book.borrow())?
            } else {
                encode_named(
                    &self.book.borrow(),
                    path.file_name()
                        .and_then(|v| v.to_str())
                        .unwrap_or("Libro.xlsx"),
                )?
            }
        };
        let tag = file
            .replace_contents(
                &bytes,
                expected.as_deref(),
                true,
                gio::FileCreateFlags::PRIVATE,
                gio::Cancellable::NONE,
            )
            .map_err(|e| e.to_string())?;
        if !csv {
            helion_core::home::remember("Helion Sheets", &path);
            self.path.replace(Some(path));
            self.stamp.replace(tag.map(|v| v.to_string()));
            self.confirmed.set(true);
            self.dirty.set(false);
            self.recovery.clear();
            self.caption();
        }
        self.error(if csv {
            "Hoja exportada a CSV"
        } else {
            "Guardado"
        });
        Ok(true)
    }
    pub fn save(self: &Rc<Self>, ask: bool, csv: bool, close: bool) {
        if self.saving.replace(true) {
            return;
        }
        let u = self.clone();
        glib::spawn_future_local(async move {
            let res = u.save_inner(ask, csv).await;
            u.saving.set(false);
            match res {
                Ok(true) if close => {
                    u.allow_close.set(true);
                    u.page.close()
                }
                Err(e) => u.alert(&e),
                _ => {}
            }
        });
    }
    pub fn closing(self: &Rc<Self>) -> glib::Propagation {
        if self.saving.get() {
            return glib::Propagation::Stop;
        }
        if self.allow_close.get() || (!self.dirty.get() && !self.editing.get()) {
            self.recovery.clear();
            OPEN.with_borrow_mut(|v| v.retain(|u| !Rc::ptr_eq(u, self)));
            return glib::Propagation::Proceed;
        }
        let u = self.clone();
        glib::spawn_future_local(async move {
            let d = gtk::AlertDialog::builder()
                .message(tr("¿Guardar los cambios del libro?"))
                .buttons([tr("Cancelar"), tr("Descartar"), tr("Guardar")])
                .default_button(2)
                .cancel_button(0)
                .build();
            match d.choose_future(Some(&u.win)).await {
                Ok(1) => {
                    u.allow_close.set(true);
                    u.page.close()
                }
                Ok(2) => u.save(false, false, true),
                _ => {}
            }
        });
        glib::Propagation::Stop
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_and_tsv() {
        let bytes = b"ID\tZona, comentario, nota\n1\tA,B,C\n";
        let m = csv_book(bytes, true, &|_| Ok(())).unwrap();
        assert_eq!(value(&m, 0, 2, 2), "A,B,C");
        let stop = |_: &'static str| -> Res<()> { Err("cancelado".into()) };
        assert!(matches!(csv_book(bytes,true,&stop),Err(e) if e=="cancelado"));
        let calls = Cell::new(0);
        let result = read_xlsx(include_bytes!("../Ventas.xlsx"), &|_| {
            calls.set(calls.get() + 1);
            if calls.get() == 3 {
                Err("cancelado".into())
            } else {
                Ok(())
            }
        });
        assert!(matches!(result,Err(e) if e=="cancelado"));
    }
    #[test]
    fn large_import() {
        let mut data = String::from("Id;Unidad;Valor;Total\n");
        for r in 2..=25001 {
            data.push_str(&format!("{r};2;3;=B{r}*C{r}\n"));
        }
        let start = Instant::now();
        let mut m = csv_book(data.as_bytes(), false, &|_| Ok(())).unwrap();
        let elapsed = start.elapsed();
        let t = Instant::now();
        m.evaluate();
        let recalc = t.elapsed();
        assert_eq!(dim(&m, 0), (25001, 4));
        assert_eq!(value(&m, 0, 25001, 4), "6");
        let t = Instant::now();
        let snapshot = m.snapshot();
        let clone = t.elapsed();
        let bytes = snapshot().unwrap();
        let t = Instant::now();
        let n = decode(&bytes).unwrap();
        eprintln!(
            "100004 celdas · CSV {elapsed:?} · cálculo {recalc:?} · captura {clone:?} · XLSX {:?}",
            t.elapsed()
        );
        assert_eq!(value(&n, 0, 25001, 4), "6");
    }
}

#[test]
fn office_interop() {
    let Some(root) = std::env::var_os("SHEETS_OFFICE_FIXTURES").map(PathBuf::from) else {
        return;
    };
    for (file, sheets, total) in [
        ("Presupuesto", 1, 3733.),
        ("Ventas", 1, 75.),
        ("Resumen", 2, 75.),
    ] {
        let name = format!("{file}.xlsx");
        let m = import(&root.join(&name), &|_| Ok(())).unwrap_or_else(|e| panic!("{file}: {e}"));
        let bytes = encode(&m).unwrap();
        let copy = decode(&bytes).unwrap();
        for b in [&m, &copy] {
            assert_eq!(b.get_worksheets_properties().len(), sheets);
            assert_eq!(
                b.get_model().get_cell_value_by_index(0, 7, 5).unwrap(),
                CellValue::Number(total)
            );
        }
        if let Some(out) = std::env::var_os("SHEETS_OFFICE_OUTPUT") {
            let mut f = fs::File::create_new(PathBuf::from(out).join(name)).unwrap();
            std::io::Write::write_all(&mut f, &bytes).unwrap();
        }
    }
}

#[test]
#[ignore = "Necesita una pantalla GTK aislada"]
fn save_writes_opened_xlsx_in_place() {
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsSaveTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let dir = std::env::temp_dir().join(format!("helion-save-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Libro.xlsx");
    let mut m = empty();
    m.set_user_input(0, 1, 1, "antes").unwrap();
    fs::write(&path, encode(&m).unwrap()).unwrap();
    let settle = || {
        for _ in 0..24 {
            let ctx = glib::MainContext::default();
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let before = OPEN.with_borrow(|o| o.len());
    open(&app, path.clone());
    for _ in 0..20 {
        settle();
        if OPEN.with_borrow(|o| o.len()) > before {
            break;
        }
    }
    let u = OPEN.with_borrow(|o| o.last().unwrap().clone());
    assert_eq!(u.path.borrow().as_ref(), Some(&path));
    u.book
        .borrow_mut()
        .set_user_input(0, 1, 1, "después")
        .unwrap();
    u.dirty.set(true);
    let ctx = glib::MainContext::default();
    // Save without a file dialog, into the opened file.
    assert_eq!(ctx.block_on(u.save_inner(false, false)), Ok(true));
    let saved = decode(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value(&saved, 0, 1, 1), "después");
    assert!(!u.dirty.get());
    // Another program changes the file. Save must not overwrite it.
    std::thread::sleep(Duration::from_millis(1100));
    fs::write(&path, encode(&m).unwrap()).unwrap();
    u.book.borrow_mut().set_user_input(0, 1, 1, "otra").unwrap();
    assert!(ctx.block_on(u.save_inner(false, false)).is_err());
    let kept = decode(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value(&kept, 0, 1, 1), "antes");
    u.allow_close.set(true);
    u.page.close();
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changes_during_import_do_not_authorize_overwriting_newer_bytes() {
    let path = std::env::temp_dir().join(format!("{}.xlsx", glib::uuid_string_random()));
    let original = encode(&empty()).unwrap();
    let mut newer = empty();
    newer.set_user_input(0, 1, 1, "external").unwrap();
    let changed = encode(&newer).unwrap();
    fs::write(&path, &original).unwrap();
    let file = gio::File::for_path(&path);
    let (book, stamp) = open_versioned(&path, &|stage| {
        if stage == "Leyendo hojas y fórmulas…" {
            // The reader already has its byte snapshot, but has not decoded it.
            std::thread::sleep(Duration::from_millis(1100));
            fs::write(&path, &changed).unwrap();
        }
        Ok(())
    }).unwrap();
    assert_eq!(value(&book, 0, 1, 1), "");
    let error = file.replace_contents(
        &original, Some(&stamp.unwrap()), true, gio::FileCreateFlags::PRIVATE,
        gio::Cancellable::NONE,
    ).unwrap_err();
    assert!(error.matches(gio::IOErrorEnum::WrongEtag));
    assert_eq!(fs::read(&path).unwrap(), changed);
    fs::remove_file(path).unwrap();
}
