use super::*;
use std::collections::HashMap;
pub const LIMIT: u64 = 256_000_000;
struct Clip {
    stream: gtk::MediaFile,
    temporary: Option<gio::File>,
}
impl Drop for Clip {
    fn drop(&mut self) {
        self.stream.pause();
        self.stream.clear();
        if let Some(f) = &self.temporary {
            let _ = f.delete(gio::Cancellable::NONE);
        }
    }
}
impl Clip {
    fn open(o: &Obj) -> Res<Self> {
        let stream = gtk::MediaFile::new();
        let mut clip = Self {
            stream,
            temporary: None,
        };
        if o.embedded {
            if o.payload.is_empty() {
                return Err(tr("No se pudo abrir").into());
            }
            let (f, io) = gio::File::new_tmp(Some("helion-XXXXXX")).map_err(files::msg)?;
            clip.temporary = Some(f.clone());
            let (_, err) = io
                .output_stream()
                .write_all(o.payload.as_slice(), gio::Cancellable::NONE)
                .map_err(files::msg)?;
            if let Some(e) = err {
                return Err(files::msg(e));
            }
            io.close(gio::Cancellable::NONE).map_err(files::msg)?;
            clip.stream.set_file(Some(&f))
        } else {
            if !Path::new(&o.text).is_file() {
                return Err(tr("Enlace roto").into());
            }
            clip.stream.set_filename(Some(&o.text))
        }
        Ok(clip)
    }
}
#[derive(Default)]
pub struct Players(RefCell<HashMap<usize, Result<Clip, String>>>);
impl Players {
    pub fn control(&self, key: gdk::Key) {
        use gdk::Key as K;
        for clip in self.0.borrow().values().flatten() {
            let s = &clip.stream;
            match key {
                K::q => {
                    s.pause();
                    if s.is_seekable() {
                        s.seek(0)
                    }
                }
                K::u => s.set_muted(!s.is_muted()),
                K::Up | K::Down => {
                    s.set_volume((s.volume() + if key == K::Up { 0.1 } else { -0.1 }).clamp(0., 1.))
                }
                K::Left | K::Right | K::Page_Up | K::Page_Down if s.is_seekable() => {
                    let delta = if matches!(key, K::Left | K::Right) {
                        s.pause();
                        250_000
                    } else {
                        3_000_000
                    };
                    let dir = if matches!(key, K::Left | K::Page_Up) {
                        -1
                    } else {
                        1
                    };
                    s.seek((s.timestamp() + dir * delta).clamp(0, s.duration().max(0)))
                }
                _ => {}
            }
        }
    }
    pub fn stop(&self) {
        self.0.borrow_mut().clear()
    }
    pub fn toggle(&self, j: usize, o: &Obj, areas: &[&DrawingArea]) {
        let mut items = self.0.borrow_mut();
        let entry = items.entry(j).or_insert_with(|| {
            let clip = Clip::open(o)?;
            for area in areas {
                let a = area.downgrade();
                clip.stream.connect_invalidate_contents(move |_| {
                    if let Some(a) = a.upgrade() {
                        a.queue_draw()
                    }
                });
                let a = area.downgrade();
                clip.stream.connect_timestamp_notify(move |_| {
                    if let Some(a) = a.upgrade() {
                        a.queue_draw()
                    }
                });
                let a = area.downgrade();
                clip.stream.connect_error_notify(move |_| {
                    if let Some(a) = a.upgrade() {
                        a.queue_draw()
                    }
                });
            }
            Ok(clip)
        });
        if let Ok(clip) = entry {
            let s = &clip.stream;
            if s.is_playing() {
                s.pause()
            } else {
                if s.is_ended() {
                    s.seek(0)
                }
                s.play()
            }
        }
        for a in areas {
            a.queue_draw()
        }
    }
    pub fn sync(&self, s: &Slide, frame: &[animation::Pose], areas: &[&DrawingArea]) {
        for (j, o) in s
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.kind == "media")
        {
            if o.hidden || frame[j].alpha <= 0. {
                self.0.borrow_mut().remove(&j);
            } else if o.autoplay && !self.0.borrow().contains_key(&j) {
                self.toggle(j, o, areas)
            }
        }
    }
    pub fn paint(&self, c: &cairo::Context, j: usize, o: &Obj) -> Option<String> {
        let items = self.0.borrow();
        let player = items.get(&j)?;
        let clip = match player {
            Ok(clip) => clip,
            Err(e) => return Some(e.clone()),
        };
        let s = &clip.stream;
        if let Some(e) = s.error() {
            return Some(e.message().into());
        }
        if s.has_video() && s.intrinsic_width() > 0 && s.intrinsic_height() > 0 {
            let (w, h) = (s.intrinsic_width() as f64, s.intrinsic_height() as f64);
            let scale = (o.w / w).min(o.h / h);
            let snap = gtk::Snapshot::new();
            s.snapshot(&snap, w * scale, h * scale);
            if let Some(node) = snap.to_node() {
                c.save().unwrap();
                c.set_source_rgb(0., 0., 0.);
                let _ = c.paint();
                c.translate((o.w - w * scale) / 2., (o.h - h * scale) / 2.);
                node.draw(c);
                c.restore().unwrap()
            }
        }
        let ratio = (s.timestamp() as f64 / s.duration().max(1) as f64).clamp(0., 1.);
        c.set_source_rgba(1., 1., 1., 0.9);
        c.rectangle(0., o.h - 5., o.w * ratio, 5.);
        let _ = c.fill();
        Some(if s.has_video() && s.is_playing() {
            String::new()
        } else {
            format!("{}   {}", if s.is_playing() { "Ⅱ" } else { "▶" }, name(o))
        })
    }
}
fn name(o: &Obj) -> String {
    Path::new(&o.text)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into()
}
pub fn caption(o: &Obj) -> String {
    format!(
        "{}   {}",
        if !o.embedded && !Path::new(&o.text).is_file() {
            tr("Enlace roto")
        } else {
            "▶"
        },
        name(o)
    )
}
fn source(o: &mut Obj, path: &Path, include: bool) -> Res<()> {
    let meta = path.metadata().map_err(files::msg)?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(tr("No se pudo abrir").into());
    }
    if include && meta.len() > LIMIT {
        return Err(tr("Máximo 256 MB por archivo incluido").into());
    }
    o.payload = if include {
        Arc::new(fs::read(path).map_err(files::msg)?)
    } else {
        Arc::default()
    };
    o.embedded = include;
    o.text = if include {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into()
    } else {
        path.to_string_lossy().into()
    };
    Ok(())
}
pub fn options(u: &Rc<Ui>, j: Option<usize>, o: Obj) {
    let (w, col) = tools::dialog(u, "Audio y vídeo");
    let path = Rc::new(RefCell::new(if o.embedded {
        None
    } else {
        Some(PathBuf::from(&o.text))
    }));
    let title = label(&o.text, "heading");
    title.set_wrap(true);
    title.set_wrap_mode(gtk::pango::WrapMode::Char);
    col.append(&title);
    let error = label("", "error");
    error.set_wrap(true);
    if !o.embedded && !Path::new(&o.text).is_file() {
        error.set_text(tr("Enlace roto"))
    }
    let include = gtk::CheckButton::with_label(tr("Incluir en la presentación"));
    include.set_active(o.embedded || j.is_none());
    let link = gtk::CheckButton::with_label(tr("Enlazar archivo"));
    link.set_group(Some(&include));
    link.set_active(!include.is_active());
    let auto = gtk::CheckButton::with_label(tr("Inicio automático"));
    auto.set_active(o.autoplay);
    {
        let path = path.clone();
        let w = w.downgrade();
        let error = error.clone();
        col.append(&btn(u, "Reemplazar archivo", move |_| {
            let (path, w, title, error) = (path.clone(), w.clone(), title.clone(), error.clone());
            glib::spawn_future_local(async move {
                if let Some(w) = w.upgrade()
                    && let Ok(f) = gtk::FileDialog::new().open_future(Some(&w)).await
                    && let Some(p) = f.path()
                {
                    title.set_text(&p.to_string_lossy());
                    path.replace(Some(p));
                    error.set_text("")
                }
            });
        }))
    }
    col.append(&include);
    col.append(&link);
    col.append(&auto);
    col.append(&error);
    let actions = Row::new(Horizontal, 6);
    for play in [true, false] {
        let (o, path, include, auto, error, w) = (
            o.clone(),
            path.clone(),
            include.clone(),
            auto.clone(),
            error.clone(),
            w.downgrade(),
        );
        let b = btn(u, if play { "Reproducir" } else { "Aplicar" }, move |u| {
            let mut obj = o.clone();
            obj.autoplay = auto.is_active();
            if let Some(path) = path.borrow().as_ref() {
                if let Err(e) = source(&mut obj, path, include.is_active()) {
                    error.set_text(tr(&e));
                    return;
                }
            } else if !include.is_active() {
                error.set_text(tr("Reemplazar archivo"));
                return;
            }
            if let Some(j) = j {
                u.change(|d, i| d.slides[i].objects[j] = obj.clone())
            } else {
                u.insert(obj.clone())
            }
            if let Some(w) = w.upgrade() {
                w.close()
            }
            if play && let Some(&id) = u.sel.borrow().last() {
                u.players.toggle(id, &obj, &[&u.canvas])
            }
        });
        b.set_hexpand(true);
        if !play {
            b.set_css_classes(&["suggested-action"])
        }
        actions.append(&b)
    }
    col.append(&actions);
    w.present()
}

#[test]
fn linked_repaired_and_embedded() {
    let (f, _) = gtk::gio::File::new_tmp(Some("helion-XXXXXX")).unwrap();
    let path = f.path().unwrap();
    let mut obj = Obj::default();
    fs::write(&path, b"sample").unwrap();
    source(&mut obj, &path, false).unwrap();
    assert!(obj.payload.is_empty());
    fs::remove_file(&path).unwrap();
    assert!(caption(&obj).starts_with(tr("Enlace roto")));
    let (next, _) = gtk::gio::File::new_tmp(Some("helion-XXXXXX")).unwrap();
    let path = next.path().unwrap();
    fs::write(&path, b"new").unwrap();
    source(&mut obj, &path, false).unwrap();
    assert!(caption(&obj).starts_with('▶'));
    source(&mut obj, &path, true).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(obj.payload.as_slice(), b"new");
    assert!(caption(&obj).starts_with('▶'));
}
