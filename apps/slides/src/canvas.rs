use super::*;
pub fn transform(d: &Deck, w: i32, h: i32, m: f64) -> (f64, f64, f64) {
    let z = (((w as f64 - 2. * m) / d.w).min((h as f64 - 2. * m) / d.h)).max(0.01);
    ((w as f64 - z * d.w) / 2., (h as f64 - z * d.h) / 2., z)
}
pub fn fit(c: &cairo::Context, d: &Deck, w: i32, h: i32, m: f64) -> f64 {
    let (x, y, z) = transform(d, w, h, m);
    c.translate(x, y);
    c.scale(z, z);
    z
}
pub fn coords(u: &Ui, x: f64, y: f64) -> (f64, f64, f64) {
    let (a, b, z) = transform(&u.deck.borrow(), u.canvas.width(), u.canvas.height(), 30.);
    ((x - a) / z, (y - b) / z, z)
}
pub fn zoom(u: &Ui, z: f64) {
    u.zoom.set(z);
    let d = u.deck.borrow();
    let w = u.viewbox.width();
    let h = u.viewbox.height();
    let base = transform(&d, w, h, 30.).2 * z;
    u.canvas
        .set_size_request((base * d.w + 60.) as i32, (base * d.h + 60.) as i32);
    u.canvas.queue_draw()
}
fn line(c: &cairo::Context, x: f64, y: f64, u: f64, v: f64) {
    c.move_to(x, y);
    c.line_to(u, v);
    let _ = c.stroke();
}
fn draw(u: &Ui, c: &cairo::Context, w: i32, h: i32) {
    let d = u.deck.borrow();
    let i = u.index.get();
    let s = &d.slides[i];
    let dark = adw::StyleManager::default().is_dark();
    render::color(c, if dark { "#19191d" } else { "#e5e5e9" });
    let _ = c.paint();
    let z = fit(c, &d, w, h, 30.);
    for k in 1..10 {
        let a = k as f64 / z;
        c.rectangle(-a, 4. / z - a, d.w + 2. * a, d.h + 2. * a);
        c.set_source_rgba(0., 0., 0., 0.018);
        let _ = c.fill();
    }
    if let Some(s) = u.editor.session.borrow().as_ref()
        && !s.new
    {
        let mut tmp = d.clone();
        tmp.slides[i].objects[s.id].text.clear();
        render::scene(c, &tmp, i, None)
    } else {
        render::live_scene(c, &d, i, i, None, Some(&u.players))
    }
    c.set_line_width(1. / z);
    if u.grid.get() {
        c.set_source_rgba(0.43, 0.48, 0.55, 0.34);
        for x in (0..d.w as usize).step_by(40) {
            line(c, x as f64, 0., x as f64, d.h)
        }
        for y in (0..d.h as usize).step_by(40) {
            line(c, 0., y as f64, d.w, y as f64)
        }
    }
    if u.rulers.get() {
        render::color(c, "#888990");
        c.set_font_size(10. / z);
        for k in (0..=(d.w.max(d.h) as usize)).step_by(20) {
            let p = k as f64;
            let h = if k % 100 == 0 { 10. } else { 4. } / z;
            if p <= d.w {
                line(c, p, -3. / z, p, -h);
                if k % 100 == 0 {
                    c.move_to(p, -14. / z);
                    let _ = c.show_text(&k.to_string());
                }
            }
            if p <= d.h {
                line(c, -3. / z, p, -h, p)
            }
        }
    }
    render::color(c, "#ef583a");
    let (gx, gy) = u.guides.get();
    if let Some(x) = gx {
        line(c, x, 0., x, d.h)
    }
    if let Some(y) = gy {
        line(c, 0., y, d.w, y)
    }
    if let Some([x, y, a, b]) = u.lasso.get() {
        c.rectangle(x, y, a, b);
        let _ = c.stroke();
    }
    if editor::active(u) {
        return;
    }
    for &j in u.sel.borrow().iter() {
        let Some(o) = s.objects.get(j) else { continue };
        o.outline(c, z, u.sel.borrow().len() == 1);
    }
}
fn snapping(
    d: &Deck,
    s: &Slide,
    ids: &[usize],
    axis: bool,
    pos: f64,
    size: f64,
    tol: f64,
) -> (f64, Option<f64>) {
    let max = if axis { d.w } else { d.h };
    let mut marks = vec![0., max / 2., max];
    let mut spans = vec![];
    for (j, o) in s.objects.iter().enumerate() {
        if !ids.contains(&j) && !o.hidden && o.connector.is_none() {
            let [x, y, right, bottom] = o.bounds();
            let (p, w) = if axis {
                (x, right - x)
            } else {
                (y, bottom - y)
            };
            marks.extend([p, p + w / 2., p + w]);
            spans.push((p, p + w))
        }
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    for pair in spans.windows(2) {
        let gap = pair[1].0 - pair[0].1;
        if gap >= 0. {
            marks.extend([pair[1].1 + gap, pair[0].0 - gap]);
            if gap >= size {
                marks.push((pair[1].0 + pair[0].1) / 2.)
            }
        }
    }
    let mut best = (tol, None);
    for target in marks {
        for pt in [pos, pos + size * 0.5, pos + size] {
            if (target - pt).abs() < best.0.abs() {
                best = (target - pt, Some(target))
            }
        }
    }
    if best.1.is_some() { best } else { (0., None) }
}
pub fn wire(u: &Rc<Ui>) {
    let weak = Rc::downgrade(u);
    u.canvas.set_draw_func(move |_, c, w, h| {
        if let Some(u) = weak.upgrade() {
            draw(&u, c, w, h)
        }
    });
    let motion = gtk::EventControllerMotion::new();
    let weak = Rc::downgrade(u);
    motion.connect_motion(move |_, x, y| {
        let Some(u) = weak.upgrade() else { return };
        let (x, y, z) = coords(&u, x, y);
        let ids = u.sel.borrow();
        let d = u.deck.borrow();
        let objects = &d.slides[u.index.get()].objects;
        let cursor = if ids.len() == 1
            && let Some(o) = objects.get(ids[0])
            && let Some(h) = o.handle(x, y, z)
        {
            match h {
                geometry::Handle::Rotate => Some("grab"),
                geometry::Handle::Size(i, j) => {
                    let angle = (j as f64).atan2(i as f64).to_degrees() + o.angle;
                    Some(
                        ["ew-resize", "nwse-resize", "ns-resize", "nesw-resize"]
                            [((angle / 45.).round() as i32).rem_euclid(4) as usize],
                    )
                }
            }
        } else if objects
            .iter()
            .rev()
            .find(|o| o.hit(x, y))
            .is_some_and(|o| !o.locked)
        {
            Some("move")
        } else {
            None
        };
        u.canvas.set_cursor_from_name(cursor);
    });
    u.canvas.add_controller(motion);
    let drag = gtk::GestureDrag::new();
    let state = Rc::new(RefCell::new(
        None::<(u64, Snapshot, f64, f64, f64, Option<geometry::Handle>, bool)>,
    ));
    let weak = Rc::downgrade(u);
    let st = state.clone();
    drag.connect_drag_begin(move |g, x, y| {
        let Some(u) = weak.upgrade() else { return };
        editor::finish(&u, false);
        u.canvas.grab_focus();
        let (x, y, z) = coords(&u, x, y);
        let d = u.deck.borrow();
        let objs = &d.slides[u.index.get()].objects;
        let mut ids = u.sel.borrow_mut();
        let shift = g
            .current_event_state()
            .contains(gdk::ModifierType::SHIFT_MASK);
        let resize = if ids.len() == 1 {
            objs.get(ids[0]).and_then(|o| o.handle(x, y, z))
        } else {
            None
        };
        let hit = objs.iter().rposition(|o| o.hit(x, y));
        if resize.is_none() {
            if let Some(j) = hit {
                if !shift && !ids.contains(&j) {
                    ids.clear()
                }
                let group = objs[j].group;
                let remove = shift && ids.contains(&j);
                for (k, o) in objs.iter().enumerate() {
                    if k == j || group > 0 && o.group == group {
                        if remove {
                            ids.retain(|&n| n != k)
                        } else if !ids.contains(&k) {
                            ids.push(k)
                        }
                    }
                }
            } else if !shift {
                ids.clear()
            }
        }
        drop(ids);
        drop(d);
        editor::sync(&u);
        layers::refresh(&u);
        st.replace(Some((
            u.revision.get(),
            u.snapshot(),
            x,
            y,
            z,
            resize,
            hit.is_none() && resize.is_none(),
        )));
        u.canvas.queue_draw()
    });
    let weak = Rc::downgrade(u);
    let st = state.clone();
    drag.connect_drag_update(move |g, dx, dy| {
        let Some(u) = weak.upgrade() else { return };
        let st = st.borrow();
        let Some((revision, (d, i, ids), x, y, z, resize, boxsel)) = st.as_ref() else {
            return;
        };
        // A command during a gesture can remove or reorder the drag targets.
        if *revision != u.revision.get() {
            return;
        }
        let s = &d.slides[*i];
        let (mut a, mut b) = (dx / z, dy / z);
        if *boxsel {
            u.lasso.set(Some([*x, *y, a, b]));
            let mut selected = ids.clone();
            for (j, o) in s.objects.iter().enumerate() {
                let [l, t, r, bottom] = o.bounds();
                if !o.hidden
                    && o.connector.is_none()
                    && l < x.max(*x + a)
                    && t < y.max(*y + b)
                    && r > x.min(*x + a)
                    && bottom > y.min(*y + b)
                {
                    for k in s.group_ids(j) {
                        if !selected.contains(&k) {
                            selected.push(k)
                        }
                    }
                }
            }
            u.sel.replace(selected);
        } else {
            if u.snap.get()
                && resize.is_none()
                && let Some([l, t, r, bottom]) = ids
                    .iter()
                    .map(|&j| &s.objects[j])
                    .filter(|o| o.connector.is_none() && !o.locked && !o.hidden)
                    .map(Obj::bounds)
                    .reduce(|a, b| {
                        [
                            a[0].min(b[0]),
                            a[1].min(b[1]),
                            a[2].max(b[2]),
                            a[3].max(b[3]),
                        ]
                    })
            {
                let (ax, gx) = snapping(d, s, ids, true, l + a, r - l, 6. / z);
                let (by, gy) = snapping(d, s, ids, false, t + b, bottom - t, 6. / z);
                u.guides.set((gx, gy));
                a += ax;
                b += by
            }
            let mut deck = u.deck.borrow_mut();
            for &j in ids {
                let o = &s.objects[j];
                if o.locked
                    || o.connector.is_some()
                    || o.group != 0
                        && s.objects
                            .iter()
                            .any(|other| other.group == o.group && other.locked)
                {
                    continue;
                }
                let t = &mut deck.slides[*i].objects[j];
                if let Some(handle) = resize {
                    t.drag_handle(
                        o,
                        *handle,
                        (*x, *y),
                        (a, b),
                        g.current_event_state()
                            .contains(gdk::ModifierType::SHIFT_MASK),
                    );
                    u.status
                        .set_text(&format!("{:.0} × {:.0}   ·   {:.1}°", t.w, t.h, t.angle));
                } else {
                    t.x = o.x + a;
                    t.y = o.y + b
                }
            }
        }
        u.canvas.queue_draw()
    });
    let weak = Rc::downgrade(u);
    drag.connect_drag_end(move |_, _, _| {
        if let Some(u) = weak.upgrade() {
            u.guides.set((None, None));
            u.lasso.set(None);
            if let Some((revision, old, ..)) = state.take()
                && revision == u.revision.get()
            {
                u.commit_edit(old);
                return;
            }
            layers::refresh(&u);
            editor::sync(&u);
            u.canvas.queue_draw()
        }
    });
    u.canvas.add_controller(drag);
    let click = gtk::GestureClick::new();
    click.set_button(0);
    let weak = Rc::downgrade(u);
    click.connect_pressed(move |g, n, x, y| {
        if let Some(u) = weak.upgrade()
            && (n == 2 || g.current_button() == 3)
        {
            let (a, b, _) = coords(&u, x, y);
            let hit = u.deck.borrow().slides[u.index.get()]
                .objects
                .iter()
                .rposition(|o| !o.hidden && o.hit(a, b));
            if let Some(j) = hit
                && !u.sel.borrow().contains(&j)
            {
                u.sel
                    .replace(u.deck.borrow().slides[u.index.get()].group_ids(j));
            }
            if g.current_button() == 3 {
                if hit.is_none() {
                    u.sel.take();
                }
                u.canvas.grab_focus();
                layers::refresh(&u);
                editor::sync(&u);
                u.canvas.queue_draw();
                context::canvas(&u, Some((x, y)))
            } else if let Some(j) = hit
                && u.deck.borrow().slides[u.index.get()].objects[j].kind == "text"
            {
                glib::idle_add_local_once({
                    let weak = Rc::downgrade(&u);
                    move || {
                        if let Some(u) = weak.upgrade() {
                            editor::start(&u, Some(j), Some((a, b)), None)
                        }
                    }
                });
            } else if let Some(j) = hit {
                let mut ids = u.sel.borrow_mut();
                ids.retain(|&k| k != j);
                ids.push(j);
                drop(ids);
                if u.deck.borrow().slides[u.index.get()].objects[j].kind == "table" {
                    let weak = Rc::downgrade(&u);
                    glib::idle_add_local_once(move || {
                        if let Some(u) = weak.upgrade() {
                            sheet::direct(&u, j, a, b)
                        }
                    });
                } else {
                    tools::edit(&u)
                }
            }
            u.canvas.queue_draw()
        }
    });
    u.canvas.add_controller(click);
    let key = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(u);
    key.connect_key_pressed(move |_, k, _, mods| {
        let Some(u) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        use gdk::Key as K;
        if mods.intersects(gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK)
            || (mods.contains(gdk::ModifierType::CONTROL_MASK)
                && !matches!(k, K::Left | K::Right | K::Up | K::Down))
        {
            return glib::Propagation::Proceed;
        }
        {
            match k {
                K::Delete | K::BackSpace => tools::command(&u, "Eliminar"),
                K::Return => tools::edit(&u),
                _ if !mods
                    .intersects(gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK)
                    && k.to_unicode().is_some_and(|c| !c.is_control()) =>
                {
                    let id = u.sel.borrow().last().copied();
                    if let Some(j) = id
                        && u.deck.borrow().slides[u.index.get()].objects[j].kind == "text"
                    {
                        editor::start(&u, Some(j), None, k.to_unicode())
                    }
                }
                K::Escape => {
                    u.sel.take();
                    layers::refresh(&u);
                    editor::sync(&u);
                    u.canvas.queue_draw()
                }
                K::Page_Down => u.go(u.index.get() + 1),
                K::Page_Up => u.go(u.index.get().saturating_sub(1)),
                K::Left | K::Right | K::Up | K::Down => {
                    let n = if mods.contains(gdk::ModifierType::CONTROL_MASK) {
                        0.25
                    } else if mods.contains(gdk::ModifierType::SHIFT_MASK) {
                        10.
                    } else {
                        1.
                    };
                    u.objects(|o| {
                        if !o.locked && o.connector.is_none() {
                            match k {
                                K::Left => o.x -= n,
                                K::Right => o.x += n,
                                K::Up => o.y -= n,
                                _ => o.y += n,
                            }
                        }
                    })
                }
                _ => return glib::Propagation::Proceed,
            }
        }
        glib::Propagation::Stop
    });
    u.canvas.add_controller(key)
}
