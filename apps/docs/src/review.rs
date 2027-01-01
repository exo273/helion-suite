use super::*;
use std::ops::Range;

pub const KEYS: &[(&str, &str)] = &[
    ("Volver al documento", "Esc / F6"),
    ("Ir a la cinta", "F6 / F10"),
    ("Salto de línea", "Mayús+Intro"),
    ("Cambiar nivel de lista", "Tab / Mayús+Tab"),
    ("Cambiar de celda", "Tab / Mayús+Tab"),
    ("Zoom", "Ctrl+rueda"),
    ("Seleccionar", "Mayús+flechas / F8 / Mayús+F8"),
    ("Saltar palabra", "Ctrl+← / →"),
    ("Párrafo", "Ctrl+↑ / ↓"),
    ("Páginas", "Ctrl+Page Up / Page Down"),
    ("Tabla", "Alt+Home / End / Page Up / Page Down"),
    ("Seleccionar todo", "Alt+Num 5 · Tabla"),
    ("Seleccionar", "Ctrl+Mayús+Home / End"),
    ("Seleccionar", "Ctrl+Mayús+← / → / ↑ / ↓"),
];

pub(crate) fn matches(text: &str, range: Range<usize>, q: &str, case: bool, whole: bool) -> Vec<Range<usize>> {
    if q.is_empty() || q.contains(['\r', '\n']) {
        return vec![];
    }
    let mut pattern = regex::escape(q);
    if whole {
        pattern = format!(r"\b{pattern}\b")
    }
    let Ok(re) = regex::RegexBuilder::new(&pattern)
        .case_insensitive(!case)
        .build()
    else {
        return vec![];
    };
    let mut hits = vec![];
    let mut start = range.start;
    while let Some(hit) = re.find_at(text, start) {
        if hit.end() > range.end {
            break;
        }
        start = hit.end();
        hits.push(hit.range());
    }
    hits
}
fn replace_hits(s: &mut State, hits: &[Range<usize>], v: &str) {
    // Entry fields are single-line. Rebuild the runs once, preserving paragraphs
    // and shifting the anchors of unmodified pictures along with their text.
    let Some(first) = hits.first() else { return };
    if s.doc.review.track || !s.doc.review.empty() {
        for r in hits.iter().rev() {
            let f = s.doc.font(r.start);
            s.doc().revised_replace(r.clone(), v, &f)
        }
        s.go(first.start, false);
        return;
    }
    let old = &s.doc;
    let mut out = Doc {
        styles: old.styles.clone(),
        paras: old.paras.clone(),
        initial: old.initial.clone(),
        language: old.language.clone(),
        warnings: old.warnings.clone(),
        ..Default::default()
    };
    let mut start = 0;
    for r in hits
        .iter()
        .cloned()
        .chain(std::iter::once(old.text.len()..old.text.len()))
    {
        let at = out.text.len();
        out.images.extend(
            old.images
                .range(start..r.start)
                .map(|(&i, im)| (at + (i - start), im.clone())),
        );
        for (span, font) in old.runs(start..r.start) {
            out.append(&old.text[span], font);
        }
        if !r.is_empty()
            && let Some((_, font)) = old.runs(r.clone()).next()
        {
            out.append(v, font);
        }
        start = r.end;
    }
    s.doc = Rc::new(out);
    s.go(first.start + v.len(), false);
}

impl Ui {
    pub fn search(self: &Rc<Self>) {
        let (w, b) = self.dialog("Buscar y reemplazar");
        let q = gtk::Entry::builder()
            .placeholder_text(tr("Buscar"))
            .activates_default(true)
            .build();
        let v = gtk::Entry::builder()
            .placeholder_text(tr("Reemplazar por"))
            .build();
        b.append(&q);
        b.append(&v);
        let case = gtk::CheckButton::with_label(tr("Distinguir mayúsculas"));
        let whole = gtk::CheckButton::with_label(tr("Palabra completa"));
        let only = gtk::CheckButton::with_label(tr("Solo en la selección inicial"));
        let scope = Rc::new(RefCell::new(self.e.borrow().now.selection()));
        only.set_sensitive(!scope.borrow().is_empty());
        for c in [&case, &whole, &only] {
            b.append(c)
        }
        let info = label("", "dim-label");
        b.append(&info);
        let weak = Rc::downgrade(self);
        let find = Rc::new({
            let (q, whole, case, only, scope) = (
                q.downgrade(),
                whole.downgrade(),
                case.downgrade(),
                only.downgrade(),
                scope.clone(),
            );
            move || {
                let (Some(u), Some(q), Some(whole), Some(case), Some(only)) = (
                    weak.upgrade(),
                    q.upgrade(),
                    whole.upgrade(),
                    case.upgrade(),
                    only.upgrade(),
                ) else {
                    return vec![];
                };
                let e = u.e.borrow();
                let text = &e.now.doc.text;
                matches(
                    text,
                    if only.is_active() {
                        scope.borrow().clone()
                    } else {
                        0..text.len()
                    },
                    &q.text(),
                    case.is_active(),
                    whole.is_active(),
                )
            }
        });
        let refresh = Rc::new({
            let find = find.clone();
            let info = info.clone();
            move || info.set_text(&format!("{} {}", find().len(), tr("coincidencias")))
        });
        q.connect_changed({
            let r = refresh.clone();
            move |_| r()
        });
        for c in [&case, &whole, &only] {
            let r = refresh.clone();
            c.connect_toggled(move |_| r());
        }
        for name in ["Buscar siguiente", "Reemplazar", "Reemplazar todo"] {
            let (find, v, info, scope, only, refresh) = (
                find.clone(),
                v.clone(),
                info.clone(),
                scope.clone(),
                only.clone(),
                refresh.clone(),
            );
            let action = button(self, name, "", move |u| {
                let hits = find();
                if hits.is_empty() {
                    info.set_text(tr("Sin resultados"));
                    return;
                }
                let selection = u.e.borrow().now.selection();
                if name == "Buscar siguiente"
                    || (name == "Reemplazar" && !hits.contains(&selection))
                {
                    let i = hits
                        .iter()
                        .position(|r| r.start >= selection.end)
                        .unwrap_or(0);
                    u.go(hits[i].start, false);
                    u.go(hits[i].end, true);
                    info.set_text(&format!("{} {} {}", i + 1, tr("de"), hits.len()));
                    return;
                }
                let hits = if name == "Reemplazar" {
                    vec![selection]
                } else {
                    hits
                };
                let value = v.text().replace(['\n', '\r'], " ");
                if hits.len().saturating_mul(value.len()) > 4_000_000 {
                    info.set_text(tr("El reemplazo es demasiado grande"));
                    return;
                }
                u.change(false, |s| replace_hits(s, &hits, &value));
                if only.is_active() {
                    let mut r = scope.borrow_mut();
                    r.end = r.end - hits.iter().map(Range::len).sum::<usize>()
                        + hits.len() * value.len();
                } else {
                    only.set_sensitive(false);
                }
                refresh();
                info.set_text(&format!(
                    "{} {} · {} {}",
                    hits.len(), tr("reemplazos"),
                    find().len(), tr("coincidencias restantes")
                ));
            });
            if name == "Buscar siguiente" {
                action.remove_css_class("flat");
                action.add_css_class("suggested-action");
                w.set_default_widget(Some(&action))
            }
            b.append(&action);
        }
        w.present();
        q.grab_focus();
    }
    pub fn shortcuts(self: &Rc<Self>) {
        let (w, b) = self.dialog("Atajos de teclado");
        let q = gtk::SearchEntry::new();
        q.set_placeholder_text(Some(tr("Buscar acción o tecla")));
        b.append(&q);
        let list = Row::new(Vertical, 8);
        let mut rows = vec![];
        for (key, shortcut) in shortcuts::help_rows() {
            let row = Row::new(Horizontal, 22);
            let shortcut = i18n::shortcut(&shortcut);
            let name = label(key, "body");
            name.set_hexpand(true);
            row.append(&name);
            row.append(&label(&shortcut, "dim-label"));
            list.append(&row);
            rows.push((format!("{} {shortcut}", tr(key)).to_lowercase(), row));
        }
        q.connect_search_changed(move |q| {
            let t = q.text().to_lowercase().replace("mayús", "shift");
            for (k, r) in &rows {
                r.set_visible(
                    t.split(['+', ' '])
                        .all(|word| k.replace("mayús", "shift").contains(word)),
                )
            }
        });
        b.append(
            &ScrolledWindow::builder()
                .min_content_height(340)
                .min_content_width(530)
                .child(&list)
                .build(),
        );
        w.present();
        q.grab_focus();
    }
    pub fn link(self: &Rc<Self>) {
        let (w, b) = self.dialog("Editar enlace");
        let e = self.e.borrow();
        let mut r = e.now.selection();
        if r.is_empty()
            && let Some(span) = e.now.doc.spans.iter().find(|s| {
                s.range.start <= r.start && s.range.end >= r.start && s.style.link.is_some()
            })
        {
            r = span.range.clone();
        }
        let url = e
            .now
            .doc
            .runs(r.clone())
            .next()
            .and_then(|(_, f)| f.link.clone())
            .unwrap_or_default();
        drop(e);
        let entry = gtk::Entry::builder()
            .placeholder_text("https://…")
            .text(url)
            .activates_default(true)
            .build();
        b.append(&label(
            "Dirección · deja el campo vacío para quitarla",
            "dim-label",
        ));
        b.append(&entry);
        self.apply(&w, &b, move |u| {
            let url = entry.text().trim().to_owned();
            u.change(false, |s| {
                let mut range = r.clone();
                if range.is_empty() {
                    s.replace(&url);
                    range.end += url.len();
                }
                s.doc().format(range, |f| {
                    f.link = (!url.is_empty()).then(|| url.clone());
                    f.underline = f.link.is_some();
                    if f.underline {
                        f.ink = 0x215abd
                    } else if f.ink == 0x215abd {
                        f.ink = Font::default().ink
                    }
                });
                s.pending = None;
            });
            true
        });
    }
}
#[test]
fn scoped_unicode_search() {
    let mut d = Doc::default();
    d.append("Árbol árboles árbol ÁRBOL", &Font::default());
    let hits = matches(
        &d.text,
        0.."Árbol árboles árbol".len(),
        "árbol",
        false,
        true,
    );
    assert_eq!(hits.len(), 2);
    let mut e = Editor::new(d);
    e.change(false, |s| replace_hits(s, &hits, "flor"));
    assert_eq!(e.now.doc.text, "flor árboles flor ÁRBOL");
    e.history(false);
    assert_eq!(e.now.doc.text, "Árbol árboles árbol ÁRBOL");
}
