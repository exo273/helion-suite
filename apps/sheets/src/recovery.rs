use super::*;
use std::{
    io::Write,
    os::unix::{
        ffi::{OsStrExt, OsStringExt},
        fs::{DirBuilderExt, OpenOptionsExt},
    },
    time::Duration,
};

#[derive(Clone, PartialEq)]
pub struct Draft(PathBuf);
impl Draft {
    fn new() -> Self {
        Self(
            data()
                .join("recovery")
                .join(glib::uuid_string_random().as_str()),
        )
    }
    pub fn available(&self) -> bool {
        self.file().is_file()
            && !OPEN.with_borrow(|o| {
                o.iter()
                    .any(|u| u.recovery.draft.borrow().as_ref() == Some(self))
            })
    }
    fn file(&self) -> PathBuf {
        self.0.join("Libro.xlsx")
    }
    pub fn source(&self) -> Option<PathBuf> {
        let raw = fs::read(self.0.join("source")).ok()?;
        (!raw.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_vec(raw)))
    }
    fn prepare(&self, source: Option<PathBuf>, bytes: &[u8]) -> std::io::Result<()> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.0)?;
        for (name, data) in [
            (
                "source.tmp",
                source
                    .as_deref()
                    .map(|p| p.as_os_str().as_bytes())
                    .unwrap_or_default(),
            ),
            ("pending", bytes),
        ] {
            let mut file = fs::OpenOptions::new()
                .mode(0o600)
                .create(true)
                .truncate(true)
                .write(true)
                .open(self.0.join(name))?;
            file.write_all(data)?;
            file.sync_all()?;
        }
        Ok(())
    }
    fn publish(&self) -> std::io::Result<()> {
        fs::rename(self.0.join("source.tmp"), self.0.join("source"))?;
        fs::rename(self.0.join("pending"), self.file())
    }
    fn remove(&self) {
        for name in ["Libro.xlsx", "source", "pending", "source.tmp"] {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
#[derive(Default)]
pub struct Recovery {
    draft: RefCell<Option<Draft>>,
    revision: Cell<u64>,
    saved: Cell<u64>,
    busy: Cell<bool>,
}
impl Recovery {
    pub fn adopt(&self, d: Draft) {
        self.draft.replace(Some(d));
    }
    pub fn clear(&self) {
        if let Some(d) = self.draft.take() {
            d.remove()
        }
        self.saved.set(self.revision.get());
    }
}
impl Ui {
    pub fn modified(&self) {
        if let Ok(mut book) = self.book.try_borrow_mut()
            && let Some(reason) = book.pivot_warning.take()
        {
            self.alert(&format!(
                "{}\n{reason}",
                tr("No se pudo actualizar la tabla dinámica")
            ));
        }
        self.dirty.set(true);
        self.recovery.revision.set(self.recovery.revision.get() + 1);
    }
    pub fn backup(self: &Rc<Self>) {
        let state = &self.recovery;
        let version = state.revision.get();
        if !self.dirty.get() || version == state.saved.get() || state.busy.replace(true) {
            return;
        }
        let d = state
            .draft
            .borrow_mut()
            .get_or_insert_with(Draft::new)
            .clone();
        let source = self.path.borrow().clone().or_else(|| self.original.clone());
        let snapshot = self.book.borrow().snapshot();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let copy = d.clone();
            let prepared = gio::spawn_blocking(move || {
                let bytes = snapshot()?;
                copy.prepare(source, &bytes).map_err(|e| e.to_string())
            })
            .await
            .unwrap_or_else(|_| Err("Falló la creación de la copia".into()));
            let Some(u) = weak.upgrade() else {
                d.remove();
                return;
            };
            let state = &u.recovery;
            state.busy.set(false);
            // A manual save or discard invalidates an in-flight backup.
            if state.draft.borrow().as_ref() != Some(&d) {
                d.remove();
                return;
            }
            match prepared.and_then(|_| d.publish().map_err(|e| e.to_string())) {
                Ok(()) => state.saved.set(version),
                Err(e) => u.error(&format!("{} · {e}", tr("No se pudo crear la copia de recuperación"))),
            }
        });
    }
}
pub fn watch(u: &Rc<Ui>) {
    let weak = Rc::downgrade(u);
    glib::timeout_add_local(Duration::from_secs(15), move || {
        let Some(u) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if !u.win.is_visible() {
            return glib::ControlFlow::Break;
        }
        u.backup();
        glib::ControlFlow::Continue
    });
}
fn pending() -> Vec<Draft> {
    let mut drafts = vec![];
    if let Ok(files) = fs::read_dir(data().join("recovery")) {
        for entry in files.flatten() {
            let d = Draft(entry.path());
            if entry.file_type().is_ok_and(|t| t.is_dir()) && d.available() {
                drafts.push(d);
            }
        }
    }
    drafts.sort_by_cached_key(|d| {
        std::cmp::Reverse(fs::metadata(d.file()).and_then(|m| m.modified()).ok())
    });
    drafts
}
thread_local! {static OFFERED:Cell<bool>=const{Cell::new(false)};}
pub fn has_pending() -> bool {
    !pending().is_empty()
}
pub fn offer(u: &Rc<Ui>) {
    if !OFFERED.with(|v| v.replace(true)) && !pending().is_empty() {
        show(u)
    }
}
pub fn show(u: &Rc<Ui>) {
    let drafts = pending();
    if drafts.is_empty() {
        u.alert("No hay libros pendientes de recuperación.");
        return;
    }
    let (dialog, panel) = tools::dialog(u, "Recuperar libros");
    panel.append(&Label::new(Some(
        tr("Abre una copia y guárdala con otro nombre."),
    )));
    let list = Row::new(Vertical, 6);
    for d in drafts {
        let src = d.source();
        let name = src
            .as_ref()
            .and_then(|p| p.file_name()?.to_str())
            .unwrap_or("Sin título");
        let date = fs::metadata(d.file())
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|t| glib::DateTime::from_unix_local(t.as_secs() as i64).ok())
            .and_then(|t| t.format("%d/%m/%Y   %H:%M:%S").ok())
            .unwrap_or_default();
        let item = Row::new(Vertical, 3);
        let title = label(name);
        title.add_css_class("heading");
        title.set_max_width_chars(42);
        item.append(&title);
        item.append(&label(&date));
        let b = Button::builder().child(&item).build();
        let app = u.app();
        let weak = dialog.downgrade();
        b.connect_clicked(move |_| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            if d.available() {
                files::start(&app, d.file(), Some(d.clone()));
            }
        });
        list.append(&b);
    }
    panel.append(
        &gtk::ScrolledWindow::builder()
            .propagate_natural_height(true)
            .max_content_height(350)
            .child(&list)
            .build(),
    );
    let later = Button::with_label(tr("Más tarde"));
    let weak = dialog.downgrade();
    later.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    panel.append(&later);
    dialog.present()
}

#[cfg(test)]
pub fn smoke(app: &adw::Application, u: &Rc<Ui>, settle: fn()) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Ventas.xlsx");
    let count = || OPEN.with_borrow(|o| o.len());
    let before = count();
    let window = files::start(app, path.clone(), None);
    window.close();
    settle();
    assert_eq!(count(), before);
    files::open(app, path.clone());
    for _ in 0..10 {
        settle();
        if count() > before {
            break;
        }
    }
    let imported = OPEN.with_borrow(|o| o.last().unwrap().clone());
    // XLSX opens in place: Save writes back to the same file.
    assert_eq!(imported.original, None);
    assert_eq!(imported.path.borrow().as_ref(), Some(&path));
    assert!(imported.stamp.borrow().is_some());
    imported.action("Recalcular");
    assert!(imported.status.text().contains("ms"));
    imported.page.close();
    assert_eq!(count(), before);
    u.modified();
    u.backup();
    let abandoned = u.recovery.draft.borrow().clone().unwrap();
    u.recovery.clear();
    settle();
    assert!(!abandoned.file().exists());
    u.modified();
    u.backup();
    for _ in 0..10 {
        settle();
        if !u.recovery.busy.get() {
            break;
        }
    }
    let d = u.recovery.draft.take().unwrap();
    assert!(pending().contains(&d));
    files::start(app, d.file(), Some(d.clone()));
    for _ in 0..10 {
        settle();
        if count() > before {
            break;
        }
    }
    assert_eq!(count(), before + 1);
    let restored = OPEN.with_borrow(|o| o.last().unwrap().clone());
    assert!(restored.dirty.get());
    assert_eq!(restored.book.borrow().settings(0).unwrap().charts.len(), 2);
    assert!(!pending().contains(&d));
    restored.allow_close.set(true);
    restored.page.close();
    assert!(!d.file().exists());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_keeps_previous_until_published() {
        let d = Draft(std::env::temp_dir().join(glib::uuid_string_random().as_str()));
        let mut m = overview().unwrap();
        let original = PathBuf::from("Árbol.xlsx");
        let snapshot = m.snapshot();
        m.set_user_input(0, 3, 4, "10").unwrap();
        d.prepare(Some(original.clone()), &snapshot().unwrap())
            .unwrap();
        d.publish().unwrap();
        assert_eq!(d.source(), Some(original));
        d.prepare(None, &m.snapshot()().unwrap()).unwrap();
        let read = || decode(&fs::read(d.file()).unwrap()).unwrap();
        let n = read();
        assert_eq!(n.settings(0).unwrap().charts.len(), 2);
        assert_eq!(n.get_cell_content(0, 3, 4).unwrap(), "6");
        d.publish().unwrap();
        assert_eq!(read().get_cell_content(0, 3, 4).unwrap(), "10");
        d.remove();
        assert!(!d.0.exists());
    }
}
