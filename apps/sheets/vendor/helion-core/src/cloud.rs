use super::*;
pub fn hash(data: &[u8]) -> String {
    glib::compute_checksum_for_data(glib::ChecksumType::Sha256, data)
        .unwrap()
        .to_string()
}
#[derive(Debug, PartialEq)]
pub enum Plan {
    Same,
    Push,
    Pull,
    Conflict,
}
pub fn plan(base: &str, local: &str, remote: &str, empty: bool) -> Plan {
    if local == remote {
        Plan::Same
    } else if local == base || empty {
        Plan::Pull
    } else if remote == base {
        Plan::Push
    } else {
        Plan::Conflict
    }
}
pub fn folder(s: &str) -> Res<gio::File> {
    let s = s.trim();
    if s.starts_with('/') {
        return Ok(gio::File::for_path(s));
    }
    let addr = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("davs://"))
        .ok_or(tr("Usa la URL HTTPS de WebDAV o selecciona una carpeta."))?;
    if addr.starts_with('/') || addr.is_empty() || addr.contains(['?', '#', '@']) {
        return Err(tr("Usa una URL WebDAV sin contraseña ni parámetros.").into());
    }
    Ok(gio::File::for_uri(&format!("davs://{addr}")))
}
use serde::{Deserialize, Serialize};
#[derive(Default, Serialize, Deserialize)]
struct Link {
    folder: String,
    base: String,
    auto: bool,
}
fn record(path: &Path) -> PathBuf {
    cfg()
        .join("sync")
        .join(hash(path.as_os_str().as_encoded_bytes()))
}
fn load(path: &Path) -> Link {
    std::fs::read(record(path))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub fn preferred() -> String {
    std::fs::read_to_string(cfg().join("nextcloud")).unwrap_or_default()
}
pub fn prefer(s: &str) -> Res<()> {
    folder(s)?;
    save(&cfg().join("nextcloud"), s.as_bytes())
}
pub(crate) fn linked(path: &Path) -> bool {
    !load(path).folder.is_empty()
}
pub fn settings(path: &Path) -> (String, bool) {
    let l = load(path);
    (
        if l.folder.is_empty() {
            preferred()
        } else {
            l.folder
        },
        l.auto,
    )
}
pub fn pause(path: &Path) -> Res<()> {
    let mut l = load(path);
    l.auto = false;
    save(&record(path), &serde_json::to_vec(&l).unwrap())
}
pub fn history(path: &Path) -> PathBuf {
    (if cfg!(test) {
        cfg()
    } else {
        glib::user_data_dir()
    })
    .join("helion-core/history")
    .join(hash(path.as_os_str().as_encoded_bytes()))
}
fn archive(path: &Path, data: &[u8], digest: &str) -> Res<PathBuf> {
    let dir = history(path);
    let p = dir
        .join(digest)
        .with_extension(path.extension().unwrap_or_default());
    if !p.exists() {
        save(&p, data)?;
    }
    Ok(p)
}
pub struct Incoming {
    pub copy: PathBuf,
    pub remote: String,
    pub local: String,
}
pub enum Outcome {
    Done(&'static str),
    Review(Incoming),
}
pub async fn sync(
    path: &Path,
    destination: &str,
    auto: bool,
    overwrite: Option<&Incoming>,
) -> Res<Outcome> {
    let folder = folder(destination)?;
    let file = folder.child(path.file_name().ok_or("Guarda el archivo primero")?);
    let src = gio::File::for_path(path);
    if src.equal(&file) {
        return Err("El archivo ya está en esa carpeta. Usa el cliente de Nextcloud.".into());
    }
    let old = load(path);
    let base = if old.folder == destination {
        old.base.as_str()
    } else {
        ""
    };
    let (local, _) = src
        .load_contents_future()
        .await
        .map_err(|e| e.to_string())?;
    let a = hash(&local);
    let mut message = "Todo al día";
    match file.load_contents_future().await {
        Err(e) if e.matches(gio::IOErrorEnum::NotFound) => {
            if !base.is_empty() || overwrite.is_some() {
                return Err("Archivo remoto ausente. Revisa la carpeta antes de continuar.".into());
            }
            let stream = file
                .create_future(gio::FileCreateFlags::PRIVATE, glib::Priority::DEFAULT)
                .await
                .map_err(|e| e.to_string())?;
            let (_, _, error) = stream
                .write_all_future(local.to_vec(), glib::Priority::DEFAULT)
                .await
                .map_err(|(_, e)| e.to_string())?;
            stream
                .close_future(glib::Priority::DEFAULT)
                .await
                .map_err(|e| e.to_string())?;
            if let Some(e) = error {
                return Err(e.to_string());
            }
            message = "Archivo subido";
        }
        Err(e) => return Err(e.to_string()),
        Ok((remote, tag)) => {
            let b = hash(&remote);
            let action = plan(base, &a, &b, false);
            if matches!(action, Plan::Pull | Plan::Conflict) && overwrite.is_none() {
                let copy = archive(path, &remote, &b)?;
                return Ok(Outcome::Review(Incoming {
                    copy,
                    remote: b,
                    local: a,
                }));
            }
            if let Some(review) = overwrite
                && (review.remote != b || review.local != a)
            {
                return Err("Hay cambios nuevos. Sincroniza otra vez.".into());
            }
            if action != Plan::Same {
                let tag = tag.ok_or("El servidor no admite verificación de versiones")?;
                archive(path, &remote, &b)?;
                file.replace_contents_future(
                    local.to_vec(),
                    Some(&tag),
                    false,
                    gio::FileCreateFlags::PRIVATE,
                )
                .await
                .map_err(|(_, e)| e.to_string())?;
                message = "Cambios subidos";
            }
        }
    }
    let link = Link {
        folder: destination.to_string(),
        base: a,
        auto,
    };
    save(&record(path), &serde_json::to_vec(&link).unwrap())?;

    Ok(Outcome::Done(message))
}
/// Use the desktop keyring rather than storing credentials with a link.
pub async fn mount(dir: &gio::File, win: Option<&gtk::Window>) -> Res<()> {
    if dir.has_uri_scheme("davs") {
        let op = win.map(|w| gtk::MountOperation::new(Some(w)));
        if let Err(e) = dir
            .mount_enclosing_volume_future(gio::MountMountFlags::NONE, op.as_ref())
            .await
            && !e.matches(gio::IOErrorEnum::AlreadyMounted)
        {
            return Err(e.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decisions() {
        assert!(folder("http://example.com").is_err());
        assert!(folder("https://user@example.com").is_err());
        assert_eq!(plan("a", "b", "c", false), Plan::Conflict);
        assert_eq!(plan("a", "b", "a", false), Plan::Push);
        assert_eq!(plan("a", "a", "b", false), Plan::Pull);
    }
    #[test]
    fn round_trip() {
        let root = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        let dest = root.join("remote");
        let path = root.join("sample.docx");
        let other = dest.join("sample.docx");
        std::fs::create_dir_all(&dest).unwrap();
        let uri = dest.to_str().unwrap();
        let ctx = glib::MainContext::new();
        ctx.with_thread_default(|| {
            ctx.block_on(async {
                save(&path, b"first").unwrap();
                sync(&path, uri, true, None).await.unwrap();
                assert_eq!(std::fs::read(&other).unwrap(), b"first");
                assert!(settings(&path).1);
                save(&path, b"next").unwrap();
                sync(&path, uri, true, None).await.unwrap();
                save(&other, b"remote edit").unwrap();
                let Outcome::Review(v) = sync(&path, uri, true, None).await.unwrap() else {
                    panic!()
                };
                assert_eq!(std::fs::read(&v.copy).unwrap(), b"remote edit");
                assert_eq!(std::fs::read(&path).unwrap(), b"next");
                save(&other, b"newer").unwrap();
                assert!(sync(&path, uri, true, Some(&v)).await.is_err());
                pause(&path).unwrap();
                assert!(!settings(&path).1);
            })
        })
        .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        std::fs::remove_dir_all(cfg()).unwrap();
    }
}
