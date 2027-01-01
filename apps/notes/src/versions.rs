use super::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::Path,
};

const LIMIT: usize = 30;
const INTERVAL: i64 = 60_000_000;
pub fn identify(l: &mut Library) {
    let mut used = HashSet::new();
    for p in &mut l.pages {
        if !glib::uuid_string_is_valid(&p.local_id) || !used.insert(p.local_id.clone()) {
            p.local_id = glib::uuid_string_random().to_string();
            used.insert(p.local_id.clone());
        }
    }
}
#[derive(Default)]
pub struct State {
    last: RefCell<Option<Page>>,
    checkpoint: Cell<i64>,
}
impl State {
    pub fn reset(&self) {
        self.last.take();
        self.checkpoint.set(0);
    }
    pub fn persist(&self, l: &Library, file: &Path) -> io::Result<()> {
        let p = &l.pages[l.current];
        let now = glib::monotonic_time();
        if let Some(prev) = self.last.borrow().as_ref() {
            if prev.local_id != p.local_id {
                self.checkpoint.set(0);
            } else if prev != p
                && (self.checkpoint.get() == 0
                    || now - self.checkpoint.get() >= INTERVAL
                    || prev.trash != p.trash)
            {
                record(l, file, prev, tr("Automática"))?;
                self.checkpoint.set(now);
            }
        }
        l.save(file)?;
        self.last.replace(Some(p.clone()));
        Ok(())
    }
}
#[derive(Serialize, Deserialize)]
struct Revision {
    page: Page,
    reason: String,
    links: HashMap<usize, String>,
}
fn folder(file: &Path, id: &str) -> io::Result<PathBuf> {
    if !glib::uuid_string_is_valid(id) {
        return Err(io::Error::other(tr("Página sin identificar")));
    }
    Ok(file.with_file_name("versiones").join(id))
}
fn files(dir: &Path) -> io::Result<Vec<(i64, PathBuf)>> {
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|s| s == "json")
            && let Some(n) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.parse::<i64>().ok())
        {
            out.push((n, path));
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.0));
    Ok(out)
}
pub fn record(l: &Library, file: &Path, p: &Page, reason: &str) -> io::Result<()> {
    let dir = folder(file, &p.local_id)?;
    let links = p
        .blocks
        .iter()
        .filter_map(|(_, b)| match b {
            blocks::Block::Link(i, _) => Some(*i),
            _ => None,
        })
        .chain(
            p.styles
                .iter()
                .filter_map(|(s, _, _)| navigation::target(s)),
        )
        .filter_map(|id| l.pages.get(id).map(|q| (id, q.local_id.clone())))
        .collect();
    let rev = Revision {
        page: p.clone(),
        reason: reason.into(),
        links,
    };
    let mut stamp = glib::real_time();
    while dir.join(format!("{stamp}.json")).exists() {
        stamp += 1
    }
    model::atomic(
        &dir.join(format!("{stamp}.json")),
        &serde_json::to_vec(&rev)?,
    )?;
    for (_, path) in files(&dir)?.into_iter().skip(LIMIT) {
        fs::remove_file(path)?;
    }
    Ok(())
}
fn read(path: &Path, id: &str) -> io::Result<Revision> {
    let rev: Revision = serde_json::from_slice(&fs::read(path)?)?;
    if rev.page.local_id != id {
        return Err(io::Error::other(tr("La versión pertenece a otra página")));
    }
    Ok(rev)
}
fn recovered(l: &Library, rev: Revision, copy: bool) -> io::Result<Library> {
    let mut next = l.clone();
    let current = &l.pages[l.current];
    let mut p = rev.page;
    if p.local_id != current.local_id {
        return Err(io::Error::other(tr("La página cambió")));
    }
    let ids: HashMap<_, _> = l
        .pages
        .iter()
        .enumerate()
        .filter(|(_, x)| x.space == current.space)
        .map(|(i, x)| (x.local_id.as_str(), i))
        .collect();
    let remap = |i: usize| rev.links.get(&i).and_then(|s| ids.get(s.as_str()).copied());
    for (_, b) in &mut p.blocks {
        if let blocks::Block::Link(i, _) = b {
            *i = remap(*i).unwrap_or(usize::MAX);
        }
    }
    p.styles.retain_mut(|(tag, _, _)| {
        let Some(i) = navigation::target(tag) else {
            return true;
        };
        let Some(j) = remap(i) else { return false };
        *tag = format!("page:{j}");
        true
    });
    p.modified = glib::real_time();
    p.parent = current.parent;
    p.folder = current.folder.clone();
    p.space = current.space;
    p.favorite = current.favorite;
    p.pinned_cover = current.pinned_cover && !copy;
    p.trash = false;
    if copy {
        p.local_id = glib::uuid_string_random().to_string();
        p.title = format!("{} · {}", p.name(), tr("Recuperada"));
        next.current = next.pages.len();
        next.pages.push(p);
    } else {
        next.pages[l.current] = p;
    }
    Library::parse(&serde_json::to_vec(&next)?)
}
fn restore(u: &Rc<Ui>, path: &Path, copy: bool) -> io::Result<()> {
    if !u.save() {
        return Err(io::Error::other(tr("No se pudo guardar la página actual")));
    }
    let p = u.current();
    let next = recovered(&u.lib.borrow(), read(path, &p.local_id)?, copy)?;
    if !copy {
        record(&u.lib.borrow(), &u.file, &p, tr("Antes de restaurar"))?;
    }
    next.save(&u.file)?;
    u.versions.reset();
    if !copy {
        u.history.take();
    }
    u.lib.replace(next);
    u.load();
    Ok(())
}
pub fn manual(u: &Rc<Ui>) {
    if !u.save() {
        return;
    }
    match record(&u.lib.borrow(), &u.file, &u.current(), tr("Manual")) {
        Ok(()) => u.status.set_text(tr("Versión guardada")),
        Err(e) => u
            .status
            .set_text(&format!("{} · {e}", tr("Error de versión"))),
    }
}
fn excerpt(p: &Page) -> String {
    let text = p.text.replace('\u{fffc}', "◈");
    let mut s = text.chars().take(6000).collect::<String>();
    for (_, block) in &p.blocks {
        if !matches!(block, blocks::Block::Media(_)) {
            s.push_str("\n\n");
            s.extend(block.plain().chars().take(500));
        }
        if s.chars().count() > 6500 {
            break;
        }
    }
    s
}
pub fn dialog(u: &Rc<Ui>) {
    if !u.save() {
        return;
    }
    let Some(parent) = u.view.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let current = u.current();
    let history = match folder(&u.file, &current.local_id).and_then(|d| files(&d)) {
        Ok(v) => v,
        Err(e) => {
            u.status.set_text(&e.to_string());
            return;
        }
    };
    let win = gtk::Window::builder()
        .transient_for(&parent)
        .modal(true)
        .title(tr("Historial de versiones"))
        .default_width(770)
        .default_height(500)
        .build();
    let root = Row::new(Vertical, 14);
    root.add_css_class("finder");
    let row = Row::new(Horizontal, 18);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    let left = scroll(&list);
    left.set_width_request(218);
    row.append(&left);
    let right = Row::new(Vertical, 8);
    right.set_hexpand(true);
    let title = label(current.name(), "title-2");
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    let info = label("", "subdued");
    let body = label("", "version-body");
    body.set_yalign(0.);
    body.set_wrap(true);
    body.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    body.set_selectable(true);
    right.append(&title);
    right.append(&info);
    right.append(&scroll(&body));
    row.append(&right);
    root.append(&row);
    let hint = label(
        tr("Al restaurar se guarda primero la versión actual."),
        "subdued",
    );
    let tools = Row::new(Horizontal, 8);
    hint.set_hexpand(true);
    hint.set_wrap(true);
    tools.append(&hint);
    let copy = Button::with_label(tr("Abrir como copia"));
    let replace = Button::with_label(tr("Restaurar"));
    replace.add_css_class("suggested-action");
    tools.append(&copy);
    tools.append(&replace);
    root.append(&tools);
    win.set_child(Some(&root));
    let selected = Rc::new(RefCell::new(None::<PathBuf>));
    for (button, as_copy) in [(&copy, true), (&replace, false)] {
        let target = selected.clone();
        let weak = win.downgrade();
        let status = hint.clone();
        bind(button, u, move |u| {
            let Some(path) = target.borrow().clone() else {
                return;
            };
            match restore(u, &path, as_copy) {
                Ok(()) => {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                }
                Err(e) => status.set_text(&e.to_string()),
            }
        });
    }
    for (time, _) in &history {
        let date = glib::DateTime::from_unix_local(time / 1_000_000)
            .and_then(|d| d.format("%d/%m/%Y  ·  %H:%M:%S"))
            .map(|s| s.to_string())
            .unwrap_or_default();
        list.append(&label(&date, "version-date"));
    }
    replace.set_sensitive(false);
    copy.set_sensitive(false);
    if history.is_empty() {
        body.set_text(tr("Todavía no hay versiones anteriores. Usa «Guardar versión» en Info para crear una ahora."));
    }
    list.connect_row_selected(move |_, r| {
        let Some((_, path)) = r.and_then(|r| history.get(r.index() as usize)) else {
            return;
        };
        let loaded = read(path, &current.local_id);
        replace.set_sensitive(loaded.is_ok());
        copy.set_sensitive(loaded.is_ok());
        selected.replace(loaded.is_ok().then(|| path.clone()));
        match loaded {
            Ok(rev) => {
                title.set_text(rev.page.name());
                info.set_text(&format!(
                    "{}  ·  {} {}  ·  {} {}",
                    rev.reason,
                    rev.page.text.split_whitespace().count(),
                    tr("palabras"),
                    rev.page.blocks.len(),
                    tr("Bloques")
                ));
                body.set_text(&excerpt(&rev.page));
            }
            Err(e) => {
                title.set_text(tr("Versión no disponible"));
                info.set_text("");
                body.set_text(&e.to_string());
            }
        }
    });
    list.select_row(list.row_at_index(0).as_ref());
    win.present();
}
fn recover(file: &Path) -> io::Result<()> {
    let backup = fs::read(file.with_file_name("recuperacion.json"))?;
    Library::parse(&backup)?;
    if file.try_exists()? {
        let bytes = fs::read(file)?;
        if Library::parse(&bytes).is_ok() {
            return Err(io::Error::other(tr(
                "La biblioteca ya es válida. Vuelve a abrir Helion.",
            )));
        }
        model::atomic(
            &file.with_file_name(format!("danada-{}.json", glib::real_time())),
            &bytes,
        )?;
    }
    model::atomic(file, &backup)
}
pub fn offer_recovery(app: &adw::Application, file: &Path, broken: bool) -> bool {
    if !broken && file.exists() {
        return false;
    }
    let Ok(backup) =
        fs::read(file.with_file_name("recuperacion.json")).and_then(|b| Library::parse(&b))
    else {
        return false;
    };
    let win = ApplicationWindow::builder()
        .application(app)
        .title(tr("Recuperar Helion Notes"))
        .default_width(460)
        .build();
    let pane = Row::new(Vertical, 15);
    pane.set_margin_top(24);
    pane.set_margin_bottom(24);
    pane.set_margin_start(24);
    pane.set_margin_end(24);
    pane.append(&label(tr("Copia de recuperación disponible"), "title-3"));
    let msg = label(
        &format!(
            "{}\n{} · {} {} · {} {}",
            tr(
                "No se pudo abrir la biblioteca. Si existe un archivo dañado, Helion lo conservará."
            ),
            tr("Copia"),
            backup.pages.len(),
            tr("páginas"),
            backup.spaces.len(),
            tr("Espacios")
        ),
        "body",
    );
    msg.set_wrap(true);
    msg.set_max_width_chars(50);
    pane.append(&msg);
    let restore = Button::with_label(tr("Recuperar biblioteca"));
    restore.add_css_class("suggested-action");
    pane.append(&restore);
    win.set_child(Some(&pane));
    let weak = win.downgrade();
    let file = file.to_owned();
    restore.connect_clicked(move |_| {
        let Some(w) = weak.upgrade() else { return };
        match recover(&file) {
            Err(e) => msg.set_text(&e.to_string()),
            Ok(()) => {
                let Some(app) = w.application().and_downcast::<adw::Application>() else {
                    return;
                };
                let _hold = app.hold();
                w.close();
                build(&app);
            }
        }
    });
    win.present();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> (PathBuf, Library) {
        let file = std::env::temp_dir()
            .join(format!("helion-version-{}", glib::uuid_string_random()))
            .join("documentos.json");
        let mut l = Library::parse(include_bytes!("../engines/samples.json")).unwrap();
        l.current = 0;
        identify(&mut l);
        (file, l)
    }
    #[test]
    fn retention_and_debounce() {
        let (f, mut l) = sample();
        let state = State::default();
        state.persist(&l, &f).unwrap();
        let dir = folder(&f, &l.pages[0].local_id).unwrap();
        let initial = l.pages[0].clone();
        for n in 0..3 {
            l.pages[0].title = n.to_string();
            state.persist(&l, &f).unwrap();
        }
        let entries = files(&dir).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            read(&entries[0].1, &initial.local_id).unwrap().page,
            initial
        );
        for i in 0..LIMIT + 2 {
            l.pages[0].title = i.to_string();
            record(&l, &f, &l.pages[0], "Manual").unwrap();
        }
        let entries = files(&dir).unwrap();
        assert_eq!(entries.len(), LIMIT);
        assert_eq!(
            read(&entries[0].1, &initial.local_id).unwrap().page.title,
            "31"
        );
        fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test]
    fn restore_remaps_links_and_preserves_folder() {
        let (f, mut l) = sample();
        l.pages[0].styles.push(("page:1".into(), 0, 1));
        let p = l.pages[0].clone();
        record(&l, &f, &p, "Manual").unwrap();
        let path = files(&folder(&f, &p.local_id).unwrap()).unwrap()[0]
            .1
            .clone();
        l.pages[0].folder = "Nuevo".into();
        l.pages[0].title = "Edición actual".into();
        l.pages.insert(1, Page::default());
        for copy in [true, false] {
            let restored = recovered(&l, read(&path, &p.local_id).unwrap(), copy).unwrap();
            let q = &restored.pages[restored.current];
            assert_eq!(
                q.title,
                if copy {
                    format!("{} · {}", p.title, tr("Recuperada"))
                } else {
                    p.title.clone()
                }
            );
            assert_eq!(q.folder, "Nuevo");
            assert_eq!(q.local_id == p.local_id, !copy);
            assert!(matches!(q.blocks[0].1, blocks::Block::Link(2, _)));
            assert!(q.styles.iter().any(|(key, _, _)| key == "page:2"));
            if copy {
                assert_eq!(restored.pages[0].title, "Edición actual");
            }
        }
        fs::remove_dir_all(f.parent().unwrap()).unwrap()
    }
    #[test]
    fn recover_missing_or_corrupt_only() {
        let (f, l) = sample();
        l.save(&f).unwrap();
        assert!(recover(&f).is_err());
        fs::write(&f, b"incompleto").unwrap();
        recover(&f).unwrap();
        assert_eq!(Library::load(&f).unwrap().pages, l.pages);
        assert!(
            fs::read_dir(f.parent().unwrap())
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("danada-")
                    && fs::read(e.path()).unwrap() == b"incompleto")
        );
        fs::remove_file(&f).unwrap();
        recover(&f).unwrap();
        assert_eq!(Library::load(&f).unwrap().pages, l.pages);
        fs::remove_dir_all(f.parent().unwrap()).unwrap()
    }
}
