use super::*;

pub fn wire(u: &Rc<Ui>, body: &Row, bar: &gtk::HeaderBar) {
    let panel = &u.layers;
    panel.set_orientation(Vertical);
    panel.set_hexpand(false);
    panel.set_width_request(268);
    panel.add_css_class("layer-panel");
    let head = Row::new(Horizontal, 4);
    let title = label(tr("Capas"), "heading");
    title.set_hexpand(true);
    head.append(&title);
    head.append(&icon(u, "window-close-symbolic", "Cerrar", toggle));
    panel.append(&head);
    let order = Row::new(Horizontal, 3);
    for (sym, key) in [
        ("go-top-symbolic", "Al frente"),
        ("go-up-symbolic", "Subir"),
        ("go-down-symbolic", "Bajar"),
        ("go-bottom-symbolic", "Al fondo"),
    ] {
        let b = icon(u, sym, key, move |u| tools::command(u, key));
        b.set_hexpand(true);
        order.append(&b);
    }
    panel.append(&order);
    panel.append(&gtk::Separator::new(Horizontal));
    let list = scroll(&u.layer_rows);
    list.set_policy(gtk::PolicyType::External, gtk::PolicyType::Automatic);
    panel.append(&list);
    panel.set_visible(false);
    body.append(panel);
    bar.pack_end(&icon(u, "view-list-symbolic", "Capas", toggle));
}
pub fn toggle(u: &Rc<Ui>) {
    u.layers.set_visible(!u.layers.is_visible());
    refresh(u)
}

pub fn title(o: &Obj, j: usize) -> String {
    if !o.name.trim().is_empty() {
        return o.name.clone();
    }
    if o.kind == "text" && !o.text.trim().is_empty() {
        return o
            .text
            .trim()
            .lines()
            .next()
            .unwrap()
            .chars()
            .take(60)
            .collect();
    }
    let name = match o.kind.as_str() {
        "line" if o.connector.is_some() => "Conector",
        "line" => "Línea",
        "image" => "Imagen",
        "table" => "Tabla",
        "number" => "Número",
        "media" => "Audio y vídeo",
        "bar" | "pie" | "column" | "plot" => "Gráfico",
        "text" => "Texto",
        k => shapes::lookup(k).map_or(k, |item| item.1),
    };
    format!("{} {}", tr(name), j + 1)
}

fn reorder(slide: &mut Slide, ids: &mut Vec<usize>, order: &[usize]) {
    for id in ids.iter_mut() {
        *id = order.iter().position(|i| i == id).unwrap()
    }
    slide.remap(order)
}
pub fn step(u: &Rc<Ui>, up: bool) {
    u.change(|d, i| {
        let s = &mut d.slides[i];
        let mut order: Vec<_> = (0..s.objects.len()).collect();
        let mut ids = u.sel.borrow_mut();
        let n = order.len();
        for k in 1..n {
            let (a, b) = if up { (n - k - 1, n - k) } else { (k, k - 1) };
            if ids.contains(&order[a]) && !ids.contains(&order[b]) {
                order.swap(a, b)
            }
        }
        reorder(s, &mut ids, &order)
    })
}

pub fn refresh(u: &Rc<Ui>) {
    if !u.layers.is_visible() {
        return;
    }
    let col = &u.layer_rows;
    while let Some(row) = col.first_child() {
        col.remove(&row)
    }
    let d = u.deck.borrow();
    let slide = &d.slides[u.index.get()];
    for (j, o) in slide.objects.iter().enumerate().rev() {
        let row = Row::new(Horizontal, 0);
        row.add_css_class("layer");
        if u.sel.borrow().contains(&j) {
            row.add_css_class("chosen")
        }
        let name = title(o, j);
        let item = btn(u, "", move |u| {
            editor::finish(u, false);
            let s = &u.deck.borrow().slides[u.index.get()];
            if s.objects[j].hidden {
                return;
            }
            u.sel.replace(s.group_ids(j));
            u.canvas.grab_focus();
            u.canvas.queue_draw();
            editor::sync(u);
            refresh(u)
        });
        let text = label(&name, "layer-title");
        if o.hidden {
            text.add_css_class("dim-label")
        }
        text.set_ellipsize(gtk::pango::EllipsizeMode::End);
        text.set_width_chars(1);
        text.set_max_width_chars(13);
        item.set_child(Some(&text));
        item.set_hexpand(true);
        item.set_tooltip_text(Some(&name));
        row.append(&item);
        row.append(&icon(u, "document-edit-symbolic", "Renombrar", move |u| {
            editor::finish(u, false);
            tools::prompt(u, "Renombrar", &name, move |u, s| {
                u.change(|d, i| d.slides[i].objects[j].name = s.trim().into())
            })
        }));
        row.append(&icon(
            u,
            if o.locked {
                "changes-allow-symbolic"
            } else {
                "changes-prevent-symbolic"
            },
            if o.locked { "Desbloquear" } else { "Bloquear" },
            move |u| {
                u.change(|d, i| {
                    let s = &mut d.slides[i];
                    let lock = !s.objects[j].locked;
                    for k in s.group_ids(j) {
                        s.objects[k].locked = lock
                    }
                })
            },
        ));
        row.append(&icon(
            u,
            if o.hidden {
                "view-conceal-symbolic"
            } else {
                "view-reveal-symbolic"
            },
            if o.hidden { "Mostrar" } else { "Ocultar" },
            move |u| {
                u.change(|d, i| {
                    let s = &mut d.slides[i];
                    let hide = !s.objects[j].hidden;
                    for k in s.group_ids(j) {
                        s.objects[k].hidden = hide;
                    }
                    u.sel.borrow_mut().retain(|&k| s.visible(&s.objects[k]));
                })
            },
        ));
        let src = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        src.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(&(j as i32).to_value()))
        });
        row.add_controller(src);
        let dst = gtk::DropTarget::new(i32::static_type(), gdk::DragAction::MOVE);
        let weak = Rc::downgrade(u);
        dst.connect_drop(move |_, value, _, _| {
            let (Some(u), Ok(from)) = (weak.upgrade(), value.get::<i32>()) else {
                return false;
            };
            u.change(|d, i| {
                let s = &mut d.slides[i];
                let mut order: Vec<_> = (0..s.objects.len()).collect();
                if from < 0 || from as usize >= order.len() {
                    return;
                }
                let id = order.remove(from as usize);
                order.insert(j, id);
                reorder(s, &mut u.sel.borrow_mut(), &order)
            });
            true
        });
        row.add_controller(dst);
        col.append(&row);
    }
}

// Keep the relative positions inside each group when aligning or distributing.
struct Unit {
    ids: Vec<usize>,
    lo: f64,
    hi: f64,
}
fn layout(
    s: &mut Slide,
    ids: &[usize],
    axis: usize,
    mode: Option<usize>,
    target: Option<f64>,
) -> Option<f64> {
    let mut units: Vec<Unit> = vec![];
    for &j in ids {
        let o = &s.objects[j];
        if o.hidden || o.connector.is_some() || units.iter().any(|g| g.ids.contains(&j)) {
            continue;
        }
        let group = s.group_ids(j);
        if group.iter().any(|&k| s.objects[k].locked) {
            continue;
        }
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &k in &group {
            if s.objects[k].connector.is_some() {
                continue;
            }
            let b = s.objects[k].bounds();
            lo = lo.min(b[axis]);
            hi = hi.max(b[axis + 2])
        }
        units.push(Unit { ids: group, lo, hi });
    }
    if units.is_empty() {
        return None;
    }
    units.sort_by(|a, b| a.lo.total_cmp(&b.lo));
    let span = units.iter().map(|u| u.hi).fold(f64::NEG_INFINITY, f64::max);
    let (lo, hi) = target.map_or((units[0].lo, span), |n| (0., n));
    if mode.is_none() && units.len() < if target.is_some() { 2 } else { 3 } {
        return None;
    }
    let gap = (hi - lo - units.iter().map(|u| u.hi - u.lo).sum::<f64>())
        / (units.len() - 1).max(1) as f64;
    let mut edge = lo;
    for unit in units {
        let delta = match mode {
            Some(0) => lo - unit.lo,
            Some(1) => (lo + hi - unit.lo - unit.hi) / 2.,
            Some(_) => hi - unit.hi,
            None => edge - unit.lo,
        };
        edge += unit.hi - unit.lo + gap;
        for k in unit.ids {
            if axis == 0 {
                s.objects[k].x += delta
            } else {
                s.objects[k].y += delta
            }
        }
    }
    Some(gap)
}
pub fn arrange(u: &Rc<Ui>, axis: usize, mode: Option<usize>, page: bool) {
    let mut gap = None;
    u.change(|d, i| {
        let target = page.then_some([d.w, d.h][axis]);
        gap = layout(&mut d.slides[i], &u.sel.borrow(), axis, mode, target)
    });
    if mode.is_none() {
        if let Some(g) = gap {
            u.status
                .set_text(&format!("{}   {:.1} px", tr("Separación"), g))
        } else {
            u.status.set_text(tr("Selecciona más objetos"))
        }
    }
}
pub fn align_dialog(u: &Rc<Ui>) {
    let (w, col) = tools::dialog(u, "Alinear");
    let scope = gtk::CheckButton::with_label(tr("Respecto a la diapositiva"));
    scope.set_active(u.sel.borrow().len() < 2);
    col.append(&scope);
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .column_spacing(6)
        .row_spacing(6)
        .build();
    for (axis, names) in [
        ["Izquierda", "Centrar H", "Derecha"],
        ["Arriba", "Centrar V", "Abajo"],
    ]
    .iter()
    .enumerate()
    {
        for (mode, &name) in names.iter().enumerate() {
            let setting = scope.clone();
            let win = w.downgrade();
            let b = btn(u, name, move |u| {
                arrange(u, axis, Some(mode), setting.is_active());
                if let Some(w) = win.upgrade() {
                    w.close()
                }
            });
            b.remove_css_class("flat");
            gallery::alignment(&b, name, axis, Some(mode));
            grid.attach(&b, mode as i32, axis as i32, 1, 1)
        }
    }
    col.append(&grid);
    let row = Row::new(Horizontal, 6);
    for (axis, key) in ["Distribuir H", "Distribuir V"].iter().enumerate() {
        let setting = scope.clone();
        let win = w.downgrade();
        let b = btn(u, key, move |u| {
            arrange(u, axis, None, setting.is_active());
            if let Some(w) = win.upgrade() {
                w.close()
            }
        });
        gallery::alignment(&b, key, axis, None);
        b.set_hexpand(true);
        b.remove_css_class("flat");
        row.append(&b)
    }
    col.append(&row);
    w.present()
}
#[test]
fn equal_gaps_and_rotated_edges() {
    let mut s = Slide::default();
    s.objects = vec![
        Obj::new("rect", 0., 0., 20., 10.),
        Obj::new("rect", 40., 0., 40., 20.),
        Obj::new("rect", 100., 0., 40., 10.),
    ];
    s.objects[1].angle = 90.;
    let ids = [0, 1, 2];
    assert_eq!(layout(&mut s, &ids, 0, None, None), Some(30.));
    assert_eq!(s.objects[1].bounds()[0], 50.);
    layout(&mut s, &ids, 1, Some(2), Some(720.));
    assert!(s.objects.iter().all(|o| o.bounds()[3] == 720.))
}
