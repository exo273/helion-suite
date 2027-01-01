use super::*;

fn action(u: &Rc<Ui>, line: i32, key: &str) {
    let b = u.view.buffer();
    let Some(mut a) = b.iter_at_line(line) else {
        return;
    };
    match key {
        "copy" => u.duplicate_line(line),
        "up" => u.shift_line(line, false),
        "down" => u.shift_line(line, true),
        "add" | "delete" => {
            let mut z = a;
            if !z.ends_line() {
                z.forward_to_line_end();
            }
            u.checkpoint(true);
            u.view.grab_focus();
            if key == "add" {
                b.insert(&mut z, "\n");
                b.place_cursor(&z);
                quick::commands(u);
            } else {
                if z.is_end() {
                    a.backward_char();
                } else {
                    z.forward_char();
                }
                b.delete(&mut a, &mut z);
                lists::normalize(&b, (line - 1).max(0), line);
                b.place_cursor(&b.iter_at_line(line).unwrap_or_else(|| b.end_iter()));
            }
        }
        _ => (),
    }
}

fn destination(view: &TextView, y: i32, source: i32) -> (i32, i32) {
    let (at, _) = view.line_at_y(y.max(0));
    let (top, h) = view.line_yrange(&at);
    let below = y >= top + h / 2;
    let slot = at.line() + i32::from(below);
    (
        slot - i32::from(slot > source),
        if below { top + h } else { top },
    )
}

pub fn wire(u: &Rc<Ui>, area: &gtk::Overlay) {
    let grip = gtk::MenuButton::builder()
        .child(&Label::new(Some("⠿")))
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .css_classes(["block-grip", "flat"])
        .tooltip_text(tr("Arrastra para mover · Clic para ver opciones"))
        .visible(false)
        .build();
    grip.set_cursor_from_name(Some("grab"));
    let pop = gtk::Popover::new();
    let menu = Row::new(Vertical, 2);
    let current = Rc::new(Cell::new(0));
    for (sym, title, key) in [
        ("list-add-symbolic", tr("Insertar debajo"), "add"),
        ("edit-copy-symbolic", tr("Duplicar bloque"), "copy"),
        ("go-up-symbolic", tr("Subir"), "up"),
        ("go-down-symbolic", tr("Bajar"), "down"),
        ("user-trash-symbolic", tr("Eliminar bloque"), "delete"),
    ] {
        let button = item(sym, title);
        let line = current.clone();
        let popup = pop.downgrade();
        bind(&button, u, move |u| {
            if let Some(p) = popup.upgrade() {
                p.popdown();
            }
            action(u, line.get(), key);
        });
        menu.append(&button);
    }
    pop.set_child(Some(&menu));
    grip.set_popover(Some(&pop));
    area.add_overlay(&grip);
    let handle = grip.downgrade();
    u.view.buffer().connect_changed(move |_| {
        if let Some(h) = handle.upgrade() {
            h.popdown();
            h.set_visible(false);
        }
    });
    let rule = Row::new(Horizontal, 0);
    rule.set_valign(gtk::Align::Start);
    rule.set_margin_start(26);
    rule.set_height_request(3);
    rule.add_css_class("block-drop");
    rule.set_can_target(false);
    rule.set_visible(false);
    area.add_overlay(&rule);
    let motion = gtk::EventControllerMotion::new();
    motion.set_propagation_phase(gtk::PropagationPhase::Capture);
    let dragging = Rc::new(Cell::new(false));
    let weak = Rc::downgrade(u);
    let line = current.clone();
    let active = dragging.clone();
    let handle = grip.clone();
    let popup = pop.clone();
    motion.connect_motion(move |_, _, y| {
        let Some(u) = weak.upgrade() else { return };
        if active.get() || popup.is_visible() {
            return;
        }
        let (at, _) = u.view.line_at_y(y as i32);
        let (top, h) = u.view.line_yrange(&at);
        line.set(at.line());
        handle.set_margin_top(top.max(0));
        handle.set_visible(y <= (top + h + 3) as f64);
    });
    let active = dragging.clone();
    let handle = grip.clone();
    motion.connect_leave(move |_| {
        if !active.get() && !pop.is_visible() {
            handle.set_visible(false);
        }
    });
    area.add_controller(motion);
    let drag = gtk::GestureDrag::new();
    drag.set_propagation_phase(gtk::PropagationPhase::Capture);
    let active = dragging.clone();
    drag.connect_drag_begin(move |g, _, _| {
        active.set(true);
        g.set_state(gtk::EventSequenceState::Claimed);
    });
    let weak = Rc::downgrade(u);
    let line = current.clone();
    let marker = rule.clone();
    drag.connect_drag_update(move |g, _, dy| {
        let Some(u) = weak.upgrade() else { return };
        let Some((_, y)) = g.start_point() else {
            return;
        };
        let handle = g.widget().unwrap();
        let (to, edge) = destination(&u.view, handle.margin_top() + (y + dy) as i32, line.get());
        marker.set_margin_top((edge - 1).max(0));
        marker.set_visible(to != line.get());
        handle.set_cursor_from_name(Some("grabbing"));
    });
    let weak = Rc::downgrade(u);
    let active = dragging.clone();
    let marker = rule.clone();
    drag.connect_drag_end(move |g, dx, dy| {
        if !active.replace(false) {
            return;
        }
        marker.set_visible(false);
        let Some(u) = weak.upgrade() else { return };
        let handle = g.widget().and_downcast::<gtk::MenuButton>().unwrap();
        handle.set_cursor_from_name(Some("grab"));
        if dx.abs() < 5. && dy.abs() < 5. {
            handle.popup();
            return;
        }
        let Some((_, y)) = g.start_point() else {
            return;
        };
        let (to, _) = destination(
            &u.view,
            handle.margin_top() + (y + dy) as i32,
            current.get(),
        );
        handle.set_visible(false);
        u.move_line(current.get(), to);
    });
    drag.connect_cancel(move |_, _| {
        dragging.set(false);
        rule.set_visible(false);
    });
    grip.add_controller(drag);
}
