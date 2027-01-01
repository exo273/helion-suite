use super::*;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

// Indices are saved in the library. Append new groups without reordering existing entries.
const CATEGORIES: [&str; 8] = [
    "General",
    "Oficina y empresa",
    "Derecho y sociedad",
    "Salud",
    "Tecnología",
    "Ingeniería",
    "Ciencias",
    "Artes y medios",
];
const ICONS: [(&str, &str); 64] = [
    ("folder-symbolic", "Carpeta"),
    ("user-home-symbolic", "Casa"),
    ("starred-symbolic", "Favoritos"),
    ("bookmark-new-symbolic", "Marcador"),
    ("applications-science-symbolic", "Química"),
    ("folder-music-symbolic", "Música"),
    ("folder-pictures-symbolic", "Fotografía"),
    ("helion-book-open-symbolic", "Lectura"),
    ("helion-building-2-symbolic", "Oficina"),
    ("helion-briefcase-business-symbolic", "Trabajo"),
    ("helion-users-symbolic", "Recursos humanos"),
    ("helion-presentation-symbolic", "Presentaciones"),
    ("helion-chart-no-axes-combined-symbolic", "Economía"),
    ("helion-calculator-symbolic", "Contabilidad"),
    ("helion-megaphone-symbolic", "Marketing"),
    ("helion-handshake-symbolic", "Negocios"),
    ("helion-scale-symbolic", "Derecho · Balanza"),
    ("helion-gavel-symbolic", "Justicia"),
    ("helion-landmark-symbolic", "Administración pública"),
    ("helion-scroll-text-symbolic", "Historia"),
    ("helion-vote-symbolic", "Ciencias políticas"),
    ("helion-globe-symbolic", "Relaciones internacionales"),
    ("helion-languages-symbolic", "Idiomas"),
    ("helion-graduation-cap-symbolic", "Educación"),
    ("helion-stethoscope-symbolic", "Medicina"),
    ("helion-heart-pulse-symbolic", "Cardiología"),
    ("helion-pill-symbolic", "Farmacia"),
    ("helion-brain-symbolic", "Psicología"),
    ("helion-syringe-symbolic", "Enfermería"),
    ("helion-tooth-symbolic", "Odontología"),
    ("helion-paw-print-symbolic", "Veterinaria"),
    ("helion-dumbbell-symbolic", "Deporte"),
    ("helion-code-xml-symbolic", "Programación"),
    ("helion-cpu-symbolic", "Informática"),
    ("helion-database-symbolic", "Bases de datos"),
    ("helion-network-symbolic", "Redes"),
    ("helion-shield-check-symbolic", "Ciberseguridad"),
    ("helion-bot-symbolic", "Robótica"),
    ("helion-binary-symbolic", "Computación"),
    ("helion-gamepad-2-symbolic", "Videojuegos"),
    ("helion-drafting-compass-symbolic", "Arquitectura"),
    ("helion-hard-hat-symbolic", "Ingeniería civil"),
    ("helion-cog-symbolic", "Mecánica"),
    ("helion-zap-symbolic", "Electricidad"),
    ("helion-hammer-symbolic", "Construcción"),
    ("helion-truck-symbolic", "Logística"),
    ("helion-factory-symbolic", "Industria"),
    ("helion-plane-symbolic", "Aviación"),
    ("helion-atom-symbolic", "Física"),
    ("helion-microscope-symbolic", "Microbiología"),
    ("helion-dna-symbolic", "Genética"),
    ("helion-sigma-symbolic", "Matemáticas"),
    ("helion-telescope-symbolic", "Astronomía"),
    ("helion-leaf-symbolic", "Ecología"),
    ("helion-sprout-symbolic", "Agronomía"),
    ("helion-mountain-symbolic", "Geología"),
    ("helion-palette-symbolic", "Bellas artes"),
    ("helion-pen-tool-symbolic", "Diseño gráfico"),
    ("helion-camera-symbolic", "Cámara"),
    ("helion-clapperboard-symbolic", "Cine"),
    ("helion-theater-symbolic", "Teatro"),
    ("helion-headphones-symbolic", "Sonido"),
    ("helion-newspaper-symbolic", "Periodismo"),
    ("helion-pencil-ruler-symbolic", "Diseño industrial"),
];

pub fn register_icons() {
    gio::resources_register_include!("spaces.gresource").expect("space icons");
    let display = gdk::Display::default().unwrap();
    gtk::IconTheme::for_display(&display).add_resource_path("/helion/spaces");
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    binding: usize,
    icon: usize,
    remote: Option<String>,
}
impl Library {
    // Older libraries used the position in the list as the Nextcloud binding.
    // Once assigned, a binding must never be reused after removing a space.
    fn init_settings(&mut self) {
        if self.settings.is_empty() {
            self.next_binding = self.spaces.len();
            self.settings = (0..self.spaces.len())
                .map(|binding| Settings {
                    binding,
                    icon: 0,
                    remote: None,
                })
                .collect();
        }
    }
    pub fn valid_bindings(&self) -> bool {
        let mut seen = HashSet::new();
        (self.settings.is_empty() && self.next_binding == 0)
            || (self.settings.len() == self.spaces.len()
                && self.next_binding < usize::MAX
                && self
                    .settings
                    .iter()
                    .all(|s| s.binding < self.next_binding && seen.insert(s.binding)))
    }
    pub fn binding(&self, file: &Path, id: usize) -> PathBuf {
        let key = self.settings.get(id).map_or(id, |s| s.binding);
        file.with_file_name(format!("nextcloud-{key}.json"))
    }
    pub fn remote(&self, id: usize) -> &str {
        self.settings
            .get(id)
            .and_then(|s| s.remote.as_deref())
            .unwrap_or(&self.spaces[id])
    }
    pub fn space_icon(&self, id: usize) -> &'static str {
        self.settings
            .get(id)
            .and_then(|s| ICONS.get(s.icon))
            .copied()
            .unwrap_or(ICONS[0])
            .0
    }
    pub fn name_taken(&self, name: &str, skip: Option<usize>) -> bool {
        let name = name.trim().to_lowercase();
        self.spaces.iter().enumerate().any(|(i, s)| {
            Some(i) != skip
                && (s.trim().to_lowercase() == name || self.remote(i).to_lowercase() == name)
        })
    }
    pub fn add_space(&mut self, name: String) -> usize {
        self.init_settings();
        self.settings.push(Settings {
            binding: self.next_binding,
            icon: 0,
            remote: None,
        });
        self.next_binding += 1;
        self.spaces.push(name);
        self.spaces.len() - 1
    }
    pub(crate) fn edit_space(
        &mut self,
        id: usize,
        name: &str,
        icon: usize,
        linked: bool,
    ) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(tr("Nombre").into());
        }
        if self.name_taken(name, Some(id)) {
            return Err(tr("Ese nombre ya está en uso.").into());
        }
        self.init_settings();
        let settings = &mut self.settings[id];
        if linked && name != self.spaces[id] {
            settings
                .remote
                .get_or_insert_with(|| self.spaces[id].clone());
        }
        self.spaces[id] = name.into();
        settings.icon = icon;
        Ok(())
    }
    fn remove_space(&mut self, id: usize) -> Result<(), String> {
        if self.spaces.len() <= 1 || id >= self.spaces.len() {
            return Err(tr("Debe quedar al menos un espacio.").into());
        }
        self.init_settings();
        self.spaces.remove(id);
        self.settings.remove(id);
        let shift = |i: usize| i - usize::from(i > id);
        self.shared.retain(|&i| i != id);
        for i in &mut self.shared {
            *i = shift(*i)
        }
        self.active = shift(self.active).min(self.spaces.len() - 1);
        let ids: HashMap<_, _> = self
            .pages
            .iter()
            .enumerate()
            .filter(|(_, p)| p.space != id)
            .enumerate()
            .map(|(new, (old, _))| (old, new))
            .collect();
        self.pages.retain(|p| p.space != id);
        for p in &mut self.pages {
            let image = p.image.take();
            cloud::remap(p, &ids, shift(p.space));
            p.image = image;
        }
        if self.pages.is_empty() {
            self.pages.push(Page {
                space: self.active,
                ..Page::default()
            });
        }
        self.current = ids
            .get(&self.current)
            .copied()
            .or_else(|| self.pages.iter().position(|p| p.space == self.active))
            .unwrap_or(0);
        Ok(())
    }
}

fn apply(u: &Rc<Ui>, id: usize, edit: Option<(&str, usize)>) -> Result<(), String> {
    if u.cloud.busy() {
        return Err(tr("Sincronizando…").into());
    }
    if !u.save() {
        return Err(tr("Error al guardar").into());
    }
    let mut next = u.lib.borrow().clone();
    if let Some((name, icon)) = edit {
        let linked = next.binding(&u.file, id).exists();
        next.edit_space(id, name, icon, linked)?;
    } else {
        let backup = u
            .file
            .with_file_name(format!("antes-eliminar-espacio-{}.json", glib::real_time()));
        next.save(&backup).map_err(|e| e.to_string())?;
        next.remove_space(id)?;
    }
    versions::identify(&mut next);
    next.save(&u.file).map_err(|e| e.to_string())?;
    if edit.is_none() {
        u.tabs.clear(u);
        u.versions.reset();
    }
    u.lib.replace(next);
    u.spaces();
    if edit.is_none() {
        u.cloud.removed(u);
        u.mode.set(0);
        u.query.set_text("");
        u.browse();
    } else {
        u.refresh()
    }
    Ok(())
}

pub fn dialog(u: &Rc<Ui>, id: usize) {
    let Some(parent) = u.space.root().and_downcast::<ApplicationWindow>() else {
        return;
    };
    if !u.save() {
        u.status.set_visible(true);
        return;
    }
    let lib = u.lib.borrow();
    let original = lib.spaces[id].clone();
    let count = lib.pages.iter().filter(|p| p.space == id).count();
    let dlg = gtk::Window::builder()
        .title(tr("Editar espacio"))
        .transient_for(&parent)
        .modal(true)
        .resizable(false)
        .build();
    let col = Row::new(Vertical, 12);
    col.add_css_class("connections");
    dlg.set_child(Some(&col));
    let entry = Entry::builder()
        .text(&original)
        .max_length(40.max(original.chars().count() as i32))
        .activates_default(true)
        .build();
    col.append(&label(tr("Nombre"), "section"));
    col.append(&entry);
    let chosen = Rc::new(Cell::new(0));
    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr("Buscar icono…"))
        .build();
    col.append(&search);
    let gallery = Row::new(Vertical, 12);
    let mut groups = Vec::new();
    let mut group = None;
    let current = lib.space_icon(id);
    let selection = label("", "subdued");
    let preview = gtk::Image::from_icon_name(current);
    let header = Row::new(Horizontal, 8);
    header.append(&preview);
    header.append(&selection);
    col.append(&header);
    for (index, category) in CATEGORIES.iter().enumerate() {
        let section = Row::new(Vertical, 5);
        section.append(&label(tr(category), "section"));
        let row = Row::new(Horizontal, 4);
        let mut buttons = Vec::new();
        for offset in 0..8 {
            let i = index * 8 + offset;
            let (name, key) = ICONS[i];
            let hint = tr(key);
            let img = gtk::Image::from_icon_name(name);
            img.set_pixel_size(20);
            let b = gtk::ToggleButton::builder()
                .child(&img)
                .tooltip_text(hint)
                .css_classes(["space-choice"])
                .build();
            b.set_group(group.as_ref());
            group.get_or_insert_with(|| b.clone());
            let value = chosen.clone();
            let text = selection.clone();
            let icon = preview.clone();
            b.connect_toggled(move |b| {
                if b.is_active() {
                    value.set(i);
                    icon.set_icon_name(Some(name));
                    text.set_text(hint);
                }
            });
            b.set_active(name == current);
            row.append(&b);
            buttons.push((
                b,
                navigation::fold(&format!("{} {hint} {key}", tr(category))),
            ));
        }
        section.append(&row);
        gallery.append(&section);
        groups.push((section, buttons));
    }
    let empty = label(tr("Sin resultados"), "subdued");
    empty.set_visible(false);
    gallery.append(&empty);
    let pane = scroll(&gallery);
    pane.set_height_request(265);
    pane.set_width_request(382);
    col.append(&pane);
    let adj = pane.vadjustment();
    search.connect_search_changed(move |e| {
        let query = navigation::fold(e.text().trim());
        let mut any = false;
        for (section, buttons) in &groups {
            let mut matching = false;
            for (button, terms) in buttons {
                let show = query.split_whitespace().all(|word| terms.contains(word));
                button.set_visible(show);
                matching |= show;
            }
            section.set_visible(matching);
            any |= matching;
        }
        empty.set_visible(!any);
        adj.set_value(0.);
    });
    if lib.binding(&u.file, id).exists() {
        let info = label(
            &format!(
                "Nextcloud · {}-{}.json\n{}",
                crate::cloud::prefix(&lib.binding(&u.file, id)),
                glib::Uri::escape_string(lib.remote(id), None, true),
                tr("El nombre remoto no cambia.")
            ),
            "subdued",
        );
        info.set_wrap(true);
        info.set_max_width_chars(36);
        col.append(&info);
    }
    let error = label("", "error");
    error.set_wrap(true);
    error.set_max_width_chars(36);
    error.set_visible(false);
    col.append(&error);
    let actions = Row::new(Horizontal, 8);
    let delete = icon("user-trash-symbolic", tr("Eliminar espacio"));
    delete.add_css_class("error");
    delete.set_sensitive(lib.spaces.len() > 1);
    if !delete.is_sensitive() {
        let note = label(tr("Debe quedar al menos un espacio."), "subdued");
        note.set_wrap(true);
        note.set_max_width_chars(36);
        col.append(&note);
    }
    let spacer = Row::new(Horizontal, 0);
    spacer.set_hexpand(true);
    let cancel = Button::with_label(tr("Cancelar"));
    let save = Button::with_label(tr("Guardar cambios"));
    save.add_css_class("suggested-action");
    actions.append(&delete);
    actions.append(&spacer);
    actions.append(&cancel);
    actions.append(&save);
    col.append(&actions);
    dlg.set_default_widget(Some(&save));
    let win = dlg.downgrade();
    cancel.connect_clicked(move |_| {
        if let Some(w) = win.upgrade() {
            w.close()
        }
    });
    let win = dlg.downgrade();
    let warning = error.clone();
    bind(&save, u, move |u| {
        match apply(u, id, Some((&entry.text(), chosen.get()))) {
            Ok(()) => {
                if let Some(w) = win.upgrade() {
                    w.close()
                }
            }
            Err(e) => {
                warning.set_text(tr(&e));
                warning.set_visible(true);
                entry.grab_focus();
            }
        }
    });
    let win = dlg.downgrade();
    bind(&delete, u, move |u| {
        let Some(w) = win.upgrade() else { return };
        let alert=gtk::AlertDialog::builder()
            .message(format!("{} · {}",tr("Eliminar espacio"),original))
            .detail(format!("{} · {count}\n\n{}",tr("Documentos"),tr("Se eliminarán las páginas locales, incluida la papelera. Se guardará una copia de seguridad. Nextcloud no se modificará.")))
            .buttons([tr("Cancelar"),tr("Eliminar espacio")]).cancel_button(0).default_button(0).build();
        let u = u.clone();
        let error = error.clone();
        glib::spawn_future_local(async move {
            if matches!(alert.choose_future(Some(&w)).await, Ok(1)) && w.is_visible() {
                match apply(&u, id, None) {
                    Ok(()) => w.close(),
                    Err(e) => {
                        error.set_text(tr(&e));
                        error.set_visible(true);
                    }
                }
            }
        });
    });
    dlg.present();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_catalog_is_complete() {
        let bytes = glib::Bytes::from_static(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/spaces.gresource"
        )));
        let resource = gio::Resource::from_data(&bytes).unwrap();
        let mut names = HashSet::new();
        assert_eq!(CATEGORIES.len() * 8, ICONS.len());
        let mut lib = library();
        for (i, (name, title)) in ICONS.iter().copied().enumerate() {
            assert!(names.insert(name));
            assert!(!title.is_empty());
            lib.edit_space(0, "Test", i, false).unwrap();
            let loaded = Library::parse(&serde_json::to_vec(&lib).unwrap()).unwrap();
            assert_eq!(loaded.space_icon(0), name);
            if i >= 7 {
                let data = resource
                    .lookup_data(
                        &format!("/helion/spaces/{name}.svg"),
                        gio::ResourceLookupFlags::NONE,
                    )
                    .unwrap();
                let image = gtk::gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(
                    data.as_ref().to_vec(),
                ))
                .unwrap();
                assert_eq!((image.width(), image.height()), (24, 24));
            }
        }
    }

    fn library() -> Library {
        Library::parse(include_bytes!("../engines/samples.json")).unwrap()
    }
    #[test]
    fn rename_and_icon_survive_reload() {
        let mut l = library();
        let name = l.spaces[0].clone();
        l.add_space("Álbum".into());
        assert!(l.edit_space(0, "  ", 2, true).is_err());
        assert!(l.edit_space(0, " álbum ", 2, true).is_err());
        l.edit_space(0, " Archivo ", 2, true).unwrap();
        l.edit_space(0, "Final", 3, true).unwrap();
        let copy = Library::parse(&serde_json::to_vec(&l).unwrap()).unwrap();
        assert_eq!(copy.spaces[0], "Final");
        assert_eq!(copy.remote(0), name);
        assert_eq!(copy.space_icon(0), ICONS[3].0);
        assert!(copy.name_taken(&name, None));
    }
    #[test]
    fn remove_remaps_links_permissions_and_bindings() {
        let mut l = library();
        let file = Path::new("documentos.json");
        l.spaces = vec!["Uno".into(), "Dos".into(), "Tres".into()];
        l.active = 2;
        l.shared = vec![1, 2];
        l.current = 3;
        l.pages = vec![
            Page {
                space: 1,
                trash: true,
                ..Default::default()
            },
            Page {
                space: 2,
                text: "\u{fffc}".into(),
                blocks: vec![(0, blocks::Block::Link(3, "Child".into()))],
                image: Some("cover".into()),
                ..Default::default()
            },
            Page {
                space: 1,
                ..Default::default()
            },
            Page {
                space: 2,
                parent: Some(1),
                text: "a".into(),
                styles: vec![("page:1".into(), 0, 1), ("page:2".into(), 0, 1)],
                ..Default::default()
            },
        ];
        l.remove_space(1).unwrap();
        assert_eq!(l.active, 1);
        assert_eq!(l.shared, [1]);
        assert_eq!(l.current, 1);
        assert_eq!(l.pages.len(), 2);
        assert_eq!(l.pages[1].parent, Some(0));
        assert_eq!(l.pages[1].styles, vec![("page:0".into(), 0, 1)]);
        assert_eq!(l.pages[0].image, Some("cover".into()));
        assert!(matches!(l.pages[0].blocks[0].1, blocks::Block::Link(1, _)));
        assert_eq!(l.binding(file, 1), Path::new("nextcloud-2.json"));
        l.add_space("Cuatro".into());
        assert_eq!(l.binding(file, 2), Path::new("nextcloud-3.json"));
        Library::parse(&serde_json::to_vec(&l).unwrap()).unwrap();
    }
    #[test]
    fn last_space_and_empty_survivor() {
        let mut l = library();
        assert!(l.remove_space(0).is_err());
        l.add_space("Otro".into());
        l.remove_space(0).unwrap();
        assert_eq!(l.spaces, ["Otro"]);
        assert_eq!(l.current, 0);
        assert!(l.pages[0].text.is_empty());
        Library::parse(&serde_json::to_vec(&l).unwrap()).unwrap();
    }
}
