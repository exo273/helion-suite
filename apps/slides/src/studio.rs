use super::*;
use webkit6::prelude::*;
pub fn launch(u: &Rc<Ui>, kind: &str, source: &str, target: Option<usize>) {
    let Some(parent) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let trial = false;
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
            glib::user_data_dir().join("helion-slides/engines/assets")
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
        .title(format!("Helion Slides · {}", tr(kind)))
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
    let page = u.index.get();
    let kind = kind.to_string();
    let weak = Rc::downgrade(u);
    let view = web.downgrade();
    let w = win.downgrade();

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
            if win.is_visible() && u.index.get() == page {
                let mut obj = Obj::new(&kind, 160., 150., 760., 360.);
                obj.text = s.into();
                obj.data = Arc::new(png);
                if let Some(j) = target {
                    u.change(|d, i| {
                        let o = &mut d.slides[i].objects[j];
                        o.text = obj.text;
                        o.data = obj.data;
                    })
                } else {
                    u.insert(obj)
                }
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
