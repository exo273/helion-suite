// The stdio transport is shared with Helion Core. Only dispatch to this
// launcher's documented actions. No shell, arbitrary binary or nested server.
mod protocol;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    io::Write,
    process::{Command, Stdio},
};

const SUITE: &[&str] = &[
    "--help",
    "--version",
    "info",
    "text",
    "convert",
    "thumbnails",
    "printers",
    "print",
];
const COMMON: &[&str] = &["--help", "new", "info", "text", "convert", "print"];
const AUTHOR: &[&str] = &[
    "schema", "inspect", "find", "replace", "create", "batch", "render", "merge",
];
const CELLS: &[&str] = &[
    "records",
    "tabs",
    "add",
    "rename",
    "delete",
    "duplicate",
    "style",
    "batch",
    "create",
    "get",
    "set",
    "clear",
    "recalc",
    "formulas",
    "validate",
];
fn actions(app: &str) -> Result<Vec<&'static str>, String> {
    let extra = match app {
        "cli" => return Ok(SUITE.to_vec()),
        "docs" | "slides" => AUTHOR,
        "sheets" => CELLS,
        "notes" => &[],
        _ => return Err("Unknown Helion tool".into()),
    };
    Ok([COMMON, extra].concat())
}

fn definitions(allow_print: bool) -> Value {
    let mut tools = vec![];
    for (app, description) in [
        (
            "cli",
            "Suite help, version, inspection, conversion, thumbnails, printers and printing.",
        ),
        (
            "docs",
            "Word processing. Use schema for plan syntax, create or batch for JSON plans and merge for mail merge. Use render with native templates. Place {{#each rows as r}} and {{/each}} on separate paragraphs around {{r.name}}. Inline {{#if active}}yes{{else}}no{{/if}} works too.",
        ),
        (
            "slides",
            "Presentation editing. Use schema for plan syntax, create or batch for JSON plans and merge for personalized slides. Use render with native templates. Put {{#each rows as r}} and {{/each}} on dedicated slides around {{r.name}}. Inline {{#if active}}yes{{else}}no{{/if}} works too.",
        ),
        (
            "sheets",
            "Spreadsheet editing, records, calculations, formula checks and JSON batches.",
        ),
        (
            "notes",
            "Notes library inspection, creation and HTML or text export.",
        ),
    ] {
        let print = if allow_print {
            "Printing enabled."
        } else {
            "Printing requires --dry-run."
        };
        tools.push(json!({"name":format!("helion_{app}"),"description":format!("{description} Pass CLI arguments as separate strings after the action. Use '-' and stdin for inline JSON. {print}"),
 "inputSchema":{"type":"object","required":["action"],"additionalProperties":false,"properties":{
 "action":{"type":"string","enum":actions(app).unwrap()},
 "args":{"type":"array","items":{"type":"string"},"description":"Positional arguments and flags, excluding helion, application and action."},
 "stdin":{"description":"Optional JSON plan or variables for the '-' argument.","type":["object","array"]}
 }}}))
    }
    json!({"tools":tools})
}

fn call(name: &str, params: &Value, allow_print: bool) -> Result<Value, String> {
    let app = name.strip_prefix("helion_").ok_or("Unknown tool")?;
    let allowed = actions(app)?;
    let action = params["action"].as_str().ok_or("Missing action")?;
    if !allowed.contains(&action) {
        return Err(format!("Unsupported action: {action}"));
    }
    if params
        .as_object()
        .unwrap()
        .keys()
        .any(|k| !matches!(k.as_str(), "action" | "args" | "stdin"))
    {
        return Err("Unknown argument".into());
    }
    let args = match params.get("args") {
        None => vec![],
        Some(Value::Array(v)) => v
            .iter()
            .map(|x| x.as_str().ok_or("Arguments must be strings"))
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err("Expected an argument array".into()),
    };
    if action == "print" && !allow_print {
        if !args.contains(&"--dry-run") || args.contains(&"--") {
            return Err(
                "Physical printing disabled. Use --dry-run or start with --allow-print".into(),
            );
        }
    }
    let input = if let Some(v) = params.get("stdin") {
        if !(v.is_object() || v.is_array()) || !args.contains(&"-") {
            return Err("Use '-' with a JSON array or object on stdin".into());
        }
        Some(serde_json::to_vec(v).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let mut cmd = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    if app != "cli" {
        cmd.arg(app);
    }
    let mut child = cmd
        .arg(action)
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let sent = if let Some(bytes) = input {
        let mut pipe = child.stdin.take().unwrap();
        Some(std::thread::spawn(move || pipe.write_all(&bytes)))
    } else {
        None
    };
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let data = match serde_json::from_slice::<Value>(&output.stdout) {
        Ok(v) if v.is_object() || v.is_array() => v,
        _ => Value::String(stdout.into_owned()),
    };
    let report = json!({"status":output.status.code(),"output":data,"stderr":stderr});
    if let Some(t) = sent {
        let written = t.join().map_err(|_| "Could not write stdin")?;
        if output.status.success() {
            written.map_err(|e| e.to_string())?
        }
    }
    if output.status.success() {
        Ok(report)
    } else {
        Err(report.to_string())
    }
}

pub fn start(args: &[OsString]) -> Result<i32, String> {
    let allow = match args {
        [] => false,
        [x] if x == "--allow-print" => true,
        _ => return Err("Usage: helion mcp [--allow-print]".into()),
    };
    let tools = definitions(allow);
    protocol::serve(|request| {
        protocol::reply(
            request,
            "helion-suite",
            env!("CARGO_PKG_VERSION"),
            tools.clone(),
            |name, p| call(name, p, allow),
        )
    });
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuse_other_executables_and_physical_prints() {
        for (app, op) in [
            ("helion_cli", "mcp"),
            ("helion_docs", "print"),
            ("helion_cli", "print"),
            ("helion_notes", "--mcp"),
            ("shell", "ls"),
        ] {
            assert!(call(app, &json!({"action":op}), false).is_err());
        }
    }
}
