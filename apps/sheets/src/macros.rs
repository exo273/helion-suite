//! Static inspection only. No VBA runtime, COM bridge or evaluation of source.
use super::*;
use std::io::{Cursor, Read, Seek};

const LIMIT_BYTES: u64 = 8 * 1024 * 1024;
#[derive(Clone)]
pub struct Module {
    name: String,
    source: String,
}
pub type Project = Res<std::sync::Arc<[Module]>>;
fn limited(r: impl Read) -> Res<Vec<u8>> {
    let mut b = Vec::new();
    r.take(LIMIT_BYTES + 1)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    if b.len() as u64 > LIMIT_BYTES {
        return Err("El módulo o proyecto supera 8 MiB.".into());
    }
    Ok(b)
}
fn project(bytes: Vec<u8>) -> Project {
    let p = calamine::vba::VbaProject::new(&mut Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut names = p.get_module_names();
    names.sort_unstable();
    let mut remaining = LIMIT_BYTES as usize;
    let mut modules = Vec::new();
    for name in names {
        let source = p.get_module(name).map_err(|e| e.to_string())?;
        remaining = remaining
            .checked_sub(source.len())
            .ok_or("El código supera 8 MiB.")?;
        modules.push(Module {
            name: name.into(),
            source: source.replace("\r\n", "\n"),
        });
    }
    modules.sort_by_key(|m| {
        !m.source
            .lines()
            .any(|l| l.to_ascii_lowercase().contains("sub "))
    });
    Ok(modules.into())
}
pub fn embedded<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> Option<Project> {
    let index = zip
        .file_names()
        .position(|n| n.is_ok_and(|v| v.eq_ignore_ascii_case("xl/vbaProject.bin")))?;
    Some(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let file = zip.by_index(index).map_err(|e| e.to_string())?;
            project(limited(file)?)
        }))
        .unwrap_or_else(|_| Err("Proyecto VBA ilegible".into())),
    )
}

#[test]
fn external_fixture() {
    let Ok(path) = std::env::var("SHEETS_XLSM_FIXTURE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let book = decode(&data).unwrap();
    let modules = book.macros.as_ref().unwrap().as_ref().unwrap();
    assert!(modules.iter().any(|m| !m.source.is_empty()));
    println!(
        "{:?}",
        modules
            .iter()
            .map(|m| (&m.name, m.source.len()))
            .collect::<Vec<_>>()
    );
    assert!(decode(&encode(&book).unwrap()).unwrap().macros.is_none());
}

mod translate;
fn text_module(bytes: &[u8]) -> Res<String> {
    use encoding_rs::{Encoding, WINDOWS_1252};
    let text = if let Some((encoding, skip)) = Encoding::for_bom(bytes) {
        encoding
            .decode_without_bom_handling_and_without_replacement(&bytes[skip..])
            .ok_or("Texto dañado")?
            .into_owned()
    } else if let Ok(s) = std::str::from_utf8(bytes) {
        s.into()
    } else {
        WINDOWS_1252.decode(bytes).0.into_owned()
    };
    if text.contains('\0') {
        return Err("Se esperaba un archivo de texto.".into());
    }
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}
fn load(path: PathBuf) -> Project {
    let file = fs::File::open(&path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "xls" => project(limited(file)?),
        "xlsm" | "xlam" | "xlsb" | "xltm" => {
            embedded(&mut zip::ZipArchive::new(file).map_err(|e| e.to_string())?)
                .ok_or_else(|| "No se encontró un proyecto VBA.".to_owned())?
        }
        "bas" | "cls" | "vbs" => Ok(vec![Module {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            source: text_module(&limited(file)?)?,
        }]
        .into()),
        _ => Err("Formato no admitido".into()),
    }
}

fn panel(row: &Row, name: &str) -> gtk::TextView {
    let box_ = Row::new(Vertical, 8);
    let header = Row::new(Horizontal, 8);
    let title = Label::new(Some(name));
    title.add_css_class("heading");
    title.set_hexpand(true);
    title.set_xalign(0.);
    header.append(&title);
    let view = gtk::TextView::builder()
        .editable(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .left_margin(12)
        .right_margin(12)
        .top_margin(12)
        .bottom_margin(12)
        .pixels_below_lines(4)
        .build();
    view.update_property(&[gtk::accessible::Property::Label(name)]);
    let copy = Button::from_icon_name("edit-copy-symbolic");
    copy.add_css_class("flat");
    let copy_name = format!("{} · {name}", tr("Copiar"));
    copy.set_tooltip_text(Some(&copy_name));
    copy.update_property(&[gtk::accessible::Property::Label(&copy_name)]);
    let buf = view.buffer();
    copy.connect_clicked(move |b| {
        b.clipboard()
            .set_text(&buf.text(&buf.start_iter(), &buf.end_iter(), false))
    });
    header.append(&copy);
    box_.append(&header);
    box_.append(
        &gtk::ScrolledWindow::builder()
            .child(&view)
            .has_frame(true)
            .hexpand(true)
            .vexpand(true)
            .build(),
    );
    row.append(&box_);
    view
}

pub fn show(u: &Ui) {
    let (win, body) = tools::dialog(u, "Macros");
    win.set_resizable(true);
    win.set_default_size(960, 560);
    let bar = Row::new(Horizontal, 10);
    let list = gtk::StringList::new(&[]);
    let picker = gtk::DropDown::new(Some(list.clone()), None::<gtk::Expression>);
    picker.set_hexpand(true);
    picker.update_property(&[gtk::accessible::Property::Label(tr("Módulo"))]);
    let open = Button::with_label(tr("Abrir código…"));
    open.set_tooltip_text(Some("VBS, BAS, CLS, XLS, XLSM, XLAM, XLSB, XLTM"));
    bar.append(&Label::new(Some(tr("Módulo"))));
    bar.append(&picker);
    bar.append(&open);
    body.append(&bar);
    let panes = Row::new(Horizontal, 14);
    panes.set_homogeneous(true);
    let left = panel(&panes, &format!("{}   ·   VBA / VBScript", tr("Original")));
    let right = panel(&panes, tr("Traducción por línea"));
    body.append(&panes);
    let status = Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.);
    body.append(&status);
    let note = Label::new(Some(tr(
        "Solo lectura. El código no se ejecuta ni se guarda en las copias del libro.",
    )));
    note.set_wrap(true);
    note.set_xalign(0.);
    note.add_css_class("dim-label");
    body.append(&note);
    let project = Rc::new(RefCell::new(u.book.borrow().macros.clone()));
    let external = project.clone();
    let data = project.clone();
    let update = move |p: &gtk::DropDown| {
        let data = data.borrow();
        let Some(Ok(modules)) = data.as_ref() else {
            status.set_text(data.as_ref().and_then(|r| r.as_ref().err()).map_or(
                tr("Abre un archivo de código o un libro con macros para comenzar."),
                String::as_str,
            ));
            return;
        };
        let Some(module) = modules.get(p.selected() as usize) else {
            return;
        };
        if module.source.len() > 256 * 1024 || module.source.lines().count() > 5000 {
            left.buffer().set_text("");
            right.buffer().set_text("");
            status
                .set_text(tr("Este módulo supera el límite de vista previa de 256 KiB o 5000 líneas."));
            return;
        }
        let guide = translate::guide(&module.source);
        left.buffer().set_text(&module.source);
        right.buffer().set_text(&guide.text);
        status.set_text(&format!(
            "{}   {}     ·     {}   {}",
            tr("Instrucciones"),
            guide.count,
            tr("Sin traducir"),
            guide.unknown
        ));
    };
    picker.connect_selected_notify(update.clone());
    let refresh = move || {
        let data = project.borrow();
        let names: Vec<_> = data
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .into_iter()
            .flat_map(|v| v.iter().map(|m| m.name.as_str()))
            .collect();
        list.splice(0, list.n_items(), &names);
        picker.set_sensitive(!names.is_empty());
        picker.set_selected(0);
        update(&picker);
    };
    refresh();
    let weak = win.downgrade();
    open.connect_clicked(move |btn| {
        let Some(win) = weak.upgrade() else { return };
        let data = external.clone();
        let refresh = refresh.clone();
        let btn = btn.clone();
        btn.set_sensitive(false);
        glib::spawn_future_local(async move {
            let filter = gtk::FileFilter::new();
            for ext in ["vbs", "bas", "cls", "xls", "xlsm", "xlam", "xlsb", "xltm"] {
                filter.add_suffix(ext)
            }
            let chooser = gtk::FileDialog::builder()
                .title(tr("Abrir código…"))
                .default_filter(&filter)
                .build();
            if let Ok(f) = chooser.open_future(Some(&win)).await
                && let Some(path) = f.path()
            {
                let result = gio::spawn_blocking(move || load(path))
                    .await
                    .unwrap_or_else(|_| Err("Archivo ilegible".into()));
                match result {
                    Ok(modules) if !modules.is_empty() => {
                        data.replace(Some(Ok(modules)));
                        refresh()
                    }
                    other => gtk::AlertDialog::builder()
                        .message(tr("No se pudo leer el código"))
                        .detail(other.err().unwrap_or_else(|| tr("No hay módulos").into()))
                        .build()
                        .show(Some(&win)),
                }
            }
            btn.set_sensitive(true);
        });
    });
    win.present()
}

#[test]
fn standalone_encodings() {
    assert_eq!(text_module(b"Espa\xf1a").unwrap(), "España");
    assert_eq!(text_module(b"\xff\xfeA\0").unwrap(), "A");
    assert!(text_module(b"a\0b").is_err());
}

#[cfg(test)]
pub fn sample() -> Project {
    Ok(vec![
        Module {
            name: "Ventas".into(),
            source: r#"Sub PrepararResumen()
    ' Encabezados
    With Worksheets("Ventas")
        .Range("A1").Value = "Trimestre"
        .Range("B1").Value = "Ingresos"
        .Range("A1:B1").Font.Bold = True
    End With

    ' Totales
    Cells(6, 1).Value = "Total"
    Range("B6").Formula = "=SUM(B2:B5)"
    Range("C2:C5").ClearContents
End Sub"#
                .into(),
        },
        Module {
            name: "Hoja1".into(),
            source: "' Sin código".into(),
        },
    ]
    .into())
}

#[test]
fn damaged_project_does_not_discard_cells() {
    use std::io::Write;
    let mut original = empty();
    original.set_user_input(0, 2, 3, "42").unwrap();
    let mut zip = zip::ZipWriter::new_append(Cursor::new(encode(&original).unwrap())).unwrap();
    for name in [
        "xl/vbaProject.bin",
        "xl/pivotTables/pivotTable1.xml",
        "xl/pivotTables/pivotTable2.xml",
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"broken").unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let book = decode(&bytes).unwrap();
    assert!(matches!(&book.macros, Some(Err(_))));
    assert_eq!(book.compatibility, ["Tablas dinámicas nativas de Excel"]);
    let copy = decode(&encode(&book).unwrap()).unwrap();
    assert!(copy.macros.is_none());
    assert_eq!(value(&copy, 0, 2, 3), "42");
}

#[test]
fn legacy_vba_fixture() {
    if let Some(path) = std::env::var_os("SHEETS_XLS_FIXTURE") {
        let modules = load(path.into()).unwrap();
        assert!(
            modules
                .iter()
                .any(|m| m.source.to_lowercase().contains("sub "))
        );
    }
}
