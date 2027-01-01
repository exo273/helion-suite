use super::*;
#[derive(Clone, Copy)]
pub(crate) struct Hit {
    pub(crate) slide: usize,
    pub(crate) id: Option<usize>,
    pub(crate) start: usize,
    pub(crate) end: usize,
}
pub(crate) fn find(d: &Deck, q: &str, case: bool, notes: bool) -> Vec<Hit> {
    let mut hits = vec![];
    if q.is_empty() {
        return hits;
    }
    let query = if case {
        q.to_string()
    } else {
        q.to_lowercase()
    };
    for (slide, s) in d.slides.iter().enumerate() {
        let mut scan = |id, text: &str| {
            let mut map = Vec::new();
            let mut search = String::new();
            for (i, c) in text.chars().enumerate() {
                if case {
                    search.push(c)
                } else {
                    search.extend(c.to_lowercase())
                }
                map.resize(search.len(), i);
            }
            for (start, v) in search.match_indices(&query) {
                hits.push(Hit {
                    slide,
                    id,
                    start: map[start],
                    end: map[start + v.len() - 1] + 1,
                })
            }
        };
        for (j, o) in s.objects.iter().enumerate() {
            if !o.locked
                && (matches!(o.kind.as_str(), "text" | "table")
                    || shapes::lookup(&o.kind).is_some())
            {
                scan(Some(j), &o.text)
            }
        }
        if notes {
            scan(None, &s.notes)
        }
    }
    hits
}
pub(crate) fn replace(d: &mut Deck, hits: &[Hit], value: &str) {
    for &Hit {
        slide,
        id,
        start,
        end,
    } in hits.iter().rev()
    {
        let s = &mut d.slides[slide];
        if let Some(j) = id {
            let o = &mut s.objects[j];
            let style = o.style_at(start);
            o.splice(start, end, value);
            if !value.is_empty() {
                o.format_range(start, start + value.chars().count(), |v| *v = style.clone())
            }
        } else {
            let at = |i| {
                s.notes
                    .char_indices()
                    .nth(i)
                    .map_or(s.notes.len(), |(n, _)| n)
            };
            s.notes.replace_range(at(start)..at(end), value)
        }
    }
}
pub fn show(u: &Rc<Ui>) {
    editor::finish(u, false);
    let (w, col) = tools::dialog(u, "Buscar y reemplazar");
    col.append(&label(tr("Buscar y reemplazar"), "title-2"));
    let query = gtk::Entry::builder()
        .placeholder_text(tr("Buscar"))
        .activates_default(true)
        .build();
    let value = gtk::Entry::builder()
        .placeholder_text(tr("Reemplazar"))
        .build();
    for (e, name) in [(&query, "Buscar"), (&value, "Reemplazar")] {
        e.update_property(&[gtk::accessible::Property::Label(tr(name))]);
        col.append(e)
    }
    let case = gtk::CheckButton::with_label(tr("Distinguir mayúsculas"));
    let notes = gtk::CheckButton::with_label(tr("Notas del orador"));
    notes.set_active(true);
    col.append(&case);
    col.append(&notes);
    let summary = label("", "heading");
    let preview = label("", "dim-label");
    preview.set_ellipsize(gtk::pango::EllipsizeMode::End);
    preview.set_max_width_chars(50);
    col.append(&summary);
    col.append(&preview);
    let nav = Row::new(Horizontal, 5);
    let actions = Row::new(Horizontal, 5);
    col.append(&nav);
    col.append(&actions);
    let state = Rc::new(RefCell::new((Vec::<Hit>::new(), 0usize)));
    let weak = Rc::downgrade(u);
    let update = {
        let state = state.clone();
        let q = query.downgrade();
        let c = case.downgrade();
        let n = notes.downgrade();
        let value = value.downgrade();
        Rc::new(move |action: usize| {
            let (Some(u), Some(q), Some(c), Some(n), Some(v)) = (
                weak.upgrade(),
                q.upgrade(),
                c.upgrade(),
                n.upgrade(),
                value.upgrade(),
            ) else {
                return;
            };
            let mut state = state.borrow_mut();
            let (hits, index) = &mut *state;
            if !hits.is_empty() {
                match action {
                    1 => *index = (*index + hits.len() - 1) % hits.len(),
                    2 => *index = (*index + 1) % hits.len(),
                    3 | 4 => {
                        let targets = if action == 3 {
                            &hits[*index..=*index]
                        } else {
                            hits.as_slice()
                        };
                        let val = v.text().replace(['\n', '\t', '\r'], " ");
                        u.change(|d, _| replace(d, targets, &val))
                    }
                    _ => {}
                }
            }
            if action == 0 || action >= 3 {
                *hits = find(&u.deck.borrow(), &q.text(), c.is_active(), n.is_active());
                if action == 0 || *index >= hits.len() {
                    *index = 0
                }
            }
            let Some(h) = hits.get(*index) else {
                summary.set_text(tr("Sin resultados"));
                preview.set_text("");
                return;
            };
            u.go(h.slide);
            let d = u.deck.borrow();
            let s = &d.slides[h.slide];
            let text = if let Some(j) = h.id {
                u.sel.replace(vec![j]);
                u.canvas.queue_draw();
                &s.objects[j].text
            } else {
                &s.notes
            };
            summary.set_text(&format!(
                "{} / {}   ·   {} {}   {}",
                *index + 1,
                hits.len(),
                tr("Diapositiva"),
                h.slide + 1,
                if h.id.is_none() {
                    tr("Notas del orador")
                } else {
                    ""
                }
            ));
            let snippet = |a: usize, b: usize| {
                glib::markup_escape_text(
                    &text
                        .chars()
                        .skip(a)
                        .take(b - a)
                        .collect::<String>()
                        .replace(['\n', '\t'], " "),
                )
            };
            preview.set_markup(&format!(
                "{}<b><u>{}</u></b>{}",
                snippet(h.start.saturating_sub(18), h.start),
                snippet(h.start, h.end),
                snippet(h.end, h.end + 25)
            ));
        })
    };
    for (i, key) in ["Anterior", "Siguiente", "Reemplazar", "Reemplazar todo"]
        .iter()
        .enumerate()
    {
        let f = update.clone();
        let b = btn(u, key, move |_| f(i + 1));
        b.set_hexpand(true);
        if i == 1 {
            b.set_css_classes(&["suggested-action"]);
            w.set_default_widget(Some(&b))
        }
        if i < 2 {
            nav.append(&b)
        } else {
            actions.append(&b)
        }
    }
    for check in [&case, &notes] {
        let f = update.clone();
        check.connect_toggled(move |_| f(0));
    }
    let weak = w.downgrade();
    col.append(&btn(u, "Cerrar", move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    }));
    query.connect_changed(move |_| update(0));
    w.present();
    query.grab_focus();
}
#[test]
fn unicode_replace() {
    let mut d = Deck::default();
    let s = &mut d.slides[0];
    s.notes = "🏔 ÁRBOL".into();
    let o = &mut s.objects[0];
    o.text = "Árbol & árbol".into();
    o.format_range(0, 5, |v| v.bold = Some(true));
    let hits = find(&d, "árbol", false, true);
    assert_eq!(hits.len(), 3);
    replace(&mut d, &hits, "Sol");
    assert_eq!(d.slides[0].notes, "🏔 Sol");
    assert_eq!(d.slides[0].objects[0].text, "Sol & Sol");
    assert_eq!(d.slides[0].objects[0].style_at(0).bold, Some(true));
    d.validate().unwrap();
}
