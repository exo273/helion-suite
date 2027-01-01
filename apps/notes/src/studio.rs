use super::*;
use blocks::{Block, Data};
use serde::{Deserialize, Serialize};
use webkit6::prelude::*;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub kind: String,
    pub source: Rc<String>,
    pub png: Rc<String>,
}
impl Media {
    pub fn html(&self) -> String {
        format!(
            "<figure><img style='max-width:100%' alt='{}' src='data:image/png;base64,{}'></figure>",
            glib::markup_escape_text(&self.kind),
            glib::markup_escape_text(&self.png)
        )
    }
    fn texture(&self) -> Option<gdk::Texture> {
        gdk::Texture::from_bytes(&glib::Bytes::from_owned(glib::base64_decode(&self.png))).ok()
    }
}
fn show(body: &Row, m: &Media) {
    while let Some(w) = body.first_child() {
        body.remove(&w)
    }
    if let Some(t) = m.texture() {
        let p = gtk::Picture::for_paintable(&t);
        p.set_content_fit(gtk::ContentFit::Contain);
        let frame = gtk::Overlay::new();
        frame.set_height_request((t.height() * 640 / t.width().max(1)).clamp(68, 340));
        frame.add_overlay(&p);
        frame.add_css_class("media");
        body.append(&frame)
    } else {
        body.append(&label(tr("Vista previa no disponible"), "subdued"))
    }
}
pub fn build(u: &Rc<Ui>, tools: &Row, body: &Row, d: &Data, m: &Media) {
    show(body, m);
    if m.kind != "Imagen" {
        let edit = Button::with_label(tr("Editar"));
        tools.append(&edit);
        let data = d.clone();
        let row = body.downgrade();
        bind(&edit, u, move |u| {
            let Block::Media(old) = data.borrow().clone() else {
                return;
            };
            let d = data.clone();
            let row = row.clone();
            launch(u, &old.kind, &old.source, false, move |u, m| {
                if let Some(row) = row.upgrade() {
                    u.checkpoint(true);
                    show(&row, &m);
                    *d.borrow_mut() = Block::Media(m);
                    u.dirty.set(true)
                }
            });
        });
    }
    let export = icon("document-save-as-symbolic", tr("Guardar archivo fuente"));
    tools.append(&export);
    let data = d.clone();
    bind(&export, u, move |u| {
        let Block::Media(old) = data.borrow().clone() else {
            return;
        };
        let file = match old.kind.as_str() {
            "Imagen" => "imagen.png",
            "Mermaid" => "diagrama.mmd",
            "TeX" => "formula.tex",
            _ => "dibujo.excalidraw",
        };
        let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
            return;
        };
        let parent = win.clone();
        gtk::FileDialog::builder().initial_name(file).build().save(
            Some(&win),
            gio::Cancellable::NONE,
            move |r| {
                if let Ok(f) = r
                    && let Some(path) = f.path()
                {
                    let result = if old.kind == "Imagen" {
                        std::fs::write(path, glib::base64_decode(&old.png))
                    } else {
                        std::fs::write(path, old.source.as_bytes())
                    };
                    if let Err(e) = result {
                        error(&parent, &e.to_string())
                    }
                }
            },
        );
    });
}
pub fn insert(u: &Rc<Ui>, kind: &str) {
    launch(u, kind, "", false, |u, m| u.insert_block(Block::Media(m)))
}
pub fn launch(
    u: &Rc<Ui>,
    kind: &str,
    source: &str,
    trial: bool,
    done: impl Fn(&Rc<Ui>, Media) + 'static,
) {
    let Some(parent) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let base = if cfg!(debug_assertions) {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("engines/assets")
    } else {
        let local = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("engines/assets");
        if local.is_dir() {
            local
        } else {
            glib::user_data_dir().join("helion-notes/engines/assets")
        }
    };
    if !base.join("board.js").exists() {
        u.status.set_text(tr("Faltan motores. Ejecuta instalar.sh"));
        return;
    }
    let uri = gio::File::for_path(base.join("index.html")).uri();
    let labels = [
        "Cargando…",
        "Guardar bloque",
        "Código fuente",
        "No se pudo cargar",
        "Escribe una expresión",
        "Ejemplos",
        "Pizarrón",
        "Dibuja al menos una figura antes de guardar.",
        "Flujo",
        "Secuencia",
        "Estado",
        "Circular",
        "Suma",
        "Raíces",
        "Integral",
    ]
    .map(tr);
    let payload = serde_json::json!({"kind":kind,"source":source,"trial":trial,"labels":labels,"lang":i18n::language()}).to_string();
    let html = include_str!("../engines/editor.html")
        .replace("HELIONDATA", &glib::base64_encode(payload.as_bytes()));
    let win = gtk::Window::builder()
        .title(format!("Helion Notes · {}", tr(kind)))
        .modal(true)
        .transient_for(&parent)
        .default_width(1040)
        .default_height(700)
        .build();
    let mgr = webkit6::UserContentManager::new();
    let web = webkit6::WebView::builder()
        .user_content_manager(&mgr)
        .build();
    win.set_child(Some(&web));
    let page = u.lib.borrow().current;
    let kind = kind.to_string();
    let weak = Rc::downgrade(u);
    let view = web.downgrade();
    let w = win.downgrade();
    let done = Rc::new(done);
    mgr.register_script_message_handler("helion", None);
    mgr.connect_script_message_received(Some("helion"), move |_, v| {
        let Some(bytes) = v.to_string_as_bytes() else {
            return;
        };
        let Ok(data) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return;
        };
        if let Some(e) = data.get("error") {
            eprintln!("STUDIO {kind}: {e}");
            return;
        }
        let (Some(win), Some(web), Some(u)) = (w.upgrade(), view.upgrade(), weak.upgrade()) else {
            return;
        };
        let kind = kind.clone();
        let cb = done.clone();
        glib::spawn_future_local(async move {
            let Some(s) = data["source"].as_str() else {
                return;
            };
            let png = if let Some(p) = data["png"].as_str() {
                p.to_owned()
            } else {
                let h = data["height"].as_i64().unwrap_or_default();
                if !(1..=12000).contains(&h) {
                    win.set_title(Some(tr(
                        "Vista demasiado grande. Reduce la altura del bloque",
                    )));
                    return;
                }
                let Ok(tex) = web
                    .snapshot_future(
                        webkit6::SnapshotRegion::FullDocument,
                        webkit6::SnapshotOptions::empty(),
                    )
                    .await
                else {
                    win.set_title(Some(tr("No se pudo capturar el bloque")));
                    return;
                };
                #[allow(deprecated)]
                let Some(pix) = gdk::pixbuf_get_from_texture(&tex) else {
                    return;
                };
                let ph = ((h as f64 * tex.width() as f64 / web.width().max(1) as f64).ceil()
                    as i32)
                    .clamp(1, tex.height());
                let pic = pix.new_subpixbuf(0, 0, tex.width(), ph);
                let Ok(bytes) = pic.save_to_bufferv("png", &[]) else {
                    return;
                };
                glib::base64_encode(&bytes).to_string()
            };
            let media = Media {
                kind,
                source: Rc::new(s.to_string()),
                png: Rc::new(png),
            };
            if win.is_visible() && u.lib.borrow().current == page && media.texture().is_some() {
                cb(&u, media);
                win.close()
            }
        });
    });
    web.connect_decide_policy(move |_, d, k| {
        if k == webkit6::PolicyDecisionType::NewWindowAction {
            d.ignore();
            return true;
        }
        if let Some(nav) = d.downcast_ref::<webkit6::NavigationPolicyDecision>()
            && let Some(mut action) = nav.navigation_action()
            && let Some(req) = action.request()
            && let Some(url) = req.uri()
            && !url.starts_with("file:")
            && url != "about:blank"
        {
            d.ignore();
            return true;
        }
        false
    });
    web.load_html(&html, Some(&uri));
    win.present();
}

fn error(win: &ApplicationWindow, msg: &str) {
    gtk::AlertDialog::builder()
        .message(tr("No se pudo procesar el archivo"))
        .detail(msg)
        .build()
        .show(Some(win));
}
enum Imported {
    Picture(String, String),
    Source(&'static str, String),
}
fn read_file(path: &std::path::Path) -> Result<Imported, String> {
    use std::fs;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 32 * 1024 * 1024 {
        return Err(tr("El tamaño máximo es de 32 MiB.").into());
    }
    let kind = match ext.as_str() {
        "png" | "jpg" | "jpeg" => {
            let pic = gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, 1600, 1200, true)
                .map_err(|e| e.to_string())?;
            let bytes = pic.save_to_bufferv("png", &[]).map_err(|e| e.to_string())?;
            return Ok(Imported::Picture(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                glib::base64_encode(&bytes).to_string(),
            ));
        }
        "mmd" | "mermaid" => "Mermaid",
        "tex" => "TeX",
        "excalidraw" => "Pizarrón",
        _ => return Err(tr("Elige PNG, JPG, MMD, Mermaid, TeX o Excalidraw.").into()),
    };
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if source.trim().is_empty() {
        return Err(tr("El archivo está vacío.").into());
    }
    if kind == "Pizarrón" {
        let json: serde_json::Value = serde_json::from_str(&source).map_err(|e| e.to_string())?;
        if !json["elements"].is_array() {
            return Err(tr("Faltan los elementos del dibujo.").into());
        }
    }
    Ok(Imported::Source(kind, source))
}
pub fn import(u: &Rc<Ui>) {
    let Some(win) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let u = u.clone();
    let page = u.lib.borrow().current;
    let dialog = gtk::FileDialog::builder()
        .title(tr("Imagen, Mermaid, TeX o Excalidraw"))
        .modal(true)
        .build();
    glib::spawn_future_local(async move {
        let Ok(f) = dialog.open_future(Some(&win)).await else {
            return;
        };
        let Some(path) = f.path() else {
            return error(&win, tr("Selecciona un archivo local."));
        };
        let result = gio::spawn_blocking(move || read_file(&path)).await;
        if page != u.lib.borrow().current {
            return error(
                &win,
                tr("Vuelve a abrir el archivo en la página de destino."),
            );
        }
        match result {
            Ok(Ok(Imported::Picture(s, png))) => u.insert_block(Block::Media(Media {
                kind: "Imagen".into(),
                source: Rc::new(s),
                png: Rc::new(png),
            })),
            Ok(Ok(Imported::Source(k, s))) => {
                launch(&u, k, &s, false, |u, m| u.insert_block(Block::Media(m)))
            }
            Ok(Err(msg)) => error(&win, &msg),
            Err(_) => error(&win, tr("No se pudo leer el contenido.")),
        }
    });
}
#[test]
fn examples_roundtrip() {
    let lib: Library = serde_json::from_str(include_str!("../engines/samples.json")).unwrap();
    let copy: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
    assert!(copy.pages == lib.pages);
    for p in copy.pages {
        for (i, b) in &p.blocks {
            assert_eq!(p.text.chars().nth(*i as usize), Some('\u{fffc}'));
            if let Block::Media(m) = b {
                assert!(glib::base64_decode(&m.png).starts_with(b"\x89PNG"));
                assert!(p.html().contains("data:image/png"))
            }
        }
    }
}
#[test]
fn local_imports() {
    let dir = std::env::temp_dir().join(format!("helion-import-{}", glib::uuid_string_random()));
    std::fs::create_dir(&dir).unwrap();
    let lib: Library = serde_json::from_str(include_str!("../engines/samples.json")).unwrap();
    for (_, b) in &lib.pages[2].blocks {
        let Block::Media(m) = b else { panic!() };
        let f = dir.join(match m.kind.as_str() {
            "Mermaid" => "example.mmd",
            "TeX" => "example.tex",
            _ => "example.excalidraw",
        });
        std::fs::write(&f, m.source.as_bytes()).unwrap();
        assert!(matches!(read_file(&f),Ok(Imported::Source(k,s)) if k==m.kind && s==*m.source));
        if m.kind == "Pizarrón" {
            std::fs::write(&f, "{}").unwrap();
            assert!(read_file(&f).is_err());
        }
        let img = dir.join("example.png");
        std::fs::write(&img, glib::base64_decode(&m.png)).unwrap();
        assert!(matches!(read_file(&img).unwrap(),Imported::Picture(_,png) if !png.is_empty()));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
