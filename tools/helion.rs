// cargo build --release --locked
mod mcp;
use std::{
    collections::HashSet,
    env,
    ffi::{OsStr, OsString},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
const HELP: &str = r#"Helion CLI 1.0.0-rc.2
helion [--headless] --convert-to FORMAT [--outdir DIR] FILE...
helion convert FILE... --to FORMAT [--outdir DIR]
helion convert INPUT OUTPUT
helion info FILE | text FILE | --cat FILE
helion mcp [--allow-print]
helion docs|slides merge TEMPLATE DATA (--outdir DIR | --combined OUTPUT)
  [--format EXT] [--name PATTERN] [--sheet NAME | --index N] [--dry-run] [--json]
helion docs|slides render TEMPLATE VARS.json|- [-o COPY] [--json] [--dry-run]
  Native blocks: {{#if active}}...{{else}}...{{/if}} and {{#each rows as r}}...{{r.name}}...{{/each}}.
  For whole paragraphs or slides, put each directive in its own paragraph or on its own slide.
helion docs|slides replace FILE QUERY TEXT [-o COPY] [--dry-run] [--json]
helion docs|slides schema | inspect FILE | find FILE QUERY
helion docs|slides create OUTPUT PLAN.json|- [--vars FILE] [--json] [--dry-run]
helion docs|slides batch INPUT PLAN.json|- [--vars FILE] [-o COPY] [--json] [--dry-run]
helion sheets create OUTPUT.xlsx [PLAN.json|-]
helion sheets records FILE [--sheet NAME | --index N]
helion sheets tabs FILE [--json]
helion sheets add FILE NAME | delete FILE NAME
helion sheets rename FILE NAME NEW | duplicate FILE NAME NEW
helion sheets style FILE RANGE bold=true fill=#235690 color=#FFFFFF [-o COPY]
helion sheets batch FILE PLAN.json|- [-o COPY] [--dry-run] [--json]
helion sheets get FILE A1:B5 [--sheet NAME] [--raw | --formula]
helion sheets set FILE A1 VALUE [B2 VALUE ...] [-o COPY] [--english | --literal]
helion sheets clear FILE A1:B5 [-o COPY]
helion sheets recalc FILE [-o COPY]
helion sheets formulas FILE [--range A1:C10] [--json]
helion sheets validate FILE [--strict] [--json]
helion printers | --list-printers
helion print FILE... [--printer NAME] [--copies N] [--pages 1,3-5] [--dry-run]
  [--duplex off|long|short] [--color color|monochrome] [--paper A4]
helion -p FILE... | --pt NAME FILE...
CSV: --input-encoding NAME --output-encoding NAME --input-delimiter CHAR --output-delimiter CHAR
     --input-quote CHAR --output-quote CHAR --skip-rows N --as-text --bom --quote-all --line-ending lf|crlf
helion thumbnails FILE... [--width PX] [--outdir DIR]
helion <docs|slides|sheets|notes> new OUTPUT | info INPUT | text INPUT | convert INPUT OUTPUT
Options: --index N (sheet/note), --pages 1,3-5, --width PX or --dpi N (images),
         --quality 1..100 (JPEG), --watermark TEXT, --title TEXT (PDF),
         --pdf-version 1.4|1.5, --version, --help
Image formats: png, jpg, jpeg, svg. Multiple pages use NAME-001.EXT.
Run helion APP --help for file formats. Existing files are never replaced."#;
fn command(app: &str) -> Command {
    let exe = format!("helion-{app}");
    let sibling = env::current_exe()
        .ok()
        .filter(|p| p.file_name() == Some(OsStr::new("helion")))
        .map(|p| p.with_file_name(&exe));
    let managed = env::var_os("HOME").map(|home| {
        let mut name = app.to_owned();
        name[..1].make_ascii_uppercase();
        PathBuf::from(home)
            .join(".local/share/helion-suite-installer")
            .join(format!("{name}.AppImage"))
    });
    let local = sibling.filter(|p| p.is_file());
    let mut cmd = if let Some(p) = local {
        Command::new(p)
    } else if let Some(p) = managed.filter(|p| p.is_file()) {
        let mut command = Command::new(p);
        if !Path::new("/dev/fuse").exists() {
            command.env("APPIMAGE_EXTRACT_AND_RUN", "1");
        }
        command
    } else {
        Command::new(exe)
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
// The first four StarCalc tokens have direct equivalents. Never drop extra settings silently.
fn starcalc(filter: &str, input: bool, options: &mut Vec<OsString>) -> Result<(), String> {
    let (name, fields) = filter.split_once(':').unwrap_or((filter, ""));
    if !name.eq_ignore_ascii_case("Text - txt - csv (StarCalc)") {
        return Err("Unsupported CSV filter name".into());
    }
    let direction = if input { "input" } else { "output" };
    let mut push = |key: &str, value: &str| {
        options.extend([
            OsString::from(format!("--{direction}-{key}")),
            OsString::from(value),
        ])
    };
    let fields = fields.split(',').map(str::trim).collect::<Vec<_>>();
    if fields.iter().skip(4).any(|s| !s.is_empty()) {
        return Err("Only the first four CSV filter fields are supported".into());
    }
    for (i, key) in ["delimiter", "quote"].iter().enumerate() {
        if let Some(s) = fields.get(i).filter(|s| !s.is_empty()) {
            let n = s
                .parse::<u8>()
                .ok()
                .filter(|n| *n == 9 || n.is_ascii_graphic())
                .ok_or("Expected a printable ASCII code or 9")?;
            push(key, &char::from(n).to_string());
        }
    }
    if let Some(label) = fields.get(2).filter(|s| !s.is_empty()) {
        let code = label.to_ascii_lowercase();
        push(
            "encoding",
            match code.as_str() {
                "76" => "utf-8",
                "1" | "ansi" => "windows-1252",
                "12" => "iso-8859-1",
                _ if code.bytes().all(|c| c.is_ascii_digit()) => {
                    return Err("Unsupported encoding number".into());
                }
                _ => &code,
            },
        )
    }
    if let Some(start) = fields.get(3).filter(|s| !s.is_empty()) {
        let row = start
            .parse::<usize>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("First record must be positive")?;
        if input {
            options.extend(["--skip-rows".into(), (row - 1).to_string().into()])
        } else if row != 1 {
            return Err("First record applies only to import".into());
        }
    }
    Ok(())
}
fn run(mut args: Vec<OsString>) -> Result<i32, String> {
    if args.first().is_some_and(|s| s == "--headless") {
        args.remove(0);
    }
    if args.first().is_some_and(|s| s == "mcp" || s == "--mcp") {
        return mcp::start(&args[1..]);
    }
    // Pass edit values verbatim, including literal strings resembling options.
    if let Some(app @ ("docs" | "slides")) = args.first().and_then(|v| v.to_str())
        && matches!(
            args.get(1).and_then(|v| v.to_str()),
            Some(
                "merge" | "replace" | "render" | "create" | "batch" | "schema" | "inspect" | "find"
            )
        )
    {
        let err = command(app).args(&args[1..]).exec();
        return Err(err.to_string());
    }
    if args.first().is_some_and(|s| s == "sheets")
        && matches!(
            args.get(1).and_then(|s| s.to_str()),
            Some(
                "records"
                    | "tabs"
                    | "add"
                    | "duplicate"
                    | "delete"
                    | "rename"
                    | "style"
                    | "batch"
                    | "create"
                    | "get"
                    | "set"
                    | "clear"
                    | "recalc"
                    | "formulas"
                    | "validate"
            )
        )
    {
        let err = command("sheets").args(&args[1..]).exec();
        eprintln!("sheets: {err}");
        return Ok(127);
    }
    if args.first().is_some_and(|s| s == "--pt") {
        let Some(printer) = args.get(1) else {
            return Err("Expected printer name and files".into());
        };
        if printer.is_empty() || printer.as_encoded_bytes().starts_with(b"-") {
            return Err("Invalid printer name".into());
        }
        args[0] = "--printer".into();
        args.insert(0, "print".into());
    }
    // Accept both common spellings for filter and destination options.
    let mut normalized = Vec::new();
    let mut flags = true;
    for arg in args {
        if arg == "--" {
            flags = false;
        }
        if flags
            && let Some((
                key @ ("--infilter" | "--outdir" | "--convert-to" | "--to" | "--printer"
                | "--copies" | "--paper" | "--color" | "--duplex" | "--pages"
                | "--input-encoding" | "--output-encoding" | "--input-delimiter"
                | "--output-delimiter" | "--encoding" | "--delimiter"),
                value,
            )) = arg.to_str().and_then(|v| v.split_once('='))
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
            println!("Helion CLI 1.0.0-rc.2");
            return Ok(0);
        }
        "printers" | "--list-printers" if args.len() == 1 => {
            let err = Command::new("lpstat").args(["-p", "-d"]).exec();
            eprintln!("CUPS lpstat unavailable: {err}");
            return Ok(127);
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
        "print" | "-p" => "print",
        "thumbnails" => "thumbnails",
        "convert" | "--convert-to" | "--outdir" | "--infilter" => "convert",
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
        if matches!(key, "--as-text" | "--dry-run" | "--quote-all" | "--bom") {
            opts.push(k.clone());
            continue;
        }
        let val = iter
            .next()
            .filter(|value| !value.as_encoded_bytes().starts_with(b"--"))
            .ok_or_else(|| format!("Missing value for {key}"))?;
        match key {
            "--outdir" if dest.is_none() => dest = Some(PathBuf::from(val)),
            "--to" | "--convert-to" if fmt.is_none() => {
                let text = val.to_str().ok_or("Expected output extension")?;
                if let Some((ext, filter)) = text.split_once(':') {
                    if !ext.eq_ignore_ascii_case("csv") {
                        return Err("Filter syntax requires CSV".into());
                    }
                    starcalc(filter, false, &mut opts)?;
                    fmt = Some("csv".into())
                } else {
                    fmt = Some(text.to_ascii_lowercase())
                }
            }
            "--infilter" => starcalc(val.to_str().ok_or("Expected CSV filter")?, true, &mut opts)?,
            "--copies" | "--duplex" | "--printer" | "--color" | "--paper" | "--input-encoding"
            | "--output-encoding" | "--input-delimiter" | "--output-delimiter"
            | "--input-quote" | "--output-quote" | "--encoding" | "--delimiter" | "--quote"
            | "--skip-rows" | "--line-ending" | "--pages" | "--width" | "--dpi" | "--quality"
            | "--index" | "--watermark" | "--title" | "--pdf-version" => {
                opts.extend([k.clone(), val.clone()])
            }
            _ => return Err(format!("Unknown or repeated option: {key}")),
        }
    }
    if inputs.is_empty() {
        return Err("No input files".into());
    }
    if action == "print" {
        if fmt.is_some() || dest.is_some() {
            return Err("Printing does not take an output format or directory".into());
        }
        let mut failed = false;
        for p in inputs {
            let status = app(&p).and_then(|name| {
                command(name)
                    .arg("print")
                    .arg(&p)
                    .args(&opts)
                    .status()
                    .map_err(|e| e.to_string())
            });
            match status {
                Ok(s) if s.success() => (),
                Ok(_) => {
                    failed = true;
                    eprintln!("Print failed: {}", p.display())
                }
                Err(e) => {
                    failed = true;
                    eprintln!("{}: {e}", p.display())
                }
            }
        }
        return Ok(i32::from(failed));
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
