//! Keep one user timer. The legacy global setting is imported only once.
use super::*;
use std::collections::BTreeMap;
pub type Policy = BTreeMap<String, String>;
pub fn local_bin(app: &str) -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap())
        .join(".local/bin")
        .join(format!("helion-{}", app.to_ascii_lowercase()))
}
pub fn read() -> Result<Policy> {
    let path = root().join("automatic.json");
    if path.exists() {
        return Ok(serde_json::from_slice(&fs::read(path)?)?);
    }
    Ok(APPS
        .into_iter()
        .filter(|a| installed(a) && auto())
        .map(|a| (a.into(), "managed".into()))
        .collect())
}
pub fn save(policy: Policy) -> Result<()> {
    let path = root().join("automatic.json");
    let previous = read()?;
    let enabled = !policy.is_empty();
    write_atomic(&path, serde_json::to_vec(&policy)?)?;
    if let Err(err) = timer(enabled) {
        write_atomic(&path, serde_json::to_vec(&previous)?)?;
        return Err(err);
    }
    Ok(())
}
pub fn set(app: &str, mode: &str) -> Result<()> {
    let mut policy = read()?;
    match mode {
        "off" => {
            policy.remove(app);
        }
        "managed" if installed(app) => {
            policy.insert(app.into(), mode.into());
        }
        version if app != "CLI" && local_bin(app).is_file() && !installed(app) => {
            semver::Version::parse(version)?;
            policy.insert(app.into(), version.into());
        }
        _ => return Err("Unknown installation".into()),
    }
    save(policy)
}
pub fn selected(policy: &Policy) -> Vec<&'static str> {
    APPS.into_iter()
        .filter(|a| match policy.get(*a).map(String::as_str) {
            Some("managed") => installed(a),
            Some(version) => semver::Version::parse(version).is_ok() && local_bin(a).is_file(),
            None => false,
        })
        .collect()
}
