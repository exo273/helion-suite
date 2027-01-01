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
    glib::user_config_dir().join("helion-docs/language")
}
fn current_language() -> &'static str {
    let saved = fs::read_to_string(path()).unwrap_or_default();
    LANGUAGES
        .iter()
        .find(|(code, _)| *code == saved.trim())
        .map_or("en", |(code, _)| *code)
}

pub fn document_language() -> &'static str {
    match current_language() {
        "es" => "es-ES",
        "fr" => "fr-FR",
        "de" => "de-DE",
        "it" => "it-IT",
        "pt" => "pt-PT",
        "nl" => "nl-NL",
        "pl" => "pl-PL",
        "sv" => "sv-SE",
        "cs" => "cs-CZ",
        "ro" => "ro-RO",
        "el" => "el-GR",
        "uk" => "uk-UA",
        "ru" => "ru-RU",
        _ => "en-US",
    }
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
    M.get_or_init(|| catalog(current_language()))
        .get(s)
        .map_or(s, String::as_str)
}
pub fn shortcut(s: &str) -> String {
    ["Mayús", "Intro", "flechas", "rueda"]
        .iter()
        .fold(s.into(), |s, k| s.replace(k, tr(k)))
}
impl Ui {
    pub fn language_dialog(self: &Rc<Self>) {
        let (w, body) = self.dialog("Idioma de la interfaz");
        let current = current_language();
        let drop = gtk::DropDown::from_strings(&LANGUAGES.map(|(_, name)| name));
        drop.set_selected(
            LANGUAGES
                .iter()
                .position(|(k, _)| *k == current.trim())
                .unwrap_or(0) as u32,
        );
        drop.update_property(&[gtk::accessible::Property::Label(tr("Idioma"))]);
        body.append(&picker::languages(&drop));
        let note = label(
            "Cierra y vuelve a abrir la aplicación para usar el nuevo idioma.",
            "dim-label",
        );
        note.set_wrap(true);
        note.set_max_width_chars(40);
        body.append(&note);
        let initial = drop.selected();
        self.apply(&w, &body, move |u| {
            if let Err(e) = files::atomic(&path(), LANGUAGES[drop.selected() as usize].0.as_bytes())
            {
                u.error(&e);
                return false;
            }
            if drop.selected() != initial {
                helion_core::language_saved(&u.win);
            }
            true
        })
    }
}
#[test]
fn all_languages() {
    let en = catalog("en");
    assert!(en.len() > 150);
    assert!(catalog("es").is_empty());
    for (k, _) in &LANGUAGES[1..] {
        let c = catalog(k);
        for key in en
            .keys()
            .map(String::as_str)
            .chain(crate::review::KEYS.iter().map(|v| v.0))
        {
            assert!(
                c.get(key)
                    .is_some_and(|t| !t.trim().is_empty() && t.len() < 600),
                "{k} {key}"
            );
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
