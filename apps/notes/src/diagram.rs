use super::*;
use blocks::{Block, Data};
use std::{
    collections::BTreeMap,
    io::Write,
    process::{Command, Stdio},
};
pub const FLOW: &str = "LR\nIdea -> Borrador -> Revisión -> Publicación";
const TREE: &str = "TB\nProyecto -> Diseño -> Prototipo\nProyecto -> Desarrollo -> Pruebas\nProyecto -> Lanzamiento";
const CYCLE: &str = "LR\nPlanificar -> Hacer -> Medir -> Mejorar -> Planificar";
const DECISION: &str =
    "TB\nBorrador -> ¿Listo?\n¿Listo? -> Publicar\n¿Listo? -> Corregir -> Borrador";
fn graph(s: &str) -> Result<String, String> {
    if s.len() > 6000 {
        return Err(tr("El diagrama supera los 6000 bytes").into());
    }
    let mut lines = s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .peekable();
    let dir = match lines.peek() {
        Some(&"TB") | Some(&"TD") => {
            lines.next();
            "TB"
        }
        Some(&"LR") => {
            lines.next();
            "LR"
        }
        _ => "LR",
    };
    let mut out = format!(
        r##"digraph G {{
graph [bgcolor="transparent", rankdir={dir}, pad=0.12, nodesep=0.32, ranksep=0.46, size="10,6", fontname="Sans"];
node [fontname="Sans",fontsize=13,shape=box,style="rounded,filled",fontcolor="#25213c",margin="0.18,0.12",penwidth=1.4];
edge [color="#9486be",penwidth=1.8,arrowsize=0.75];
"##
    );
    let mut nodes = BTreeMap::new();
    let mut count = 0;
    for (i, line) in lines.enumerate() {
        let line = line.replace("-->", "->").replace('→', "->");
        let mut prev = None;
        for name in line.split("->").map(str::trim) {
            if name.is_empty() || name.chars().count() > 70 {
                return Err(format!(
                    "{} {}",
                    tr("Revisa los nombres en la conexión"),
                    i + 1
                ));
            }
            let n = nodes.len();
            let id = *nodes.entry(name.to_string()).or_insert(n);
            if id == n {
                let (border, fill) = [
                    ("#a48ae6", "#eee6ff"),
                    ("#76aedc", "#e1f1ff"),
                    ("#e6a254", "#ffefd6"),
                    ("#5ab396", "#d9f5eb"),
                    ("#e589a8", "#ffe3f0"),
                ][n % 5];
                let shape = if name.ends_with('?') {
                    "diamond"
                } else {
                    "box"
                };
                let text = name.replace('\\', "\\\\").replace('"', "\\\"");
                out += &format!(
                    "n{id} [label=\"{text}\",shape={shape},color=\"{border}\",fillcolor=\"{fill}\"];\n"
                );
            }
            if let Some(p) = prev {
                out += &format!("n{p} -> n{id};\n");
                count += 1;
            }
            prev = Some(id);
        }
    }
    if nodes.len() > 50 || count > 80 {
        return Err(tr("Máximo 50 nodos y 80 conexiones").into());
    }
    if nodes.is_empty() {
        return Err(tr("Escribe una conexión, por ejemplo Idea -> Plan").into());
    }
    Ok(out + "}")
}
pub fn render(s: &str) -> Result<Vec<u8>, String> {
    let src = graph(s)?;
    let mut child = Command::new("/usr/bin/dot")
        .arg("-Tsvg")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| tr("Se necesita Graphviz para dibujar"))?;
    let ok = child
        .stdin
        .take()
        .unwrap()
        .write_all(src.as_bytes())
        .is_ok();
    let result = child
        .wait_with_output()
        .map_err(|_| tr("No se pudo dibujar"))?;
    if ok && result.status.success() {
        Ok(result.stdout)
    } else {
        Err(tr("Revisa las conexiones").into())
    }
}
fn preview(r: &Row, s: &str, height: i32) -> bool {
    while let Some(w) = r.first_child() {
        r.remove(&w)
    }
    match render(s).and_then(|b| {
        let stream = gtk::gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(b));
        gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale(
            &stream,
            1600,
            950,
            true,
            gtk::gio::Cancellable::NONE,
        )
        .map(|p| gdk::Texture::for_pixbuf(&p))
        .map_err(|e| e.to_string())
    }) {
        Ok(tex) => {
            let pic = gtk::Picture::for_paintable(&tex);
            pic.set_content_fit(gtk::ContentFit::Contain);
            let frame = gtk::Overlay::new();
            frame.set_height_request(
                height
                    .min((tex.height() as f32 / tex.width() as f32 * 540.) as i32 + 20)
                    .max(95),
            );
            frame.add_overlay(&pic);
            r.append(&frame);
            true
        }
        Err(error) => {
            let msg = label(&error, "error");
            msg.set_wrap(true);
            r.append(&msg);
            false
        }
    }
}
fn source(d: &Data) -> String {
    d.borrow().plain()
}
fn edit(u: &Rc<Ui>, d: &Data, body: &Row) {
    let Some(parent) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let w = gtk::Window::builder()
        .transient_for(&parent)
        .title(tr("Editar diagrama"))
        .default_width(720)
        .default_height(570)
        .modal(true)
        .build();
    let col = Row::new(Vertical, 12);
    col.add_css_class("graph-dialog");
    w.set_child(Some(&col));
    let bar = Row::new(Horizontal, 6);
    col.append(&bar);
    let text = TextView::builder()
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .top_margin(12)
        .left_margin(12)
        .right_margin(12)
        .build();
    let buf = text.buffer();
    buf.set_text(&source(d));
    for (title, template) in [
        (tr("Proceso"), FLOW),
        (tr("Árbol"), TREE),
        (tr("Ciclo"), CYCLE),
        (tr("Decisión"), DECISION),
    ] {
        let b = Button::with_label(title);
        let buf = buf.clone();
        b.connect_clicked(move |_| {
            buf.begin_user_action();
            buf.delete(&mut buf.start_iter(), &mut buf.end_iter());
            buf.insert_at_cursor(template);
            buf.end_user_action()
        });
        bar.append(&b);
    }
    let note = label(
        "Una conexión por línea. Usa A -> B -> C. Repite un nombre para unir ramas.\nPrimera línea LR para horizontal o TB para vertical. Termina con ? para un rombo.",
        "subdued",
    );
    note.set_wrap(true);
    col.append(&note);
    let pane = scroll(&text);
    pane.set_min_content_height(106);
    col.append(&pane);
    let plot = Row::new(Vertical, 4);
    plot.add_css_class("plot");
    col.append(&plot);
    preview(&plot, &source(d), 210);
    let save = Button::with_label(tr("Aplicar diagrama"));
    save.add_css_class("suggested-action");
    col.append(&save);
    let pending = Rc::new(RefCell::new(None::<glib::SourceId>));
    let apply = save.downgrade();
    buf.connect_changed(move |b| {
        if let Some(id) = pending.borrow_mut().take() {
            id.remove()
        }
        let s = b.text(&b.start_iter(), &b.end_iter(), true).to_string();
        let plot = plot.clone();
        let later = pending.clone();
        let apply = apply.clone();
        if let Some(btn) = apply.upgrade() {
            btn.set_sensitive(false)
        }
        *pending.borrow_mut() = Some(glib::timeout_add_local_once(
            Duration::from_millis(270),
            move || {
                later.borrow_mut().take();
                if let Some(btn) = apply.upgrade() {
                    btn.set_sensitive(preview(&plot, &s, 210))
                }
            },
        ));
    });
    let win = w.downgrade();
    let d = d.clone();
    let body = body.clone();
    bind(&save, u, move |u| {
        let s = buf
            .text(&buf.start_iter(), &buf.end_iter(), true)
            .to_string();
        if preview(&body, &s, 230) {
            u.checkpoint(true);
            *d.borrow_mut() = Block::Diagram(s);
            u.dirty.set(true);
            if let Some(w) = win.upgrade() {
                w.close()
            }
        }
    });
    w.present();
}
pub fn build(u: &Rc<Ui>, tools: &Row, body: &Row, d: &Data) {
    let b = Button::with_label(tr("Editar"));
    b.add_css_class("flat");
    tools.append(&b);
    let save = icon("document-save-as-symbolic", tr("Guardar SVG"));
    tools.append(&save);
    let data = d.clone();
    bind(&save, u, move |u| {
        let Some(w) = u.view.root().and_downcast::<ApplicationWindow>() else {
            return;
        };
        let Ok(svg) = render(&source(&data)) else {
            u.status.set_text(tr("Error de Graphviz"));
            return;
        };
        let weak = Rc::downgrade(u);
        gtk::FileDialog::builder()
            .initial_name("diagrama.svg")
            .build()
            .save(Some(&w), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res
                    && let Some(path) = file.path()
                    && let Some(u) = weak.upgrade()
                {
                    if path.extension().is_some_and(|s| s == "svg")
                        && std::fs::write(path, svg).is_ok()
                    {
                        u.status.set_text(tr("Diagrama guardado"))
                    } else {
                        u.status.set_text(tr("No se pudo guardar el SVG"))
                    }
                }
            });
    });
    let body = body.clone();
    let d = d.clone();
    preview(&body, &source(&d), 230);
    bind(&b, u, move |u| edit(u, &d, &body));
}
#[test]
fn layouts() {
    for s in [FLOW, TREE, CYCLE, DECISION, "LR\nCafé -> Día & noche"] {
        assert!(render(s).unwrap().starts_with(b"<?xml"));
    }
    assert!(graph("a -> ").is_err());
}
