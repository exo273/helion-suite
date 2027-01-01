mod i18n;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};
mod policy;
mod ui;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const APPS: [&str; 5] = ["Docs", "Sheets", "Slides", "Notes", "CLI"];
const BASE: &str = "https://gethelion.app/updates/v1";
const ARCH: &str = env::consts::ARCH;
#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}
#[derive(Deserialize)]
struct Catalog {
    serial: u64,
    files: Vec<Package>,
}
#[derive(Deserialize)]
struct Package {
    app: String,
    arch: String,
    file: String,
    size: u64,
    sha256: String,
    version: String,
}
fn root() -> PathBuf {
    PathBuf::from(env::var_os("HOME").expect("HOME")).join(".local/share/helion-suite-installer")
}
fn run(cmd: &mut Command) -> Result<()> {
    let result = cmd.output()?;
    if !result.status.success() {
        return Err(format!(
            "{:?}: {} {}",
            cmd.get_program(),
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(())
}
fn download(name: &str, to: &Path, max: u64) -> Result<()> {
    run(Command::new("curl")
        .args([
            "-q",
            "--fail",
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--connect-timeout",
            "15",
            "--max-time",
            "1800",
            "--retry",
            "2",
            "--max-filesize",
            &max.to_string(),
            "-o",
        ])
        .arg(to)
        .arg(format!("{BASE}/{name}")))
}
fn signed_catalog(dir: &Path, bytes: &[u8], floor: u64) -> Result<Catalog> {
    let e: Envelope = serde_json::from_slice(bytes)?;
    if e.signature.len() != 128 || !e.signature.is_ascii() {
        return Err("Invalid signature".into());
    }
    let sig = (0..128)
        .step_by(2)
        .map(|i| u8::from_str_radix(&e.signature[i..i + 2], 16))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    fs::write(dir.join("release.pub"), include_bytes!("../release.pub"))?;
    fs::write(dir.join("payload"), &e.payload)?;
    fs::write(dir.join("signature"), sig)?;
    run(Command::new("openssl").current_dir(dir).args([
        "pkeyutl",
        "-verify",
        "-pubin",
        "-inkey",
        "release.pub",
        "-rawin",
        "-in",
        "payload",
        "-sigfile",
        "signature",
    ]))?;
    let c: Catalog = serde_json::from_str(&e.payload)?;
    if c.serial < floor.max(58) {
        return Err("Outdated update channel".into());
    }
    for app in APPS {
        if app == "CLI" && c.serial < 60 {
            continue;
        }
        let ext = if app == "CLI" { "bin" } else { "AppImage" };
        let mut matching = c.files.iter().filter(|p| p.arch == ARCH && p.app == app);
        let p = matching.next().ok_or("Missing package")?;
        if matching.next().is_some()
            || p.file != format!("Helion-{app}-{}-{ARCH}.{ext}", p.version)
            || p.file.contains('/')
            || p.size == 0
        {
            return Err("Invalid package".into());
        }
    }
    Ok(c)
}
fn valid(path: &Path, p: &Package) -> Result<bool> {
    if !path.is_file() || fs::metadata(path)?.len() != p.size {
        return Ok(false);
    }
    let mut f = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 128 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        == p.sha256)
}
fn write_atomic(path: &Path, data: impl AsRef<[u8]>) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}
fn executable(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}
fn icon(name: &str) -> &'static [u8] {
    match name {
        "Docs" => include_bytes!("../../apps/docs/helion-docs.svg"),
        "Slides" => include_bytes!("../../apps/slides/helion-slides.svg"),
        "Sheets" => include_bytes!("../../apps/sheets/helion-sheets.svg"),
        "Notes" => include_bytes!("../../apps/notes/helion-notes.svg"),
        _ => include_bytes!("../../helion.svg"),
    }
}
fn link_cli(dir: &Path, bin: &Path) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    for name in ["helion", "helion-suite-cli"] {
        let path = dir.join(name);
        match std::os::unix::fs::symlink(bin, &path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if fs::read_link(&path).ok().as_deref() == Some(bin) {
                    return Ok(path);
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
    Err(format!("CLI command names already in use. Run {}", bin.display()).into())
}
fn launcher(name: &str, bin: &Path) -> Result<()> {
    let dir = root().parent().unwrap().join("applications");
    fs::create_dir_all(&dir)?;
    let svg = root().join(format!("{name}.svg"));
    write_atomic(&svg, icon(name))?;
    let exe = bin.to_str().ok_or("Invalid path")?;
    if exe.contains(['\n', '\r', '"', '`', '$', '\\', '%']) {
        return Err("Unsupported home path".into());
    }
    let args = if name == "Installer" { "" } else { " %F" };
    write_atomic(
        &dir.join(format!("helion-managed-{}.desktop", name.to_lowercase())),
        format!(
            "[Desktop Entry]\nType=Application\nName=Helion {name}\nExec=\"{exe}\"{args}\nIcon={}\nCategories=Office;\nTerminal=false\n",
            svg.display()
        ),
    )
}
fn timer(enable: bool) -> Result<()> {
    let units = PathBuf::from(env::var_os("HOME").unwrap()).join(".config/systemd/user");
    fs::create_dir_all(&units)?;
    let service = units.join("helion-update.service");
    let timer = units.join("helion-update.timer");
    if !enable && !timer.exists() {
        return Ok(());
    }
    if enable {
        write_atomic(
            &service,
            "[Unit]\nDescription=Helion Suite update\n[Service]\nType=oneshot\nExecStart=%h/.local/share/helion-suite-installer/helion-installer --scheduled\n",
        )?;
        write_atomic(
            &timer,
            "[Unit]\nDescription=Daily Helion Suite updates\n[Timer]\nOnCalendar=daily\nPersistent=true\nRandomizedDelaySec=30min\n[Install]\nWantedBy=timers.target\n",
        )?;
    }
    run(Command::new("systemctl").args(["--user", "daemon-reload"]))?;
    run(Command::new("systemctl").args([
        "--user",
        if enable { "enable" } else { "disable" },
        "--now",
        "helion-update.timer",
    ]))?;
    write_atomic(&root().join("auto"), if enable { "on" } else { "off" })
}
fn auto() -> bool {
    fs::read_to_string(root().join("auto")).as_deref().ok() == Some("on")
}
fn managed_bin(app: &str) -> PathBuf {
    if app == "CLI" {
        root().join("helion")
    } else {
        root().join(format!("{app}.AppImage"))
    }
}
fn installed(app: &str) -> bool {
    managed_bin(app).is_file()
}
fn locked() -> Result<File> {
    let dir = root();
    fs::create_dir_all(&dir)?;
    let lock = File::create(dir.join("lock"))?;
    lock.try_lock()?;
    Ok(lock)
}
fn catalog() -> Result<Catalog> {
    let dir = root();
    let channel = dir.join("channel.json");
    download("channel.json", &channel, 65536)?;
    let counter = dir.join("serial");
    let floor = if counter.exists() {
        fs::read_to_string(&counter)?.parse()?
    } else {
        58
    };
    let c = signed_catalog(&dir, &fs::read(channel)?, floor.max(60))?;
    write_atomic(&counter, c.serial.to_string())?;
    Ok(c)
}
#[derive(Clone, Copy)]
enum Choice {
    Keep,
    Set(bool),
}
fn apply(selected: Vec<&str>, automatic: Option<Choice>, report: impl Fn(String)) -> Result<()> {
    let _lock = locked()?;
    execute(selected, automatic, false, report)
}
fn execute(
    selected: Vec<&str>,
    automatic: Option<Choice>,
    scheduled: bool,
    report: impl Fn(String),
) -> Result<()> {
    let dir = root();
    let mut policy = policy::read()?;
    let c = catalog()?;
    if automatic.is_some() {
        let tmp = dir.join("installer.new");
        fs::copy(env::current_exe()?, &tmp)?;
        executable(&tmp)?;
        let bin = dir.join("helion-installer");
        fs::rename(tmp, &bin)?;
        launcher("Installer", &bin)?;
    }
    for app in selected {
        let p = c
            .files
            .iter()
            .find(|p| p.arch == ARCH && p.app == app)
            .ok_or("Unknown app")?;
        report(format!(
            "Helion {app} · {} · {} MB",
            p.version,
            p.size / 1000000
        ));
        let local = scheduled && policy.get(app).is_some_and(|m| m != "managed");
        let bin = if local {
            if semver::Version::parse(&p.version)? <= semver::Version::parse(&policy[app])? {
                continue;
            }
            policy::local_bin(app)
        } else {
            managed_bin(app)
        };
        if !valid(&bin, p)? {
            let tmp = bin.with_extension("download.part");
            let result = (|| -> Result<()> {
                download(&format!("packages/{}", p.file), &tmp, p.size)?;
                if !valid(&tmp, p)? {
                    return Err("SHA-256 mismatch".into());
                }
                executable(&tmp)?;
                if local {
                    let backup = bin.with_extension("before-helion-update");
                    if !backup.exists() {
                        fs::hard_link(&bin, backup)?;
                    }
                }
                fs::rename(&tmp, &bin)?;
                Ok(())
            })();
            if result.is_err() {
                let _ = fs::remove_file(tmp);
            }
            result?;
        }
        executable(&bin)?;
        if local {
            policy.insert(app.into(), p.version.clone());
            write_atomic(&dir.join("automatic.json"), serde_json::to_vec(&policy)?)?;
            continue;
        }
        if let Some(enabled) = automatic {
            match enabled {
                Choice::Set(false) => {
                    policy.remove(app);
                }
                Choice::Set(true) => {
                    policy.insert(app.into(), "managed".into());
                }
                Choice::Keep => {
                    if policy.contains_key(app) {
                        policy.insert(app.into(), "managed".into());
                    }
                }
            }
        }
        if app == "CLI" {
            let dir = PathBuf::from(env::var_os("HOME").ok_or("HOME")?).join(".local/bin");
            let path = link_cli(&dir, &bin)?;
            report(format!("CLI · {}", path.display()));
        } else {
            launcher(app, &bin)?;
        }
        write_atomic(&dir.join(format!("{app}.version")), &p.version)?;
    }
    if automatic.is_some() {
        policy::save(policy)?
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let managed = || {
        APPS.into_iter()
            .filter(|a| installed(a))
            .collect::<Vec<_>>()
    };
    match args.first().map(String::as_str) {
        None => ui::show(),
        Some("--update") => apply(managed(), None, |s| println!("{s}")),
        Some("--install") => {
            let apps: Vec<_> = APPS
                .into_iter()
                .filter(|a| {
                    args.iter()
                        .any(|s| s.eq_ignore_ascii_case(a) || s == "--all")
                })
                .collect();
            if apps.is_empty()
                || args[1..].iter().any(|s| {
                    !["--auto", "--all"].contains(&s.as_str())
                        && !APPS.iter().any(|a| s.eq_ignore_ascii_case(a))
                })
            {
                return Err("Invalid selection".into());
            }
            apply(
                apps,
                Some(if args.iter().any(|s| s == "--auto") {
                    Choice::Set(true)
                } else {
                    Choice::Keep
                }),
                |s| println!("{s}"),
            )
        }
        Some("--scheduled") => {
            let _lock = locked()?;
            let apps = policy::selected(&policy::read()?);
            if apps.is_empty() {
                return Ok(());
            }
            execute(apps, None, true, |s| println!("{s}"))
        }
        Some("--check" | "--set-auto" | "--auto-status") => {
            let app = APPS
                .into_iter()
                .find(|a| args.get(1).is_some_and(|s| s.eq_ignore_ascii_case(a)))
                .ok_or("Unknown app")?;
            let _lock = locked()?;
            match args[0].as_str() {
                "--check" => println!(
                    "{}",
                    catalog()?
                        .files
                        .into_iter()
                        .find(|p| p.app == app && p.arch == ARCH)
                        .ok_or("Missing package")?
                        .version
                ),
                "--set-auto" => policy::set(app, args.get(2).ok_or("Missing policy")?)?,
                _ => println!(
                    "{}",
                    if policy::read()?.contains_key(app) {
                        "on"
                    } else {
                        "off"
                    }
                ),
            }
            Ok(())
        }
        Some("--no-auto") => {
            let _lock = locked()?;
            policy::save(policy::Policy::new())
        }
        _ => {
            println!(
                "helion-installer [--install (--all | docs sheets slides notes cli) [--auto] | --update | --check APP | --auto-status APP | --set-auto APP managed|off | --no-auto]"
            );
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cli_link_preserves_existing_commands() {
        let dir = env::temp_dir().join(format!("helion-path-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let bin = dir.join("managed");
        fs::write(&bin, "CLI").unwrap();
        let link = dir.join("helion");
        assert_eq!(link_cli(&dir, &bin).unwrap(), link);
        assert_eq!(link_cli(&dir, &bin).unwrap(), link);
        fs::remove_file(&link).unwrap();
        fs::write(&link, "existing").unwrap();
        assert_eq!(link_cli(&dir, &bin).unwrap(), dir.join("helion-suite-cli"));
        assert_eq!(fs::read_to_string(&link).unwrap(), "existing");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn accepts_signed_release_and_rejects_tampering_and_rollback() {
        let dir = env::temp_dir().join(format!("helion-channel-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let bytes = include_bytes!("../tests/rc58.json");
        let catalog = signed_catalog(&dir, bytes, 58).unwrap();
        assert_eq!(catalog.files.len(), 8);
        assert!(signed_catalog(&dir, bytes, 59).is_err());
        let tampered = String::from_utf8_lossy(bytes).replace("1.0.0-rc.58", "1.0.0-rc.59");
        assert!(signed_catalog(&dir, tampered.as_bytes(), 58).is_err());
        let mut pkg = catalog.files.into_iter().next().unwrap();
        pkg.size = 3;
        pkg.sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into();
        let file = dir.join("test");
        fs::write(&file, b"abc").unwrap();
        assert!(valid(&file, &pkg).unwrap());
        fs::write(&file, b"abd").unwrap();
        assert!(!valid(&file, &pkg).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }
}
