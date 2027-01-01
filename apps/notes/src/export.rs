mod book;
use super::*;
use std::sync::{Arc, OnceLock};
use webkit6::prelude::*;

const PRINT: &str = r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none';img-src data:;style-src 'unsafe-inline'">
<style>
*{-webkit-print-color-adjust:exact;print-color-adjust:exact;box-sizing:border-box}
body{max-width:none;margin:0;padding:0;color:#242432;background:white;font:11pt/1.5 "Liberation Sans","DejaVu Sans",sans-serif;overflow-wrap:anywhere}
h1{font-size:22pt;line-height:1.18;margin:0 0 5mm;padding:0 0 4mm;border-bottom:1px solid #dedce6}
h1,h3{break-after:avoid}
article{orphans:2;widows:2}
figure,article>div,tr,img{break-inside:avoid;page-break-inside:avoid}
figure{margin:3mm 0;text-align:center}
img{max-width:100%;max-height:210mm;object-fit:contain}
.cover{height:34mm;overflow:hidden;border-radius:9px;margin-bottom:6mm}.cover img{width:100%;height:100%;display:block;object-fit:cover}
pre{white-space:pre-wrap;overflow-wrap:anywhere;padding:3mm;background:#f3f3f7;font-size:9.5pt;border-radius:6px}
table{table-layout:fixed;width:100%;font-size:10pt;margin:3mm 0}
td,th{padding:1.7mm;overflow-wrap:anywhere;vertical-align:top}
</style>"#;
fn html(p: &Page) -> String {
    let cover = if p.cover {
        let png = library::art(p).save_to_png_bytes();
        format!(
            "<div class='cover'><img style='{}' alt='' src='data:image/png;base64,{}'></div>",
            p.crop.print_style(),
            glib::base64_encode(&png)
        )
    } else {
        String::new()
    };
    p.html().replacen("<h1>", &format!("{PRINT}{cover}<h1>"), 1)
}
struct Temp(gio::File);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = self.0.delete(gio::Cancellable::NONE);
    }
}
fn printer() -> Result<String, String> {
    // Refuse to fall back to a default (potentially physical) printer.
    let found = Arc::new(OnceLock::new());
    let localized = glib::dgettext(Some("gtk40"), "Print to File").to_string();
    let capture = found.clone();
    gtk::enumerate_printers(
        move |p| {
            if p.is_virtual()
                && p.accepts_pdf()
                && (p.name() == "Print to File" || p.name().as_str() == localized)
            {
                let _ = capture.set(p.name().to_string());
                true
            } else {
                false
            }
        },
        true,
    );
    found
        .get()
        .cloned()
        .ok_or(tr("GTK no encontró la impresora virtual de archivos.").into())
}
async fn print_html(html: &str, name: &str) -> Result<Vec<u8>, String> {
    glib::future_with_timeout(Duration::from_secs(90), print_sheet(html, name))
        .await
        .map_err(|_| tr("Tiempo de exportación agotado."))?
}
async fn print_sheet(html: &str, name: &str) -> Result<Vec<u8>, String> {
    let (file, stream) =
        gio::File::new_tmp(Some("helion-XXXXXX.pdf")).map_err(|e| e.to_string())?;
    let tmp = Temp(file);
    stream
        .close(gio::Cancellable::NONE)
        .map_err(|e| e.to_string())?;
    let web = webkit6::WebView::new();
    let settings = webkit6::Settings::new();
    settings.set_enable_javascript(false);
    settings.set_print_backgrounds(true);
    web.set_settings(&settings);
    let setup = gtk::PageSetup::new();
    setup.set_paper_size(&gtk::PaperSize::new(Some("iso_a4")));
    setup.set_top_margin(17., gtk::Unit::Mm);
    setup.set_bottom_margin(17., gtk::Unit::Mm);
    setup.set_left_margin(18., gtk::Unit::Mm);
    setup.set_right_margin(18., gtk::Unit::Mm);
    let print = gtk::PrintSettings::new();
    print.set_printer(name);
    print.set("output-file-format", Some("pdf"));
    print.set("output-uri", Some(&tmp.0.uri()));
    let (tx, rx) = futures_channel::oneshot::channel();
    let done = Rc::new(RefCell::new(Some(tx)));
    let finish = move |res: Result<(), String>| {
        if let Some(tx) = done.borrow_mut().take() {
            let _ = tx.send(res);
        }
    };
    let (tx, rxload) = futures_channel::oneshot::channel();
    let loaded = Rc::new(RefCell::new(Some(tx)));
    let failed = loaded.clone();
    web.connect_load_failed(move |_, _, _, e| {
        if let Some(tx) = failed.borrow_mut().take() {
            let _ = tx.send(Err(e.to_string()));
        }
        true
    });
    web.connect_load_changed(move |_, event| {
        if event == webkit6::LoadEvent::Finished
            && let Some(tx) = loaded.borrow_mut().take()
        {
            let _ = tx.send(Ok(()));
        }
    });
    web.load_html(html, None);
    rxload
        .await
        .map_err(|_| tr("Error al cargar la página."))??;
    let op = webkit6::PrintOperation::new(&web);
    op.set_page_setup(&setup);
    op.set_print_settings(&print);
    let error = finish.clone();
    op.connect_failed(move |_, e| error(Err(e.to_string())));
    op.connect_finished(move |_| finish(Ok(())));
    op.print();
    rx.await.map_err(|_| tr("No se completó la impresión."))??;
    let (data, _) = tmp
        .0
        .load_contents_future()
        .await
        .map_err(|e| e.to_string())?;
    if !data.starts_with(b"%PDF-") || !data.trim_ascii_end().ends_with(b"%%EOF") {
        return Err(tr("El PDF generado está incompleto.").into());
    }
    Ok(data.to_vec())
}
async fn write(
    file: &gio::File,
    chapters: &[book::Chapter],
    as_pdf: bool,
    exclusive: bool,
) -> Result<(), String> {
    let bytes = if as_pdf {
        book::render(chapters).await?
    } else {
        chapters[0].page.html().into_bytes()
    };
    if exclusive {
        let stream = file
            .create_future(gio::FileCreateFlags::PRIVATE, glib::Priority::DEFAULT)
            .await
            .map_err(|e| e.to_string())?;
        let (_, _, failure) = stream
            .write_all_future(bytes, glib::Priority::DEFAULT)
            .await
            .map_err(|(_, e)| e.to_string())?;
        stream
            .close_future(glib::Priority::DEFAULT)
            .await
            .map_err(|e| e.to_string())?;
        if let Some(e) = failure {
            return Err(e.to_string());
        }
    } else {
        file.replace_contents_future(
            bytes,
            None,
            false,
            gio::FileCreateFlags::REPLACE_DESTINATION,
        )
        .await
        .map_err(|(_, e)| e.to_string())?;
    }
    Ok(())
}
fn destination(file: &gio::File, ext: &str) -> Result<(gio::File, bool), String> {
    let mut name = file.basename().ok_or(tr("Elige un nombre de archivo."))?;
    match name.extension() {
        Some(current) if current.eq_ignore_ascii_case(ext) => Ok((file.clone(), false)),
        None => {
            name.set_extension(ext);
            Ok((
                file.parent().ok_or(tr("Elige una carpeta."))?.child(name),
                true,
            ))
        }
        _ => Err(format!("{} .{ext}", tr("Usa la extensión"))),
    }
}
pub fn choose(u: &Rc<Ui>, as_pdf: bool) {
    if !u.paper.is_visible() || !u.save() {
        return;
    }
    let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let chapters = book::branch(&u.lib.borrow(), as_pdf);
    let u = u.clone();
    glib::spawn_future_local(async move {
        let ext = if as_pdf { "pdf" } else { "html" };
        let filter = gtk::FileFilter::new();
        filter.add_suffix(ext);
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let dialog = gtk::FileDialog::builder()
            .title(if as_pdf {
                tr("Exportar a PDF")
            } else {
                tr("Exportar a HTML")
            })
            .modal(true)
            .filters(&filters)
            .initial_name(format!(
                "{}.{ext}",
                chapters[0].page.name().replace('/', "-")
            ))
            .build();
        let Ok(file) = dialog.save_future(Some(&win)).await else {
            return;
        };
        let (file, exclusive) = match destination(&file, ext) {
            Ok(dest) => dest,
            Err(e) => {
                gtk::AlertDialog::builder()
                    .message(e)
                    .build()
                    .show(Some(&win));
                return;
            }
        };
        u.status.set_text(tr("Exportando…"));
        let _hold = win.application().map(|app| app.hold());
        let result = write(&file, &chapters, as_pdf, exclusive).await;
        match result {
            Ok(()) => u.status.set_text(if as_pdf {
                "PDF exportado"
            } else {
                "HTML exportado"
            }),
            Err(e) => {
                u.status.set_text(tr("Error al exportar"));
                gtk::AlertDialog::builder()
                    .message(tr("No se pudo exportar la página"))
                    .detail(e)
                    .build()
                    .show(Some(&win))
            }
        }
    });
}
#[cfg(debug_assertions)]
pub fn demo(win: ApplicationWindow, mut page: Page, path: String) {
    glib::spawn_future_local(async move {
        let lib = Library::parse(include_bytes!("../engines/samples.json")).unwrap();
        page.crop = cover::Crop::example();
        for i in [3, 2] {
            let p = &lib.pages[i];
            page.text.push_str(&format!("\n\n{}\n", p.name()));
            let at = page.text.chars().count() as i32;
            page.text += &p.text;
            page.blocks
                .extend(p.blocks.iter().map(|(n, b)| (at + n, b.clone())));
        }
        page.text += "\n\nFin de la prueba de exportación.";
        let mut sample = lib;
        sample.pages = vec![
            page,
            Page {
                title: "Investigación & diseño".into(),
                text: "Primera subpágina".into(),
                parent: Some(0),
                card: true,
                cover: true,
                ..Default::default()
            },
            Page {
                title: "Conclusiones".into(),
                text: "Última sección".into(),
                parent: Some(0),
                ..Default::default()
            },
            Page {
                title: "Análisis".into(),
                text: "Página anidada".into(),
                parent: Some(1),
                ..Default::default()
            },
        ];
        sample.current = 0;
        if std::env::var_os("HELION_LONG").is_some() {
            for i in 0..18 {
                sample.pages.push(Page {
                    title: format!("{} {i}", tr("Notas adicionales")),
                    parent: Some(0),
                    ..Default::default()
                });
            }
        }
        match write(
            &gio::File::for_path(path),
            &book::branch(&sample, true),
            true,
            false,
        )
        .await
        {
            Ok(()) => {
                println!("PDF_OK")
            }
            Err(e) => eprintln!("PDF: {e}"),
        }
        win.close()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_extensions() {
        let file = gio::File::for_path("/tmp/Nota en español");
        let (target, new) = destination(&file, "pdf").unwrap();
        assert!(new);
        assert_eq!(
            target.basename().unwrap().to_str(),
            Some("Nota en español.pdf")
        );
        assert!(
            !destination(&gio::File::for_path("/tmp/Nota.PDF"), "pdf")
                .unwrap()
                .1
        );
        assert!(destination(&gio::File::for_path("/tmp/documentos.json"), "pdf").is_err());
    }
    #[test]
    fn printable_document() {
        let p = Page {
            title: "Título <prueba>".into(),
            text: "Fórmula".into(),
            styles: vec![("deco:focus:#a783f7".into(), 0, 7)],
            ..Default::default()
        };
        let s = html(&p);
        assert!(s.contains("Título &lt;prueba&gt;") && s.contains("border-left:4px solid #a783f7"));
        assert!(!s.contains("<div class='cover'"));
        assert!(!p.html().contains("print-color-adjust"));
    }
}
