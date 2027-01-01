// rustc --edition 2024 -O tools/helion.rs -o helion
use std::{
    collections::HashSet,
    env,
    ffi::{OsStr, OsString},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
const HELP: &str = r#"Helion CLI 0.3.0
helion [--headless] --convert-to FORMAT [--outdir DIR] FILE...
helion convert FILE... --to FORMAT [--outdir DIR]
helion convert INPUT OUTPUT
helion info FILE | text FILE | --cat FILE
helion thumbnails FILE... [--width PX] [--outdir DIR]
helion <docs|slides|sheets|notes> new OUTPUT | info INPUT | text INPUT | convert INPUT OUTPUT
Options: --index N (sheet/note), --pages 1,3-5, --width PX or --dpi N (images),
         --quality 1..100 (JPEG), --watermark TEXT, --title TEXT (PDF),
         --pdf-version 1.4|1.5, --version, --help
Image formats: png, jpg, jpeg, svg. Multiple pages use NAME-001.EXT.
Run helion APP --help for file formats. Existing files are never replaced."#;
fn command(app: &str) -> Command {
    let exe = format!("helion-{app}");
    let mut cmd = match env::current_exe()
        .ok()
        .map(|p| p.with_file_name(&exe))
        .filter(|p| p.is_file())
    {
        Some(p) => Command::new(p),
        None => Command::new(exe),
    };
    cmd.arg("--headless");
    cmd
}
fn app(p: &Path) -> Result<&'static str, String> {
    match p
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "docx" | "odt" | "ott" => Ok("docs"),
        "pptx" | "mslide" | "odp" | "otp" => Ok("slides"),
        "xlsx" | "xlsm" | "ods" | "ots" | "csv" | "tsv" => Ok("sheets"),
        "json" => Ok("notes"),
        _ => Err(format!("Unknown input format: {}", p.display())),
    }
}
fn run(mut args: Vec<OsString>) -> Result<i32, String> {
    if args.first().is_some_and(|s| s == "--headless") {
        args.remove(0);
    }
    // Accept both common spellings for filter and destination options.
    let mut normalized = Vec::new();
    let mut flags = true;
    for arg in args {
        if arg == "--" {
            flags = false;
        }
        if flags
            && let Some((key @ ("--outdir" | "--convert-to" | "--to"), value)) =
                arg.to_str().and_then(|v| v.split_once('='))
        {
            if value.is_empty() {
                return Err(format!("Missing value for {key}"));
            }
            normalized.extend([OsString::from(key), OsString::from(value)]);
        } else {
            normalized.push(arg)
        }
    }
    let args = normalized;
    let first = args.first().and_then(|a| a.to_str()).unwrap_or("");
    match first {
        "" | "-h" | "--help" => {
            println!("{HELP}");
            return Ok(0);
        }
        "-V" | "--version" => {
            println!("Helion CLI 0.3.0");
            return Ok(0);
        }
        "docs" | "slides" | "sheets" | "notes" => {
            let err = command(first).args(&args[1..]).exec();
            eprintln!("{first}: {err}");
            return Ok(127);
        }
        _ => (),
    }
    let action = match first {
        "--cat" | "text" => "text",
        "info" => "info",
        "thumbnails" => "thumbnails",
        "convert" | "--convert-to" | "--outdir" => "convert",
        _ => return Err("Unknown command. Try helion --help".into()),
    };
    let mut iter = args
        .iter()
        .skip(if first.starts_with("--") && first != "--cat" {
            0
        } else {
            1
        });
    let mut dest = None;
    let mut fmt = None;
    let mut inputs = vec![];
    let mut opts = vec![];
    while let Some(k) = iter.next() {
        let key = k.to_str().unwrap_or("");
        if key == "--" {
            inputs.extend(iter.map(PathBuf::from));
            break;
        }
        if !key.starts_with('-') {
            inputs.push(PathBuf::from(k));
            continue;
        }
        let val = iter
            .next()
            .ok_or_else(|| format!("Missing value for {key}"))?;
        match key {
            "--outdir" if dest.is_none() => dest = Some(PathBuf::from(val)),
            "--to" | "--convert-to" if fmt.is_none() => {
                fmt = Some(
                    val.to_str()
                        .ok_or("Expected output extension")?
                        .to_ascii_lowercase(),
                )
            }
            "--pages" | "--width" | "--dpi" | "--quality" | "--index" | "--watermark"
            | "--title" | "--pdf-version" => opts.extend([k.clone(), val.clone()]),
            _ => return Err(format!("Unknown or repeated option: {key}")),
        }
    }
    if inputs.is_empty() {
        return Err("No input files".into());
    }
    if action == "thumbnails" {
        if fmt.is_some() {
            return Err("Thumbnails use PNG".into());
        }
        fmt = Some("png".into());
        if !opts.iter().any(|o| o == "--width" || o == "--dpi") {
            opts.extend(["--width".into(), "320".into()])
        }
    }
    if action == "info" || action == "text" {
        if fmt.is_some() || dest.is_some() || inputs.len() != 1 {
            return Err("Expected one input".into());
        }
        let err = command(app(&inputs[0])?)
            .arg(action)
            .arg(&inputs[0])
            .args(opts)
            .exec();
        eprintln!("{err}");
        return Ok(127);
    }
    let Some(ext) = fmt else {
        if inputs.len() != 2 || dest.is_some() {
            return Err("Expected INPUT OUTPUT or --to FORMAT".into());
        }
        let err = command(app(&inputs[0])?)
            .arg("convert")
            .args(inputs)
            .args(opts)
            .exec();
        eprintln!("{err}");
        return Ok(127);
    };
    if ext.is_empty() || !ext.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("Use a plain extension such as pdf".into());
    }
    let dir = dest.unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    let mut jobs = vec![];
    for p in inputs {
        let mut out = dir.join(p.file_name().ok_or("Expected file name")?);
        out.set_extension(&ext);
        if !seen.insert(out.clone()) {
            return Err(format!("Duplicate output: {}", out.display()));
        }
        jobs.push((p, out));
    }
    let mut failed = false;
    for (p, out) in jobs {
        let result = app(&p).and_then(|name| {
            command(name)
                .arg("convert")
                .arg(&p)
                .arg(&out)
                .args(&opts)
                .status()
                .map_err(|e| e.to_string())
        });
        match result {
            Ok(s) if s.success() => {
                if !matches!(ext.as_str(), "png" | "jpeg" | "jpg" | "svg") {
                    println!("{}", out.display())
                }
            }
            Ok(_) => {
                failed = true;
                eprintln!("Failed: {}", p.display())
            }
            Err(e) => {
                failed = true;
                eprintln!("{}: {e}", p.display())
            }
        }
    }
    Ok(i32::from(failed))
}
fn main() {
    std::process::exit(run(env::args_os().skip(1).collect()).unwrap_or_else(|e| {
        eprintln!("helion: {e}");
        2
    }))
}
