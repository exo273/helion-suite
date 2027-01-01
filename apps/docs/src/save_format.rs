use crate::tr;
use adw::prelude::*;
use std::path::Path;
pub fn extension<'a>(path: &Path, formats: &[&'a str]) -> Option<&'a str> {
    let suffix = path.extension()?.to_str()?;
    formats
        .iter()
        .copied()
        .find(|s| suffix.eq_ignore_ascii_case(s))
}
// The portal's save dialog doesn't reliably expose the user's selected filter.
pub async fn choose(
    win: &gtk::ApplicationWindow,
    formats: &[(&'static str, &str)],
    current: Option<&Path>,
) -> Option<&'static str> {
    let dialog = adw::AlertDialog::builder()
        .heading(tr("Guardar como"))
        .close_response("cancel")
        .build();
    dialog.add_response("cancel", tr("Cancelar"));
    let active = current
        .and_then(Path::extension)
        .and_then(|v| v.to_str())
        .unwrap_or(formats[0].0);
    for &(ext, label) in formats {
        dialog.add_response(ext, &format!("{label} · {}", ext.to_uppercase()));
        if active.eq_ignore_ascii_case(ext) {
            dialog.set_default_response(Some(ext));
            dialog.set_response_appearance(ext, adw::ResponseAppearance::Suggested);
        }
    }
    let choice = dialog.choose_future(Some(win)).await;
    formats.iter().find(|f| f.0 == choice.as_str()).map(|f| f.0)
}
