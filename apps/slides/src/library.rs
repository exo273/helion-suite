use super::*;
use files::msg;
pub fn app(u: &Ui) -> adw::Application {
    u.win.application().unwrap().downcast().unwrap()
}
pub fn window(u: &Ui) -> Rc<Ui> {
    build(&app(u))
}
fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.into())
}
fn existing(path: &Path) -> Option<Rc<Ui>> {
    let p = canonical(path);
    WINDOWS.with_borrow(|v| {
        v.iter()
            .find(|u| u.source.borrow().as_ref() == Some(&p))
            .cloned()
    })
}
pub fn other(u: &Ui, path: &Path) -> bool {
    existing(path).is_some_and(|v| v.session != u.session)
}
pub fn open(app: &adw::Application, path: &Path) {
    if let Some(u) = existing(path) {
        u.page.present();
        return;
    }
    let empty = WINDOWS.with_borrow(|v| {
        v.iter()
            .find(|u| {
                u.page.active()
                    && u.win.is_active()
                    && u.win.is_sensitive()
                    && !u.dirty.get()
                    && u.source.borrow().is_none()
                    && u.undo.borrow().is_empty()
                    && !editor::active(u)
            })
            .cloned()
    });
    let u = empty.unwrap_or_else(|| build(app));
    files::import(&u, path.into())
}
pub fn recent() -> Vec<PathBuf> {
    fs::read(data().join("recent.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub fn record(u: &Ui, path: &Path) {
    let p = canonical(path);
    u.source.replace(Some(p.clone()));
    let mut v = recent();
    v.retain(|a| *a != p && a.is_file());
    v.insert(0, p);
    v.truncate(16);
    if let Ok(bytes) = serde_json::to_vec(&v) {
        let _ = model::atomic(&data().join("recent.json"), &bytes);
    }
}
fn key(path: &Path) -> String {
    glib::compute_checksum_for_data(
        glib::ChecksumType::Sha256,
        canonical(path).as_os_str().as_encoded_bytes(),
    )
    .unwrap()
    .into()
}
fn history(path: &Path) -> PathBuf {
    data().join("history").join(key(path))
}
fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| save_format::extension(p, &["mslide", "pptx", "odp"]).is_some() && p.is_file())
        .collect();
    v.sort_by_cached_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    v
}
pub fn backup(path: &Path) -> Res<()> {
    let dir = history(path);
    preserve(path, &dir).map_err(msg)
}
fn preserve(path: &Path, dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let tmp = dir.join(format!("{}.tmp", glib::uuid_string_random()));
    let result = fs::copy(path, &tmp).and_then(|_| {
        fs::rename(
            &tmp,
            tmp.with_extension(path.extension().unwrap_or_default()),
        )
    });
    if let Err(e) = result {
        let _ = fs::remove_file(tmp);
        return Err(e);
    }
    for p in entries(dir).into_iter().skip(8) {
        let _ = fs::remove_file(p);
    }
    Ok(())
}
fn recovery(u: &Ui) -> PathBuf {
    data()
        .join("recovery")
        .join(format!("{}.mslide", u.session))
}
fn clear_file(p: &Path) {
    let _ = fs::remove_file(p);
    let _ = fs::remove_file(p.with_extension("origin"));
}
pub fn clear(u: &Ui) {
    u.recovery_epoch.set(u.recovery_epoch.get() + 1);
    clear_file(&recovery(u));
    if let Some(p) = u.restored.take() {
        clear_file(&p)
    }
}
pub fn autosave(u: &Rc<Ui>) {
    if !u.autosave.replace(false) {
        return;
    }
    if u.writing.replace(true) {
        u.autosave.set(true);
        return;
    }
    let d = editor::autosave(u);
    let p = recovery(u);
    let tmp = p.with_extension("pending");
    let stage = tmp.clone();
    let epoch = u.recovery_epoch.get();
    let weak = Rc::downgrade(u);
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || {
            files::native(&d).and_then(|v| model::atomic(&stage, &v).map_err(msg))
        })
        .await
        .unwrap_or_else(|_| Err(tr("Archivo no válido").into()));
        if let Some(u) = weak.upgrade() {
            u.writing.set(false);
            // A save or discard invalidates every older in-flight snapshot.
            if u.dirty.get() && u.recovery_epoch.get() == epoch {
                match result.and_then(|_| fs::rename(&tmp, &p).map_err(msg)) {
                    Ok(()) => {
                        let name = u
                            .source
                            .borrow()
                            .as_ref()
                            .map(|v| v.to_string_lossy().to_string())
                            .unwrap_or_else(|| tr("Sin título").into());
                        let _ = model::atomic(&p.with_extension("origin"), name.as_bytes());
                        if let Some(old) = u.restored.take() {
                            clear_file(&old)
                        }
                    }
                    Err(e) => {
                        u.autosave.set(true);
                        u.status.set_text(tr(&e))
                    }
                }
            }
        }
        let _ = fs::remove_file(tmp);
    });
}
pub fn pending() -> Vec<PathBuf> {
    let mut v = entries(&data().join("recovery"));
    let old = data().join("recovery.mslide");
    if old.is_file() {
        v.push(old)
    }
    WINDOWS.with_borrow(|all| {
        v.retain(|p| {
            !all.iter()
                .any(|u| *p == recovery(u) || u.restored.borrow().as_ref() == Some(p))
        })
    });
    v
}
pub fn startup() {
    thread_local! {static STARTED:Cell<bool>=const{Cell::new(false)};}
    if !STARTED.with(|s| s.replace(true))
        && !pending().is_empty()
        && let Some(u) = WINDOWS.with_borrow(|v| v.first().cloned())
    {
        list(&u, 2)
    }
}
pub fn list(u: &Rc<Ui>, mode: usize) {
    let title = ["Recientes", "Historial", "Recuperar"][mode];
    let paths = match mode {
        0 => recent(),
        1 => u
            .path
            .borrow()
            .as_ref()
            .map(|p| entries(&history(p)))
            .unwrap_or_default(),
        _ => pending(),
    };
    let (win, col) = tools::dialog(u, title);
    win.set_default_size(540, 390);
    col.append(&label(tr(title), "title-2"));
    let items = Row::new(Vertical, 5);
    let sc = scroll(&items);
    sc.set_vexpand(true);
    col.append(&sc);
    if paths.is_empty() {
        items.append(&label(tr("Sin archivos disponibles"), "dim-label"))
    }
    for p in paths {
        let name = match mode {
            1 => u
                .path
                .borrow()
                .as_ref()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
            2 => fs::read_to_string(p.with_extension("origin"))
                .unwrap_or_else(|_| tr("Sin título").into()),
            _ => p.to_string_lossy().into_owned(),
        };
        let date = p
            .metadata()
            .and_then(|v| v.modified())
            .ok()
            .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|t| glib::DateTime::from_unix_local(t.as_secs() as i64).ok())
            .and_then(|t| t.format("%x  %X").ok())
            .unwrap_or_default();
        let line = Row::new(Horizontal, 4);
        let weak = win.downgrade();
        let path = p.clone();
        let b = btn(u, "Abrir", move |u| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            if mode == 0 {
                open(&app(u), &path);
                return;
            }
            match office::read(&path) {
                Ok(d) => {
                    let new = window(u);
                    files::load(&new, d, None, true);
                    if mode == 2 {
                        new.restored.replace(Some(path.clone()));
                    }
                }
                Err(e) => u.error(&e),
            }
        });
        let info = Row::new(Vertical, 3);
        let title = label(
            Path::new(&name)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&name),
            "heading",
        );
        title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        info.append(&title);
        let desc = label(&format!("{date}    {name}"), "dim-label");
        desc.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        info.append(&desc);
        b.set_child(Some(&info));
        b.set_hexpand(true);
        b.set_tooltip_text(Some(&name));
        line.append(&b);
        if mode == 2 {
            let weak = line.downgrade();
            line.append(&icon(u, "user-trash-symbolic", "Descartar", move |_| {
                let target = data()
                    .join("discarded")
                    .join(format!("{}.mslide", glib::uuid_string_random()));
                if fs::create_dir_all(target.parent().unwrap())
                    .and_then(|_| fs::rename(&p, &target))
                    .is_ok()
                {
                    let _ = fs::remove_file(p.with_extension("origin"));
                    if let Some(row) = weak.upgrade() {
                        row.set_visible(false)
                    }
                }
            }));
        }
        items.append(&line)
    }
    let weak = win.downgrade();
    col.append(&btn(u, "Cerrar", move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    }));
    win.present()
}
#[test]
fn independent_history() {
    let tmp = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    fs::create_dir(&tmp).unwrap();
    for folder in ["a", "b"] {
        let p = tmp.join(folder).join("same.mslide");
        let dir = tmp.join(key(&p));
        for n in 0..10 {
            model::atomic(&p, format!("{folder}{n}").as_bytes()).unwrap();
            preserve(&p, &dir).unwrap()
        }
        assert_eq!(entries(&dir).len(), 8);
        assert!(
            entries(&dir)
                .iter()
                .all(|f| fs::read_to_string(f).unwrap().starts_with(folder))
        );
    }
    fs::remove_dir_all(tmp).unwrap()
}

#[test]
#[ignore = "Requires an isolated desktop and XDG_DATA_HOME"]
fn windows_and_recovery() {
    assert!(std::env::var_os("HELION_TEST_DESKTOP").is_some());
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.HelionSlides.WindowsTest")
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let dir = data().join("fixtures");
    fs::create_dir_all(&dir).unwrap();
    for name in ["a", "b", "a"] {
        let path = dir.join(format!("{name}.mslide"));
        fs::copy("assets/Bienvenida.mslide", &path).unwrap();
        open(&app, &path)
    }
    let windows = WINDOWS.with_borrow(|v| v.clone());
    assert_eq!(windows.len(), 2);
    let a = &windows[0];
    let b = &windows[1];
    assert_eq!(a.win, b.win);
    assert!(a.page.active(), "reopening a selects its existing tab");
    a.page.step(false);
    assert!(b.page.active());
    b.page.step(true);
    assert!(a.page.active());
    assert_eq!(recent().len(), 2);
    for (n, u) in windows.iter().enumerate() {
        u.change(|d, _| d.slides[0].notes = format!("test {n}"));
        u.history(false);
        assert!(!u.deck.borrow().slides[0].notes.starts_with("test "));
        u.history(true);
        autosave(u);
    }
    let ctx = glib::MainContext::default();
    let start = std::time::Instant::now();
    while a.writing.get() || b.writing.get() {
        assert!(start.elapsed().as_secs() < 10);
        ctx.iteration(true);
    }
    for (n, u) in windows.iter().enumerate() {
        assert_eq!(
            office::read(&recovery(u)).unwrap().slides[0].notes,
            format!("test {n}")
        );
    }
    files::save(a, false);
    while a.dirty.get() {
        assert!(start.elapsed().as_secs() < 15);
        ctx.iteration(true);
    }
    assert!(!recovery(a).exists());
    assert!(recovery(b).exists());
    assert_eq!(entries(&history(&dir.join("a.mslide"))).len(), 1);
    assert_eq!(
        office::read(&dir.join("a.mslide")).unwrap().slides[0].notes,
        "test 0"
    );
    assert!(
        !office::read(&dir.join("b.mslide")).unwrap().slides[0]
            .notes
            .starts_with("test ")
    );
    a.page.close();
    assert_eq!(WINDOWS.with_borrow(|v| v.len()), 1);
    b.dirty.set(false);
    b.page.close();
    assert_eq!(pending(), vec![recovery(b)]);
}
#[test]
#[ignore = "Set SLIDES_PHOTO and run in a separate optimized test process"]
fn hundred_slides() {
    use std::time::Instant;
    let img = fs::read(std::env::var_os("SLIDES_PHOTO").unwrap()).unwrap();
    let path = std::env::temp_dir().join(format!("{}.mslide", glib::uuid_string_random()));
    let mut d = Deck::default();
    d.slides.clear();
    let data = Arc::new(glib::base64_encode(&img).to_string());
    for i in 0..100 {
        let mut s = d.layout(1);
        if i % 10 == 0 {
            s.objects.push(Obj {
                data: data.clone(),
                ..Obj::new("image", 50., 150., 1000., 450.)
            })
        }
        d.slides.push(s)
    }
    model::atomic(&path, &files::native(&d).unwrap()).unwrap();
    drop(d);
    let start = Instant::now();
    let mut d = office::read(&path).unwrap();
    let open = start.elapsed();
    let start = Instant::now();
    let mut undo = Vec::new();
    for i in 0..100 {
        undo.push(d.clone());
        if undo.len() > 80 {
            undo.remove(0);
        }
        d.slides[i].notes = format!("Edit {i}")
    }
    let edit = start.elapsed();
    let start = Instant::now();
    model::atomic(&path, &files::native(&d).unwrap()).unwrap();
    let save = start.elapsed();
    assert_eq!(office::read(&path).unwrap().slides[99].notes, "Edit 99");
    let status = fs::read_to_string("/proc/self/status").unwrap();
    eprintln!(
        "bytes={} open={open:?} edits={edit:?} save={save:?} {}",
        path.metadata().unwrap().len(),
        status.lines().find(|s| s.starts_with("VmHWM")).unwrap()
    );
    fs::remove_file(path).unwrap();
}
