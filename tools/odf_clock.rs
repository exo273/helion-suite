// rustc --edition 2024 --crate-type cdylib odf_wall.rs -o wall.so
// rustc --edition 2024 odf_clock.rs -o clock
// LO=/path/to/soffice ./clock original_dir roundtrip_dir new_output_dir
// Both documents in each pair must agree pixel-for-pixel. A second time
// zone also proves that neither side has been flattened to static text.
use std::{env, fs, path::Path, process::Command};
fn run(cmd: &mut Command) -> Vec<u8> {
    let result = cmd.output().expect("launch tool");
    assert!(
        result.status.success(),
        "{cmd:?} {}",
        String::from_utf8_lossy(&result.stderr)
    );
    result.stdout
}
fn main() {
    let args: Vec<_> = env::args_os().collect();
    let out = Path::new(&args[3]);
    fs::create_dir(out).unwrap();
    let out = out.canonicalize().unwrap();
    let lo = env::var_os("LO").unwrap_or_else(|| "soffice".into());
    for (file, pages) in [("numfmt.odp", 9), ("cachedValue.ods", 4)] {
        let mut last = None;
        for zone in ["UTC0", "UTC-13"] {
            let dir = out.join(format!("{file}-{zone}"));
            fs::create_dir(&dir).unwrap();
            let files = [1, 2].map(|i| {
                let path = dir.join(format!("{i}-{file}"));
                fs::copy(Path::new(&args[i]).join(file), &path).unwrap();
                path
            });
            let [a, b] = files.each_ref().map(|p| p.with_extension("pdf"));
            run(Command::new(&lo)
                .env("TZ", zone)
                .env(
                    "LD_PRELOAD",
                    env::current_exe().unwrap().with_file_name("wall.so"),
                )
                .arg(format!(
                    "-env:UserInstallation=file://{}/profile",
                    dir.display()
                ))
                .args(["--headless", "--convert-to", "pdf", "--outdir"])
                .arg(&dir)
                .args(&files));
            let [x, y] = [&a, &b].map(|p| run(Command::new("pdftotext").arg(p).arg("-")));
            assert_eq!(x, y);
            assert_eq!(x.iter().filter(|&&v| v == 12).count(), pages);
            if let Some(prev) = last.take() {
                assert_ne!(x, prev, "static fields in {file}");
            }
            last = Some(x);
            for page in 1..=pages {
                let pixels = [&a, &b].map(|p| {
                    run(Command::new("pdftoppm")
                        .args(["-scale-to", "640", "-singlefile", "-f", &page.to_string()])
                        .arg(p))
                });
                assert!(pixels[0] == pixels[1], "{file} {zone} page {page}");
            }
            println!("{file} {zone}: {pages}/{pages}");
        }
    }
}
