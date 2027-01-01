use crate::i18n::tr;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

fn is_default<T: Default + PartialEq>(x: &T) -> bool {
    *x == T::default()
}
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub local_id: String,
    pub blocks: Vec<(i32, crate::blocks::Block)>,
    pub parent: Option<usize>,
    pub card: bool,
    pub colors: [Option<String>; 4],
    #[serde(skip_serializing_if = "is_default")]
    pub crop: crate::cover::Crop,
    #[serde(skip_serializing_if = "is_default")]
    pub font_size: u8,
    #[serde(skip_serializing_if = "is_default")]
    pub leading: u8,
    #[serde(skip_serializing_if = "is_default")]
    pub backdrop: u8,
    pub pinned_cover: bool,
    pub space: usize,
    pub theme: usize,
    pub font: usize,
    pub wide: bool,
    pub landscape: usize,
    pub modified: i64,
    #[serde(default)]
    pub image: Option<PathBuf>,
    pub title: String,
    pub text: String,
    pub styles: Vec<(String, i32, i32)>,
    pub folder: String,
    pub favorite: bool,
    pub trash: bool,
    pub cover: bool,
}
impl Page {
    pub fn name(&self) -> &str {
        if self.title.trim().is_empty() {
            tr("Sin título")
        } else {
            self.title.trim()
        }
    }
    pub fn welcome() -> Self {
        Self::welcome_in(crate::i18n::language())
    }
    fn welcome_in(code: &str) -> Self {
        let catalog = crate::i18n::catalog(code);
        let tr = |key: &'static str| catalog.get(key).map_or(key, String::as_str);
        let spanish = "Este es tu espacio para escribir, ordenar ideas y darles forma. Todo lo que crees aquí se guarda en tu equipo.

Una página en blanco
Pulsa Ctrl + N para empezar. Escribe el título y pulsa Intro para pasar al texto. Puedes organizar tus páginas en carpetas desde el panel derecho.

Prueba el editor
☐  Selecciona estas palabras y elige un color.
☐  Pulsa la casilla para marcar esta tarea.
☐  Oculta los paneles laterales para escribir sin distracciones.

Las buenas ideas suelen empezar con una sola línea.";
        let text = if code == "es" {
            spanish.to_owned()
        } else {
            format!(
                "{}\n\n{}\nCtrl + N · {}\n\n{}\n☐  {}. {}\n☐  {}\n☐  {}\n\n{}",
                tr("Todo lo que crees aquí se guarda en tu equipo."),
                tr("Una página en blanco"),
                tr("Nueva página"),
                tr("Prueba el editor"),
                tr("Selecciona estas palabras"),
                tr("Elige un color."),
                tr("Pulsa la casilla para marcar esta tarea."),
                tr("Oculta los paneles laterales para escribir sin distracciones."),
                tr("Las buenas ideas suelen empezar con una sola línea.")
            )
        };
        let mut p = Page {
            title: tr("Bienvenido a Helion Notes").into(),
            text,
            cover: true,
            folder: tr("Personal").into(),
            ..Default::default()
        };
        for (tag, s) in [
            ("h2", "Una página en blanco"),
            ("h2", "Prueba el editor"),
            ("bold", "Ctrl + N"),
            ("purple", "Selecciona estas palabras"),
            (
                "quote",
                "Las buenas ideas suelen empezar con una sola línea.",
            ),
        ] {
            let s = tr(s);
            let Some(at) = p.text.find(s) else { continue };
            let i = p.text[..at].chars().count() as i32;
            p.styles.push((tag.into(), i, i + s.chars().count() as i32));
        }
        p
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Library {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<crate::spaces::Settings>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub next_binding: usize,
    #[serde(default)]
    pub shared: Vec<usize>,
    #[serde(default)]
    pub appearance: u32,
    #[serde(default)]
    pub palettes: Vec<(String, [String; 4])>,
    #[serde(default = "spaces")]
    pub spaces: Vec<String>,
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub compact: bool,
    pub pages: Vec<Page>,
    pub current: usize,
}
fn is_zero(n: &usize) -> bool {
    *n == 0
}
fn spaces() -> Vec<String> {
    vec![tr("Mi espacio").into()]
}
impl Library {
    // Only the pristine initial notebook can follow a locale change.
    // Never infer a template from its title or rewrite imported documents.
    pub fn localize_starter(&mut self) {
        if self.pages.len() != 1
            || self.spaces.len() != 1
            || self.pages[0].modified != 0
            || !self.shared.is_empty()
            || self.pages[0].title == tr("Bienvenido a Helion Notes")
        {
            return;
        }
        for (code, _) in crate::i18n::LANGUAGES {
            let mut original = Page::welcome_in(code);
            original.local_id.clone_from(&self.pages[0].local_id);
            if original != self.pages[0] {
                continue;
            }
            let catalog = crate::i18n::catalog(code);
            if self.spaces[0]
                != catalog
                    .get("Mi espacio")
                    .map_or("Mi espacio", String::as_str)
            {
                return;
            }
            let mut next = Page::welcome();
            next.local_id = original.local_id;
            self.pages[0] = next;
            self.spaces = spaces();
            break;
        }
    }

    pub fn load(file: &Path) -> io::Result<Self> {
        let bytes = match fs::read(file) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Ok(Self {
                    shared: vec![],
                    pages: vec![Page::welcome()],
                    current: 0,
                    spaces: spaces(),
                    settings: vec![],
                    next_binding: 0,
                    active: 0,
                    compact: false,
                    appearance: 0,
                    palettes: vec![],
                });
            }
            Err(e) => return Err(e),
        };
        Self::parse(&bytes)
    }
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        let lib: Self = serde_json::from_slice(bytes)?;
        if !lib.valid_bindings()
            || lib.active >= lib.spaces.len()
            || lib.pages.iter().any(|p| p.space >= lib.spaces.len())
            || lib.current >= lib.pages.len()
        {
            return Err(io::Error::other(tr("Índice de páginas inválido")));
        }
        if lib.pages.iter().enumerate().any(|(i, p)| {
            p.parent
                .is_some_and(|j| j >= i || lib.pages[j].space != p.space)
        }) {
            return Err(io::Error::other(tr("Jerarquía de páginas inválida")));
        }
        for p in &lib.pages {
            let mut prev = -1;
            let chars = p.text.chars().collect::<Vec<_>>();
            for (i, block) in &p.blocks {
                if *i <= prev || chars.get(*i as usize) != Some(&'\u{fffc}') {
                    return Err(io::Error::other(tr("Bloque mal ubicado")));
                }
                if let crate::blocks::Block::Table(rows) = block
                    && (rows.is_empty()
                        || rows.len() > 200
                        || rows[0].is_empty()
                        || rows[0].len() > 24
                        || rows.iter().any(|r| r.len() != rows[0].len()))
                {
                    return Err(io::Error::other(tr("Tabla inválida")));
                }
                prev = *i;
            }
        }
        Ok(lib)
    }
    pub fn save(&self, file: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec(self)?;
        atomic(file, &bytes)?;
        if file.file_name() == Some(std::ffi::OsStr::new("documentos.json")) {
            atomic(&file.with_file_name("recuperacion.json"), &bytes)?;
        }
        Ok(())
    }
}
pub fn atomic(file: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let dir = file.parent().unwrap();
    fs::create_dir_all(dir)?;
    let tmp = file.with_extension(format!("{}.tmp", gtk::glib::uuid_string_random()));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| {
        out.write_all(bytes)?;
        out.sync_all()?;
        fs::rename(&tmp, file)?;
        fs::File::open(dir)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

impl Page {
    pub fn html(&self) -> String {
        use gtk::glib::markup_escape_text as esc;
        let mut out = format!(
            "<!doctype html><html lang='{}'><meta charset='utf-8'><title>{}</title><style>table{{border-collapse:collapse;width:100%;margin:16px 0;white-space:pre-wrap}}td,th{{border:1px solid #cac7d9;text-align:left;padding:9px}}th{{background:#ede7ff}}body{{max-width:740px;margin:5em auto;padding:0 2em;font:17px/1.6 system-ui;color:#272437}}article{{white-space:pre-wrap;overflow-wrap:anywhere}}</style><h1>{}</h1><article>",
            crate::i18n::language(),
            esc(self.name()),
            esc(self.name())
        );
        let mut events = std::collections::BTreeMap::<i32, Vec<(bool, &str)>>::new();
        for (key, a, z) in &self.styles {
            events.entry(*a).or_default().push((true, key));
            events.entry(*z).or_default().push((false, key));
        }
        for (at, _) in &self.blocks {
            events.entry(*at).or_default();
            events.entry(*at + 1).or_default();
        }
        let mut active = std::collections::BTreeSet::new();
        let mut prev = 0;
        let data: Vec<_> = self.text.chars().collect();
        events.entry(data.len() as i32).or_default();
        let mut decoration = None;
        for (i, changes) in events {
            if i < 0 || i as usize > data.len() {
                continue;
            }
            let mut attrs = String::new();
            for &k in &active {
                attrs.push_str(match k {
                    "h1" => "font-size:1.65em;font-weight:bold;",
                    "h3" => "font-size:1.1em;font-weight:bold;",
                    "strong" => "font-weight:bold;",
                    "caption" => "font-size:0.82em;",

                    "center" => "display:block;text-align:center;",
                    "right" => "display:block;text-align:right;",
                    "indent" => "padding-left:2em;",
                    "h2" => "font-size:1.27em;font-weight:bold;",
                    "bold" => "font-weight:bold;",
                    "italic" => "font-style:italic;",
                    "quote" => "color:#805bc0;font-style:italic;",
                    "underline" => "text-decoration:underline;",
                    "strike" => "text-decoration:line-through;",
                    "code" => "font-family:monospace;",
                    _ => continue,
                });
            }
            let mut ink = None;
            let mut mark = None;
            for &k in &active {
                match crate::editor::paint(k) {
                    Some((true, c)) => mark = Some((c, k.starts_with("hl"))),
                    Some((false, c)) => ink = Some(c),
                    None => {}
                }
            }
            if let Some((c, true)) = mark {
                attrs += &format!("background:{c}66;")
            } else if let Some((c, false)) = mark {
                attrs += &format!("background:{c};");
                ink.get_or_insert(crate::editor::contrast(c));
            }
            if let Some(c) = ink {
                attrs += &format!("color:{c};");
            }
            let current = active.iter().find_map(|k| crate::decor::css(k));
            if current != decoration {
                if decoration.is_some() {
                    out += "</div>";
                }
                if let Some(css) = &current {
                    out += &format!("<div style='{css}'>");
                }
                decoration = current;
            }
            let piece = data[prev..i as usize].iter().collect::<String>();
            if let Some((_, block)) = self.blocks.iter().find(|(at, _)| *at == prev as i32) {
                out += &block.html()
            } else {
                out += &format!("<span style='{attrs}'>{}</span>", esc(&piece));
            }
            for (add, k) in changes {
                if add {
                    active.insert(k);
                } else {
                    active.remove(k);
                }
            }
            prev = i as usize;
        }
        if decoration.is_some() {
            out += "</div>"
        }
        out + "</article></html>"
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("helion-notes-{}", std::process::id()));
        let f = dir.join("pages.json");
        let mut l = Library::load(&f).unwrap();
        l.save(&f).unwrap();
        l = Library::load(&f).unwrap();
        assert_eq!(l.pages[0].title, tr("Bienvenido a Helion Notes"));
        l.pages.push(Page {
            title: "¡Día 🪻!".into(),
            favorite: true,
            ..Default::default()
        });
        l.current = 1;
        l.save(&f).unwrap();
        let x = Library::load(&f).unwrap();
        assert!(x.pages == l.pages && x.current == 1);
        fs::write(&f, "{").unwrap();
        assert!(Library::load(&f).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn only_untouched_starters_follow_language() {
    let mut lib =
        Library::load(&std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str()))
            .unwrap();
    for (lang, _) in crate::i18n::LANGUAGES {
        let mut page = Page::welcome_in(lang);
        page.local_id = "stable".into();
        lib.spaces[0] = crate::i18n::catalog(lang)
            .get("Mi espacio")
            .cloned()
            .unwrap_or("Mi espacio".into());
        lib.pages[0] = page.clone();
        lib.pages[0].text.push('!');
        lib.localize_starter();
        assert!(lib.pages[0].text.ends_with('!'));
        lib.pages[0] = page;
        lib.localize_starter();
        assert_eq!(lib.pages[0].text, Page::welcome().text, "{lang}");
        assert_eq!(lib.pages[0].local_id, "stable");
    }
}
