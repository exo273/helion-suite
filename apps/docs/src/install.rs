// Per-user installation. No global MIME preferences are changed.
use super::*;
use std::os::unix::fs::PermissionsExt;
pub fn run() -> std::io::Result<()> {
    let base = glib::user_data_dir();
    let dir = glib::home_dir().join(".local/bin");
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!(".docs-{}", glib::uuid_string_random()));
    let bin = dir.join("helion-docs");
    fs::copy(std::env::current_exe()?, &tmp)?;
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))?;
    fs::rename(tmp, &bin)?;
    for name in ["hicolor", "TahoeFino"] {
        let theme = base.join("icons").join(name);
        if name != "hicolor" && !theme.is_dir() {
            continue;
        }
        let apps = theme.join("scalable/apps");
        fs::create_dir_all(&apps)?;
        fs::write(
            apps.join(format!("{ID}.svg")),
            if name == "TahoeFino" {
                include_bytes!("../helion-docs-sticker.svg").as_slice()
            } else {
                include_bytes!("../helion-docs.svg").as_slice()
            },
        )?;
        if theme.join("index.theme").exists() {
            let _ = std::process::Command::new("gtk-update-icon-cache")
                .arg("-f")
                .arg(theme)
                .status();
        }
    }
    let apps = base.join("applications");
    fs::create_dir_all(&apps)?;
    fs::write(
        apps.join(format!("{ID}.desktop")),
        include_str!("../helion-docs.desktop")
            .replace("Exec=helion-docs", &format!("Exec=\"{}\"", bin.display())),
    )?;
    let _ = std::process::Command::new("update-desktop-database")
        .arg(apps)
        .status();
    fs::create_dir_all(data())?;
    if !data().join("Bienvenida.docx").exists() {
        fs::write(
            data().join("Bienvenida.docx"),
            include_bytes!("../Bienvenida.docx"),
        )?;
    }
    println!("Helion Docs instalado en {}", bin.display());
    Ok(())
}
