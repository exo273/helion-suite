use super::*;
use blocks::Block;
const ITEMS: &[(&str, &str)] = &[
    ("Título", "h1"),
    ("Subtítulo", "h2"),
    ("Encabezado", "h3"),
    ("Lista con viñetas", "bullet"),
    ("Lista numerada", "number"),
    ("Tarea", "task"),
    ("Tabla simple", "table"),
    ("Colección · Tabla", "grid"),
    ("Galería", "gallery"),
    ("Kanban", "kanban"),
    ("Diagrama Mermaid", "Mermaid"),
    ("Fórmula TeX", "TeX"),
    ("Pizarrón", "Pizarrón"),
    ("Imagen o archivo fuente", "import"),
    ("Bloque de código", "codeblock"),
    ("Página", "page"),
    ("Tarjeta", "card"),
    ("Cita", "quote"),
    ("Enfoque", "deco:focus:#a783f7"),
    ("Bloque de color", "deco:fill:#4f9cf8"),
    ("Marco", "deco:frame:#22b48f"),
    ("Línea inferior", "deco:line:#ea9949"),
    ("Quitar decoración", "deco:none"),
    ("Separador", "sep"),
    ("Fecha de hoy", "date"),
    ("Insertar /", "literal"),
];
fn clean(s: &str) -> String {
    s.to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
}
pub fn run(u: &Rc<Ui>, k: &str) {
    u.view.grab_focus();
    match k {
        "import" => studio::import(u),
        "table" => u.insert_block(Block::table()),
        "grid" | "gallery" | "kanban" => {
            u.insert_block(Block::Collection(collection::Collection {
                mode: match k {
                    "grid" => 0,
                    "gallery" => 1,
                    _ => 2,
                },
                ..Default::default()
            }))
        }
        "Mermaid" | "TeX" | "Pizarrón" => studio::insert(u, k),
        "codeblock" => u.insert_block(Block::Code("rust".into(), String::new())),
        "page" | "card" => u.create_child(k == "card"),
        "sep" | "literal" | "date" => {
            let b = u.view.buffer();
            b.begin_user_action();
            let text = match k {
                "sep" => "────────────────────\n".to_string(),
                "literal" => "/".to_string(),
                _ => glib::DateTime::now_local()
                    .unwrap()
                    .format("%d/%m/%Y")
                    .unwrap()
                    .to_string(),
            };
            b.insert_at_cursor(&text);
            b.end_user_action();
        }
        _ => u.format(k),
    }
}
pub fn commands(u: &Rc<Ui>) {
    let b = u.view.buffer();
    let at = b.iter_at_offset(b.cursor_position());
    let r = u.view.iter_location(&at);
    let Some(wrap) = u.view.parent().and_downcast::<gtk::Overlay>() else {
        return;
    };
    let pop = gtk::Frame::builder()
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .css_classes(["commands"])
        .build();
    pop.set_margin_start(r.x().min((u.view.width() - 285).max(0)).max(0));
    pop.set_margin_top(if r.y() > 360 {
        r.y() - 339
    } else {
        r.y() + r.height() + 2
    });
    wrap.add_overlay(&pop);
    let col = Row::new(Vertical, 6);
    let input = Entry::builder()
        .placeholder_text(tr("Buscar bloque…"))
        .width_chars(25)
        .build();
    col.append(&input);
    let list = Row::new(Vertical, 1);
    let pane = ScrolledWindow::builder()
        .child(&list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(270)
        .build();
    col.append(&pane);
    let mut options = Vec::new();
    for &(name, k) in ITEMS {
        let name = tr(name);
        let btn = item(
            match k {
                "page" => "text-x-generic-symbolic",
                "card" | "table" | "grid" | "gallery" | "kanban" => "view-grid-symbolic",
                "task" => "checkbox-checked-symbolic",
                "bullet" | "number" => "view-list-symbolic",
                _ => "list-add-symbolic",
            },
            name,
        );
        let p = pop.downgrade();
        bind(&btn, u, move |u| {
            if let Some(p) = p.upgrade() {
                dismiss(&p)
            }
            run(u, k)
        });
        list.append(&btn);
        options.push((clean(name), btn));
    }
    let empty = label(tr("Sin resultados"), "subdued");
    empty.set_visible(false);
    list.append(&empty);
    let nav = gtk::EventControllerKey::new();
    nav.set_propagation_phase(gtk::PropagationPhase::Capture);
    let buttons = options.clone();
    let viewport = pane.clone();
    let rows = list.clone();
    nav.connect_key_pressed(move |_, key, _, _| {
        if !matches!(key, gdk::Key::Up | gdk::Key::Down) {
            return glib::Propagation::Proceed;
        }
        let visible = buttons
            .iter()
            .map(|(_, b)| b)
            .filter(|b| b.property::<bool>("visible"))
            .collect::<Vec<_>>();
        if let Some(i) = visible.iter().position(|b| b.has_css_class("chosen")) {
            let next = if key == gdk::Key::Down {
                (i + 1) % visible.len()
            } else {
                (i + visible.len() - 1) % visible.len()
            };
            visible[i].remove_css_class("chosen");
            visible[next].add_css_class("chosen");
            if let Some(rect) = visible[next].compute_bounds(&rows) {
                viewport
                    .vadjustment()
                    .clamp_page(rect.y() as f64, (rect.y() + rect.height()) as f64);
            }
        }
        glib::Propagation::Stop
    });
    input.add_controller(nav);
    let opts = options.clone();
    input.connect_changed(move |e| {
        let q = clean(&e.text());
        let mut found = false;
        let prefix = opts.iter().any(|(s, _)| s.starts_with(q.trim()));
        for (s, b) in &opts {
            let on = if prefix {
                s.starts_with(q.trim())
            } else {
                s.contains(q.trim())
            };
            b.set_visible(on);
            if on && !found {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
            found |= on;
        }
        empty.set_visible(!found);
        pane.vadjustment().set_value(0.);
    });
    input.connect_activate(move |_| {
        if let Some((_, b)) = options.iter().find(|(_, b)| b.has_css_class("chosen")) {
            b.emit_clicked()
        }
    });
    pop.set_child(Some(&col));
    let focus = gtk::EventControllerFocus::new();
    let parent = pop.downgrade();
    focus.connect_leave(move |_| {
        if let Some(p) = parent.upgrade() {
            glib::idle_add_local_once(move || dismiss(&p));
        }
    });
    pop.add_controller(focus);
    let esc = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(u);
    esc.connect_key_pressed(move |_, k, _, _| {
        if k == gdk::Key::Escape
            && let Some(u) = weak.upgrade()
        {
            u.view.grab_focus();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    pop.add_controller(esc);
    if let Some(btn) = list.first_child() {
        btn.add_css_class("chosen")
    }
    input.grab_focus();
    #[cfg(debug_assertions)]
    if std::env::var_os("HELION_DEMO").is_some() {
        input.set_text("ta");
    }
}
fn dismiss(p: &gtk::Frame) {
    if let Some(w) = p.parent().and_downcast::<gtk::Overlay>() {
        w.remove_overlay(p)
    }
}
pub fn wire(u: &Rc<Ui>, wrap: &gtk::Overlay) {
    let bar = Row::new(Horizontal, 2);
    bar.add_css_class("floating");
    bar.set_visible(false);
    bar.set_halign(gtk::Align::Start);
    bar.set_valign(gtk::Align::Start);
    for (text, k, hint) in [
        ("<b>B</b>", "bold", tr("Negrita")),
        ("<i>I</i>", "italic", tr("Cursiva")),
        ("<u>U</u>", "underline", tr("Subrayar")),
        ("<s>S</s>", "strike", tr("Tachar")),
        ("&lt;/&gt;", "code", tr("Código")),
        ("●", "hl#ffdf30", tr("Amarillo")),
        ("●", "hl#4cdab5", tr("Menta")),
        ("●", "hl#b698ff", tr("Lavanda")),
        ("×", "reset-mark", tr("Quitar resaltado")),
    ] {
        let l = Label::new(None);
        l.set_markup(text);
        if let Some(c) = k.strip_prefix("hl") {
            l.set_markup(&format!("<span foreground='{c}' size='large'>●</span>"))
        }
        let b = Button::builder()
            .child(&l)
            .tooltip_text(hint)
            .focus_on_click(false)
            .css_classes(["flat"])
            .build();
        bar.append(&b);
        bind(&b, u, move |u| u.format(k));
    }
    let ai = Button::builder()
        .label(tr("IA"))
        .tooltip_text(tr("Estudiar o revisar la selección"))
        .focus_on_click(false)
        .css_classes(["flat"])
        .build();
    bar.append(&ai);
    bind(&ai, u, agents::study);
    wrap.add_overlay(&bar);
    let weak = Rc::downgrade(u);
    let pending = Rc::new(Cell::new(false));
    let floating = bar.downgrade();
    u.view.buffer().connect_mark_set(move |_, _, m| {
        if !matches!(m.name().as_deref(), Some("insert" | "selection_bound"))
            || pending.replace(true)
        {
            return;
        }
        let weak = weak.clone();
        let pending = pending.clone();
        let w = floating.clone();
        glib::timeout_add_local_once(Duration::from_millis(85), move || {
            pending.set(false);
            let (Some(bar), Some(u)) = (w.upgrade(), weak.upgrade()) else {
                return;
            };
            let b = u.view.buffer();
            let Some((a, z)) = b.selection_bounds() else {
                bar.set_visible(false);
                return;
            };
            if b.slice(&a, &z, true).contains('\u{fffc}') {
                bar.set_visible(false);
                return;
            }
            position(&bar, &u, &a, &z);
        });
    });
    let weak = Rc::downgrade(u);
    let button = bar.downgrade();
    glib::timeout_add_local(Duration::from_millis(240), move || {
        let (Some(u), Some(bar)) = (weak.upgrade(), button.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        if bar.is_visible() {
            if let Some((a, z)) = u.view.buffer().selection_bounds() {
                position(&bar, &u, &a, &z)
            } else {
                bar.set_visible(false)
            }
        }
        glib::ControlFlow::Continue
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(u);
    keys.connect_key_pressed(move |_, k, _, m| {
        use gdk::{Key as K, ModifierType as M};
        let Some(u) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        if !u.view.is_focus() {
            return glib::Propagation::Proceed;
        }
        let b = u.view.buffer();
        let at = b.iter_at_offset(b.cursor_position());
        if k == K::Escape && bar.is_visible() {
            bar.set_visible(false)
        } else if (k == K::slash
            && !m.intersects(M::CONTROL_MASK | M::ALT_MASK)
            && at.starts_line()
            && at.ends_line()
            && !b.has_selection())
            || (k == K::space && m.contains(M::CONTROL_MASK))
        {
            commands(&u)
        } else if m.contains(M::ALT_MASK | M::SHIFT_MASK) && matches!(k, K::Up | K::Down) {
            u.shift_line(at.line(), k == K::Down)
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    });
    u.view.add_controller(keys)
}
#[cfg(debug_assertions)]
pub fn demo(u: &Rc<Ui>, mode: &str) {
    let mut l = u.lib.borrow_mut();
    let i = l.current;
    l.pages[i] = Page {
        title: "Estudio de color".into(),
        folder: "Diseño".into(),
        text:
            "Una paleta para el otoño\nAzul de noche y cobre para el texto.\n\nEnsayos de impresión"
                .into(),
        styles: vec![("h2".into(), 0, 24), ("hl#f59437".into(), 41, 46)],
        ..Default::default()
    };
    drop(l);
    u.load();
    let b = u.view.buffer();
    b.place_cursor(&b.end_iter());
    u.convert(true);
    assert_eq!(u.current().title, "Ensayos de impresión");
    b.set_text("Comparar dos papeles con luz de tarde.");
    u.ascend();
    assert_eq!(u.current().blocks.len(), 1);
    b.place_cursor(&b.end_iter());
    let c = collection::Collection {
        title: "Edición de otoño".into(),
        mode: 2,
        records: [
            ("Bocetos", "Elegir tres variantes", 0),
            ("Tipografía", "Revisar contraste", 1),
            ("Portada", "Aprobada", 2),
        ]
        .into_iter()
        .map(|(a, b, status)| collection::Record {
            name: a.into(),
            note: b.into(),
            status,
        })
        .collect(),
    };
    u.insert_block(Block::Collection(c.clone()));
    assert!(u.save());
    let p = u.current();
    assert!(p.html().contains("Tipografía"));
    u.shift_line(b.iter_at_offset(p.blocks[1].0).line(), false);
    assert!(u.save());
    assert_eq!(u.current().blocks[0].1, Block::Collection(c));
    u.travel(false);
    assert!(u.save());
    assert_eq!(p.blocks, u.current().blocks);
    u.load();
    fn find<T: glib::object::IsA<gtk::Widget>>(w: &gtk::Widget) -> Option<T> {
        if let Ok(t) = w.clone().downcast::<T>() {
            return Some(t);
        }
        let mut child = w.first_child();
        while let Some(c) = child {
            if let Some(t) = find(&c) {
                return Some(t);
            }
            child = c.next_sibling()
        }
        None
    }
    let outer = u.live.borrow()[1].container.clone();
    let dd = find::<gtk::DropDown>(outer.upcast_ref()).unwrap();
    for m in 0..3 {
        dd.set_selected(m);
        assert!(u.save());
        let Block::Collection(data) = u.current().blocks[1].1.clone() else {
            panic!()
        };
        assert_eq!(data.mode, m as usize);
        assert_eq!(data.records[1].status, 1)
    }
    if mode == "tabla" {
        blocks::demo(u);
        let outer = u.live.borrow()[0].container.clone();
        let e = find::<Entry>(outer.upcast_ref()).unwrap();
        let weak = Rc::downgrade(u);
        glib::timeout_add_local_once(Duration::from_millis(300), move || {
            e.grab_focus();
            let u = weak.upgrade().unwrap();
            let t = u.active_table.borrow().upgrade().unwrap();
            t.modify(&u, "ac");
            assert!(u.save());
            assert!(u.current().html().contains("text-align:center"));
        });
    } else if mode == "menu" {
        b.place_cursor(&b.iter_at_line(2).unwrap());
        let weak = Rc::downgrade(u);
        glib::timeout_add_local_once(Duration::from_millis(300), move || {
            commands(&weak.upgrade().unwrap())
        });
    } else if mode == "code" {
        b.place_cursor(&b.end_iter());
        u.insert_block(Block::Code("rust".into(), "let total = 3 + 2;".into()));
        assert!(u.save());
        u.load();
        assert_eq!(u.current().blocks.len(), 3)
    } else {
        u.view.grab_focus();
        b.select_range(&b.iter_at_offset(25), &b.iter_at_offset(38));
    }
}

fn position(bar: &Row, u: &Ui, a: &gtk::TextIter, z: &gtk::TextIter) {
    let start = u.view.iter_location(a);
    let end = u.view.iter_location(z);
    bar.set_visible(true);
    let width = bar.measure(Horizontal, -1).1 - bar.margin_start();
    let top = if start.y() > 48 || (start.y() > 18 && end.y() - start.y() > 80) {
        start.y() - 46
    } else {
        end.y() + end.height() + 3
    };
    bar.set_margin_start(
        ((start.x() + end.x() - width) / 2).clamp(0, (u.view.width() - width - 5).max(0)),
    );
    bar.set_margin_top(top.max(0));
}
