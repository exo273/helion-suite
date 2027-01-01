// Run from the repository root. Only stages artifacts, never publishes or installs.
use std::{env, fs, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    eprintln!("+ {cmd:?}");
    assert!(cmd.status().unwrap().success(), "{cmd:?}");
}
fn tool(program: &str, args: &[&str]) {
    run(Command::new(program).args(args));
}
fn main() {
    let version = fs::read_to_string("Cargo.toml")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("version=\""))
        .unwrap()
        .trim_end_matches('"')
        .to_owned();
    let name = format!("Helion-Docs-{version}-Linux-x86_64");
    assert_eq!(env::consts::ARCH, "x86_64");
    let out = PathBuf::from("dist");
    fs::create_dir_all(&out).unwrap();
    let stage = out.join(format!("stage-{}", std::process::id()));
    fs::create_dir(&stage).unwrap();
    let root = stage.canonicalize().unwrap();
    let writer = root.join("writer");
    fs::create_dir(&writer).unwrap();
    let mut office = Command::new("soffice");
    office
        .arg(format!(
            "-env:UserInstallation=file://{}/profile",
            root.display()
        ))
        .args(["--headless", "--convert-to", "docx", "--outdir"])
        .arg(&writer);
    let mut tests = Command::new("cargo");
    tests.args(["test", "--locked", "writer_", "--", "--ignored"]);
    for (key, filename) in [
        ("EXTERNAL_DOCX", "Bienvenida"),
        ("WRITER_TABLE", "Tablas"),
        ("WRITER_CONTRACT", "Contrato"),
        ("WRITER_REVIEW", "Revision"),
        ("WRITER_SECTIONS", "Secciones"),
        ("WRITER_REFS", "Memoria"),
        ("WRITER_OBJECTS", "Objetos"),
    ] {
        let file = format!("{filename}.docx");
        office.arg(&file);
        tests.env(key, writer.join(file));
    }
    tool("cargo", &["fmt", "--check"]);
    tool(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );
    run(&mut office);
    run(Command::new("cargo")
        .args(["test", "--locked"])
        .env("EXTERNAL_DOCX", writer.join("Bienvenida.docx")));
    run(&mut tests);
    for n in ["10", "100", "300"] {
        run(Command::new("cargo")
            .args([
                "test",
                "--locked",
                "benchmark_pages",
                "--",
                "--ignored",
                "--nocapture",
            ])
            .env("DOCS_PAGES", n));
    }
    tool(
        "cargo",
        &[
            "rustc",
            "--locked",
            "--bin",
            "helion-docs",
            "--",
            "-C",
            "opt-level=2",
            "-C",
            "debug-assertions=no",
            "-C",
            "strip=symbols",
        ],
    );
    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| "../../target".into());
    let native = root.join("HelionDocs");
    fs::create_dir(&native).unwrap();
    fs::copy(
        target.join("debug/helion-docs"),
        native.join("helion-docs"),
    )
    .unwrap();
    run(Command::new(native.join("helion-docs")).arg("--version"));
    tool("desktop-file-validate", &["helion-docs.desktop"]);
    for path in fs::read_dir(".").unwrap().flatten() {
        if path.file_type().unwrap().is_file()
            && matches!(
                path.path().extension().and_then(|s| s.to_str()),
                Some("docx" | "pdf" | "md" | "svg" | "desktop" | "png" | "toml" | "lock")
            )
        {
            fs::copy(path.path(), native.join(path.file_name())).unwrap();
        }
    }
    run(Command::new("cp")
        .args(["-R", "src", "tools", "fixtures", "locales"])
        .arg(&native));
    let id = "io.github.exo273.HelionDocs";
    let fp = |args: &[&str]| run(Command::new("flatpak").current_dir(&root).args(args));
    fp(&[
        "build-init",
        "app",
        id,
        "org.gnome.Platform",
        "org.gnome.Platform",
        "51",
    ]);
    for (src, dst, mode) in [
        ("helion-docs", "bin/helion-docs".into(), "755"),
        (
            "helion-docs.svg",
            format!("share/icons/hicolor/scalable/apps/{id}.svg"),
            "644",
        ),
        (
            "helion-docs.desktop",
            format!("share/applications/{id}.desktop"),
            "644",
        ),
        (
            "Bienvenida.docx",
            "share/helion-docs/Bienvenida.docx".into(),
            "644",
        ),
    ] {
        run(Command::new("install")
            .args(["-D", "-m", mode])
            .arg(native.join(src))
            .arg(root.join("app/files").join(dst)));
    }
    fp(&[
        "build",
        "--runtime",
        "app",
        "/app/bin/helion-docs",
        "--version",
    ]);
    fp(&[
        "build-finish",
        "--command=helion-docs",
        "--share=ipc",
        "--socket=wayland",
        "--socket=fallback-x11",
        "--device=dri",
        "app",
    ]);
    fp(&["build-export", "repo", "app", "stable"]);
    let bundle = format!("{name}.flatpak");
    let tar = format!("{name}.tar.gz");
    fp(&["build-bundle", "repo", &bundle, id, "stable"]);
    run(Command::new("tar")
        .current_dir(&root)
        .args(["-czf", &tar, "HelionDocs"]));
    let hashes = Command::new("sha256sum")
        .current_dir(&root)
        .args([&tar, &bundle])
        .output()
        .unwrap();
    assert!(hashes.status.success());
    for file in [&bundle, &tar] {
        fs::rename(root.join(file), out.join(file)).unwrap();
    }
    fs::write(out.join(format!("{name}.sha256")), hashes.stdout).unwrap();
    fs::rename(native.join("helion-docs"), out.join("helion-docs")).unwrap();
    fs::remove_dir_all(stage).unwrap();
}
