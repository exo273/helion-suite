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

pub fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    a == b
        || matches!((a.metadata(),b.metadata()),(Ok(x),Ok(y)) if x.dev()==y.dev() && x.ino()==y.ino())
}
#[test]
fn protect_original_and_aliases() {
    use std::fs;
    let dir = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
    fs::create_dir(&dir).unwrap();
    let original = dir.join("original");
    fs::write(&original, "untouched").unwrap();
    fs::hard_link(&original, dir.join("alias")).unwrap();
    std::os::unix::fs::symlink(&original, dir.join("link")).unwrap();
    for name in ["original", "alias", "link"] {
        assert!(same_file(&original, &dir.join(name)));
    }
    assert!(!same_file(&original, &dir.join("copy")));
    fs::remove_dir_all(dir).unwrap();
}
