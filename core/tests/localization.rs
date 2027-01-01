use helion_core::messages_for;
use std::{collections::HashMap, fs, path::Path};

const LANGUAGES: &str = "en de fr it pt nl pl cs sv ro el uk ru";

#[test]
fn shared_catalogs_are_complete() {
    let en = messages_for("en");
    assert!(messages_for("es").is_empty());
    for code in LANGUAGES.split_whitespace() {
        let map = messages_for(code);
        assert_eq!(en.len(), map.len(), "{code}");
        for key in en.keys() {
            assert!(
                map.get(key).is_some_and(|s| !s.trim().is_empty()),
                "{code}: {key}"
            );
        }
        for key in [
            "Original protegido · Guarda una copia para conservar los cambios",
            "Guarda una copia",
            "Compartir texto por MCP",
            "Insertar cuadro en la diapositiva",
            "Abrir copia remota",
            "Importado en",
        ] {
            assert_ne!(map[key], key, "{code}: {key}");
        }
        assert!(
            map["Usa punto y coma o un rango como =A1:A20"].contains("=A1:A20"),
            "{code}"
        );
    }
}

// Check literal lookups separately from catalog parity. A key absent from
// every catalog would otherwise silently display the Spanish source text.
fn check_tree(root: &Path, messages: &HashMap<String, String>) {
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_tree(&path, messages);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path).unwrap();
            for (at, _) in source.match_indices("tr(") {
                if source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let Some(start) = source[at + 3..].trim_start().strip_prefix('"') else {
                    continue;
                };
                let Some((key, _)) = start.split_once('"') else {
                    continue;
                };
                if !matches!(key, "Helion Slides" | "Helion Sheets") {
                    assert!(messages.contains_key(key), "{}: {key}", path.display());
                }
            }
        }
    }
}

#[test]
fn literal_lookups_have_english_entries() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let shared = messages_for("en");
    check_tree(&root.join("src"), &shared);
    for name in ["docs", "sheets", "slides", "notes"] {
        let app = root.join("../apps").join(name);
        let mut map = shared.clone();
        let local: HashMap<String, String> =
            serde_json::from_slice(&fs::read(app.join("locales/en.json")).unwrap()).unwrap();
        map.extend(local);
        check_tree(&app.join("src"), &map);
    }
}
