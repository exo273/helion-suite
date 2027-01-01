use super::*;
use std::collections::BTreeMap;

impl Library {
    pub fn touch(&mut self) {
        self.pages[self.current].modified = glib::real_time();
    }
    fn matches(&self, p: &Page, mode: usize, folder: &str, q: &str) -> bool {
        p.space == self.active
            && p.trash == (mode == 2)
            && match mode {
                1 => p.favorite,
                4 => p.text.contains('☐') || p.text.contains('☑'),
                5 => p.folder == folder,
                3 => !p.folder.is_empty(),
                _ => true,
            }
            && (q.is_empty()
                || format!("{} {} {}", p.title, p.text, p.folder)
                    .to_lowercase()
                    .contains(q)
                || p.blocks
                    .iter()
                    .any(|(_, b)| b.plain().to_lowercase().contains(q)))
    }
}
pub fn art(p: &Page) -> gdk::Texture {
    if let Some(ref path) = p.image
        && let Ok(tex) = gdk::Texture::from_filename(path)
    {
        return tex;
    }
    svg(match p.landscape {
        1 => include_bytes!("../bosque.svg"),
        2 => include_bytes!("../dunas.svg"),
        3 => include_bytes!("../noche.svg"),
        _ => include_bytes!("../portada.svg"),
    })
}
fn reset(r: &Row) {
    while let Some(w) = r.first_child() {
        r.remove(&w)
    }
}
fn clipped(text: &str, css: &str) -> Label {
    let l = label(text, css);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(21);
    l
}
fn card(p: &Page, title: &str, detail: &str, compact: bool) -> Button {
    let inner = Row::new(if compact { Horizontal } else { Vertical }, 0);
    let cover = cover::Cover::new(p);
    cover.set_size_request(
        if compact { 112 } else { 206 },
        if compact { 76 } else { 112 },
    );
    cover.set_hexpand(!compact);
    let frame = gtk::Overlay::new();
    frame.set_child(Some(&Row::new(Vertical, 0)));
    frame.add_overlay(&cover);
    frame.set_size_request(
        if compact { 112 } else { 206 },
        if compact { 76 } else { 112 },
    );
    frame.set_overflow(gtk::Overflow::Hidden);
    inner.append(&frame);
    let desc = Row::new(Vertical, 6);
    desc.add_css_class("description");
    desc.set_hexpand(true);
    desc.append(&clipped(title, "title-4"));
    desc.append(&clipped(detail, "subdued"));
    if !compact {
        let snippet = p
            .text
            .replace('\u{fffc}', " ")
            .split_whitespace()
            .take(35)
            .collect::<Vec<_>>()
            .join(" ");
        let t = clipped(&snippet, "snippet");
        t.set_wrap(true);
        t.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        t.set_lines(3);
        t.set_height_request(56);
        t.set_yalign(0.);
        desc.append(&t);
    }
    inner.append(&desc);
    let b = Button::builder()
        .child(&inner)
        .css_classes(["book"])
        .tooltip_text(title)
        .build();
    b.set_overflow(gtk::Overflow::Hidden);
    b
}
impl Ui {
    pub fn editing(&self, on: bool) {
        self.home.set_visible(!on);
        self.paper.set_visible(on);
        self.inspector.set_visible(on && !self.hidden.get());
        for w in &self.actions {
            w.set_visible(on)
        }
        self.status.set_visible(on);
    }
    pub fn toggle_tools(&self) {
        if self.paper.is_visible() {
            self.hidden.set(!self.hidden.get());
            self.inspector.set_visible(!self.hidden.get());
        }
    }
    pub fn browse(self: &Rc<Self>) {
        if !self.save() {
            self.status.set_visible(true);
            return;
        }
        self.editing(false);
        self.refresh();
    }
    pub fn open(self: &Rc<Self>, i: usize) {
        if self.paper.is_visible() && self.lib.borrow().current == i {
            self.view.grab_focus();
            return;
        }
        if self.save() {
            self.lib.borrow_mut().current = i;
            self.load();
            self.view.grab_focus();
        }
    }
    fn book(self: &Rc<Self>, f: &str) {
        self.mode.set(5);
        *self.filter.borrow_mut() = f.into();
        self.query.set_text("");
        self.browse();
    }
    pub fn spaces(self: &Rc<Self>) {
        let lib = self.lib.borrow();
        let active = &lib.spaces[lib.active];
        let short = if active.chars().count() > 20 {
            format!("{}…", active.chars().take(19).collect::<String>())
        } else {
            active.clone()
        };
        let top = Row::new(Horizontal, 8);
        top.append(&gtk::Image::from_icon_name(lib.space_icon(lib.active)));
        let name = Label::new(Some(&short));
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.set_hexpand(true);
        top.append(&name);
        self.space.set_child(Some(&top));
        self.space.set_always_show_arrow(true);
        self.space.set_tooltip_text(Some(active));
        for (chooser, moving) in [(&self.space, false), (&self.move_to, true)] {
            let pop = gtk::Popover::new();
            let menu = Row::new(Vertical, 3);
            for (i, s) in lib.spaces.iter().enumerate() {
                let b = item(
                    if i == lib.active {
                        "object-select-symbolic"
                    } else {
                        lib.space_icon(i)
                    },
                    s,
                );
                b.set_tooltip_text(Some(s));
                b.set_sensitive(!moving || i != lib.active);
                let row = Row::new(Horizontal, 2);
                b.set_hexpand(true);
                row.append(&b);
                if !moving {
                    let edit = icon("document-edit-symbolic", tr("Editar espacio"));
                    edit.set_tooltip_text(Some(&format!("{} · {s}", tr("Editar espacio"))));
                    let popup = pop.downgrade();
                    bind(&edit, self, move |u| {
                        if let Some(pop) = popup.upgrade() {
                            pop.popdown()
                        }
                        spaces::dialog(u, i);
                    });
                    row.append(&edit);
                }
                menu.append(&row);
                let popup = pop.downgrade();
                bind(&b, self, move |u| {
                    if let Some(pop) = popup.upgrade() {
                        pop.popdown()
                    }
                    if !u.save() {
                        return;
                    }
                    if moving {
                        u.change(|p| {
                            p.space = i;
                            p.parent = None;
                            p.pinned_cover = false;
                        });
                        if !u.save() {
                            return;
                        }
                    }
                    u.switch(i);
                });
            }
            let pane = scroll(&menu);
            pane.set_vexpand(false);
            pane.set_width_request(238);
            pane.set_propagate_natural_width(true);
            pane.set_max_content_width(330);
            pop.add_css_class("spaces-menu");
            pane.set_max_content_height(360);
            pane.set_propagate_natural_height(true);
            pop.set_child(Some(&pane));
            chooser.set_popover(Some(&pop))
        }
    }
    fn switch(self: &Rc<Self>, i: usize) {
        self.lib.borrow_mut().active = i;
        self.query.set_text("");
        self.mode.set(0);
        self.spaces();
        self.browse();
        if !self.persist() {
            self.status.set_visible(true)
        }
    }
    pub fn setup(self: &Rc<Self>) {
        self.spaces();
        if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
            self.lib.borrow_mut().spaces.push("Trabajo".into());
            self.switch(1);
            self.book("Prueba");
            self.create();
            self.title.set_text("Proyecto");
            self.view.buffer().set_text("Texto de prueba");
            self.browse();
            assert_eq!(self.lib.borrow().pages[1].folder, "Prueba");
            assert_eq!(self.lib.borrow().pages[1].space, 1);
            assert_eq!(self.grid.child_at_index(1), None);
            assert!(self.grid.child_at_index(0).is_some());
            self.switch(0);
            assert_eq!(self.grid.child_at_index(1), None);
            assert!(self.grid.child_at_index(0).is_some());
            self.mode.set(3);
            self.browse();
            assert!(self.grid.child_at_index(0).is_some());
            self.mode.set(0);
            self.lib.borrow_mut().current = 0;
        }
        if cfg!(debug_assertions) && std::env::var_os("HELION_PREVIEW").is_some() {
            let mut l = self.lib.borrow_mut();
            for (i, (title, folder, text)) in [
                (
                    "Cuaderno de campo",
                    "Viajes",
                    "Sendero del bosque · Sábado\n☐  Preparar el mapa y la cámara antes de salir.",
                ),
                ("Identidad visual", "Diseño", "Paleta de color, tipografías y primeros bocetos para el escritorio."),
                (
                    "Lecturas de verano",
                    "Lecturas",
                    "Una selección de ensayos y cuentos para leer durante las próximas vacaciones.",
                ),
                (
                    "Plan semanal",
                    "Personal",
                    "☐  Revisar el calendario\n☑  Ordenar los apuntes\n☐  Reservar tiempo para escribir",
                ),
                ("Luz de invierno", "Fotografía", "Apuntes de la sesión del domingo. Probar velocidades lentas junto al río."),
            ]
            .into_iter()
            .enumerate()
            {
                l.pages.push(Page {
                    title: title.into(),
                    folder: folder.into(),
                    text: text.into(),
                    landscape: (i + 1) % 4,
                    cover: true,
                    favorite: i == 1,
                    ..Default::default()
                });
            }
        }
        if !self.file.exists() {
            self.persist();
        }
        if cfg!(debug_assertions) && std::env::var_os("HELION_BOOKS").is_some() {
            self.mode.set(3);
            self.browse()
        } else if cfg!(debug_assertions) && std::env::var_os("HELION_EDITOR").is_some() {
            if std::env::var_os("HELION_TREE").is_some() {
                self.demo_tree();
            }
            self.load()
        } else {
            self.browse()
        }
    }
    pub fn refresh(self: &Rc<Self>) {
        self.refresh_tabs();
        reset(&self.list);
        reset(&self.folder_list);
        while let Some(w) = self.grid.first_child() {
            self.grid.remove(&w)
        }
        let lib = self.lib.borrow();
        let mode = self.mode.get();
        let q = self.query.text().trim().to_lowercase();
        let heading = if mode == 5 {
            self.filter.borrow().clone()
        } else {
            [
                tr("Todos los documentos"),
                tr("Favoritos"),
                tr("Papelera"),
                tr("Cuadernos"),
                tr("Tareas"),
            ][mode]
                .into()
        };
        for (i, b) in self.nav.iter().enumerate() {
            if mode == i {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
        }
        let home = self.home.property::<bool>("visible");
        if home {
            self.crumb.set_text(&lib.spaces[lib.active]);
            self.heading.set_text(&heading)
        }
        self.library_pane.set_visible(home);
        self.up
            .set_visible(!home && lib.visible_parent(lib.current).is_some());
        if !home {
            self.render_tree(&lib);
            return;
        }
        let mut books = BTreeMap::<String, Vec<usize>>::new();
        let mut docs = vec![];
        for (i, p) in lib.pages.iter().enumerate().rev() {
            if p.space == lib.active && !p.folder.is_empty() && !p.trash {
                books.entry(p.folder.clone()).or_default().push(i);
            }
            if q.is_empty() && matches!(mode, 0 | 5) && lib.visible_parent(i).is_some() {
                continue;
            }
            if lib.matches(p, mode, &self.filter.borrow(), &q) {
                docs.push(i)
            }
        }
        self.grid
            .set_max_children_per_line(if lib.compact { 1 } else { 6 });
        if !books.is_empty() {
            self.folder_list.append(&label(tr("Cuadernos"), "section"));
        }
        let mut covers = Vec::new();
        for (folder, ids) in books {
            let b = item("folder-symbolic", &folder);
            if mode == 5 && folder == *self.filter.borrow() {
                b.add_css_class("chosen")
            }
            self.folder_list.append(&b);
            let name = folder.clone();
            bind(&b, self, move |u| u.book(&name));
            if mode == 3 && ids.iter().any(|i| docs.contains(i)) {
                let id = ids
                    .iter()
                    .find(|&&i| lib.pages[i].pinned_cover)
                    .or_else(|| ids.iter().find(|&&i| lib.pages[i].cover))
                    .unwrap_or(&ids[0]);
                let b = card(
                    &lib.pages[*id],
                    &folder,
                    &format!(
                        "{} {}",
                        ids.len(),
                        if ids.len() == 1 {
                            tr("página")
                        } else {
                            tr("páginas")
                        }
                    ),
                    lib.compact,
                );
                b.set_widget_name(&format!("child{id}"));
                covers.push(*id);
                bind(&b, self, move |u| u.book(&folder));
                self.grid.insert(&b, -1)
            }
        }
        for i in docs {
            let p = &lib.pages[i];
            let b = item(
                if p.favorite {
                    "starred-symbolic"
                } else {
                    "text-x-generic-symbolic"
                },
                p.name(),
            );
            bind(&b, self, move |u| u.open(i));
            self.list.append(&b);
            if mode != 3 {
                let detail = if mode == 4 {
                    format!(
                        "{} {}   ·   {} {}",
                        p.text.matches('☐').count(),
                        tr("Pendientes"),
                        p.text.matches('☑').count(),
                        tr("completas")
                    )
                } else {
                    format!(
                        "{}{}   ·   {} {}",
                        if p.favorite { "★  " } else { "" },
                        if p.folder.is_empty() {
                            tr("Sin cuaderno")
                        } else {
                            &p.folder
                        },
                        p.text.split_whitespace().count(),
                        tr("palabras")
                    )
                };
                let c = card(p, p.name(), &detail, lib.compact);
                c.set_widget_name(&format!("child{i}"));
                covers.push(i);
                bind(&c, self, move |u| u.open(i));
                self.grid.insert(&c, -1)
            }
        }
        self.design.cards(&lib, &covers);
        self.blank.set_visible(self.grid.first_child().is_none());
        self.blank.set_text(if !q.is_empty() {
            tr("No hay resultados en este espacio.")
        } else {
            match mode {
                1 => tr("Marca una página con la estrella para verla aquí."),
                2 => tr("La papelera está vacía."),
                3 => tr("Crea un cuaderno para agrupar tus páginas."),
                4 => tr("Añade casillas en el editor para ver las páginas con tareas."),
                _ => tr("Crea tu primera página con Ctrl + N."),
            }
        });
    }
}
pub fn wire(
    u: &Rc<Ui>,
    home: &Button,
    newbook: &Button,
    newspace: &Button,
    tile: &Button,
    lines: &Button,
) {
    bind(home, u, |u| {
        u.mode.set(0);
        u.query.set_text("");
        u.browse()
    });
    for (btn, compact) in [(tile, false), (lines, true)] {
        bind(btn, u, move |u| {
            u.lib.borrow_mut().compact = compact;
            u.persist();
            u.refresh()
        })
    }
    for (btn, space) in [(newbook, false), (newspace, true)] {
        bind(btn, u, move |u| {
            if !u.save() {
                return;
            }
            let Some(w) = u.home.root().and_downcast::<ApplicationWindow>() else {
                return;
            };
            let dlg = gtk::Window::builder()
                .title(if space {
                    tr("Nuevo espacio")
                } else {
                    tr("Nuevo cuaderno")
                })
                .transient_for(&w)
                .modal(true)
                .resizable(false)
                .build();
            let col = Row::new(Vertical, 12);
            col.set_margin_top(20);
            col.set_margin_bottom(20);
            col.set_margin_start(20);
            col.set_margin_end(20);
            let e = Entry::builder()
                .width_chars(32)
                .max_length(40)
                .placeholder_text(tr("Nombre"))
                .activates_default(true)
                .build();
            col.append(&e);
            let warning = label(tr("Ese nombre ya está en uso."), "error");
            warning.set_visible(false);
            col.append(&warning);
            let msg = warning.clone();
            e.connect_changed(move |_| msg.set_visible(false));
            let go = Button::with_label(if space {
                tr("Crear espacio")
            } else {
                tr("Crear cuaderno y primera página")
            });
            go.add_css_class("suggested-action");
            col.append(&go);
            dlg.set_child(Some(&col));
            dlg.set_default_widget(Some(&go));
            let d = dlg.downgrade();
            bind(&go, u, move |u| {
                let name = e.text().trim().to_string();
                if name.is_empty() {
                    e.grab_focus();
                    return;
                }
                if space {
                    let mut l = u.lib.borrow_mut();
                    if l.name_taken(&name, None) {
                        warning.set_visible(true);
                        e.select_region(0, -1);
                        e.grab_focus();
                        return;
                    }
                    let idx = l.add_space(name);
                    drop(l);
                    u.switch(idx)
                } else {
                    let exists = {
                        let l = u.lib.borrow();
                        l.pages
                            .iter()
                            .any(|p| p.space == l.active && p.folder == name && !p.trash)
                    };
                    u.book(&name);
                    if !exists {
                        u.create()
                    }
                }
                if let Some(d) = d.upgrade() {
                    d.close()
                }
            });
            dlg.present();
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_and_filter() {
        let mut l: Library = serde_json::from_str(
            r#"{"pages":[{"title":"Apuntes","text":"☐ Leer","folder":"Clase","favorite":true,"trash":false,"cover":true,"styles":[["bold",0,1]]}],"current":0}"#,
        )
        .unwrap();
        assert_eq!(l.spaces, [tr("Mi espacio")]);
        for mode in [0, 1, 3, 4, 5] {
            assert!(l.matches(&l.pages[0], mode, "Clase", "leer"));
        }
        l.spaces.push("Trabajo".into());
        l.active = 1;
        for mode in 0..6 {
            assert!(!l.matches(&l.pages[0], mode, "Clase", ""));
        }
        assert_eq!(l.pages[0].styles.len(), 1);
    }
}
