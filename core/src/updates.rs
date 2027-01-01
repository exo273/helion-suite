//! The UI only checks metadata. Package verification and replacement belong to the installer.
use super::*;
use soup::prelude::SessionExt;
use std::{process::Command, sync::OnceLock};
static APP: OnceLock<(&str, &str)> = OnceLock::new();
pub fn register(app: &'static str, version: &'static str) {
    let _ = APP.set((app, version));
}
fn directory() -> PathBuf {
    glib::home_dir().join(".local/share/helion-suite-installer")
}
fn manager() -> PathBuf {
    directory().join("helion-installer")
}
fn mode(app: &str, version: &'static str) -> Option<&'static str> {
    if Path::new("/.flatpak-info").exists() || !manager().is_file() {
        return None;
    }
    let managed = directory().join(format!("{app}.AppImage"));
    if managed.is_file() {
        return std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|p| p == &managed)
            .map(|_| "managed");
    }
    let local = glib::home_dir().join(format!(".local/bin/helion-{}", app.to_lowercase()));
    let path = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    (path.as_ref() == Some(&local)).then_some(version)
}
async fn command(
    app: &'static str,
    verb: &'static str,
    arg: Option<&'static str>,
) -> Option<String> {
    gio::spawn_blocking(move || {
        let mut c = Command::new(manager());
        c.args([verb, app]);
        if let Some(a) = arg {
            c.arg(a);
        }
        let r = c.output().ok()?;
        r.status
            .success()
            .then(|| String::from_utf8_lossy(&r.stdout).trim().to_owned())
    })
    .await
    .ok()
    .flatten()
}
async fn latest(app: &'static str, managed: bool) -> Option<semver::Version> {
    if managed {
        if let Some(v) = command(app, "--check", None)
            .await
            .and_then(|v| v.parse().ok())
        {
            return Some(v);
        }
    }
    // Standalone and sandbox builds may read version information, never execute it.
    let session = soup::Session::new();
    session.set_timeout(15);
    let req = soup::Message::new("GET", "https://gethelion.app/updates/v1/channel.json").ok()?;
    req.set_flags(soup::MessageFlags::NO_REDIRECT);
    let data = session
        .send_and_read_future(&req, glib::Priority::DEFAULT)
        .await
        .ok()?;
    if req.status_code() != 200 || data.len() > 65536 {
        return None;
    }
    let envelope: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let payload: serde_json::Value = serde_json::from_str(envelope["payload"].as_str()?).ok()?;
    let file = payload["files"]
        .as_array()?
        .iter()
        .find(|f| f["app"] == app && f["arch"] == std::env::consts::ARCH)?;
    file["version"].as_str()?.parse().ok()
}
pub fn append(parent: &gtk::Box) {
    let Some(&(app, version)) = APP.get() else {
        return;
    };
    let mode = mode(app, version);
    let heading = gtk::Label::builder()
        .label(format!("Helion {app} · {version}"))
        .xalign(0.)
        .build();
    heading.add_css_class("heading");
    parent.append(&heading);
    let line = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let daily = gtk::CheckButton::with_label(tr("Actualizaciones automáticas"));
    daily.set_sensitive(false);
    daily.set_hexpand(true);
    let check = gtk::Button::with_label(tr("Buscar actualizaciones"));
    line.append(&daily);
    check.set_halign(gtk::Align::Start);
    line.append(&check);
    parent.append(&line);
    let hint = gtk::Label::builder()
        .xalign(0.)
        .wrap(true)
        .max_width_chars(56)
        .build();
    hint.add_css_class("dim-label");
    let fallback = if Path::new("/.flatpak-info").exists() {
        "Flatpak"
    } else {
        "Helion Suite Installer ≥ 0.2"
    };
    hint.set_text(match mode{
 Some("managed")=>"gethelion.app",
 Some(_)=>tr("Las nuevas versiones reemplazarán el ejecutable local por un AppImage. Se conservará una copia del original."),
 None=>fallback});
    parent.append(&hint);
    let status = gtk::Label::builder()
        .xalign(0.)
        .wrap(true)
        .visible(false)
        .build();
    parent.append(&status);
    let download = gtk::LinkButton::with_label(
        "https://gethelion.app/downloads/#installer",
        "gethelion.app ↗",
    );
    download.set_halign(gtk::Align::Start);
    download.set_visible(false);
    parent.append(&download);
    if let Some(kind) = mode {
        glib::spawn_future_local(async move {
            match command(app, "--auto-status", None).await.as_deref() {
                Some(value @ ("on" | "off")) => daily.set_active(value == "on"),
                _ => {
                    hint.set_text(fallback);
                    return;
                }
            }
            daily.set_sensitive(true);
            daily.connect_toggled(move |button| {
                if !button.is_sensitive() {
                    return;
                }
                let desired = button.is_active();
                let button = button.clone();
                let hint = hint.clone();
                button.set_sensitive(false);
                glib::spawn_future_local(async move {
                    if command(app, "--set-auto", Some(if desired { kind } else { "off" }))
                        .await
                        .is_none()
                    {
                        button.set_active(!desired);
                        hint.set_text(&format!("{} · systemd --user", tr("No se pudo guardar.")));
                    }
                    button.set_sensitive(true);
                });
            });
        });
    }
    check.connect_clicked(move |button| {
        button.set_sensitive(false);
        download.set_visible(false);
        status.set_visible(true);
        status.set_text("…");
        let button = button.clone();
        let status = status.clone();
        let download = download.clone();
        glib::spawn_future_local(async move {
            match latest(app, mode.is_some()).await {
                Some(v) if semver::Version::parse(version).is_ok_and(|old| v > old) => {
                    status.set_text(&format!("{} · {v}", tr("Actualización disponible")));
                    download.set_visible(true)
                }
                Some(_) => status.set_text(tr("La aplicación está al día.")),
                None => status.set_text(tr("No se pudieron buscar actualizaciones.")),
            }
            button.set_sensitive(true);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Needs GTK, an isolated HOME, a test installer and network"]
    fn manual_check_while_disabled() {
        gtk::init().unwrap();
        register("Docs", "1.0.0-rc.58");
        let parent = gtk::Box::new(gtk::Orientation::Vertical, 0);
        append(&parent);
        let row = parent.first_child().unwrap().next_sibling().unwrap();
        let daily = row
            .first_child()
            .unwrap()
            .downcast::<gtk::CheckButton>()
            .unwrap();
        let check = row.last_child().unwrap().downcast::<gtk::Button>().unwrap();
        let status = parent
            .last_child()
            .unwrap()
            .prev_sibling()
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap();
        let wait = |widget: &gtk::Widget| {
            let ctx = glib::MainContext::default();
            let start = std::time::Instant::now();
            while !widget.is_sensitive() {
                assert!(start.elapsed().as_secs() < 30);
                ctx.iteration(false);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        wait(daily.upcast_ref());
        assert!(!daily.is_active());
        check.emit_clicked();
        wait(check.upcast_ref());
        assert_eq!(status.text(), "La aplicación está al día.");
        assert!(!daily.is_active());
    }
}
