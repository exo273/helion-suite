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
#[derive(serde::Serialize, serde::Deserialize, Clone)]
#[serde(default)]
pub struct Preferences {
    pub language: String,
    pub dictionary: String,
    pub enabled: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: "en".into(),
            dictionary: "en_US".into(),
            enabled: true,
        }
    }
}
fn path() -> PathBuf {
    glib::user_config_dir().join("helion-slides/language.json")
}
impl Preferences {
    pub fn load() -> Self {
        std::fs::read(path())
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        model::atomic(&path(), &serde_json::to_vec_pretty(self)?)
    }
}
type Catalog = HashMap<String, String>;
fn catalog(code: &str) -> Catalog {
    let data = match code {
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
    let local: Catalog = serde_json::from_str(data).expect("Invalid translation catalog");
    messages.extend(local);
    messages
}
static LOCALE: OnceLock<(String, Catalog)> = OnceLock::new();
pub fn init() {
    let prefs = Preferences::load();
    let code = LANGUAGES
        .iter()
        .find(|(code, _)| *code == prefs.language)
        .unwrap_or(&LANGUAGES[1])
        .0;
    let _ = LOCALE.set((code.into(), catalog(code)));
}
pub fn language() -> &'static str {
    LOCALE.get().map_or("en", |x| &x.0)
}
pub fn tr(source: &str) -> &str {
    LOCALE
        .get()
        .and_then(|x| x.1.get(source))
        .map_or(source, String::as_str)
}
#[test]
fn complete_catalogs() {
    let en = catalog("en");
    assert!(en.len() > 150);
    for (code, _) in &LANGUAGES[1..] {
        let d = catalog(code);
        assert_eq!(d.len(), en.len(), "{code}");
        for key in en.keys() {
            assert!(
                d.get(key).is_some_and(|s| !s.trim().is_empty()),
                "{code}: {key}"
            )
        }
    }
}

pub fn configure() {
    helion_core::localize(tr);
    helion_core::home::register_language(helion_core::home::Language {
        choices: &LANGUAGES,
        current: || Preferences::load().language,
        write: |code| {
            let mut prefs = Preferences::load();
            if prefs.dictionary.split('_').next()==Some(prefs.language.as_str())
                && let Some(next)=helion_core::dictionaries::resolve(&crate::spell::dictionaries(),code){
                prefs.dictionary=next.to_owned();
            }
            prefs.language = code.to_owned();
            prefs.save().map_err(|e| e.to_string())
        },
    });
}
