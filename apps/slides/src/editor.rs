use super::*;
use gtk::pango;
pub struct Session {
    pub id: usize,
    pub draft: Obj,
    pending: Option<(usize, Style)>,
    undo: Vec<(Obj, i32)>,
    redo: Vec<(Obj, i32)>,
    original_dirty: bool,
    pub new: bool,
}
impl Session {
    fn remember(&mut self, pos: i32) {
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push((self.draft.clone(), pos));
        self.redo.clear()
    }
}
#[derive(Default)]
pub struct Editor {
    pub session: RefCell<Option<Session>>,
    pub layer: gtk::Overlay,
    pub thumb: RefCell<Option<glib::WeakRef<DrawingArea>>>,
    pub view: TextView,
    pub panel: gtk::ScrolledWindow,
    marks: DrawingArea,
    tags: RefCell<Vec<gtk::TextTag>>,
    pub buttons: RefCell<Vec<(&'static str, Button)>>,
    busy: Cell<bool>,
    zoom: Cell<f64>,
}
pub fn active(u: &Ui) -> bool {
    u.editor.session.borrow().is_some()
}
pub fn finish(u: &Rc<Ui>, cancel: bool) {
    let e = &u.editor;
    let Some(s) = e.session.take() else { return };
    e.panel.set_visible(false);
    if let Some(t) = e.thumb.borrow().as_ref().and_then(|w| w.upgrade()) {
        t.queue_draw()
    }
    u.canvas.grab_focus();
    u.canvas.queue_draw();
    if !cancel && !(s.new && s.draft.text.is_empty()) {
        if s.new {
            u.insert(s.draft)
        } else if s.draft != u.deck.borrow().slides[u.index.get()].objects[s.id] {
            u.change(|d, i| d.slides[i].objects[s.id] = s.draft)
        } else {
            u.dirty.set(s.original_dirty)
        }
    } else {
        u.dirty.set(s.original_dirty)
    }
    if !u.dirty.get() {
        u.autosave.set(false);
        library::clear(u)
    } else {
        u.autosave.set(true)
    }
    u.caption();
    sync(u);
}
pub fn draft_slide(u: &Ui) -> Slide {
    let mut slide = u.deck.borrow().slides[u.index.get()].clone();
    if let Some(s) = u.editor.session.borrow().as_ref() {
        let objects = &mut slide.objects;
        if s.new {
            objects.push(s.draft.clone())
        } else {
            objects[s.id] = s.draft.clone()
        }
    }
    slide
}
pub fn autosave(u: &Ui) -> Deck {
    let mut d = u.deck.borrow().clone();
    if active(u) {
        d.slides[u.index.get()] = draft_slide(u);
    }
    d
}
pub fn start(u: &Rc<Ui>, id: Option<usize>, point: Option<(f64, f64)>, typed: Option<char>) {
    finish(u, false);
    let e = &u.editor;
    let obj = id
        .map(|i| u.deck.borrow().slides[u.index.get()].objects[i].clone())
        .unwrap_or_else(|| Obj::text("", 140., 140., 520., 135., 34., false));
    let pos = obj.text.chars().count() as i32;
    let b = e.view.buffer();
    e.busy.set(true);
    b.set_text(&obj.text);
    e.busy.set(false);
    e.session.replace(Some(Session {
        id: id.unwrap_or(usize::MAX),
        draft: obj,
        pending: None,
        original_dirty: u.dirty.get(),
        new: id.is_none(),
        undo: vec![],
        redo: vec![],
    }));
    e.panel.set_visible(true);
    e.layer.queue_allocate();
    u.canvas.queue_draw();
    e.view.grab_focus();
    style(u);
    b.place_cursor(&b.iter_at_offset(pos));
    if let Some(ch) = typed {
        b.select_range(&b.start_iter(), &b.end_iter());
        b.delete_selection(true, true);
        b.insert_at_cursor(&ch.to_string());
    } else if let Some((x, y)) = point {
        let weak = Rc::downgrade(u);
        let skip = Cell::new(true);
        e.view.add_tick_callback(move |view, _| {
            if skip.replace(false) {
                return glib::ControlFlow::Continue;
            }
            if let Some(u) = weak.upgrade()
                && let Some(s) = u.editor.session.borrow().as_ref()
            {
                let z = u.editor.zoom.get();
                let px = ((x - s.draft.x) * z) as i32;
                let py = ((y - s.draft.y) * z) as i32;
                if let Some((mut it, t)) = view.iter_at_position(px, py) {
                    it.forward_chars(t);
                    view.buffer().place_cursor(&it)
                } else if let Some(it) = view.iter_at_location(px, py) {
                    view.buffer().place_cursor(&it)
                }
            }
            glib::ControlFlow::Break
        });
    }
    sync(u)
}
fn scale(u: &Ui) -> f64 {
    canvas::transform(&u.deck.borrow(), u.canvas.width(), u.canvas.height(), 30.).2
}
fn style(u: &Ui) {
    let e = &u.editor;
    let session = e.session.borrow();
    let Some(s) = session.as_ref() else { return };
    let o = &s.draft;
    let d = u.deck.borrow();
    let b = e.view.buffer();
    let table = b.tag_table();
    for t in e.tags.take() {
        table.remove(&t)
    }
    let z = scale(u);
    e.zoom.set(z);
    let add = |tag: gtk::TextTag, a: i32, end: i32| {
        table.add(&tag);
        b.apply_tag(&tag, &b.iter_at_offset(a), &b.iter_at_offset(end));
        e.tags.borrow_mut().push(tag)
    };
    let scoped = d.local_style(u.index.get());
    let d = scoped.as_ref().unwrap_or(&d);
    let family = if o.font.is_empty() { &d.font } else { &o.font };
    let size = (render::fitted_size(&d, o) * z).max(1.);
    e.view.set_left_margin((4. * z) as i32);
    e.view.set_right_margin((4. * z) as i32);
    e.view.set_justification(match o.align {
        1 => gtk::Justification::Center,
        2 => gtk::Justification::Right,
        _ => gtk::Justification::Left,
    });
    for (a, end, st) in o.segments(0, b.char_count() as usize) {
        let link = rich::url(&st.link);
        let color = d.color(
            st.ink
                .as_deref()
                .unwrap_or(if link { "#2877d3" } else { &o.ink }),
        );
        let mut font = pango::FontDescription::new();
        font.set_family(render::font(st.font.as_deref().unwrap_or(family)));
        font.set_absolute_size(st.size.unwrap_or(o.size) / o.size * size * 1024.);
        font.set_weight(if st.bold.unwrap_or(o.bold) {
            pango::Weight::Bold
        } else {
            pango::Weight::Normal
        });
        font.set_style(if st.italic.unwrap_or(o.italic) {
            pango::Style::Italic
        } else {
            pango::Style::Normal
        });
        let mut tag = gtk::TextTag::builder()
            .font_desc(&font)
            .foreground(color)
            .strikethrough(o.strike)
            .line_height(o.spacing as f32)
            .pixels_below_lines((o.gap * z) as i32);
        if st.underline.unwrap_or(o.underline) || link {
            tag = tag.underline(pango::Underline::Single)
        }
        if !st.highlight.is_empty() {
            tag = tag.background(d.color(&st.highlight))
        }
        add(tag.build(), a as i32, end as i32)
    }
    for i in 0..b.line_count() {
        let p = o.para(i as usize);
        if p.list == 0 && p.level == 0 {
            continue;
        }
        if let Some(a) = b.iter_at_line(i) {
            let end = b.iter_at_line(i + 1).unwrap_or_else(|| b.end_iter());
            add(
                gtk::TextTag::builder()
                    .left_margin(
                        (4. * z + size * (p.level as f64 * 1.3 + if p.list > 0 { 1.6 } else { 0. }))
                            as i32,
                    )
                    .build(),
                a.offset(),
                end.offset(),
            );
        }
    }
    e.marks.queue_draw();
}
fn selection(b: &gtk::TextBuffer) -> (usize, usize) {
    if let Some((a, z)) = b.selection_bounds() {
        (a.offset() as usize, z.offset() as usize)
    } else {
        let pos = b.cursor_position() as usize;
        (pos, pos)
    }
}
pub fn sync(u: &Ui) {
    let e = &u.editor;
    let ss = e.session.borrow();
    let d = u.deck.borrow();
    let current = ss.as_ref().map(|s| &s.draft).or_else(|| {
        u.sel
            .borrow()
            .last()
            .and_then(|j| d.slides[u.index.get()].objects.get(*j))
    });
    let media_selected = current.is_some_and(|o| o.kind == "media");
    let current = current.filter(|o| o.kind == "text");
    let b = e.view.buffer();
    let slide_transition = d.slides[u.index.get()].transition;
    let scoped = d.local_style(u.index.get());
    let d = scoped.as_ref().unwrap_or(&d);
    let (a, end) = selection(&b);
    for (key, btn) in e.buttons.borrow().iter() {
        if *key == "Pausar / reanudar" {
            btn.set_sensitive(media_selected);
        }
        let on = current.is_some_and(|o| {
            let st = if ss.is_some() {
                ss.as_ref()
                    .and_then(|s| s.pending.as_ref())
                    .filter(|(at, _)| *at == a && a == end)
                    .map(|(_, style)| style.clone())
                    .unwrap_or_else(|| o.style_at(if a == end { a.saturating_sub(1) } else { a }))
            } else {
                Style::default()
            };
            let p = if ss.is_some() {
                o.para(b.iter_at_offset(a as i32).line() as usize)
            } else {
                o.para(0)
            };
            match *key {
                "Fuente" => {
                    let name = st.font.as_deref().unwrap_or(if o.font.is_empty() {
                        &d.font
                    } else {
                        &o.font
                    });
                    btn.set_tooltip_text(Some(name));
                    btn.set_label(&format!("{name}  ▾"));
                }
                "Tamaño" => btn.set_label(&format!("{}  ▾", st.size.unwrap_or(o.size))),
                _ => {}
            }
            match *key {
                "Negrita" => st.bold.unwrap_or(o.bold),
                "Subrayado" => st.underline.unwrap_or(o.underline),
                "Cursiva" => st.italic.unwrap_or(o.italic),
                "Enlace" => !st.link.is_empty(),
                "Viñetas" => p.list == 1,
                "Lista numerada" => p.list == 2,
                "Izquierda" => o.align == 0,
                "Centro" => o.align == 1,
                "Derecha" => o.align == 2,
                _ => false,
            }
        });
        if current.is_none() && matches!(*key, "Tamaño" | "Fuente") {
            btn.set_tooltip_text(Some(tr(key)));
            btn.set_label(tr(key));
        }
        let transition =
            ["Ninguna", "Desvanecer", "Deslizar", "Empujar"].get(slide_transition) == Some(key);
        if matches!(*key, "Fuente" | "Tamaño")
            && let Some(label) = btn.child().and_downcast::<Label>()
        {
            label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            let chars = if *key == "Fuente" { 17 } else { 8 };
            label.set_width_chars(if *key == "Fuente" && current.is_some() {
                12
            } else {
                -1
            });
            label.set_max_width_chars(chars);
        }
        if transition || on || (*key == "Independiente" && scoped.is_some()) {
            btn.add_css_class("chosen")
        } else {
            btn.remove_css_class("chosen")
        }
    }
}
fn changed(u: &Ui) {
    u.changed();
    style(u);
    sync(u);
    if let Some(t) = u.editor.thumb.borrow().as_ref().and_then(|w| w.upgrade()) {
        t.queue_draw()
    }
    u.editor.layer.queue_allocate();
    u.editor.marks.queue_draw();
}
pub fn undo(u: &Ui, redo: bool) {
    let e = &u.editor;
    let b = e.view.buffer();
    let mut ss = e.session.borrow_mut();
    let Some(s) = ss.as_mut() else { return };
    let (a, z) = if redo {
        (&mut s.redo, &mut s.undo)
    } else {
        (&mut s.undo, &mut s.redo)
    };
    let Some((o, pos)) = a.pop() else { return };
    z.push((s.draft.clone(), b.cursor_position()));
    s.draft = o;
    s.pending = None;
    let text = s.draft.text.clone();
    drop(ss);
    e.busy.set(true);
    b.set_text(&text);
    b.place_cursor(&b.iter_at_offset(pos));
    e.busy.set(false);
    changed(u)
}
pub fn format(u: &Rc<Ui>, key: &'static str, value: &str) {
    let e = &u.editor;
    let b = e.view.buffer();
    let mut ss = e.session.borrow_mut();
    let Some(s) = ss.as_mut() else { return };
    let (a, end) = selection(&b);
    let mut last = b.iter_at_offset(end as i32);
    if a != end {
        last.backward_char();
    }
    let first = b.iter_at_offset(a as i32).line() as usize;
    let last = last.line() as usize;
    if a != end
        || matches!(
            key,
            "Viñetas" | "Lista numerada" | "Tab" | "BackTab" | "Izquierda" | "Centro" | "Derecha"
        )
    {
        s.remember(b.cursor_position());
    }
    let o = &mut s.draft;
    let st = if a == end {
        s.pending
            .as_ref()
            .filter(|(at, _)| *at == a)
            .map(|(_, style)| style.clone())
            .unwrap_or_else(|| o.style_at(a.saturating_sub(1)))
    } else {
        o.style_at(a)
    };
    let bold = st.bold.unwrap_or(o.bold);
    let italic = st.italic.unwrap_or(o.italic);
    let underline = st.underline.unwrap_or(o.underline);
    match key {
        "Izquierda" | "Centro" | "Derecha" => {
            o.align = match key {
                "Centro" => 1,
                "Derecha" => 2,
                _ => 0,
            }
        }
        "Viñetas" | "Lista numerada" | "Tab" | "BackTab" => {
            o.paras.resize(
                b.line_count() as usize,
                Para {
                    list: o.list,
                    level: 0,
                },
            );
            let list = if key == "Viñetas" { 1 } else { 2 };
            let desired = if o.para(first).list == list { 0 } else { list };
            for p in &mut o.paras[first..=last] {
                match key {
                    "Tab" => p.level = (p.level + 1).min(8),
                    "BackTab" => p.level = p.level.saturating_sub(1),
                    _ => p.list = desired,
                }
            }
        }
        _ => {
            let base = o.size;
            let apply = |v: &mut Style| match key {
                "Aumentar fuente" | "Reducir fuente" => {
                    v.size = Some(
                        (v.size.unwrap_or(base) + if key == "Aumentar fuente" { 2. } else { -2. })
                            .clamp(6., 400.),
                    )
                }
                "Negrita" => v.bold = Some(!bold),
                "Cursiva" => v.italic = Some(!italic),
                "Subrayado" => v.underline = Some(!underline),
                "Color" => v.ink = Some(value.into()),
                "Tamaño" => v.size = value.parse().ok(),
                "Fuente" => v.font = Some(value.into()),
                "Resaltado" => v.highlight = value.into(),
                "Enlace" => v.link = value.into(),
                _ => {}
            };
            if a == end {
                let mut next = st;
                apply(&mut next);
                s.pending = Some((a, next));

                drop(ss);
                sync(u);
                e.view.grab_focus();
                return;
            }
            s.pending = None;
            o.format_range(a, end, apply);
        }
    }
    drop(ss);
    changed(u);
    e.view.grab_focus();
}
pub fn command(u: &Rc<Ui>, key: &'static str) -> bool {
    if !active(u) {
        return false;
    }
    let b = u.editor.view.buffer();
    match key {
        "Negrita" | "Cursiva" | "Subrayado" | "Viñetas" | "Lista numerada" | "Izquierda"
        | "Centro" | "Derecha" => format(u, key, ""),
        "Enlace" => {
            let (a, end) = selection(&b);
            if a == end {
                u.status.set_text(tr("Selecciona texto"));
                return true;
            }
            let link = u
                .editor
                .session
                .borrow()
                .as_ref()
                .unwrap()
                .draft
                .style_at(a)
                .link;
            tools::prompt(u, key, &link, |u, v| {
                let v = v.trim();
                if v.is_empty() || rich::url(v) {
                    format(u, "Enlace", v)
                } else {
                    u.error("https://…  ·  http://…")
                }
            })
        }
        "Tamaño" => {
            let s = u.editor.session.borrow();
            let o = &s.as_ref().unwrap().draft;
            let size = o.style_at(selection(&b).0).size.unwrap_or(o.size);
            tools::size_dialog(u, size, |u, v| format(u, "Tamaño", &v.to_string()))
        }
        "Color" | "Resaltado" => tools::paint(u, key),
        "Quitar resaltado" => format(u, "Resaltado", ""),
        "Fuente" => tools::font(u, false),
        "Copiar" | "Cortar" | "Pegar" => {
            let cb = gtk::prelude::WidgetExt::clipboard(&u.win);
            match key {
                "Copiar" => b.copy_clipboard(&cb),
                "Cortar" => b.cut_clipboard(&cb, true),
                _ => b.paste_clipboard(&cb, None, true),
            }
        }
        "Editar" => {
            u.editor.view.grab_focus();
        }
        _ => {
            finish(u, false);
            return false;
        }
    }
    true
}
pub fn wire(u: &Rc<Ui>) {
    let e = &u.editor;
    e.view.set_wrap_mode(gtk::WrapMode::WordChar);
    e.view.add_css_class("inline");
    e.view.set_accepts_tab(false);
    e.panel.set_child(Some(&e.view));
    e.panel.add_css_class("editbox");
    e.panel
        .set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    e.panel.set_visible(false);
    e.layer.add_overlay(&e.panel);
    e.marks.set_can_target(false);
    e.layer.add_overlay(&e.marks);
    let weak = Rc::downgrade(u);
    e.layer.connect_get_child_position(move |layer, child| {
        let u = weak.upgrade()?;
        let e = &u.editor;
        if child != &e.panel {
            return None;
        }
        let ss = e.session.borrow();
        let o = &ss.as_ref()?.draft;
        let (x, y, z) = canvas::transform(&u.deck.borrow(), layer.width(), layer.height(), 30.);
        if (e.zoom.get() - z).abs() > 0.0001 {
            let weak = Rc::downgrade(&u);
            glib::idle_add_local_once(move || {
                if let Some(u) = weak.upgrade() {
                    style(&u)
                }
            });
        }
        Some(gdk::Rectangle::new(
            (x + o.x * z).round() as i32,
            (y + o.y * z).round() as i32,
            (o.w * z).round().max(28.) as i32,
            (o.h * z).max(o.size * z * 1.35).round().max(32.) as i32,
        ))
    });
    let weak = Rc::downgrade(u);
    e.marks.set_draw_func(move |_, c, _, _| {
        let Some(u) = weak.upgrade() else { return };
        let e = &u.editor;
        let session = e.session.borrow();
        let Some(s) = session.as_ref() else { return };
        let b = e.view.buffer();
        let o = &s.draft;
        let z = e.zoom.get();
        let Some(bounds) = e.panel.compute_bounds(&e.layer) else {
            return;
        };
        c.rectangle(
            bounds.x() as f64,
            bounds.y() as f64,
            bounds.width() as f64,
            bounds.height() as f64,
        );
        c.clip();
        c.translate(
            bounds.x() as f64,
            bounds.y() as f64 - e.panel.vadjustment().value(),
        );
        render::color(c, u.deck.borrow().color(&o.ink));
        let size = render::fitted_size(&u.deck.borrow(), o);
        c.set_font_size(size * z * 0.85);
        for (i, prefix) in o.prefixes().iter().enumerate() {
            if prefix.is_empty() {
                continue;
            }
            if let Some(it) = b.iter_at_line(i as i32) {
                let y = e.view.iter_location(&it).y();
                c.move_to(
                    (4. + o.para(i).level as f64 * size * 1.3) * z,
                    y as f64 + size * z,
                );
                let _ = c.show_text(prefix);
            }
        }
    });
    let marks = e.marks.downgrade();
    e.panel.vadjustment().connect_value_changed(move |_| {
        if let Some(m) = marks.upgrade() {
            m.queue_draw()
        }
    });
    let b = e.view.buffer();
    b.set_enable_undo(false);
    let weak = Rc::downgrade(u);
    b.connect_insert_text(move |_, it, text| {
        if let Some(u) = weak.upgrade()
            && !u.editor.busy.get()
            && let Some(s) = u.editor.session.borrow_mut().as_mut()
        {
            let at = it.offset();
            s.remember(at);
            let at = at as usize;
            s.draft.splice(at, at, text);
            if let Some((p, style)) = s.pending.take()
                && p == at
            {
                s.draft
                    .format_range(at, at + text.chars().count(), |v| *v = style.clone());
            }
        }
    });
    let weak = Rc::downgrade(u);
    b.connect_delete_range(move |_, a, b| {
        if let Some(u) = weak.upgrade()
            && !u.editor.busy.get()
            && let Some(s) = u.editor.session.borrow_mut().as_mut()
        {
            s.pending = None;
            s.remember(a.offset());
            s.draft.splice(a.offset() as usize, b.offset() as usize, "")
        }
    });
    let weak = Rc::downgrade(u);
    b.connect_changed(move |_| {
        if let Some(u) = weak.upgrade()
            && !u.editor.busy.get()
            && active(&u)
        {
            changed(&u)
        }
    });
    let weak = Rc::downgrade(u);
    b.connect_cursor_position_notify(move |_| {
        if let Some(u) = weak.upgrade()
            && !u.editor.busy.get()
        {
            sync(&u)
        }
    });
    let key = gtk::EventControllerKey::new();
    key.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(u);
    key.connect_key_pressed(move |_, k, _, mods| {
        let Some(u) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        use gdk::Key as K;
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
        if mods.intersects(gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK) {
            return glib::Propagation::Proceed;
        }
        match (ctrl, k) {
            (_, K::Escape) => finish(&u, true),
            (true, K::Return) => finish(&u, false),
            (true, K::z | K::Z | K::y) => undo(&u, shift || k == K::y),
            (false, K::Tab | K::ISO_Left_Tab) => {
                format(&u, if shift { "BackTab" } else { "Tab" }, "")
            }
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    e.view.add_controller(key);
    let weak = Rc::downgrade(u);
    u.view.connect_has_focus_notify(move |v| {
        if v.has_focus()
            && let Some(u) = weak.upgrade()
            && active(&u)
        {
            finish(&u, false);
            v.grab_focus();
        }
    });
}
