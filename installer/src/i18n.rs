use std::{collections::HashMap, env, sync::OnceLock};

type Strings = HashMap<String, String>;

fn catalogs() -> &'static HashMap<String, Strings> {
    static ALL: OnceLock<HashMap<String, Strings>> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../locales.json")).expect("installer translations")
    })
}

fn language(locale: &str) -> &str {
    locale.split(['_', '-', '.', '@']).next().unwrap_or("en")
}

pub fn tr(source: &'static str) -> &'static str {
    static CURRENT: OnceLock<Option<&'static Strings>> = OnceLock::new();
    CURRENT
        .get_or_init(|| {
            let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
                .iter()
                .filter_map(|s| env::var(s).ok())
                .find(|s| !s.is_empty())?;
            catalogs().get(language(&locale))
        })
        .and_then(|messages| messages.get(source))
        .map_or(source, String::as_str)
}

#[test]
fn installer_languages() {
    assert_eq!(language("pt_BR.UTF-8"), "pt");
    assert_eq!(language("es-419"), "es");
    assert!(!catalogs().contains_key(language("C.UTF-8")));
    for code in "es fr de it pt nl pl sv cs ro el uk ru".split_whitespace() {
        let entries = &catalogs()[code];
        for call in include_str!("ui.rs").split("tr(\"").skip(1) {
            let key = call.split('"').next().unwrap();
            assert!(!entries[key].trim().is_empty(), "{code} {key}");
        }
        assert_eq!(entries.len(), 12);
    }
}
