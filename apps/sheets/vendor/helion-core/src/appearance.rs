//! Each executable registers its own two embedded SVGs. Never replace third-party artwork.
use super::*;
use std::{cell::RefCell, sync::OnceLock};
struct Artwork {
    id: &'static str,
    full: &'static [u8],
    sticker: &'static [u8],
}
static ART: OnceLock<Artwork> = OnceLock::new();
thread_local! {
    static IMAGES: RefCell<Vec<glib::WeakRef<gtk::Image>>> = const { RefCell::new(Vec::new()) };
}
pub fn register(id: &'static str, full: &'static [u8], sticker: &'static [u8]) {
    let _ = ART.set(Artwork { id, full, sticker });
}
const KEYS: [&str; 4] = ["auto", "full", "sticker", "custom"];
const CUSTOM: u32 = 3;
// Normalize to a self-contained square SVG with a single raster layer.
// Never install markup or external references from the user's source file.
fn import_icon(path: &Path) -> Option<Vec<u8>> {
    use gtk::gdk_pixbuf::Pixbuf;
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 5_000_000 {
        return None;
    }
    let (format, w, h) = Pixbuf::file_info(path)?;
    if !matches!(format.name().as_deref(), Some("png" | "svg"))
        || w <= 0
        || h <= 0
        || i64::from(w) * i64::from(h) > 32_000_000
    {
        return None;
    }
    let pix = Pixbuf::from_file_at_scale(path, 512, 512, true).ok()?;
    let data = glib::base64_encode(&pix.save_to_bufferv("png", &[]).ok()?);
    Some(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="512" height="512"><image width="512" height="512" preserveAspectRatio="xMidYMid meet" xlink:href="data:image/png;base64,{data}"/></svg>"#).into_bytes())
}

impl Artwork {
    fn file(&self) -> PathBuf {
        cfg().join(format!("{}.icon", self.id))
    }
    fn custom_file(&self) -> PathBuf {
        cfg().join(format!("{}.custom.svg", self.id))
    }
    fn custom(&self) -> Option<Vec<u8>> {
        std::fs::read(self.custom_file())
            .ok()
            .filter(|v| !v.is_empty())
    }
    fn selected(&self) -> u32 {
        let current = std::fs::read_to_string(self.file()).unwrap_or_default();
        KEYS.iter().position(|k| *k == current.trim()).unwrap_or(0) as u32
    }
    fn svg(&self, choice: u32, themed: bool) -> &'static [u8] {
        match choice {
            1 => self.full,
            2 => self.sticker,
            _ if themed => self.sticker,
            _ => self.full,
        }
    }
    fn apply(&self, choice: u32, base: &Path, pending: Option<&[u8]>) -> Res<()> {
        let previous = self.custom();
        let custom = if choice == CUSTOM {
            Some(pending.or(previous.as_deref()).ok_or("Icon")?)
        } else {
            None
        };
        if choice == self.selected() && (choice != CUSTOM || custom == previous.as_deref()) {
            return Ok(());
        }
        let key = KEYS.get(choice as usize).ok_or("Icon")?;
        for theme in ["hicolor", "TahoeFino"] {
            let path = base
                .join("icons")
                .join(theme)
                .join("scalable/apps")
                .join(format!("{}.svg", self.id));
            if path.is_symlink() {
                continue;
            }
            if let Ok(old) = std::fs::read(&path)
                && (old == self.full
                    || old == self.sticker
                    || Some(old.as_slice()) == previous.as_deref())
            {
                save(
                    &path,
                    custom.unwrap_or_else(|| self.svg(choice, theme == "TahoeFino")),
                )?;
            }
        }
        if let Some(bytes) = custom {
            save(&self.custom_file(), bytes)?;
        }
        save(&self.file(), key.as_bytes())?;
        IMAGES.with_borrow_mut(|images| {
            images.retain(|weak| {
                let Some(im) = weak.upgrade() else {
                    return false;
                };
                paint(&im, custom.unwrap_or_else(|| self.svg(choice, true)));
                true
            })
        });
        Ok(())
    }
}
fn paint(image: &gtk::Image, bytes: &[u8]) {
    image.set_from_gicon(&gio::BytesIcon::new(&glib::Bytes::from(bytes)));
}
pub fn bind(image: &gtk::Image) {
    if let Some(a) = ART.get() {
        let choice = a.selected();
        if choice == CUSTOM
            && let Some(bytes) = a.custom()
        {
            paint(image, &bytes)
        } else {
            paint(image, a.svg(choice, true))
        }
        IMAGES.with_borrow_mut(|images| {
            images.retain(|weak| weak.upgrade().is_some());
            images.push(image.downgrade());
        })
    }
}
pub struct Picker(gtk::DropDown, Rc<RefCell<Option<Vec<u8>>>>);
impl Picker {
    pub fn append(parent: &gtk::Box) -> Option<Self> {
        let a = ART.get()?;
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let image = gtk::Image::new();
        image.set_pixel_size(36);
        let name = gtk::Label::new(Some(tr("Icono de la aplicación")));
        name.set_wrap(true);
        name.set_xalign(0.);
        name.set_hexpand(true);
        let options = gtk::StringList::new(&[tr("Automático"), tr("Completo"), "Sticker"]);
        let custom = Rc::new(RefCell::new(a.custom()));
        if custom.borrow().is_some() {
            options.append(tr("Personalizado"));
        }
        let choice = gtk::DropDown::new(Some(options.clone()), None::<gtk::Expression>);
        name.set_mnemonic_widget(Some(&choice));
        let initial = a.selected();
        choice.set_selected(if initial < options.n_items() {
            initial
        } else {
            0
        });
        line.append(&image);
        let render = {
            let custom = custom.clone();
            move |c: &gtk::DropDown| {
                if c.selected() == CUSTOM
                    && let Some(bytes) = custom.borrow().as_deref()
                {
                    paint(&image, bytes);
                } else {
                    paint(&image, a.svg(c.selected(), true));
                }
            }
        };
        render(&choice);
        choice.connect_selected_notify(render);
        let browse = gtk::Button::from_icon_name("document-open-symbolic");
        browse.set_tooltip_text(Some(tr("Elegir icono…")));
        browse.update_property(&[gtk::accessible::Property::Label(tr("Elegir icono…"))]);
        line.append(&name);
        line.append(&choice);
        line.append(&browse);
        parent.append(&line);
        browse.connect_clicked({
            let choice = choice.clone();
            let custom = custom.clone();
            move |button| {
                let Some(parent) = button.root().and_downcast::<gtk::Window>() else {
                    return;
                };
                let filter = gtk::FileFilter::new();
                filter.set_name(Some("PNG · SVG"));
                filter.add_mime_type("image/png");
                filter.add_mime_type("image/svg+xml");
                let filters = gio::ListStore::new::<gtk::FileFilter>();
                filters.append(&filter);
                let dialog = gtk::FileDialog::builder()
                    .title(tr("Elegir icono…"))
                    .filters(&filters)
                    .build();
                let choice = choice.clone();
                let custom = custom.clone();
                let options = options.clone();
                glib::spawn_future_local(async move {
                    let Ok(file) = dialog.open_future(Some(&parent)).await else {
                        return;
                    };
                    let loaded =
                        gio::spawn_blocking(move || file.path().and_then(|p| import_icon(&p)))
                            .await
                            .ok()
                            .flatten();
                    let Some(bytes) = loaded else {
                        gtk::AlertDialog::builder()
                            .message(tr("Elige un archivo PNG o SVG válido de hasta 5 MB."))
                            .build()
                            .show(Some(&parent));
                        return;
                    };
                    custom.replace(Some(bytes));
                    if options.n_items() == CUSTOM {
                        options.append(tr("Personalizado"));
                    }
                    if choice.selected() == CUSTOM {
                        choice.notify("selected");
                    } else {
                        choice.set_selected(CUSTOM);
                    }
                });
            }
        });
        Some(Self(choice, custom))
    }
    pub fn changed(&self, f: impl Fn() + 'static) {
        self.0.connect_selected_notify(move |_| f());
    }
    pub fn apply(&self) -> Result<(), String> {
        ART.get().unwrap().apply(
            self.0.selected(),
            &glib::user_data_dir(),
            self.1.borrow().as_deref(),
        )
    }
}
#[test]
fn icon_choice_is_scoped_and_preserves_custom_art() {
    let a = Artwork {
        id: "test",
        full: b"full",
        sticker: b"small",
    };
    let base = cfg().join("test-icons");
    let path = base.join("icons/hicolor/scalable/apps/test.svg");
    save(&path, a.full).unwrap();
    a.apply(2, &base, None).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), a.sticker);
    assert_eq!(a.selected(), 2);
    a.apply(CUSTOM, &base, Some(b"user")).unwrap();
    assert_eq!(a.selected(), CUSTOM);
    assert_eq!(a.custom().unwrap(), b"user");
    assert_eq!(std::fs::read(&path).unwrap(), b"user");
    a.apply(CUSTOM, &base, Some(b"other")).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"other");
    a.apply(0, &base, None).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), a.full);
    save(&path, b"custom").unwrap();
    a.apply(1, &base, None).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"custom");
    assert!(a.apply(4, &base, None).is_err());
}

#[test]
fn import_and_render_icons() {
    use gtk::gdk_pixbuf::Pixbuf;
    let path = cfg().join("source.svg");
    save(&path,br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><rect width="24" height="16" fill="red"/></svg>"#).unwrap();
    let result = import_icon(&path).expect("SVG");
    save(&path, &result).unwrap();
    let normalized = Pixbuf::from_file(&path).unwrap();
    assert_eq!((normalized.width(), normalized.height()), (512, 512));
    assert_eq!(
        normalized.pixel_bytes().unwrap()[256 * normalized.rowstride() as usize + 256 * 4],
        255
    );
    let png = cfg().join("image.png");
    save(&png, &normalized.save_to_bufferv("png", &[]).unwrap()).unwrap();
    assert!(import_icon(&png).is_some());
    save(&path, b"invalid").unwrap();
    assert!(import_icon(&path).is_none());
}
