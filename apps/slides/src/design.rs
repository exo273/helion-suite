use super::*;
use serde::{Deserialize, Serialize};
// All frames are stored in slide-relative units so the master survives resizing.
pub type Frames = std::collections::BTreeMap<String, [f64; 5]>;
pub fn valid(f: &Frames) -> bool {
    f.values().all(|[x, y, w, h, s]| {
        x.abs() <= 10.
            && y.abs() <= 10.
            && *w > 0.
            && *w <= 10.
            && *h > 0.
            && *h <= 10.
            && *s > 0.
            && *s <= 0.5
    })
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brand {
    pub frames: Frames,
    font: String,
    #[serde(default, deserialize_with = "crate::office::master_svg::deserialize")]
    master_svg: Arc<String>,
    logo: Arc<String>,
    numbers: bool,
    footer: String,
    palette: [String; 4],
}
impl Deck {
    // Pre-0.5 files have no slot IDs. Only link a layout when its entire
    // geometry matches, leaving hand-made slides unchanged.
    pub fn recognize_layouts(&mut self) {
        if self.slides.iter().all(|s| s.layout_id.is_some()) {
            return;
        }
        let candidates: Vec<_> = (0..7).map(|n| self.layout(n)).collect();
        for s in self
            .slides
            .iter_mut()
            .filter(|s| s.layout_id.is_none() && s.local.is_none())
        {
            if let Some(layout) = candidates.iter().find(|l| {
                l.objects.len() == s.objects.len()
                    && l.objects.iter().zip(&s.objects).all(|(a, b)| {
                        a.kind == b.kind
                            && [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h]
                                .iter()
                                .all(|x| x.abs() < 0.001)
                    })
            }) {
                s.layout_id = layout.layout_id;
                for (o, t) in s.objects.iter_mut().zip(&layout.objects) {
                    o.slot = t.slot.clone()
                }
            }
        }
    }
    pub fn style_only(&self) -> Self {
        Self {
            odp_margins: self.odp_margins,
            w: self.w,
            h: self.h,
            slides: vec![],
            table_styles: self.table_styles.clone(),
            frames: self.frames.clone(),
            font: self.font.clone(),
            palette: self.palette.clone(),
            master_svg: self.master_svg.clone(),
            logo: self.logo.clone(),
            numbers: self.numbers,
            footer: self.footer.clone(),
        }
    }
    pub fn brand(&self) -> Brand {
        Brand {
            frames: self.frames.clone(),
            font: self.font.clone(),
            master_svg: self.master_svg.clone(),
            logo: self.logo.clone(),
            numbers: self.numbers,
            footer: self.footer.clone(),
            palette: self.palette.clone(),
        }
    }
    pub fn local_style(&self, i: usize) -> Option<Self> {
        let b = self.slides[i].local.as_ref()?;
        Some(Self {
            odp_margins: self.odp_margins,
            slides: vec![],
            table_styles: self.table_styles.clone(),
            w: self.w,
            h: self.h,
            frames: b.frames.clone(),
            font: b.font.clone(),
            master_svg: b.master_svg.clone(),
            logo: b.logo.clone(),
            numbers: b.numbers,
            footer: b.footer.clone(),
            palette: b.palette.clone(),
        })
    }
    pub fn master_bounds(&self) -> [f64; 4] {
        let [x, y, w, h, _] = self
            .frames
            .get("master_svg")
            .copied()
            .unwrap_or([0., 0., 1., 1., 0.01]);
        [x * self.w, y * self.h, w * self.w, h * self.h]
    }
    pub fn place(&self, key: &str, o: &mut Obj) {
        if let Some([x, y, w, h, s]) = self.frames.get(key) {
            o.x = x * self.w;
            o.y = y * self.h;
            o.w = w * self.w;
            o.h = h * self.h;
            o.size = s * self.h.min(self.w)
        }
    }
    pub fn decorations(&self, i: usize, preview: bool) -> Vec<Obj> {
        let mut v = vec![];
        let mut push = |key: &str, mut o: Obj| {
            o.slot = key.into();
            o.x *= self.w / 1280.;
            o.w *= self.w / 1280.;
            o.y *= self.h / 720.;
            o.h *= self.h / 720.;
            o.size *= (self.w / 1280.).min(self.h / 720.);
            self.place(key, &mut o);
            v.push(o)
        };
        if preview || !self.footer.is_empty() {
            push(
                "footer",
                Obj::text(
                    if self.footer.is_empty() {
                        tr("Pie de página")
                    } else {
                        &self.footer
                    },
                    50.,
                    675.,
                    1105.,
                    34.,
                    16.,
                    false,
                ),
            )
        }
        if preview || self.numbers {
            push(
                "number",
                Obj::text(&(i + 1).to_string(), 1208., 675., 60., 32., 17., true),
            )
        }
        if !self.logo.is_empty() {
            push(
                "logo",
                Obj {
                    data: self.logo.clone(),
                    ..Obj::new("image", 1152., 22., 94., 64.)
                },
            )
        } else if preview {
            push(
                "logo",
                Obj {
                    fill: "accent".into(),
                    ink: "paper".into(),
                    ..Obj::text(tr("Logo"), 1152., 22., 94., 64., 19., true)
                },
            )
        }
        v
    }
    pub fn apply_master(&mut self, next: &Self) {
        for n in 0..LAYOUTS.len() {
            let before = self.layout(n);
            let after = next.layout(n);
            for s in self
                .slides
                .iter_mut()
                .filter(|s| s.layout_id == Some(n) && s.local.is_none())
            {
                update_slots(s, &before, &after)
            }
        }
        self.frames = next.frames.clone();
        self.master_svg = next.master_svg.clone();
        self.logo = next.logo.clone();
        self.font = next.font.clone();
        self.footer = next.footer.clone();
        self.numbers = next.numbers;
    }
    pub fn toggle_local(&mut self, i: usize) {
        if let Some(old) = self.local_style(i) {
            if let Some(n) = self.slides[i].layout_id {
                let before = old.layout(n);
                let after = self.layout(n);
                update_slots(&mut self.slides[i], &before, &after)
            }
            self.slides[i].local = None;
        } else {
            self.slides[i].local = Some(self.brand())
        }
    }
    pub fn relayout(&mut self, i: usize, n: usize, reset: bool) {
        let base = self.local_style(i);
        let style = base.as_ref().unwrap_or(self);
        let target = style.layout(n);
        let cover = style.layout(0);
        let s = &mut self.slides[i];
        // Only discard untouched, generated cover ornaments with no connector endpoints.
        if s.layout_id == Some(0) && n != 0 {
            let mut keep: Vec<_> = (0..s.objects.len()).collect();
            for decoration in cover.objects.iter().skip(2) {
                if let Some(j) = s.objects.iter().position(|o| o == decoration)
                    && !s
                        .objects
                        .iter()
                        .any(|o| o.connector.is_some_and(|(a, b)| a == j || b == j))
                {
                    keep.retain(|&k| k != j)
                }
            }
            s.remap(&keep)
        }
        // First reserve exact matches, then match legacy or free objects by kind.
        let mut taken = vec![false; s.objects.len()];
        let mut matches = vec![None; target.objects.len()];
        for exact in [true, false] {
            for (j, t) in target.objects.iter().enumerate() {
                if t.slot.is_empty() || matches[j].is_some() {
                    continue;
                }
                if let Some(k) = s
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|&(k, o)| {
                        !taken[k]
                            && (o.kind == t.kind || (t.kind == "placeholder" && o.kind == "image"))
                            && (if exact {
                                o.slot == t.slot
                            } else {
                                !reset
                                    && !o.locked
                                    && !o.hidden
                                    && o.group == 0
                                    && !cover.objects.iter().skip(2).any(|v| v == o)
                            })
                    })
                    .max_by_key(|(k, o)| {
                        (
                            if t.slot == "title" { o.size as i32 } else { 0 },
                            std::cmp::Reverse(*k),
                        )
                    })
                    .map(|(k, _)| k)
                {
                    taken[k] = true;
                    matches[j] = Some(k);
                }
            }
        }
        for o in &mut s.objects {
            o.slot.clear()
        }
        for (t, m) in target.objects.into_iter().zip(matches) {
            if t.slot.is_empty() {
                if s.layout_id != Some(0) && !s.objects.contains(&t) {
                    s.objects.push(t)
                }
                continue;
            }
            if let Some(j) = m {
                let o = &mut s.objects[j];
                o.slot = t.slot.clone();
                if !o.locked {
                    inherit(o, &t, &t, true);
                    if reset {
                        o.font.clear();
                        o.angle = 0.
                    }
                }
            } else {
                s.objects.push(t)
            }
        }
        s.layout_id = Some(n)
    }
}
fn update_slots(s: &mut Slide, before: &Slide, after: &Slide) {
    for o in &mut s.objects {
        if o.locked || o.slot.is_empty() {
            continue;
        }
        if let Some(j) = before.objects.iter().position(|b| b.slot == o.slot) {
            inherit(o, &before.objects[j], &after.objects[j], false)
        }
    }
}
fn inherit(o: &mut Obj, old: &Obj, next: &Obj, force: bool) {
    for (v, a, b) in [
        (&mut o.x, old.x, next.x),
        (&mut o.y, old.y, next.y),
        (&mut o.w, old.w, next.w),
        (&mut o.h, old.h, next.h),
        (&mut o.size, old.size, next.size),
    ] {
        if force || (*v - a).abs() < 1e-5 {
            *v = b
        }
    }
}

fn markers(d: &Deck, n: usize) -> Vec<Obj> {
    let mut items = d.layout(n).objects;
    items.retain(|o| !o.slot.is_empty());
    for o in &mut items {
        o.slot = format!("{n}:{}", o.slot)
    }
    items.extend(d.decorations(0, true));
    items
}
pub fn master(u: &Rc<Ui>) {
    let (w, col) = tools::dialog(u, "Patrón");
    w.set_default_size(900, 560);
    let base = u.deck.borrow().style_only();
    let init = u.deck.borrow().slides[u.index.get()].layout_id.unwrap_or(1);
    let draft = Rc::new(RefCell::new(base));
    let top = Row::new(Horizontal, 8);
    let layouts = gtk::DropDown::from_strings(&LAYOUTS.map(tr));
    layouts.set_selected(init as u32);
    let font = gtk::FontDialogButton::new(Some(gtk::FontDialog::new()));
    font.set_level(gtk::FontLevel::Family);
    let mut desc = gtk::pango::FontDescription::new();
    desc.set_family(&draft.borrow().font);
    font.set_font_desc(&desc);
    let footer = gtk::Entry::builder()
        .placeholder_text(tr("Pie de página"))
        .hexpand(true)
        .text(&draft.borrow().footer)
        .build();
    let num = gtk::CheckButton::with_label(tr("Numeración"));
    num.set_active(draft.borrow().numbers);
    top.append(&picker::menu(&layouts, &LAYOUTS, 3, |b, j| {
        let mut t = draft.borrow().style_only();
        t.slides.push(t.layout(j));
        gallery::illustrate(b, LAYOUTS[j], &gallery::thumb(Rc::new(t), 0, 124))
    }));
    top.append(&font);
    top.append(&footer);
    top.append(&num);
    col.append(&top);
    let a = DrawingArea::builder()
        .vexpand(true)
        .height_request(260)
        .build();
    col.append(&a);
    let row = Row::new(Horizontal, 8);
    let pick = gtk::DropDown::from_strings(&[]);
    a.set_cursor_from_name(Some("move"));
    let size = gtk::SpinButton::with_range(1., 4096., 1.);
    row.append(&pick);
    row.append(&size);
    let current = Rc::new(Cell::new(0usize));
    let sync = Rc::new(Cell::new(false));
    let refresh = Rc::new({
        let draft = draft.clone();
        let a = a.clone();
        let pick = pick.downgrade();
        let size = size.downgrade();
        let current = current.clone();
        let sync = sync.clone();
        move || {
            let (Some(pick), Some(size)) = (pick.upgrade(), size.upgrade()) else {
                return;
            };
            sync.set(true);
            let d = draft.borrow();
            let items = markers(&d, current.get());
            let names = items
                .iter()
                .map(|o| {
                    tr(match o.slot.split(':').next_back().unwrap() {
                        "title" => "Título",
                        "body" => "Texto",
                        "body2" => "Texto 2",
                        "head" => "Subtítulo",
                        "head2" => "Subtítulo 2",
                        "image" => "Imagen",
                        "number" => "Numeración",
                        "footer" => "Pie de página",
                        _ => "Logo",
                    })
                })
                .collect::<Vec<_>>();
            let j = (pick.selected() as usize).min(items.len() - 1);
            pick.set_model(Some(&gtk::StringList::new(&names)));
            pick.set_selected(j as u32);
            size.set_sensitive(items[j].kind == "text" && items[j].slot != "logo");
            size.set_range(1., (0.5 * d.w.min(d.h)).max(1.));
            size.set_value(items[j].size);
            sync.set(false);
            a.queue_draw()
        }
    });
    current.set(init);
    pick.set_selected(0);
    {
        let refresh = refresh.clone();
        let current = current.clone();
        layouts.connect_selected_notify(move |l| {
            current.set(l.selected() as usize);
            refresh()
        });
    }
    {
        let draft = draft.clone();
        let current = current.clone();
        let sync = sync.clone();
        let a = a.clone();
        let size = size.clone();
        pick.connect_selected_notify(move |p| {
            if sync.get() {
                return;
            }
            if let Some(o) = markers(&draft.borrow(), current.get()).get(p.selected() as usize) {
                sync.set(true);
                size.set_sensitive(o.kind == "text" && o.slot != "logo");
                size.set_value(o.size);
                sync.set(false);
                a.queue_draw()
            }
        });
    }
    refresh();
    pick.set_selected(0);
    {
        let draft = draft.clone();
        let current = current.clone();
        let a = a.clone();
        let pick = pick.downgrade();
        size.connect_value_changed(move |v| {
            if sync.get() {
                return;
            }
            if let Some(p) = pick.upgrade() {
                let mut d = draft.borrow_mut();
                let mut o = markers(&d, current.get())[p.selected() as usize].clone();
                o.size = v.value();
                store(&mut d, &o);
                a.queue_draw()
            }
        });
    }
    {
        let draft = draft.clone();
        let current = current.clone();
        let pick = pick.downgrade();
        a.set_draw_func(move |_, c, w, h| {
            let Some(pick) = pick.upgrade() else { return };
            let d = draft.borrow();
            let n = current.get();
            let z = canvas::fit(c, &d, w, h, 14.);
            render::color(c, d.color("paper"));
            c.rectangle(0., 0., d.w, d.h);
            let _ = c.fill();
            for o in d.layout(n).objects.iter().filter(|o| o.slot.is_empty()) {
                render::draw(c, &d, o, 0)
            }
            let items = markers(&d, n);
            for o in &items {
                render::draw(c, &d, o, 0);
                o.outline(c, z, false)
            }
            if let Some(o) = items.get(pick.selected() as usize) {
                o.draw_handles(c, z, true, false)
            }
        });
    }
    let drag = gtk::GestureDrag::new();
    let origin = Rc::new(RefCell::new(None));
    {
        let draft = draft.clone();
        let current = current.clone();
        let pick = pick.downgrade();
        let origin = origin.clone();
        drag.connect_drag_begin(move |g, x, y| {
            let Some(pick) = pick.upgrade() else { return };
            origin.take();
            let a = g.widget().unwrap();
            let d = draft.borrow();
            let (l, t, z) = canvas::transform(&d, a.width(), a.height(), 14.);
            let (x, y) = ((x - l) / z, (y - t) / z);
            let items = markers(&d, current.get());
            let j = pick.selected() as usize;
            let handle = items[j]
                .handle(x, y, z)
                .filter(|v| *v != geometry::Handle::Rotate);
            let index = if handle.is_some() {
                j
            } else if let Some(k) = items.iter().rposition(|o| o.hit(x, y)) {
                k
            } else {
                return;
            };
            pick.set_selected(index as u32);
            origin.replace(Some((items[index].clone(), handle, (x, y), z)));
        });
    }
    {
        let draft = draft.clone();
        drag.connect_drag_update(move |g, dx, dy| {
            let Some((o, h, start, z)) = origin.borrow().clone() else {
                return;
            };
            let mut v = o.clone();
            let delta = (dx / z, dy / z);
            if let Some(h) = h {
                v.drag_handle(&o, h, start, delta, false)
            } else {
                v.x += delta.0;
                v.y += delta.1
            }
            let mut d = draft.borrow_mut();
            v.w = v.w.min(d.w);
            v.h = v.h.min(d.h);
            v.x = v.x.clamp(0., d.w - v.w);
            v.y = v.y.clamp(0., d.h - v.h);
            store(&mut d, &v);
            g.widget().unwrap().queue_draw()
        });
    }
    a.add_controller(drag);
    {
        let draft = draft.clone();
        let a = a.downgrade();
        font.connect_font_desc_notify(move |b| {
            if let Some(f) = b.font_desc().and_then(|d| d.family()) {
                draft.borrow_mut().font = f.to_string();
                if let Some(a) = a.upgrade() {
                    a.queue_draw()
                }
            }
        });
    }
    {
        let draft = draft.clone();
        let a = a.clone();
        footer.connect_changed(move |e| {
            draft.borrow_mut().footer = e.text().to_string();
            a.queue_draw()
        });
    }
    {
        let draft = draft.clone();
        let pick = pick.clone();
        let refresh = refresh.clone();
        row.append(&btn(u, "Restablecer", move |_| {
            let key = markers(&draft.borrow(), current.get())[pick.selected() as usize]
                .slot
                .clone();
            draft.borrow_mut().frames.remove(&key);
            refresh()
        }));
    }
    let spacer = Row::new(Horizontal, 0);
    spacer.set_hexpand(true);
    row.append(&spacer);
    {
        let draft = draft.clone();
        let a = a.clone();
        let w = w.downgrade();
        row.append(&btn(u, "Logo", move |u| {
            let (draft, a, u, w) = (draft.clone(), a.clone(), u.clone(), w.clone());
            glib::spawn_future_local(async move {
                let Some(w) = w.upgrade() else { return };
                if let Ok(f) = gtk::FileDialog::new().open_future(Some(&w)).await {
                    if let Some(bytes) = f.path().and_then(|p| fs::read(p).ok()) {
                        let data = Arc::new(glib::base64_encode(&bytes).to_string());
                        if render::pix(&data).is_some() {
                            draft.borrow_mut().logo = data;
                            a.queue_draw();
                            return;
                        }
                    }
                    u.error(tr("Imagen no válida"))
                }
            });
        }));
    }
    {
        let draft = draft.clone();
        row.append(&icon(u, "edit-clear-symbolic", "Quitar logo", move |_| {
            draft.borrow_mut().logo = Arc::default();
            a.queue_draw()
        }));
    }
    col.append(&row);
    tools::apply(u, &w, &col, move |u| {
        draft.borrow_mut().numbers = num.is_active();
        u.change(|d, _| d.apply_master(&draft.borrow()))
    })
}
fn store(d: &mut Deck, o: &Obj) {
    d.frames.insert(
        o.slot.clone(),
        [
            o.x / d.w,
            o.y / d.h,
            o.w / d.w,
            o.h / d.h,
            o.size / d.w.min(d.h),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twenty_slides_and_independent_cover() {
        let mut d = Deck::default();
        d.slides[0].bg = "#112233".into();
        d.slides[0].objects[0].text = "Portada única".into();
        d.toggle_local(0);
        let cover = d.slides[0].clone();
        for _ in 0..20 {
            d.slides.push(d.layout(1))
        }
        d.slides[1].objects[0].x = 111.;
        d.slides[1].objects[1].font = "Monospace".into();
        let mut next = d.clone();
        next.font = "Serif".into();
        next.logo=Arc::new(glib::base64_encode(br##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><circle cx="6" cy="6" r="6" fill="#def"/></svg>"##).to_string());
        next.footer = "Prueba".into();
        next.numbers = true;
        next.frames
            .insert("1:title".into(), [0.125, 0.1, 0.75, 0.15, 0.1]);
        next.frames
            .insert("logo".into(), [0.875, 0.05, 0.1, 0.1, 0.04]);
        d.apply_master(&next);
        assert_eq!(d.slides[0], cover);
        let old = d.local_style(0).unwrap();
        assert_eq!(old.font, "Sans");
        assert!(old.decorations(0, false).is_empty());
        for i in 1..=20 {
            let style = d.local_style(i);
            let style = style.as_ref().unwrap_or(&d);
            let decor = style.decorations(i, false);
            assert_eq!(decor[2].data, next.logo);
            assert_eq!(decor[2].x, 1120.);
            assert_eq!(decor[1].text, (i + 1).to_string());
            assert_eq!(style.font, "Serif");
            let o = &d.slides[i].objects[0];
            assert_eq!(o.size, 72.);
            assert_eq!(o.x, if i == 1 { 111. } else { 160. });
        }
        assert_eq!(d.slides[1].objects[1].font, "Monospace");
        let p = std::env::temp_dir().join(format!("{}.mslide", glib::uuid_string_random()));
        fs::write(&p, files::native(&d).unwrap()).unwrap();
        let saved = office::read(&p).unwrap();
        fs::remove_file(&p).unwrap();
        assert_eq!(saved, d);
        let p = p.with_extension("pptx");
        office::write(&d, &p, false).unwrap();
        let round = office::read(&p).unwrap();
        fs::remove_file(&p).unwrap();
        assert_eq!(round.slides.len(), 21);
        assert_eq!(round.slides[0].objects[0].font, "Sans");
        assert_eq!(round.slides[1].objects[0].font, "Serif");
        assert!(round.slides[20].objects.iter().all(|o| o.kind != "image"));
        assert_eq!(round.footer, "Prueba");
        assert_eq!(round.decorations(20, false).len(), 3);
        assert!(
            round
                .local_style(0)
                .unwrap()
                .decorations(0, false)
                .is_empty()
        );
        assert_eq!(round.slides[20].layout_id, Some(1));
        assert_eq!(round.layout(1).objects[0].x, 160.);
        assert_eq!(round.decorations(20, false)[2].x, 1120.);
        office::write(&round, &p, false).unwrap();
        let twice = office::read(&p).unwrap();
        fs::remove_file(&p).unwrap();
        assert_eq!(twice.slides[20].objects.len(), d.slides[20].objects.len());
        assert_eq!(twice.decorations(20, false).len(), 3);
        assert_eq!(twice.decorations(20, false)[2].kind, "image");
        assert!(!twice.logo.is_empty());
        assert!(round.slides[0].objects.iter().all(|o| o.kind != "image"))
    }
    #[test]
    fn layouts_preserve_content_and_connections() {
        let mut d = Deck::default();
        let s = &mut d.slides[0];
        s.objects[0].text = "Prueba".into();
        s.notes = "Notas".into();
        s.objects.push(Obj {
            connector: Some((0, 1)),
            ..Obj::default()
        });
        s.objects.push(Obj {
            data: Arc::new("foto".into()),
            ..Obj::new("image", 50., 50., 200., 200.)
        });
        d.relayout(0, 7, false);
        assert_eq!(d.slides[0].objects.len(), 4);
        d.slides[0].objects[0].x = 4.;
        d.relayout(0, 7, true);
        let s = &d.slides[0];
        assert_eq!(s.objects[0].x, 74.);
        assert_eq!(s.objects[0].text, "Prueba");
        assert_eq!(s.objects[2].connector, Some((0, 1)));
        assert_eq!(s.objects[3].slot, "image");
        assert_eq!(s.objects[3].data.as_str(), "foto");
        assert_eq!(s.notes, "Notas");
        d.relayout(0, 5, false);
        assert_eq!(d.slides[0].objects.len(), 4);
    }
    #[test]
    fn legacy_slots_require_matching_geometry() {
        let mut d = Deck::default();
        d.slides.push(d.layout(1));
        d.slides.push(d.layout(2));
        for s in &mut d.slides {
            s.layout_id = None;
            for o in &mut s.objects {
                o.slot.clear()
            }
        }
        d.slides[1].objects[0].text = "Personal".into();
        d.slides[2].objects[1].x += 60.;
        d.recognize_layouts();
        assert_eq!(d.slides[0].layout_id, Some(0));
        assert_eq!(d.slides[1].objects[0].slot, "title");
        assert_eq!(d.slides[1].objects[0].text, "Personal");
        assert!(d.slides[2].layout_id.is_none())
    }
    #[test]
    fn relink_and_resize() {
        let mut d = Deck::default();
        d.toggle_local(0);
        d.slides[0].objects[0].y = 210.;
        d.frames
            .insert("0:title".into(), [0.2, 0.2, 0.5, 0.25, 0.1]);
        d.size(640., 360.);
        d.toggle_local(0);
        let t = &d.slides[0].objects[0];
        assert_eq!(t.x, 128.);
        assert_eq!(t.y, 105.);
        assert_eq!(t.size, 36.);
    }
}
