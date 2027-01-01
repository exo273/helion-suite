// Run inside an isolated graphical session with the previous and new binaries.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
fn launch(home: &Path, label: &str) {
    let mut child = Command::new(home.join(".local/bin/helion-docs"))
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("G_DEBUG", "fatal-criticals")
        .arg(Path::new("Bienvenida.docx").canonicalize().unwrap())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1800));
    assert!(child.try_wait().unwrap().is_none(), "{label}");
    child.kill().unwrap();
    child.wait().unwrap();
}
fn main() {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let old = args.next().expect("previous binary");
    let new = args.next().expect("candidate binary");
    let test = args.next().expect("Rust test executable");
    let base = env::temp_dir().join(format!("helion-test-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let install = |exe: &Path, home: &Path| {
        let ok = Command::new(exe)
            .arg("--install")
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .status()
            .unwrap();
        assert!(ok.success());
    };
    // Only this test process and its children see these private profiles.
    for (name, prev) in [("clean", false), ("upgrade", true)] {
        let home = base.join(name);
        fs::create_dir(&home).unwrap();
        let file = home.join("data/helion-docs/Bienvenida.docx");
        if prev {
            install(&old, &home);
            fs::copy("Contrato.docx", &file).unwrap();
        }
        install(&new, &home);
        assert_eq!(
            fs::read(&file).unwrap(),
            fs::read(if prev {
                "Contrato.docx"
            } else {
                "Bienvenida.docx"
            })
            .unwrap()
        );
        assert_eq!(
            fs::read(&new).unwrap(),
            fs::read(home.join(".local/bin/helion-docs")).unwrap()
        );
        launch(&home, name);
    }
    for case in [
        "gtk_recovery",
        "keyboard_and_accessibility",
        "visual_matrix",
    ] {
        let home = base.join(case);
        fs::create_dir(&home).unwrap();
        let ok = Command::new(&test)
            .args([case, "--ignored", "--nocapture"])
            .env("HOME", &home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("DOCS_SHOTS", &home)
            .env("G_DEBUG", "fatal-criticals")
            .status()
            .unwrap();
        assert!(ok.success(), "{case}");
    }
    println!("GTK · {}", base.display());
}
