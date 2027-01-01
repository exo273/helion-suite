use super::*;
use std::{collections::BTreeMap, fs};
pub fn dictionaries(app: &str) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![
        glib::user_data_dir().join(app).join("dictionaries"),
        glib::user_data_dir().join("hunspell"),
    ];
    if let Some(paths) = std::env::var_os("DICPATH") {
        dirs.extend(std::env::split_paths(&paths).filter(|d| d.is_absolute()));
    }
    if let Some(appdir) = std::env::var_os("APPDIR") {
        dirs.push(PathBuf::from(appdir).join("usr/share/hunspell"));
    }
    for data in glib::system_data_dirs() {
        dirs.push(data.join("hunspell"));
        dirs.push(data.join("myspell/dicts"));
    }
    dirs.extend([
        PathBuf::from("/app/share/hunspell"),
        PathBuf::from("/run/host/usr/share/hunspell"),
        PathBuf::from("/usr/share/hunspell"),
        PathBuf::from("/usr/share/myspell/dicts"),
        PathBuf::from("/usr/share/myspell"),
    ]);
    dirs.extend(
        fs::read_dir("/opt/onlyoffice/desktopeditors/dictionaries")
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path()),
    );
    for root in [
        glib::user_data_dir().join("flatpak"),
        PathBuf::from("/var/lib/flatpak"),
    ] {
        let runtime = root
            .join("runtime/org.gnome.Platform.Locale")
            .join(std::env::consts::ARCH);
        for ver in fs::read_dir(runtime).into_iter().flatten().flatten() {
            for lang in fs::read_dir(ver.path().join("active/files"))
                .into_iter()
                .flatten()
                .flatten()
            {
                dirs.push(
                    lang.path()
                        .join("share")
                        .join(lang.file_name())
                        .join("hunspell"),
                );
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    for dir in dirs {
        if !seen.insert(dir.clone()) {
            continue;
        }
        for file in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = file.path();
            if !p.is_file() || p.extension().and_then(|x| x.to_str()) != Some("dic") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let code = stem.replace('-', "_");
            if !code
                .split('_')
                .all(|s| (2..=8).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic()))
                || code.starts_with("hyph_")
            {
                continue;
            }
            let aff = p.with_extension("aff");
            if std::io::BufRead::lines(std::io::BufReader::new(match fs::File::open(aff) {
                Ok(f) => f,
                Err(_) => continue,
            }))
            .take(80)
            .map_while(std::result::Result::ok)
            .any(|line| {
                line.trim_start_matches('\u{feff}')
                    .split_whitespace()
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
                    .eq_ignore_ascii_case("SET UTF-8")
            }) {
                out.entry(code).or_insert(p);
            }
        }
    }
    if !out.contains_key("es_ES")
        && let Ok(p) = bundled_spanish()
    {
        out.insert("es_ES".into(), p);
    }
    out
}

// Hunspell takes filenames. Only materialize the bundled pair when needed,
// outside the read-only app bundle and independently of the host locale.
pub fn bundled_spanish() -> Res<PathBuf> {
    let dir = glib::user_cache_dir().join("helion-core/hunspell/26.8.0.3");
    for (name, bytes) in [
        (
            "es_ES.aff",
            include_bytes!("../dictionaries/es_ES.aff").as_slice(),
        ),
        (
            "es_ES.dic",
            include_bytes!("../dictionaries/es_ES.dic").as_slice(),
        ),
    ] {
        let p = dir.join(name);
        if fs::metadata(&p).map(|m| m.len()).ok() != Some(bytes.len() as u64)
            || fs::read(&p).as_deref().ok() != Some(bytes)
        {
            save(&p, bytes)?;
        }
    }
    Ok(dir.join("es_ES.dic"))
}

pub fn resolve<'a>(dicts: &'a BTreeMap<String, PathBuf>, requested: &str) -> Option<&'a str> {
    let code = requested.split(['.', '@']).next()?.replace('-', "_");
    let lang = code.split('_').next()?;
    let same = |s: &&String| {
        s.split('_')
            .next()
            .is_some_and(|k| k.eq_ignore_ascii_case(lang))
    };
    dicts
        .keys()
        .find(|k| k.eq_ignore_ascii_case(&code))
        .or_else(|| dicts.keys().find(|k| k.eq_ignore_ascii_case(lang)))
        .or_else(|| dicts.keys().find(|k| same(k) && k.as_str() == "es_ES"))
        .or_else(|| dicts.keys().find(same))
        .map(String::as_str)
}

#[test]
fn regional_fallback() {
    let mut d = BTreeMap::new();
    for code in ["es_AR", "es_ES", "es_CL"] {
        d.insert(code.to_owned(), PathBuf::new());
    }
    assert_eq!(resolve(&d, "es-cl.UTF-8"), Some("es_CL"));
    assert_eq!(resolve(&d, "es-MX"), Some("es_ES"));
    assert_eq!(resolve(&d, "en-US"), None);
}
