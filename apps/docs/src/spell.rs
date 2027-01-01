use super::*;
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
    helion_core::dictionaries::dictionaries("helion-docs")
}
use std::io::Write;
use unicode_segmentation::UnicodeSegmentation;
struct Review {
    dict: Dictionary,
    skip: HashSet<String>,
    path: PathBuf,
    pos: usize,
}
impl Review {
    fn next(&mut self, text: &str) -> Option<(usize, String)> {
        for (offset, w) in text[self.pos..].unicode_word_indices() {
            if w.chars().any(char::is_alphabetic) && !self.skip.contains(w) && !self.dict.correct(w)
            {
                self.pos += offset;
                return Some((self.pos, w.into()));
            }
        }
        None
    }
}
impl Ui {
    pub fn spell(self: &Rc<Self>) {
        let dicts = dictionaries();
        if dicts.is_empty() {
            self.error("Instala un diccionario Hunspell UTF-8, por ejemplo hunspell-es.");
            return;
        }
        let (win, b) = self.dialog("Ortografía");
        b.append(&label("Idioma del documento", "heading"));
        let codes = dicts.keys().map(String::as_str).collect::<Vec<_>>();
        let lang = gtk::DropDown::from_strings(&codes);
        let current = self.e.borrow().now.doc.language.replace('-', "_");
        let preferred = helion_core::dictionaries::resolve(&dicts, &current);
        lang.set_selected(
            codes
                .iter()
                .position(|&c| Some(c) == preferred)
                .unwrap_or(0) as u32,
        );
        b.append(&lang);
        let choices = Row::new(Vertical, 6);
        b.append(&choices);
        let weak = Rc::downgrade(self);
        let refresh = move |lang: &gtk::DropDown| {
            let Some(u) = weak.upgrade() else { return };
            let Some((code, path)) = dicts.iter().nth(lang.selected() as usize) else {
                return;
            };
            let Some(dict) = Dictionary::open(path) else {
                u.error("No se pudo abrir el diccionario");
                return;
            };
            let path = data().join("words").join(format!("{code}.txt"));
            let skip = fs::read_to_string(&path)
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
            u.check_word(
                &choices,
                Rc::new(RefCell::new(Review {
                    dict,
                    skip,
                    path,
                    pos: 0,
                })),
            );
        };
        refresh(&lang);
        let weak = Rc::downgrade(self);
        lang.connect_selected_notify(move |l| {
            if let Some(u) = weak.upgrade()
                && let Some(item) = l
                    .selected_item()
                    .and_then(|x| x.downcast::<gtk::StringObject>().ok())
            {
                u.change(false, |s| {
                    s.doc().language = item.string().replace('_', "-")
                });
            }
            refresh(l)
        });
        win.present();
    }
    fn check_word(self: &Rc<Self>, box_: &Row, state: Rc<RefCell<Review>>) {
        while let Some(c) = box_.first_child() {
            box_.remove(&c)
        }
        let hit = state.borrow_mut().next(&self.e.borrow().now.doc.text);
        let Some((start, w)) = hit else {
            box_.append(&label("Revisión terminada", "heading"));
            return;
        };
        self.go(start, false);
        self.go(start + w.len(), true);
        let title = label(&w, "title-3");
        title.set_max_width_chars(30);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        box_.append(&title);
        let values = state.borrow().dict.suggest(&w);
        let entry = gtk::Entry::builder()
            .placeholder_text(tr("Escribe una corrección"))
            .text(values.first().map_or(w.as_str(), String::as_str))
            .build();
        box_.append(&entry);
        for value in values {
            let e = entry.clone();
            let b = Button::with_label(&value);
            b.add_css_class("flat");
            b.connect_clicked(move |_| e.set_text(&value));
            box_.append(&b);
        }
        let actions = Row::new(Horizontal, 4);
        box_.append(&actions);
        for name in ["Ignorar", "Añadir al diccionario", "Cambiar"] {
            let (w, entry, state, parent) =
                (w.clone(), entry.clone(), state.clone(), box_.downgrade());
            let action = button(self, name, "", move |u| {
                let Some(parent) = parent.upgrade() else {
                    return;
                };
                let mut st = state.borrow_mut();
                if name == "Cambiar" {
                    let v = entry.text();
                    u.change(false, |s| s.replace(&v));
                    st.pos = start + v.len()
                } else {
                    if name == "Añadir al diccionario" {
                        let write = || -> std::io::Result<()> {
                            fs::create_dir_all(st.path.parent().unwrap())?;
                            let mut file = fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(&st.path)?;
                            writeln!(file, "{w}")
                        };
                        if let Err(e) = write() {
                            u.error(&e.to_string());
                            return;
                        }
                        st.skip.insert(w.clone());
                    }
                    st.pos = start + w.len();
                }
                drop(st);
                u.check_word(&parent, state.clone())
            });
            if name == "Cambiar" {
                action.remove_css_class("flat");
                action.add_css_class("suggested-action")
            }
            actions.append(&action);
        }
    }
}
#[test]
fn spanish_when_installed() {
    let dicts = dictionaries();
    {
        let p = dicts.get("es_ES").expect("Spanish dictionary");
        let d = Dictionary::open(p).unwrap();
        assert!(d.correct("documento"));
        assert!(!d.correct("documnto"));
        assert!(d.suggest("documnto").iter().any(|s| s == "documento"));
    }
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
