use super::*;
use files::msg;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
#[derive(Default)]
struct Progress {
    page: AtomicUsize,
    cancel: AtomicBool,
}
thread_local! {static JOB:RefCell<Option<Arc<Progress>>>=const{RefCell::new(None)};}
pub fn step(page: usize) -> Res<()> {
    JOB.with_borrow(|slot| {
        if let Some(p) = slot {
            if p.cancel.load(Relaxed) {
                return Err(tr("Cancelar").into());
            }
            p.page.store(page + 1, Relaxed);
        }
        Ok(())
    })
}
struct Task {
    d: Deck,
    path: PathBuf,
    format: usize,
    ext: &'static str,
    all: bool,
    index: usize,
}
impl Task {
    fn run(&self, progress: Arc<Progress>) -> Res<()> {
        let batch = self.all && (7..10).contains(&self.format);
        let dest = if batch {
            self.path.with_extension("")
        } else {
            self.path.clone()
        };
        let tmp = dest.with_extension(format!("{}.part", glib::uuid_string_random()));
        if batch {
            fs::create_dir(&tmp).map_err(msg)?
        }
        JOB.with(|slot| slot.replace(Some(progress.clone())));
        let result = std::panic::catch_unwind(|| {
            step(0)?;
            match self.format {
                0 | 1 => office::write(&self.d, &tmp, self.format == 1),
                13 => fs::write(&tmp, office::print_odp(&self.d)?).map_err(msg),
                12 => fs::write(&tmp, office::hybrid_profile(&self.d, false)?).map_err(msg),
                11 => fs::write(&tmp, crate::office::hybrid(&self.d)?).map_err(msg),
                10 => fs::write(&tmp, files::visual(&self.d)?).map_err(msg),
                2..=6 => files::pdf(&self.d, &tmp, [0, 1, 2, 4, 6][self.format - 2]),
                _ if batch => (0..self.d.slides.len()).try_for_each(|i| {
                    step(i)?;
                    files::image(
                        &self.d,
                        i,
                        &tmp.join(format!("{:03}.{}", i + 1, self.ext)),
                        self.ext,
                    )
                }),
                _ => files::image(&self.d, self.index, &tmp, self.ext),
            }?;
            if progress.cancel.load(Relaxed) {
                return Err(tr("Cancelar").into());
            }
            if batch && dest.exists() {
                return Err(tr("Ese nombre ya está en uso.").into());
            }
            if self.format >= 10 {
                helion_core::publish::staged_new(&tmp, &dest).map_err(msg)?;
                let _ = fs::remove_file(&tmp);
                Ok(())
            } else {
                fs::rename(&tmp, &dest).map_err(msg)
            }
        })
        .unwrap_or_else(|_| Err(tr("Archivo no válido").into()));
        JOB.with(|slot| slot.take());
        if result.is_err() {
            if batch {
                let _ = fs::remove_dir_all(tmp);
            } else {
                let _ = fs::remove_file(tmp);
            }
        }
        result
    }
}
pub fn start(u: &Rc<Ui>, d: Deck, path: PathBuf, format: usize, ext: &'static str, all: bool) {
    let total = if (7..10).contains(&format) && !all {
        1
    } else {
        d.slides.len()
    };
    let task = Task {
        d,
        path,
        format,
        ext,
        all,
        index: u.index.get(),
    };
    let p = Arc::new(Progress::default());
    let (win, col) = tools::dialog(u, "Exportar");
    col.append(&label(tr("Exportando…"), "title-2"));
    let bar = gtk::ProgressBar::builder().show_text(true).build();
    col.append(&bar);
    let weak = win.downgrade();
    let cancel = btn(u, "Cancelar", move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    col.append(&cancel);
    let job = p.clone();
    win.connect_close_request(move |_| {
        job.cancel.store(true, Relaxed);
        glib::Propagation::Stop
    });
    win.present();
    let job = p.clone();
    let timer = glib::timeout_add_local(Duration::from_millis(100), move || {
        let n = job.page.load(Relaxed).min(total);
        bar.set_fraction(n as f64 / total as f64);
        bar.set_text(Some(&format!("{n} / {total}")));
        if job.cancel.load(Relaxed) {
            cancel.set_sensitive(false);
            bar.set_text(Some(tr("Cancelando…")))
        }
        glib::ControlFlow::Continue
    });
    let u = u.clone();
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || task.run(p))
            .await
            .unwrap_or_else(|_| Err(tr("Archivo no válido").into()));
        timer.remove();
        win.destroy();
        match result {
            Ok(()) => u.status.set_text(tr("Exportado")),
            Err(e) if e == tr("Cancelar") => u.status.set_text(tr("Exportación cancelada")),
            Err(e) => u.error(&e),
        }
    });
}
#[test]
fn staged_exports() {
    let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    fs::create_dir(&dir).unwrap();
    let d = office::read(Path::new("assets/Datos.mslide")).unwrap();
    for (format, ext) in [
        (0, "pptx"),
        (1, "odp"),
        (2, "pdf"),
        (7, "png"),
        (8, "jpg"),
        (9, "svg"),
    ] {
        let path = dir.join(format!("a{format}.{ext}"));
        fs::write(&path, b"old").unwrap();
        let task = Task {
            d: d.clone(),
            path: path.clone(),
            format,
            ext,
            all: format >= 7,
            index: 0,
        };
        let p = Arc::new(Progress::default());
        p.cancel.store(true, Relaxed);
        assert!(task.run(p).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        task.run(Arc::default()).unwrap();
        if format >= 7 {
            assert_eq!(fs::read_dir(path.with_extension("")).unwrap().count(), 4)
        } else {
            assert!(path.metadata().unwrap().len() > 1000)
        }
    }
    fs::remove_dir_all(dir).unwrap()
}

#[test]
fn cancel_after_first_page() {
    let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    fs::create_dir(&dir).unwrap();
    let path = dir.join("existing.pdf");
    fs::write(&path, b"old").unwrap();
    let mut d = Deck::default();
    d.slides = vec![Slide::layout(1); 100];
    let task = Task {
        d,
        path: path.clone(),
        format: 2,
        ext: "pdf",
        all: false,
        index: 0,
    };
    let progress = Arc::new(Progress::default());
    let worker = progress.clone();
    let handle = std::thread::spawn(move || task.run(worker));
    while progress.page.load(Relaxed) < 2 && !handle.is_finished() {
        std::thread::yield_now()
    }
    progress.cancel.store(true, Relaxed);
    assert_eq!(handle.join().unwrap(), Err(tr("Cancelar").into()));
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn new_odp_no_clobber() {
    for format in 10..=13 {
        let grant = std::env::var_os(format!("HELION_TEST_NEW_ODP_{format}"));
        let path = grant.as_ref().map(PathBuf::from).unwrap_or_else(|| {
            std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()))
        });
        let task = Task {
            d: Deck::default(),
            path: path.clone(),
            format,
            ext: "odp",
            all: false,
            index: 0,
        };
        task.run(Arc::default()).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"PK"));
        assert!(task.run(Arc::default()).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        if grant.is_none() {
            fs::remove_file(path).unwrap();
        }
    }
}
