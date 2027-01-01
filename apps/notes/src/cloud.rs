use super::*;
use blocks::Block;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
type Res<T> = Result<T, String>;
#[derive(Default, Serialize, Deserialize)]
struct Binding {
    uri: String,
    base: String,
    #[serde(default)]
    automatic: bool,
    #[serde(default)]
    helion: bool,
}
impl Binding {
    fn prefix(&self) -> &'static str {
        if self.helion || self.uri.is_empty() {
            "Helion"
        } else {
            "Meridian"
        }
    }
}
pub fn prefix(path: &std::path::Path) -> &'static str {
    read(path).prefix()
}
fn write_binding(path: &std::path::Path, binding: &Binding) -> Res<()> {
    let conf = serde_json::to_vec(binding).map_err(|e| e.to_string())?;
    gio::File::for_path(path)
        .replace_contents(
            &conf,
            None,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[derive(Default)]
pub struct State {
    button: glib::WeakRef<Button>,
    busy: Cell<bool>,
    edits: RefCell<HashMap<usize, i64>>,
    polled: RefCell<HashMap<usize, i64>>,
    reports: RefCell<HashMap<usize, Result<String, String>>>,
    waiting: RefCell<std::collections::HashSet<usize>>,
}
impl State {
    pub fn busy(&self) -> bool {
        self.busy.get()
    }
    pub fn removed(&self, u: &Ui) {
        self.edits.borrow_mut().clear();
        self.polled.borrow_mut().clear();
        self.waiting.borrow_mut().clear();
        self.reports.borrow_mut().clear();
        if let Some(button) = self.button.upgrade() {
            feedback(u, &button)
        }
    }
    pub fn saved(&self, id: usize) {
        self.edits.borrow_mut().insert(id, glib::monotonic_time());
    }
    fn due(&self, id: usize, now: i64, home: bool) -> bool {
        let last = self.polled.borrow().get(&id).copied();
        let changed = self.edits.borrow().get(&id).copied();
        last.is_none_or(|t| now - t >= 60_000_000)
            || changed.is_some_and(|c| now - c >= 4_000_000 && last.is_none_or(|t| c > t))
            || (home && self.waiting.borrow().contains(&id))
    }
    fn report(&self, id: usize, result: Res<String>) {
        let time = glib::DateTime::now_local()
            .unwrap()
            .format("%H:%M")
            .unwrap();
        self.reports
            .borrow_mut()
            .insert(id, result.map(|s| format!("{s} · {time}")));
    }
}
fn ready(u: &Ui) -> bool {
    let Some(win) = u.space.root().and_downcast::<ApplicationWindow>() else {
        return false;
    };
    win.is_visible()
        && !gtk::Window::list_toplevels().iter().any(|w| {
            w.downcast_ref::<gtk::Window>()
                .is_some_and(|w| w.is_visible() && w.is_modal())
        })
}
pub fn watch(u: &Rc<Ui>, button: &Button) {
    if cfg!(debug_assertions)
        && std::env::var_os("HELION_PREVIEW").is_some()
        && std::env::var_os("HELION_TEST_SYNC").is_none()
    {
        return;
    }
    let weak = Rc::downgrade(u);
    u.cloud.button.set(Some(button));
    let btn = button.downgrade();
    glib::timeout_add_local(Duration::from_secs(2), move || {
        let (Some(u), Some(button)) = (weak.upgrade(), btn.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        if u.cloud.busy.get() || u.dirty.get() || !ready(&u) {
            return glib::ControlFlow::Continue;
        }
        let now = glib::monotonic_time();
        let count = u.lib.borrow().spaces.len();
        for id in 0..count {
            if !u.cloud.due(id, now, u.home.is_visible()) {
                continue;
            }
            u.cloud.polled.borrow_mut().insert(id, now);
            let binding = read(&u.lib.borrow().binding(&u.file, id));
            if !binding.automatic || binding.uri.is_empty() || binding.base.is_empty() {
                continue;
            }
            let app = u.clone();
            let button = button.clone();
            app.cloud.waiting.borrow_mut().remove(&id);
            app.cloud.busy.set(true);
            button.set_tooltip_text(Some(tr("Sincronizando…")));
            glib::spawn_future_local(async move {
                let res = sync(&app, None, id, &binding.uri, false, true).await;
                app.cloud.busy.set(false);
                app.cloud.report(id, res);
                feedback(&app, &button);
            });
            break;
        }
        glib::ControlFlow::Continue
    });
}
fn feedback(u: &Ui, btn: &Button) {
    let reports = u.cloud.reports.borrow();
    let lib = u.lib.borrow();
    let mut list = vec![];
    for (id, name) in lib.spaces.iter().enumerate() {
        if let Some(result) = reports.get(&id) {
            let msg = match result {
                Ok(s) | Err(s) => s,
            };
            list.push(format!("{name} · {msg}"))
        }
    }
    btn.set_tooltip_text(Some(&list.join("\n")));
    let icon = if reports.values().any(Result::is_err) {
        "dialog-warning-symbolic"
    } else if !u.cloud.waiting.borrow().is_empty() {
        "folder-download-symbolic"
    } else {
        "folder-remote-symbolic"
    };
    if let Some(image) = btn
        .child()
        .and_then(|row| row.first_child())
        .and_downcast::<gtk::Image>()
    {
        image.set_icon_name(Some(icon))
    }
}

use helion_core::cloud::{Plan, folder, hash, plan};
pub(crate) fn remap(p: &mut Page, ids: &HashMap<usize, usize>, space: usize) {
    p.parent = p.parent.and_then(|i| ids.get(&i).copied());
    p.space = space;
    p.image = None;
    p.styles.retain_mut(|(tag, _, _)| {
        let Some(id) = navigation::target(tag) else {
            return true;
        };
        let Some(next) = ids.get(&id) else {
            return false;
        };
        *tag = format!("page:{next}");
        true
    });
    for (_, b) in &mut p.blocks {
        if let Block::Link(i, title) = b {
            if let Some(j) = ids.get(i) {
                *i = *j
            } else {
                *i = usize::MAX;
                *title = tr("Página no disponible").into()
            }
        }
    }
}
fn snapshot(l: &Library) -> Res<Vec<u8>> {
    let indexes: Vec<_> = l
        .pages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.space == l.active)
        .map(|(i, _)| i)
        .collect();
    let ids = indexes.iter().enumerate().map(|(a, &b)| (b, a)).collect();
    let pages = indexes
        .iter()
        .map(|&i| {
            let mut p = l.pages[i].clone();
            p.local_id.clear();
            remap(&mut p, &ids, 0);
            p
        })
        .collect();
    let copy = Library {
        settings: vec![],
        next_binding: 0,
        active: 0,
        current: 0,
        pages,
        spaces: vec![l.remote(l.active).to_owned()],
        shared: vec![],
        palettes: vec![],
        appearance: 0,
        compact: false,
    };
    serde_json::to_vec(&copy).map_err(|e| e.to_string())
}
fn merge(local: &Library, data: &[u8], fork: bool) -> Res<Library> {
    let remote = Library::parse(data).map_err(|_| tr("Archivo de Helion inválido o vacío"))?;
    if remote.spaces != [local.remote(local.active).to_owned()] {
        return Err(tr("El archivo corresponde a otro espacio.").into());
    }
    let mut out = local.clone();
    if fork {
        let name = format!(
            "{} · copia {}",
            local.spaces[local.active],
            glib::DateTime::now_local()
                .unwrap()
                .format("%d-%m %H.%M.%S")
                .unwrap()
        );
        out.active = out.spaces.len();
        out.add_space(name);
    }
    let target = out.active;
    let mut index = HashMap::new();
    out.pages.retain(|p| p.space != target);
    for (i, (old, _)) in local
        .pages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.space != target)
        .enumerate()
    {
        index.insert(old, i);
    }
    for p in &mut out.pages {
        let img = p.image.clone();
        remap(p, &index, p.space);
        p.image = img;
    }
    let start = out.pages.len();
    let ids = (0..remote.pages.len()).map(|i| (i, i + start)).collect();
    let originals: Vec<_> = local.pages.iter().filter(|p| p.space == target).collect();
    for (i, mut p) in remote.pages.into_iter().enumerate() {
        let invalid = p.blocks.iter().any(|(_, b)| match b {
            Block::Collection(c) => c.mode > 2 || c.records.iter().any(|r| r.status > 2),
            _ => false,
        });
        if p.image.is_some() || invalid {
            return Err(tr("Datos externos incompatibles").into());
        }
        p.local_id = originals
            .get(i)
            .filter(|old| old.title == p.title || (!old.text.is_empty() && old.text == p.text))
            .map(|old| old.local_id.clone())
            .unwrap_or_default();
        remap(&mut p, &ids, target);
        if let Some(old) = originals.get(i).filter(|old| old.title == p.title) {
            p.image = old.image.clone();
        }
        out.pages.push(p)
    }
    out.current = start;
    Ok(out)
}
enum Incoming {
    Pull(Vec<u8>),
    Conflict {
        remote: Vec<u8>,
        tag: Option<glib::GString>,
    },
}
fn comparison(local: &Library, remote: &Library) -> String {
    let summary = |a: &Library, b: &Library| {
        let changed = a
            .pages
            .iter()
            .enumerate()
            .filter(|(i, p)| b.pages.get(*i) != Some(*p))
            .map(|(_, p)| {
                format!(
                    "{}{}",
                    if p.trash {
                        format!("{} · ", tr("Papelera"))
                    } else {
                        String::new()
                    },
                    p.name().chars().take(37).collect::<String>()
                )
            })
            .collect::<Vec<_>>();
        let mut names = changed
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ");
        if changed.len() > 4 {
            names += &format!(" · +{}", changed.len() - 4);
        }
        format!(
            "{} {} · {} {}\n{}",
            a.pages.len(),
            tr("páginas"),
            tr("Diferencias"),
            changed.len(),
            names
        )
    };
    format!(
        "{} · {}\n\nNextcloud · {}\n\n{}",
        tr("Este equipo"),
        summary(local, remote),
        summary(remote, local),
        tr(
            "Elige qué versión sincronizar para todo el espacio. La otra quedará en un espacio local independiente."
        )
    )
}
async fn resolve(win: &gtk::Window, local: &Library, remote: &[u8]) -> Res<bool> {
    let here = Library::parse(&snapshot(local)?).map_err(|e| e.to_string())?;
    let there = Library::parse(remote).map_err(|_| tr("Archivo remoto no válido."))?;
    if here.spaces != there.spaces {
        return Err(tr("El archivo corresponde a otro espacio.").into());
    }
    let dialog = gtk::AlertDialog::builder()
        .message(format!(
            "{} · «{}»",
            tr("Cambios simultáneos"),
            here.spaces[0]
        ))
        .detail(comparison(&here, &there))
        .buttons([tr("Cancelar"), tr("Usar este equipo"), tr("Usar Nextcloud")])
        .cancel_button(0)
        .default_button(0)
        .modal(true)
        .build();
    match dialog.choose_future(Some(win)).await {
        Ok(1) => Ok(true),
        Ok(2) => Ok(false),
        _ => Err(tr("Conflicto pendiente. No se sustituyó ninguna versión.").into()),
    }
}
fn conflict_copy(local: &Library, remote: &[u8], keep_local: bool) -> Res<Library> {
    if keep_local {
        return merge(local, remote, true);
    }
    let mut next = merge(local, remote, false)?;
    let original = local.active;
    let local_data = snapshot(local)?;
    let originals = local.pages.iter().filter(|p| p.space == original);
    next = merge(&next, &local_data, true)?;
    for (p, old) in next
        .pages
        .iter_mut()
        .filter(|p| p.space == next.active)
        .zip(originals)
    {
        p.image = old.image.clone();
    }
    Ok(next)
}
async fn exchange(
    file: &gio::File,
    local: Vec<u8>,
    base: &str,
    empty: bool,
    fork: bool,
) -> Res<(Option<Incoming>, String, String)> {
    let a = hash(&local);
    let (data, tag) = match file.load_contents_future().await {
        Ok(v) => v,
        Err(e) if e.matches(gio::IOErrorEnum::NotFound) => {
            if fork || empty || !base.is_empty() {
                return Err(tr("No se encontró el archivo remoto. Comprueba la carpeta y el nombre del espacio.").into());
            }
            let f = file
                .create_future(gio::FileCreateFlags::PRIVATE, glib::Priority::DEFAULT)
                .await
                .map_err(|e| e.to_string())?;
            let (_, _, error) = f
                .write_all_future(local, glib::Priority::DEFAULT)
                .await
                .map_err(|(_, e)| e.to_string())?;
            f.close_future(glib::Priority::DEFAULT)
                .await
                .map_err(|e| e.to_string())?;
            if let Some(e) = error {
                return Err(e.to_string());
            }
            return Ok((None, a, tr("Espacio subido").into()));
        }
        Err(e) => return Err(e.to_string()),
    };
    let b = hash(&data);
    let choice = if fork {
        Plan::Pull
    } else {
        plan(base, &a, &b, empty)
    };
    match choice {
        Plan::Same => Ok((None, a, tr("Todo al día").into())),
        Plan::Push => {
            let tag = tag.as_deref().ok_or(tr(
                "El servidor no permite comprobar cambios. No se sobrescribió el archivo.",
            ))?;
            file.replace_contents_future(local, Some(tag), false, gio::FileCreateFlags::PRIVATE)
                .await
                .map_err(|(_, e)| e.to_string())?;
            Ok((None, a, tr("Cambios subidos").into()))
        }
        Plan::Pull => Ok((
            Some(Incoming::Pull(data.to_vec())),
            b,
            tr("Cambios descargados").into(),
        )),
        Plan::Conflict => Ok((
            Some(Incoming::Conflict {
                remote: data.to_vec(),
                tag,
            }),
            b,
            tr("Conflicto resuelto · copia local conservada").into(),
        )),
    }
}
async fn sync(
    u: &Rc<Ui>,
    win: Option<&gtk::Window>,
    id: usize,
    uri: &str,
    fork: bool,
    automatic: bool,
) -> Res<String> {
    if !u.save() {
        return Err(tr("No se pudo guardar la biblioteca.").into());
    }
    let dir = folder(uri)?;
    let mut l = u.lib.borrow().clone();
    let original = l.active;
    l.active = id;
    let empty = !l.pages.iter().any(|p| p.space == id);
    let local = snapshot(&l)?;
    let path = u.lib.borrow().binding(&u.file, id);
    let old = read(&path);
    let name = format!(
        "{}-{}.json",
        old.prefix(),
        glib::Uri::escape_string(l.remote(id), None, true)
    );
    let file = dir.child(name);

    let base = if old.uri == uri { &old.base } else { "" };
    if empty && !base.is_empty() && !fork {
        return Err(tr(
            "El espacio local está vacío. Usa Descargar copia para recuperar las notas remotas.",
        )
        .into());
    }
    helion_core::cloud::mount(&dir, win).await?;
    let (data, mut base, msg) = exchange(&file, local, base, empty, fork).await?;
    u.cloud.waiting.borrow_mut().remove(&id);
    if let Some(incoming) = data {
        if matches!(incoming, Incoming::Conflict { .. }) && win.is_none() {
            return Err(tr(
                "Cambios simultáneos. Pulsa Sincronizar ahora para elegir una versión.",
            )
            .into());
        }
        if win.is_none() && (!u.home.is_visible() || !ready(u)) {
            u.cloud.waiting.borrow_mut().insert(id);
            return Ok(tr("Descarga pendiente · vuelve a Documentos").into());
        }
        let mut upload = None;
        let mut next = match incoming {
            Incoming::Pull(data) => merge(&l, &data, fork)?,
            Incoming::Conflict { remote, tag } => {
                let win = win.ok_or(tr("Conflicto pendiente"))?;
                let keep = resolve(win, &l, &remote).await?;
                let next = conflict_copy(&l, &remote, keep)?;
                if keep {
                    let etag = tag.ok_or(tr(
                        "El servidor no permite comprobar cambios. No se sobrescribió el archivo.",
                    ))?;
                    upload = Some((etag, remote, snapshot(&l)?));
                } else {
                    let (latest, _) = file
                        .load_contents_future()
                        .await
                        .map_err(|e| e.to_string())?;
                    if hash(&latest) != base {
                        return Err(
                            tr("Nextcloud cambió mientras elegías. Vuelve a sincronizar.").into(),
                        );
                    }
                }
                next
            }
        };
        l.active = original;
        if !fork {
            next.active = original;
            if let Some(index) = next
                .pages
                .iter()
                .position(|p| p.local_id == l.pages[l.current].local_id)
                .or_else(|| next.pages.iter().position(|p| p.space == original))
            {
                next.current = index;
            }
        }
        if win.is_some_and(|w| !w.is_visible())
            || u.dirty.get()
            || serde_json::to_vec(&*u.lib.borrow()).ok() != serde_json::to_vec(&l).ok()
        {
            return Err(tr("La biblioteca cambió. Vuelve a sincronizar.").into());
        }
        l.save(
            &u.file
                .with_file_name(format!("antes-nextcloud-{}.json", glib::real_time())),
        )
        .map_err(|e| e.to_string())?;
        if let Some((tag, remote, local)) = upload {
            model::atomic(
                &u.file
                    .with_file_name(format!("remota-nextcloud-{}.json", glib::real_time())),
                &remote,
            )
            .map_err(|e| e.to_string())?;
            base = hash(&local);
            file.replace_contents_future(local, Some(&tag), false, gio::FileCreateFlags::PRIVATE)
                .await
                .map_err(|(_, e)| e.to_string())?;
        } else if !fork {
            let from = l.pages.iter().filter(|p| p.space == id);
            let to = next.pages.iter().filter(|p| p.space == id);
            for (p, q) in from.zip(to) {
                if p.modified != q.modified
                    || p.title != q.title
                    || p.text != q.text
                    || p.blocks != q.blocks
                    || p.styles != q.styles
                {
                    versions::record(&l, &u.file, p, tr("Antes de Nextcloud"))
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        versions::identify(&mut next);
        u.versions.reset();
        next.save(&u.file).map_err(|e| e.to_string())?;
        u.tabs.clear(u);
        u.lib.replace(next);
        if win.is_some() {
            u.mode.set(0);
            u.query.set_text("");
        }
        u.spaces();
        u.browse();
    }
    if !fork && (old.uri != uri || old.base != base || old.automatic != automatic) {
        write_binding(
            &path,
            &Binding {
                uri: uri.into(),
                base,
                automatic,
                helion: old.prefix() == "Helion",
            },
        )?;
    }
    Ok(msg)
}
fn read(path: &std::path::Path) -> Binding {
    std::fs::read(path)
        .ok()
        .and_then(|s| serde_json::from_slice(&s).ok())
        .unwrap_or_default()
}
pub fn dialog(u: &Rc<Ui>) {
    let Some(parent) = u.space.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    let win = gtk::Window::builder()
        .title("Nextcloud")
        .modal(true)
        .transient_for(&parent)
        .default_width(490)
        .build();
    let row = Row::new(Vertical, 12);
    row.add_css_class("connections");
    win.set_child(Some(&row));
    let id = u.lib.borrow().active;
    row.append(&label(&u.lib.borrow().spaces[id], "brand"));
    row.append(&label(
        &format!(
            "{}-{}.json",
            prefix(&u.lib.borrow().binding(&u.file, id)),
            glib::Uri::escape_string(u.lib.borrow().remote(id), None, true)
        ),
        "subdued",
    ));
    let info = label(
        tr(
            "Este espacio incluye la papelera. Elige una carpeta sincronizada o pega la dirección WebDAV de Nextcloud.",
        ),
        "subdued",
    );
    info.set_wrap(true);
    info.set_max_width_chars(50);
    row.append(&info);
    let path = u.lib.borrow().binding(&u.file, id);
    let entry = Entry::builder()
        .placeholder_text("https://…/remote.php/dav/files/usuario/")
        .text({
            let uri = read(&path).uri;
            if uri.is_empty() {
                helion_core::cloud::preferred()
            } else {
                uri
            }
        })
        .build();
    row.append(&entry);
    let choose = Button::with_label(tr("Elegir carpeta sincronizada…"));
    row.append(&choose);
    let w = win.downgrade();
    let e = entry.clone();
    choose.connect_clicked(move |_| {
        if let Some(w) = w.upgrade() {
            let e = e.clone();
            gtk::FileDialog::new().select_folder(Some(&w), gio::Cancellable::NONE, move |r| {
                if let Ok(f) = r {
                    e.set_text(
                        &f.path()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|| f.uri().into()),
                    )
                }
            })
        }
    });
    let state = label(
        tr("La primera sincronización crea un archivo por espacio."),
        "subdued",
    );
    state.set_wrap(true);
    state.set_max_width_chars(50);
    if let Some(Ok(s) | Err(s)) = u.cloud.reports.borrow().get(&id) {
        state.set_text(s)
    }
    let auto = gtk::CheckButton::with_label(tr("Sincronización automática"));
    let existing = read(&path);
    auto.set_active(existing.uri.is_empty() || existing.automatic);
    row.append(&auto);
    let desc = label(
        tr(
            "Sube los cambios tras una pausa y revisa el servidor cada minuto mientras Helion esté abierto. Las descargas se aplican al volver a la biblioteca.",
        ),
        "subdued",
    );
    desc.set_wrap(true);
    desc.set_max_width_chars(50);
    row.append(&desc);
    row.append(&state);
    let weak = Rc::downgrade(u);
    let status = state.clone();
    auto.connect_toggled(move |check| {
        let Some(app) = weak.upgrade() else { return };
        let mut saved = read(&path);
        if saved.uri.is_empty() {
            status.set_text(tr("Pulsa Sincronizar ahora para conectar el espacio."));
            return;
        }
        if saved.automatic == check.is_active() {
            return;
        }
        if app.cloud.busy.get() {
            check.set_active(saved.automatic);
            status.set_text(tr("Espera a que termine la sincronización."));
            return;
        }
        saved.automatic = check.is_active();
        if let Err(e) = write_binding(&path, &saved) {
            check.set_active(!saved.automatic);
            status.set_text(tr(&e));
            return;
        }
        app.cloud.polled.borrow_mut().remove(&id);
        app.cloud.waiting.borrow_mut().remove(&id);
        status.set_text(if saved.automatic {
            tr("Sincronización automática activada.")
        } else {
            tr("Sincronización automática en pausa.")
        });
    });
    let line = Row::new(Horizontal, 8);
    line.set_homogeneous(true);
    row.append(&line);
    for (name, fork) in [
        (tr("Descargar copia"), true),
        (tr("Sincronizar ahora"), false),
    ] {
        let b = Button::with_label(name);
        if !fork {
            b.add_css_class("suggested-action")
        }
        line.append(&b);
        let w = win.downgrade();
        let state = state.clone();
        let e = entry.clone();
        let auto = auto.clone();
        bind(&b, u, move |u| {
            let Some(w) = w.upgrade() else { return };
            if u.cloud.busy.replace(true) {
                state.set_text(tr("Ya hay una sincronización en curso."));
                return;
            }
            let automatic = auto.is_active();
            let u = u.clone();
            let state = state.clone();
            let uri = e.text().trim().to_owned();
            w.set_sensitive(false);
            w.set_deletable(false);
            state.set_text(tr("Sincronizando…"));
            glib::spawn_future_local(async move {
                let res = sync(&u, Some(&w), id, &uri, fork, automatic).await;
                if res.is_ok() {
                    let _ = helion_core::cloud::prefer(&uri);
                }
                u.cloud.busy.set(false);
                u.cloud
                    .polled
                    .borrow_mut()
                    .insert(id, glib::monotonic_time());
                u.cloud.report(id, res.clone());
                if let Some(btn) = u.cloud.button.upgrade() {
                    feedback(&u, &btn)
                }
                w.set_sensitive(true);
                w.set_deletable(true);
                match res {
                    Ok(_) if fork => w.close(),
                    Ok(s) | Err(s) => state.set_text(&s),
                }
            });
        });
    }
    win.present();
}

#[cfg(debug_assertions)]
pub fn test_watch(u: Rc<Ui>, win: ApplicationWindow) {
    glib::spawn_future_local(async move {
        let dir = u.file.parent().unwrap().join("simulated-nextcloud");
        std::fs::create_dir_all(&dir).unwrap();
        let uri = dir.to_str().unwrap();
        let id = u.lib.borrow().active;
        let file = dir.join(format!(
            "Helion-{}.json",
            glib::Uri::escape_string(&u.lib.borrow().spaces[id], None, true)
        ));
        sync(&u, None, id, uri, false, true).await.unwrap();
        assert!(file.exists());
        u.open(0);
        u.title.set_text("Cambio local");
        assert!(u.save());
        u.cloud
            .polled
            .borrow_mut()
            .insert(id, glib::monotonic_time() - 1);
        u.cloud.saved(id);
        glib::timeout_future(Duration::from_secs(7)).await;
        let mut remote = Library::load(&file).unwrap();
        assert_eq!(remote.pages[0].title, "Cambio local");
        remote.pages[0].title = "Cambio remoto".into();
        remote.save(&file).unwrap();
        u.cloud.polled.borrow_mut().remove(&id);
        glib::timeout_future(Duration::from_secs(3)).await;
        assert!(u.cloud.waiting.borrow().contains(&id));
        assert_eq!(u.title.text().as_str(), "Cambio local");
        u.browse();
        glib::timeout_future(Duration::from_secs(3)).await;
        assert!(
            u.lib
                .borrow()
                .pages
                .iter()
                .any(|p| p.title == "Cambio remoto")
        );
        assert_eq!(
            snapshot(&u.lib.borrow()).unwrap(),
            std::fs::read(file).unwrap()
        );
        println!("SYNC_OK");
        win.close();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Library {
        Library::parse(include_bytes!("../engines/samples.json")).unwrap()
    }
    #[test]
    fn isolation() {
        let mut l = sample();
        l.pages[0].image = Some("/tmp/external.jpg".into());
        l.spaces.push("Otro".into());
        l.shared.push(0);
        l.pages[0].styles.push(("page:1".into(), 0, 1));
        l.pages.push(Page {
            space: 1,
            title: "Privada".into(),
            ..Default::default()
        });
        let data = snapshot(&l).unwrap();
        let one = Library::parse(&data).unwrap();
        assert_eq!(one.pages.len(), 4);
        assert!(one.shared.is_empty());
        assert!(one.pages[0].image.is_none());
        let copy = merge(&l, &data, false).unwrap();
        assert_eq!(copy.pages[0].title, "Privada");
        assert_eq!(copy.pages[2].parent, Some(1));
        assert!(
            copy.pages[1]
                .styles
                .iter()
                .any(|(tag, _, _)| tag == "page:2")
        );
        assert!(copy.pages[1].image.is_some());
        assert!(matches!(copy.pages[1].blocks[0].1, Block::Link(2, _)));
        assert_eq!(data, snapshot(&copy).unwrap());
        let fork = merge(&l, &data, true).unwrap();
        assert_eq!(fork.pages.len(), 9);
        assert!(!fork.shared.contains(&fork.active));
        assert_eq!(fork.pages[6].parent, Some(5));
        assert!(merge(&l, b"{}", false).is_err());
    }
    #[test]
    fn timers() {
        let s = State::default();
        assert!(s.due(0, 0, false));
        s.polled.borrow_mut().insert(0, 1);
        assert!(!s.due(0, 60_000_000, false));
        assert!(s.due(0, 60_000_001, false));
        s.edits.borrow_mut().insert(0, 2_000_000);
        assert!(!s.due(0, 5_999_999, true));
        assert!(s.due(0, 6_000_000, true));
        s.polled.borrow_mut().insert(0, 6_000_000);
        s.waiting.borrow_mut().insert(0);
        assert!(!s.due(0, 7_000_000, false));
        assert!(s.due(0, 7_000_000, true));
        let old: Binding =
            serde_json::from_str(r#"{"uri":"https://example.org","base":"a"}"#).unwrap();
        assert!(!old.automatic);
    }
    #[test]
    fn conflict_keeps_both_branches() {
        let mut lib = sample();
        versions::identify(&mut lib);
        let mut other = lib.clone();
        other.pages[0].title = "Desde el servidor".into();
        let data = snapshot(&other).unwrap();
        assert!(!String::from_utf8_lossy(&data).contains("local_id"));
        for keep_local in [true, false] {
            let mut result = conflict_copy(&lib, &data, keep_local).unwrap();
            versions::identify(&mut result);
            let n = lib.pages.len();
            assert_eq!(result.pages.len(), n * 2);
            assert_eq!(result.pages[0].title == lib.pages[0].title, keep_local);
            assert_eq!(result.pages[n].title == lib.pages[0].title, !keep_local);
            assert_eq!(result.pages[n + 1].parent, Some(n));
            assert_ne!(result.pages[n].local_id, result.pages[0].local_id);
            assert!(Library::parse(&serde_json::to_vec(&result).unwrap()).is_ok());
        }
    }
    #[test]
    fn versions() {
        assert_eq!(plan("a", "a", "b", false), Plan::Pull);
        assert_eq!(plan("a", "b", "a", false), Plan::Push);
        assert_eq!(plan("a", "b", "c", false), Plan::Conflict);
        assert_eq!(plan("", "a", "b", false), Plan::Conflict);
        assert_eq!(plan("", "a", "b", true), Plan::Pull);
        assert_eq!(plan("", "b", "b", false), Plan::Same);
        assert!(folder("https://user:pass@example.org").is_err());
        assert!(
            folder("https://example.org/remote.php/dav/files/jane")
                .unwrap()
                .has_uri_scheme("davs")
        );
    }
    #[test]
    fn folder_roundtrip() {
        let path = std::env::temp_dir().join(format!("helion-{}.json", glib::uuid_string_random()));
        let file = gio::File::for_path(&path);
        glib::MainContext::new().block_on(async {
            let mut l = sample();
            let original = snapshot(&l).unwrap();
            let (_, base, _) = exchange(&file, original.clone(), "", false, false)
                .await
                .unwrap();
            let remote_name = l.spaces[0].clone();
            l.edit_space(0, "Renombrado", 2, true).unwrap();
            assert_eq!(snapshot(&l).unwrap(), original);
            assert_eq!(l.remote(0), remote_name);
            let imported = merge(&l, &original, false).unwrap();
            assert_eq!(imported.spaces[0], "Renombrado");
            assert_eq!(imported.space_icon(0), l.space_icon(0));
            l.pages[0].title = "Nuevo".into();
            let data = snapshot(&l).unwrap();
            let (_, next, _) = exchange(&file, data.clone(), &base, false, false)
                .await
                .unwrap();
            let (remote, _, _) = exchange(&file, original, &base, false, false)
                .await
                .unwrap();
            assert!(matches!(remote,Some(Incoming::Pull(d)) if d==data));
            assert!(matches!(
                exchange(&file, vec![0], &base, false, false)
                    .await
                    .unwrap()
                    .0,
                Some(Incoming::Conflict { .. })
            ));
            assert_eq!(hash(&std::fs::read(&path).unwrap()), next);
        });
        std::fs::remove_file(path).unwrap()
    }
}
