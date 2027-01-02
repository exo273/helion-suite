use super::*;
use std::{collections::HashSet, ffi::OsString, os::unix::fs::DirBuilderExt, process::Command};

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn records(data: &Path, selector: Option<(&str, &str)>) -> Result<Vec<Value>, String> {
    let bin = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("helion-sheets");
    let mut cmd = if bin.is_file() {
        Command::new(bin)
    } else {
        Command::new("helion-sheets")
    };
    cmd.args(["--headless", "records"]);
    if let Some((flag, name)) = selector {
        cmd.args([flag, name]);
    }
    let res = cmd
        .arg("--")
        .arg(data)
        .output()
        .map_err(|e| format!("Helion Sheets: {e}"))?;
    if !res.status.success() {
        return Err(String::from_utf8_lossy(&res.stderr).trim().to_string());
    }
    if res.stdout.len() as u64 > MAX {
        return Err("Merge records exceed 32 MiB".into());
    }
    let rows: Vec<Value> = serde_json::from_slice(&res.stdout).map_err(|e| e.to_string())?;
    if rows.is_empty() || rows.iter().any(|v| !v.is_object()) {
        return Err("Invalid merge records".into());
    }
    Ok(rows)
}

fn stem(pattern: &str, record: &Value) -> Result<String, String> {
    let mut text = pattern.to_owned();
    let mut budget = 240;
    for (r, v) in slots(
        pattern,
        record.as_object().ok_or("Expected record")?,
        &mut budget,
    )?
    .into_iter()
    .rev()
    {
        text.replace_range(r, &v)
    }
    if text.trim().is_empty()
        || text.starts_with('.')
        || text.len() > 240
        || text.contains(['/', '\\'])
        || text.chars().any(char::is_control)
    {
        return Err("Invalid output filename".into());
    }
    Ok(text)
}

fn run(
    app: &str,
    args: &[OsString],
    build: impl Fn(Option<&Path>, &str, &[u8]) -> Build,
) -> Result<Value, String> {
    let mut seen = HashSet::new();
    let mut paths = vec![];
    let (mut dir, mut combined, mut format, mut pattern, mut selector) =
        (None, None, None, None, None);
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let k = arg.to_str().ok_or("Expected UTF-8 argument")?;
        if !k.starts_with("--") {
            paths.push(Path::new(arg));
            continue;
        }
        if !seen.insert(k) {
            return Err(format!("Repeated {k}"));
        }
        if matches!(k, "--json" | "--dry-run") {
            continue;
        }
        let value = iter
            .next()
            .and_then(|x| x.to_str())
            .filter(|v| !v.is_empty() && !v.starts_with("--"))
            .ok_or_else(|| format!("Value required for {k}"))?;
        match k {
            "--outdir" => dir = Some(Path::new(value)),
            "--combined" => combined = Some(Path::new(value)),
            "--name" => pattern = Some(value),
            "--format" => format = Some(value),
            "--sheet" | "--index" if selector.is_none() => selector = Some((k, value)),
            _ => return Err(format!("Unknown or conflicting option {k}")),
        }
    }
    let [template, data] = paths.as_slice() else {
        return Err("Expected TEMPLATE and DATA".into());
    };
    let ext = |p: &Path| {
        p.extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    let plan = ext(template) == "json";
    if dir.is_some() == combined.is_some()
        || combined.is_some() && (format.is_some() || pattern.is_some())
    {
        return Err("Choose --outdir DIR or --combined FILE".into());
    }
    let dry = seen.contains("--dry-run");
    let rows = records(data, selector)?;
    let count = rows.len();
    let bytes = if plan { read(template)? } else { vec![] };
    let fmt = if let Some(file) = combined {
        ext(file)
    } else {
        format
            .unwrap_or(if app == "docs" { "docx" } else { "pptx" })
            .to_ascii_lowercase()
    };
    if !fmt.bytes().all(|b| b.is_ascii_alphanumeric()) || fmt.is_empty() {
        return Err("Invalid format".into());
    }
    let base = dir
        .or_else(|| combined.and_then(Path::parent))
        .unwrap_or(Path::new("."));
    let base = if base.as_os_str().is_empty() {
        Path::new(".")
    } else {
        base
    };
    let records = if combined.is_some() {
        vec![json!({"rows":rows,"count":count})]
    } else {
        rows
    };
    let mut targets = vec![];
    let mut names = HashSet::new();
    for (i, row) in records.iter().enumerate() {
        let target = if let Some(file) = combined {
            file.to_owned()
        } else {
            let name = match pattern {
                Some(p) => stem(p, row)?,
                None => format!("record-{:04}", i + 1),
            };
            base.join(format!("{name}.{fmt}"))
        };
        if !names.insert(target.clone()) || target.symlink_metadata().is_ok() {
            return Err(format!(
                "Duplicate or existing destination: {}",
                target.display()
            ));
        }
        targets.push(target)
    }
    let stage = if dry {
        None
    } else {
        fs::create_dir_all(base).map_err(|e| e.to_string())?;
        let p = base.join(format!(".helion-{}", gtk::glib::uuid_string_random()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&p)
            .map_err(|e| e.to_string())?;
        Some(Stage(p))
    };
    for (i, row) in records.iter().enumerate() {
        let generate = || -> Result<(), String> {
            let data = if plan {
                expand(&bytes, &serde_json::to_vec(row).map_err(|e| e.to_string())?)?
            } else {
                json!([{"op":"render","variables":row}])
                    .to_string()
                    .into_bytes()
            };
            let (result, _) = build((!plan).then_some(*template), &fmt, &data)?;
            if let Some(stage) = &stage {
                publish(&stage.0.join(i.to_string()), &result)?
            }
            Ok(())
        };
        generate().map_err(|e| format!("Record {}: {e}", i + 1))?;
    }
    if let Some(stage) = stage {
        for (i, target) in targets.iter().enumerate() {
            crate::publish::staged_new(&stage.0.join(i.to_string()), target)
                .map_err(|e| format!("Published {i} files before {}: {e}", target.display()))?
        }
    }
    Ok(json!({"ok":true,"dry_run":dry,"records":count,"files":targets}))
}

pub(super) fn dispatch(
    app: &str,
    args: &[OsString],
    build: impl Fn(Option<&Path>, &str, &[u8]) -> Build,
) -> ! {
    let json = args.iter().any(|x| x == "--json");
    match run(app, args, build) {
        Ok(result) => {
            if json {
                println!("{result}")
            } else {
                for p in result["files"].as_array().unwrap() {
                    println!("{}", p.as_str().unwrap())
                }
            }
            std::process::exit(0)
        }
        Err(e) => {
            if json {
                println!("{}", json!({"ok":false,"error":e}))
            }
            eprintln!("helion {app} merge: {e}");
            std::process::exit(1)
        }
    }
}
