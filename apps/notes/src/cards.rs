use super::*;
use std::{fs, io, path::Path};

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
struct Card {
    origin: String,
    front: String,
    back: String,
    due: i64,
    days: i64,
}
fn now() -> i64 {
    glib::real_time() / 1_000_000
}
impl Card {
    fn grade(&mut self, grade: usize, time: i64) {
        let d = self.days.clamp(0, 365);
        self.days = match grade {
            0 => 0,
            1 => (d + 1) / 2,
            2 => 2 * d.max(1),
            _ => 3 * d + 4,
        }
        .clamp(if grade == 0 { 0 } else { 1 }, 365);
        self.due = time + if grade == 0 { 600 } else { self.days * 86400 };
    }
}
fn read(path: &Path) -> io::Result<Vec<Card>> {
    match fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e),
    }
}
fn write(path: &Path, cards: &[Card]) -> io::Result<()> {
    model::atomic(path, &serde_json::to_vec(cards)?)
}
fn add(path: &Path, id: &str, text: &str) -> Result<usize, String> {
    if id.is_empty() {
        return Err(tr("Guarda la página primero.").into());
    }
    let mut cards = read(path).map_err(|e| e.to_string())?;
    let start = cards.len();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((a, b)) = line
            .split_once('|')
            .map(|(a, b)| (a.trim(), b.trim()))
            .filter(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('|'))
        else {
            return Err(format!(
                "{} {} · {} | {}",
                tr("Línea"),
                i + 1,
                tr("Pregunta"),
                tr("Respuesta")
            ));
        };
        if !cards
            .iter()
            .any(|c| c.origin == id && c.front == a && c.back == b)
        {
            cards.push(Card {
                origin: id.into(),
                front: a.into(),
                back: b.into(),
                days: 0,
                due: now(),
            });
        }
    }
    if cards.len() == start {
        return Err(tr("Sin fichas nuevas. Revisa si están repetidas.").into());
    }
    write(path, &cards).map_err(|e| e.to_string())?;
    Ok(cards.len() - start)
}
pub fn import(u: &Ui, id: &str, text: &str) -> Result<String, String> {
    add(&u.file.with_file_name("fichas.json"), id, text).map(|n| {
        format!(
            "{} · {n}. {}",
            tr("Fichas nuevas"),
            tr("Repásalas en Estudiar.")
        )
    })
}
fn manage(u: &Rc<Ui>, win: &gtk::Window, body: &Row) {
    let path = u.file.with_file_name("fichas.json");
    let Ok(cards) = read(&path) else {
        show(u, win, body);
        return;
    };
    let popup = gtk::Window::builder()
        .title(tr("Mis fichas"))
        .modal(true)
        .transient_for(win)
        .default_width(480)
        .default_height(440)
        .build();
    let list = Row::new(Vertical, 10);
    list.add_css_class("connections");
    let l = u.lib.borrow();
    for (idx, c) in cards.iter().enumerate() {
        let Some(p) = l
            .pages
            .iter()
            .find(|p| p.local_id == c.origin && p.space == l.active && !p.trash)
        else {
            continue;
        };
        let title = label(p.name(), "section");
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        list.append(&title);
        let front = Entry::builder().text(&c.front).build();
        let back = Entry::builder().text(&c.back).build();
        list.append(&front);
        list.append(&back);
        let row = Row::new(Horizontal, 8);
        list.append(&row);
        let remove = gtk::CheckButton::with_label(tr("Eliminar"));
        row.append(&remove);
        let save = Button::with_label(tr("Aplicar"));
        row.append(&save);
        let status = label("", "subdued");
        row.append(&status);
        let (w, b, d, path, expected) = (
            win.downgrade(),
            body.downgrade(),
            popup.downgrade(),
            path.clone(),
            c.clone(),
        );
        bind(&save, u, move |u| {
            let Some(((w, b), d)) = w.upgrade().zip(b.upgrade()).zip(d.upgrade()) else {
                return;
            };
            let result = read(&path).and_then(|mut all| {
                if all.get(idx) != Some(&expected) {
                    return Err(io::Error::other(tr("Reabre la lista.")));
                }
                if remove.is_active() {
                    all.remove(idx);
                } else {
                    let (q, a) = (
                        front.text().trim().to_owned(),
                        back.text().trim().to_owned(),
                    );
                    if q.is_empty() || a.is_empty() {
                        return Err(io::Error::other(tr("Completa ambos campos.")));
                    }
                    all[idx].front = q;
                    all[idx].back = a;
                }
                write(&path, &all)
            });
            match result {
                Ok(()) => {
                    d.close();
                    show(u, &w, &b)
                }
                Err(e) => status.set_text(&e.to_string()),
            }
        });
    }
    popup.set_child(Some(&scroll(&list)));
    popup.present()
}
fn show(u: &Rc<Ui>, win: &gtk::Window, body: &Row) {
    while let Some(child) = body.first_child() {
        body.remove(&child)
    }
    let path = u.file.with_file_name("fichas.json");
    let cards = match read(&path) {
        Ok(c) => c,
        Err(e) => {
            body.append(&label(&e.to_string(), "error"));
            return;
        }
    };
    let l = u.lib.borrow();
    let mut deck: Vec<_> = cards
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            l.pages
                .iter()
                .position(|p| p.local_id == c.origin && !p.trash && p.space == l.active)
                .map(|p| (i, p, c))
        })
        .collect();
    deck.sort_by_key(|(_, _, c)| c.due);
    let time = now();
    let pending = deck.iter().filter(|(_, _, c)| c.due <= time).count();
    let header = Row::new(Horizontal, 10);
    body.append(&header);
    header.append(&label(
        &format!("{} · {pending} / {}", tr("Pendientes"), deck.len()),
        "section",
    ));
    let Some(&(i, p, c)) = deck.first() else {
        body.append(&label(
            tr("Crea tu primera ficha desde una página."),
            "subdued",
        ));
        return;
    };
    let edit = Button::with_label(tr("Mis fichas"));
    header.append(&edit);
    let (w, b) = (win.downgrade(), body.downgrade());
    bind(&edit, u, move |u| {
        if let Some((w, b)) = w.upgrade().zip(b.upgrade()) {
            manage(u, &w, &b)
        }
    });
    if pending == 0 {
        let date = glib::DateTime::from_unix_local(c.due)
            .and_then(|d| d.format("%d/%m · %H:%M"))
            .unwrap_or_default();
        body.append(&label(
            &format!("{} · {date}", tr("Próximo repaso")),
            "brand",
        ));
        let again = Button::with_label(tr("Comprobar pendientes"));
        body.append(&again);
        let (w, b) = (win.downgrade(), body.downgrade());
        bind(&again, u, move |u| {
            if let (Some(w), Some(b)) = (w.upgrade(), b.upgrade()) {
                show(u, &w, &b)
            }
        });
        return;
    }
    let page = item("go-next-symbolic", l.pages[p].name());
    body.append(&page);
    let w = win.downgrade();
    let id = c.origin.clone();
    bind(&page, u, move |u| {
        let target = {
            let l = u.lib.borrow();
            l.pages
                .iter()
                .position(|p| p.local_id == id && !p.trash && p.space == l.active)
        };
        if let Some(i) = target {
            if let Some(w) = w.upgrade() {
                w.close()
            }
            u.open(i)
        }
    });
    let content = Row::new(Vertical, 18);
    let q = label(&c.front, "brand");
    let a = label(&c.back, "body");
    for t in [&q, &a] {
        t.set_wrap(true);
        t.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        t.set_selectable(true);
        content.append(t)
    }
    a.set_visible(false);
    let pane = scroll(&content);
    pane.set_min_content_height(120);
    body.append(&pane);
    let reveal = Button::with_label(tr("Mostrar respuesta"));
    body.append(&reveal);
    let grades = Row::new(Horizontal, 6);
    grades.set_homogeneous(true);
    grades.set_visible(false);
    body.append(&grades);
    let row = grades.clone();
    reveal.connect_clicked(move |b| {
        a.set_visible(true);
        b.set_visible(false);
        row.set_visible(true)
    });
    let status = label("", "subdued");
    body.append(&status);
    for (g, title) in [tr("Otra vez"), tr("Difícil"), tr("Bien"), tr("Fácil")]
        .iter()
        .enumerate()
    {
        let mut preview = c.clone();
        preview.grade(g, time);
        let delay = if g == 0 {
            "10 min".into()
        } else {
            format!("{} d", preview.days)
        };
        let btn = Button::with_label(&format!("{title}\n{delay}"));
        grades.append(&btn);
        let (w, b, status, expected, path) = (
            win.downgrade(),
            body.downgrade(),
            status.clone(),
            c.clone(),
            path.clone(),
        );
        bind(&btn, u, move |u| {
            let Some((w, b)) = w.upgrade().zip(b.upgrade()) else {
                return;
            };
            let result = read(&path).and_then(|mut cards| {
                if cards.get(i) != Some(&expected) {
                    return Err(io::Error::other(tr(
                        "La ficha cambió. Vuelve a abrir Estudiar.",
                    )));
                }
                cards[i].grade(g, now());
                write(&path, &cards)
            });
            match result {
                Ok(()) => show(u, &w, &b),
                Err(e) => status.set_text(&e.to_string()),
            }
        });
    }
}
pub fn dialog(u: &Rc<Ui>) {
    if !u.save() {
        return;
    }
    let Some(parent) = u.space.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let win = gtk::Window::builder()
        .title(tr("Estudiar"))
        .modal(true)
        .transient_for(&parent)
        .default_width(530)
        .default_height(520)
        .build();
    let root = Row::new(Vertical, 14);
    root.add_css_class("connections");
    win.set_child(Some(&root));
    let body = Row::new(Vertical, 10);
    body.set_vexpand(true);
    root.append(&body);
    show(u, &win, &body);
    if study::active(u) {
        let page = u.current();
        let ai = Button::with_label(tr("Asistente IA · estudiar o escribir"));
        root.append(&ai);
        let w = win.downgrade();
        bind(&ai, u, move |u| {
            if let Some(w) = w.upgrade() {
                w.close()
            }
            agents::study(u)
        });
        let title = label(
            &format!("{} · {}", tr("Nueva ficha"), page.name()),
            "section",
        );
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        root.append(&title);
        let q = Entry::builder().placeholder_text(tr("Pregunta")).build();
        let a = Entry::builder().placeholder_text(tr("Respuesta")).build();
        let buf = u.view.buffer();
        if let Some((s, e)) = buf.selection_bounds() {
            a.set_text(&buf.text(&s, &e, true).replace('\n', " "))
        }
        let add = Button::with_label(tr("Añadir ficha"));
        add.add_css_class("suggested-action");
        root.append(&q);
        root.append(&a);
        root.append(&add);
        let status = label(
            tr("Las fichas y el progreso se guardan en este equipo."),
            "subdued",
        );
        root.append(&status);
        let w = win.downgrade();
        bind(&add, u, move |u| {
            let text = format!("{} | {}", q.text(), a.text());
            match self::add(&u.file.with_file_name("fichas.json"), &page.local_id, &text) {
                Ok(_) => {
                    q.set_text("");
                    a.set_text("");
                    q.grab_focus();
                    status.set_text(tr("Ficha guardada."));
                    if let Some(w) = w.upgrade() {
                        show(u, &w, &body)
                    }
                }
                Err(e) => status.set_text(tr(&e)),
            }
        });
    } else {
        root.append(&label(
            tr("Abre una página para añadir fichas o usar la IA."),
            "subdued",
        ))
    }
    win.present()
}
#[test]
fn review_and_import() {
    let path = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    assert_eq!(add(&path, "p", "a | b\na | b").unwrap(), 1);
    let mut deck = read(&path).unwrap();
    deck[0].grade(2, 0);
    assert_eq!(deck[0].due, 172800);
    deck[0].grade(2, 0);
    assert_eq!(deck[0].days, 4);
    deck[0].grade(0, 1);
    assert_eq!(deck[0].due, 601);
    write(&path, &deck).unwrap();
    assert!(add(&path, "p", "a|b").is_err());
    assert!(add(&path, "p", "x|y\nmal").is_err());
    assert_eq!(read(&path).unwrap(), deck);
    fs::remove_file(path).unwrap()
}
