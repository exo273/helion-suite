use gtk::{gio, glib, prelude::*};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};
pub mod appearance;
pub mod updates;
pub mod cli;
pub mod publish;
pub mod dictionaries;
pub mod styles;
pub mod cloud;
pub mod mcp;
pub mod panel;
pub mod providers;
type Res<T> = Result<T, String>;
static TRANSLATE: std::sync::OnceLock<fn(&str) -> &str> = std::sync::OnceLock::new();
pub fn localize(f: fn(&str) -> &str) {
    let _ = TRANSLATE.set(f);
}
fn tr(s: &str) -> &str {
    TRANSLATE.get().map_or(s, |f| f(s))
}
#[cfg(test)]
fn cfg() -> PathBuf {
    thread_local! {static TEMP:PathBuf=std::env::temp_dir().join(glib::uuid_string_random().as_str());}
    TEMP.with(Clone::clone)
}
#[cfg(not(test))]
fn cfg() -> PathBuf {
    glib::user_config_dir().join("helion-core")
}
fn save(path: &Path, bytes: &[u8]) -> Res<()> {
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    gio::File::for_path(path)
        .replace_contents(
            bytes,
            None,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}
pub mod home;

/// Language catalogs are loaded once per process. Only notify after saving.
pub fn language_saved(widget: &impl IsA<gtk::Widget>) {
    if let Some(parent) = widget.root().and_downcast::<gtk::Window>() {
        gtk::AlertDialog::builder()
            .buttons([tr("Cerrar")])
            .default_button(0)
            .cancel_button(0)
            .message(tr("Guardado"))
            .detail(tr("Cierra y vuelve a abrir la aplicación para usar el nuevo idioma."))
            .build()
            .show(Some(&parent));
    }
}
pub mod visual_odf;
mod messages;
pub use messages::messages_for;
pub mod documents;
