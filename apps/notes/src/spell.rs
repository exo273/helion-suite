use super::*;
use i18n::{LANGUAGES, Preferences};
use std::{
    collections::{BTreeMap, HashSet},
    ffi::{CStr, CString, c_char, c_void},
    fs,
    path::Path,
    ptr,
};

// Each dictionary is owned on the GTK thread. No string returned by Hunspell outlives its list.
#[link(name = "hunspell")]
unsafe extern "C" {
    fn Hunspell_create(aff: *const c_char, dic: *const c_char) -> *mut c_void;
    fn Hunspell_destroy(h: *mut c_void);
    fn Hunspell_get_dic_encoding(h: *mut c_void) -> *const c_char;
    fn Hunspell_spell(h: *mut c_void, w: *const c_char) -> i32;
    fn Hunspell_suggest(h: *mut c_void, list: *mut *mut *mut c_char, w: *const c_char) -> i32;
    fn Hunspell_free_list(h: *mut c_void, list: *mut *mut *mut c_char, n: i32);
}
struct Dictionary(*mut c_void);
impl Drop for Dictionary {
    fn drop(&mut self) {
        unsafe { Hunspell_destroy(self.0) }
    }
}
impl Dictionary {
    fn open(path: &Path) -> Option<Self> {
        let aff = CString::new(path.with_extension("aff").as_os_str().as_encoded_bytes()).ok()?;
        let dic = CString::new(path.as_os_str().as_encoded_bytes()).ok()?;
        let h = unsafe { Hunspell_create(aff.as_ptr(), dic.as_ptr()) };
        if h.is_null() {
            return None;
        }
        let d = Self(h);
        let enc = unsafe { Hunspell_get_dic_encoding(h) };
        if enc.is_null()
            || !unsafe { CStr::from_ptr(enc) }
                .to_bytes()
                .eq_ignore_ascii_case(b"UTF-8")
        {
            return None;
        }
        Some(d)
    }
    fn correct(&self, s: &str) -> bool {
        CString::new(s).is_ok_and(|w| unsafe { Hunspell_spell(self.0, w.as_ptr()) != 0 })
    }
    fn suggest(&self, s: &str) -> Vec<String> {
        let Ok(w) = CString::new(s) else {
            return vec![];
        };
        let mut list = ptr::null_mut();
        let mut result = vec![];
        unsafe {
            let n = Hunspell_suggest(self.0, &mut list, w.as_ptr());
            if !list.is_null() && n > 0 {
                for i in 0..n.min(6) {
                    result.push(
                        CStr::from_ptr(*list.add(i as usize))
                            .to_string_lossy()
                            .into_owned(),
                    )
                }
                Hunspell_free_list(self.0, &mut list, n);
            }
        }
        result
    }
}
fn dictionaries() -> BTreeMap<String, PathBuf> {
    helion_core::dictionaries::dictionaries("helion-notes")
}
fn words_path(code: &str) -> PathBuf {
    glib::user_data_dir()
        .join("helion-notes/words")
        .join(format!("{code}.txt"))
}
struct Checker {
    code: String,
    dict: Dictionary,
    known: HashSet<String>,
    ignored: HashSet<String>,
}
impl Checker {
    fn load(code: &str, path: &Path) -> Option<Self> {
        Some(Self {
            code: code.into(),
            dict: Dictionary::open(path)?,
            known: fs::read_to_string(words_path(code))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect(),
            ignored: HashSet::new(),
        })
    }
    fn accept(&mut self, word: &str, save: bool) -> std::io::Result<()> {
        let word = word.to_lowercase();
        if save {
            let mut known = self.known.clone();
            known.insert(word);
            let mut entries: Vec<_> = known.iter().cloned().collect();
            entries.sort();
            model::atomic(&words_path(&self.code), entries.join("\n").as_bytes())?;
            self.known = known
        } else {
            self.ignored.insert(word);
        }
        Ok(())
    }
    fn mistakes(&self, s: &str) -> Vec<(i32, i32)> {
        let mut errors = vec![];
        let mut pos = 0;
        let mut cache = std::collections::HashMap::new();
        for token in s.split_inclusive(|c: char| c.is_whitespace() || c == '\u{fffc}') {
            if !token.contains("://")
                && !token.contains('@')
                && !token.contains("www.")
                && !token.contains('_')
            {
                let mut start = 0;
                let mut offset = pos;
                for (i, (byte, c)) in token
                    .char_indices()
                    .chain(std::iter::once((token.len(), ' ')))
                    .enumerate()
                {
                    if c.is_alphabetic() || matches!(c, '\'' | '’' | '\u{300}'..='\u{36f}') {
                        continue;
                    }
                    let word = &token[start..byte];
                    let end = pos + i as i32;
                    if (2..=60).contains(&(end - offset))
                        && !*cache.entry(word).or_insert_with(|| {
                            let key = word.to_lowercase();
                            self.known.contains(&key)
                                || self.ignored.contains(&key)
                                || self.dict.correct(word)
                        })
                    {
                        errors.push((offset, end))
                    }
                    start = byte + c.len_utf8();
                    offset = end + 1;
                }
            }
            pos += token.chars().count() as i32;
        }
        errors
    }
}
type State = Rc<RefCell<Option<Checker>>>;
fn scan(b: &gtk::TextBuffer, tag: &gtk::TextTag, state: &State) {
    let (start, end) = b.bounds();
    b.remove_tag(tag, &start, &end);
    if let Some(c) = state.borrow().as_ref() {
        let code = b.tag_table().lookup("code");
        for (a, z) in c.mistakes(&b.slice(&start, &end, true)) {
            let it = b.iter_at_offset(a);
            if !code.as_ref().is_some_and(|t| it.has_tag(t)) {
                b.apply_tag(tag, &it, &b.iter_at_offset(z))
            }
        }
    }
}
fn settings(
    window: &gtk::Window,
    appearance: &gtk::DropDown,
    cloud: &Button,
    u: &Rc<Ui>,
    tag: &gtk::TextTag,
    state: &State,
    paths: BTreeMap<String, PathBuf>,
    prefs: Preferences,
) {
    let root = Row::new(Vertical, 6);
    window.set_child(Some(&root));
    let stack = gtk::Stack::new();
    let tabs = gtk::StackSwitcher::builder()
        .stack(&stack)
        .halign(gtk::Align::Center)
        .margin_top(12)
        .build();
    root.append(&tabs);
    root.append(&stack);
    let col = Row::new(Vertical, 9);
    col.add_css_class("connections");
    stack.add_titled(&scroll(&col), Some("general"), tr("General"));
    let styles = helion_core::styles::Picker::append(&stack);
    let agents = Row::new(Vertical, 10);
    agents.add_css_class("connections");
    stack.add_titled(&scroll(&agents), Some("agents"), tr("Chat y agentes"));
    let weak = Rc::downgrade(u);
    window.connect_show(move |_| {
        if let Some(u) = weak.upgrade() {
            while let Some(child) = agents.first_child() {
                agents.remove(&child);
            }
            agents::preferences(&u, &agents);
        }
    });
    col.append(&label(tr("Apariencia de Helion"), "section"));
    col.append(appearance);
    col.append(&label(tr("Idioma de la interfaz"), "section"));
    let ui = gtk::DropDown::from_strings(&LANGUAGES.map(|(_, name)| name));
    ui.set_selected(
        LANGUAGES
            .iter()
            .position(|(code, _)| *code == i18n::language())
            .unwrap_or(0) as u32,
    );
    col.append(&ui);
    helion_core::updates::append(&col);
    let icon = helion_core::appearance::Picker::append(&col);
    let toggle = gtk::CheckButton::with_label(tr("Revisar ortografía"));
    toggle.set_active(prefs.enabled);
    toggle.set_sensitive(!paths.is_empty());
    col.append(&toggle);
    col.append(&label(tr("Idioma de escritura"), "section"));
    let codes: Vec<_> = paths.keys().cloned().collect();
    let titles: Vec<_> = codes
        .iter()
        .map(|code| {
            let name = LANGUAGES
                .iter()
                .find(|(k, _)| Some(*k) == code.split('_').next())
                .map(|(_, name)| *name);
            name.map_or_else(|| code.clone(), |n| format!("{n} · {code}"))
        })
        .collect();
    let dict = gtk::DropDown::from_strings(&titles.iter().map(String::as_str).collect::<Vec<_>>());
    dict.set_selected(
        codes
            .iter()
            .position(|s| s == &prefs.dictionary)
            .map_or(gtk::INVALID_LIST_POSITION, |n| n as u32),
    );
    if dict.selected() == gtk::INVALID_LIST_POSITION {
        toggle.set_active(false);
    }
    // Follow the UI language only while the dictionary follows the previous language.
    let chooser = dict.downgrade();
    let old = std::cell::Cell::new(ui.selected());
    let available = paths.clone();
    let options = codes.clone();
    ui.connect_selected_notify(move |ui| {
        let previous = old.replace(ui.selected());
        if let (Some(dict), Some((code, _))) =
            (chooser.upgrade(), LANGUAGES.get(ui.selected() as usize))
            && options.get(dict.selected() as usize).is_none_or(|current| {
                current.split('_').next() == LANGUAGES.get(previous as usize).map(|v| v.0)
            })
            && let Some(next) = helion_core::dictionaries::resolve(&available, code)
            && let Some(index) = options.iter().position(|s| s == next)
        {
            dict.set_selected(index as u32);
        }
    });
    dict.set_sensitive(!codes.is_empty());
    col.append(&dict);
    let status = label(
        if codes.is_empty() {
            tr("No hay diccionarios instalados.")
        } else if state.borrow().is_none() && prefs.enabled {
            tr("Elige un diccionario local.")
        } else {
            ""
        },
        "subdued",
    );
    status.set_wrap(true);
    status.set_max_width_chars(32);
    root.append(&status);
    let save = Button::with_label(tr("Aplicar"));
    save.add_css_class("suggested-action");
    root.append(&save);
    col.append(&gtk::Separator::new(Horizontal));
    col.append(cloud);
    let weak_window = window.downgrade();
    bind(cloud, u, move |u| {
        if let Some(win) = weak_window.upgrade() {
            win.set_visible(false);
        }
        cloud::dialog(u);
    });
    let state = state.clone();
    let tag = tag.clone();
    let last = std::cell::Cell::new(ui.selected());
    bind(&save, u, move |u| {
        let language = LANGUAGES[ui.selected() as usize].0.to_owned();
        let enabled = toggle.is_active() && !codes.is_empty();
        let code = codes
            .get(dict.selected() as usize)
            .unwrap_or(&prefs.dictionary);
        let next = if enabled {
            let Some(c) = paths.get(code).and_then(|p| Checker::load(code, p)) else {
                status.set_text(tr("Elige un diccionario local."));
                return;
            };
            Some(c)
        } else {
            None
        };
        let p = Preferences {
            language,
            enabled,
            dictionary: code.clone(),
        };
        if styles.apply().is_err()
            || icon.as_ref().is_some_and(|i| i.apply().is_err())
            || p.save().is_err()
        {
            status.set_text(tr("No se pudo guardar."));
            return;
        }
        if last.replace(ui.selected()) != ui.selected() {
            helion_core::language_saved(&ui);
        }
        state.replace(next);
        scan(&u.view.buffer(), &tag, &state);
        status.set_text(if p.language != i18n::language() {
            tr("Cierra y vuelve a abrir la aplicación para usar el nuevo idioma.")
        } else {
            tr("Guardado")
        });
    });
}
pub fn wire(u: &Rc<Ui>, bar: &gtk::HeaderBar, appearance: &gtk::DropDown, cloud: &Button) {
    let paths = dictionaries();
    let mut prefs = Preferences::load();
    if let Some(code) = helion_core::dictionaries::resolve(&paths, &prefs.dictionary)
        .or_else(|| helion_core::dictionaries::resolve(&paths, &prefs.language))
    {
        prefs.dictionary = code.to_owned();
    }
    let state = Rc::new(RefCell::new(
        paths
            .get(&prefs.dictionary)
            .filter(|_| prefs.enabled)
            .and_then(|p| Checker::load(&prefs.dictionary, p)),
    ));
    // Anonymous tags are excluded from page serialization, undo history and exports.
    let tag = gtk::TextTag::builder()
        .underline(gtk::pango::Underline::Error)
        .underline_rgba(&gdk::RGBA::new(0.95, 0.22, 0.26, 1.))
        .build();
    let b = u.view.buffer();
    b.tag_table().add(&tag);
    let menu = icon("preferences-system-symbolic", tr("Configuración"));
    bar.pack_end(&menu);
    let window = gtk::Window::builder()
        .title(tr("Configuración"))
        .modal(true)
        .hide_on_close(true)
        .destroy_with_parent(true)
        .default_width(490)
        .default_height(600)
        .build();
    settings(&window, appearance, cloud, u, &tag, &state, paths, prefs);
    menu.connect_clicked(move |button| {
        let parent = button.root().and_downcast::<gtk::Window>();
        window.set_transient_for(parent.as_ref());
        window.present();
    });
    let pending = Rc::new(RefCell::new(None::<glib::SourceId>));
    let (st, t) = (state.clone(), tag.clone());
    b.connect_changed(move |b| {
        if let Some(id) = pending.take() {
            id.remove()
        }
        if st.borrow().is_none() {
            return;
        }
        let (buf, st, t) = (b.downgrade(), st.clone(), t.clone());
        let timer = pending.clone();
        let id = glib::timeout_add_local_once(Duration::from_millis(370), move || {
            timer.take();
            if let Some(b) = buf.upgrade() {
                scan(&b, &t, &st)
            }
        });
        pending.replace(Some(id));
    });
    let click = gtk::GestureClick::new();
    click.set_button(3);
    click.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(u);
    click.connect_pressed(move |g, _, x, y| {
        let Some(u) = weak.upgrade() else { return };
        let (bx, by) =
            u.view
                .window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
        let Some(mut a) = u.view.iter_at_location(bx, by) else {
            return;
        };
        if !a.has_tag(&tag) {
            return;
        }
        let mut z = a;
        if !a.starts_tag(Some(&tag)) {
            a.backward_to_tag_toggle(Some(&tag));
        }
        z.forward_to_tag_toggle(Some(&tag));
        let b = u.view.buffer();
        let word = b.text(&a, &z, true).to_string();
        let Some(items) = state.borrow().as_ref().map(|c| c.dict.suggest(&word)) else {
            return;
        };
        g.set_state(gtk::EventSequenceState::Claimed);
        let pop = gtk::Popover::new();
        pop.set_parent(&u.view);
        pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        let col = Row::new(Vertical, 3);
        pop.set_child(Some(&col));
        col.append(&label(
            if items.is_empty() {
                tr("Sin sugerencias")
            } else {
                tr("Sugerencias")
            },
            "section",
        ));
        let start = a.offset();
        let end = z.offset();
        let id = u.current().local_id;
        for (idx, title) in items
            .iter()
            .map(String::as_str)
            .map(|s| (0, s))
            .chain([(1, tr("Ignorar")), (2, tr("Añadir al diccionario"))])
        {
            if idx == 1 {
                col.append(&gtk::Separator::new(Horizontal))
            }
            let btn = Button::with_label(title);
            btn.add_css_class("flat");
            col.append(&btn);
            let (pop, st, t, word, repl, id) = (
                pop.downgrade(),
                state.clone(),
                tag.clone(),
                word.clone(),
                title.to_owned(),
                id.clone(),
            );
            bind(&btn, &u, move |u| {
                if let Some(p) = pop.upgrade() {
                    p.popdown()
                }
                let b = u.view.buffer();
                if u.current().local_id != id || end > b.char_count() {
                    return;
                }
                let (mut a, mut z) = (b.iter_at_offset(start), b.iter_at_offset(end));
                if b.slice(&a, &z, true).as_str() != word {
                    return;
                }
                if idx == 0 {
                    u.checkpoint(true);
                    let styles = a.tags();
                    let tags: Vec<_> = styles.iter().filter(|x| x.name().is_some()).collect();
                    b.begin_user_action();
                    b.delete(&mut a, &mut z);
                    b.insert_with_tags(&mut a, &repl, &tags);
                    b.place_cursor(&a);
                    b.end_user_action();
                } else {
                    if let Some(c) = st.borrow_mut().as_mut()
                        && c.accept(&word, idx == 2).is_err()
                    {
                        u.status.set_text(tr("No se pudo guardar."));
                        return;
                    }
                    scan(&b, &t, &st)
                }
            });
        }
        pop.connect_closed(|p| p.unparent());
        pop.popup()
    });
    u.view.add_controller(click);
}
#[test]
fn check_spanish() {
    let paths = dictionaries();
    let p = paths.get("es_ES").expect("Spanish dictionary");
    let c = Checker::load("es_ES", p).unwrap();
    assert!(c.dict.correct("ortografía"));
    assert!(!c.dict.correct("ortograffa"));
    assert!(
        c.dict
            .suggest("ortografia")
            .iter()
            .any(|s| s == "ortografía")
    );
    assert_eq!(
        c.mistakes("día \u{fffc} ortograffa https://ejemplo.zz"),
        [(6, 16)]
    );
}

#[test]
fn spanish_fallback_and_regional_alias() {
    let path = helion_core::dictionaries::bundled_spanish().unwrap();
    let mut pairs = vec![path];
    if std::env::var_os("HELION_TEST_UBUNTU").is_some() {
        let paths = dictionaries();
        let alias = &paths["es_CL"];
        assert!(alias.is_symlink());
        assert_eq!(
            alias.canonicalize().unwrap(),
            paths["es_ES"].canonicalize().unwrap()
        );
        pairs.push(alias.clone());
    }
    for path in pairs {
        let dict = Dictionary::open(&path).unwrap();
        assert!(dict.correct("ortografía") && dict.correct("pingüino"));
        assert!(!dict.correct("ortograffa"));
        assert!(dict.suggest("documnto").iter().any(|s| s == "documento"));
    }
}
