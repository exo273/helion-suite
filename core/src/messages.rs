use std::collections::HashMap;

/// Shared UI strings. App-specific wording takes priority when catalogs overlap.
/// Spanish is the source language, so its lookups return the original text.
pub fn messages_for(language: &str) -> HashMap<String, String> {
    let json = match language {
        "en" => include_str!("../locales/en.json"),
        "fr" => include_str!("../locales/fr.json"),
        "de" => include_str!("../locales/de.json"),
        "pt" => include_str!("../locales/pt.json"),
        "it" => include_str!("../locales/it.json"),
        "nl" => include_str!("../locales/nl.json"),
        "pl" => include_str!("../locales/pl.json"),
        "ro" => include_str!("../locales/ro.json"),
        "cs" => include_str!("../locales/cs.json"),
        "sv" => include_str!("../locales/sv.json"),
        "el" => include_str!("../locales/el.json"),
        "uk" => include_str!("../locales/uk.json"),
        "ru" => include_str!("../locales/ru.json"),
        _ => return HashMap::new(),
    };
    serde_json::from_str(json).expect("embedded Helion UI catalog")
}
