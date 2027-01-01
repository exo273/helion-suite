use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn migrate_and_isolate_automatic_updates() {
    let home = std::env::temp_dir().join(format!("helion-prefs-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let dir = home.join(".local/share/helion-suite-installer");
    fs::create_dir_all(&dir).unwrap();
    let ctl = home.join("systemctl");
    fs::write(&ctl, "#!/bin/sh\necho \"$@\" >> \"$HOME/log\"\n").unwrap();
    fs::set_permissions(&ctl, fs::Permissions::from_mode(0o755)).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_helion-installer"))
            .env("HOME", &home)
            .env("PATH", &home)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    };
    for name in ["Docs", "Notes"] {
        fs::write(dir.join(format!("{name}.AppImage")), []).unwrap();
    }
    fs::write(dir.join("auto"), "on").unwrap();
    run(&["--set-auto", "docs", "off"]);
    assert_eq!(run(&["--auto-status", "Docs"]), "off\n");
    assert_eq!(run(&["--auto-status", "Notes"]), "on\n");
    assert!(
        fs::read_to_string(home.join("log"))
            .unwrap()
            .contains("enable --now")
    );
    run(&["--set-auto", "Notes", "off"]);
    assert!(
        fs::read_to_string(home.join("log"))
            .unwrap()
            .ends_with("disable --now helion-update.timer\n")
    );
    assert_eq!(run(&["--scheduled"]), "");
    run(&["--set-auto", "Docs", "managed"]);
    assert_eq!(run(&["--auto-status", "Notes"]), "off\n");
    fs::write(&ctl, "#!/bin/sh\nexit 1\n").unwrap();
    let failed = Command::new(env!("CARGO_BIN_EXE_helion-installer"))
        .env("HOME", &home)
        .env("PATH", &home)
        .args(["--set-auto", "Docs", "off"])
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert_eq!(run(&["--auto-status", "Docs"]), "on\n");
    fs::remove_dir_all(home).unwrap();
}
