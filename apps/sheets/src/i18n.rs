use super::*;
use std::{collections::HashMap, sync::OnceLock};
pub const LANGUAGES: [(&str, &str); 14] = [
    ("es", "Español"),
    ("en", "English"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("sv", "Svenska"),
    ("cs", "Čeština"),
    ("ro", "Română"),
    ("el", "Ελληνικά"),
    ("uk", "Українська"),
    ("ru", "Русский"),
];

fn path() -> PathBuf {
    glib::user_config_dir().join("helion-sheets/language")
}
fn current_language() -> &'static str {
    let saved = fs::read_to_string(path()).unwrap_or_default();
    LANGUAGES.iter().find(|(code, _)| *code == saved.trim()).map_or("en", |(code, _)| *code)
}

// Like the translation catalog, the active locale changes on restart.
pub(crate) fn active_language() -> &'static str {
    static CODE: OnceLock<&'static str> = OnceLock::new();
    CODE.get_or_init(current_language)
}

type Catalog = HashMap<String, String>;
fn catalog(code: &str) -> Catalog {
    let src = match code {
        "en" => include_str!("../locales/en.json"),
        "fr" => include_str!("../locales/fr.json"),
        "de" => include_str!("../locales/de.json"),
        "it" => include_str!("../locales/it.json"),
        "pt" => include_str!("../locales/pt.json"),
        "nl" => include_str!("../locales/nl.json"),
        "pl" => include_str!("../locales/pl.json"),
        "sv" => include_str!("../locales/sv.json"),
        "cs" => include_str!("../locales/cs.json"),
        "ro" => include_str!("../locales/ro.json"),
        "el" => include_str!("../locales/el.json"),
        "uk" => include_str!("../locales/uk.json"),
        "ru" => include_str!("../locales/ru.json"),

        _ => return Catalog::new(),
    };
    let mut messages = helion_core::messages_for(code);
    let local: Catalog = serde_json::from_str(src).expect("embedded catalog");
    messages.extend(local);
    messages
}
pub fn tr(s: &str) -> &str {
    static M: OnceLock<Catalog> = OnceLock::new();
    M.get_or_init(|| catalog(active_language()))
        .get(s)
        .map_or(s, String::as_str)
}
impl Ui {
    pub fn language_dialog(&self) {
        let (w, body) = tools::dialog(self, "Idioma");
        let current = current_language();
        let dd = gtk::DropDown::from_strings(&LANGUAGES.map(|(_, n)| n));
        dd.set_selected(
            LANGUAGES
                .iter()
                .position(|(k, _)| *k == current.trim())
                .unwrap_or_default() as u32,
        );
        dd.update_property(&[gtk::accessible::Property::Label(tr("Idioma"))]);
        body.append(&dd);
        let note = Label::new(Some(tr("Cierra y vuelve a abrir la aplicación para usar el nuevo idioma.")));
        note.set_wrap(true);
        note.set_max_width_chars(44);
        body.append(&note);
        let initial = dd.selected();
        let window = self.win.downgrade();
        tools::apply(&w, &body, "Aceptar", move || {
            let p = path();
            fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
            gio::File::for_path(p)
                .replace_contents(
                    LANGUAGES[dd.selected() as usize].0.as_bytes(),
                    None,
                    false,
                    gio::FileCreateFlags::PRIVATE,
                    gio::Cancellable::NONE,
                )
                .map_err(|e| e.to_string())?;
            if dd.selected() != initial && let Some(win) = window.upgrade() {
                helion_core::language_saved(&win);
            }
            Ok(())
        })
    }
}
#[test]
fn catalogs() {
    let reference = catalog("en");
    for (code, _) in &LANGUAGES[1..] {
        let d = catalog(code);
        for key in reference.keys() {
            assert!(d.get(key).is_some_and(|v| !v.trim().is_empty()), "{code} {key}");
        }
        for key in [
            "Módulo",
            "Abrir código…",
            "Original",
            "Traducción por línea",
            "Instrucciones",
            "Sin traducir",
            "Solo lectura. El código no se ejecuta ni se guarda en las copias del libro.",
            "Abre un archivo de código o un libro con macros para comenzar.",
        ] {
            assert!(
                d.get(key).is_some_and(|v| !v.trim().is_empty()),
                "{code} {key}"
            );
        }
        for &(tab, items) in ribbon::TABS {
            for &key in items.iter().chain([&tab]) {
                if !matches!(key, "|" | "%") {
                    assert!(
                        d.get(key).is_some_and(|v| !v.trim().is_empty()),
                        "{code} {key}"
                    )
                }
            }
        }
    }
}

pub fn configure() {
    // Called during single-threaded startup, before GTK initializes gettext.
    unsafe { std::env::set_var("LANGUAGE", current_language()) };
    helion_core::localize(tr);
    helion_core::home::register_language(helion_core::home::Language {
        choices: &LANGUAGES,
        current: || current_language().to_owned(),
        write: |code| {
            let p = path();
            fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
            gio::File::for_path(p)
                .replace_contents(
                    code.as_bytes(),
                    None,
                    false,
                    gio::FileCreateFlags::PRIVATE,
                    gio::Cancellable::NONE,
                )
                .map(|_| ())
                .map_err(|e| e.to_string())
        },
    });
}
