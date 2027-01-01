// Shared, headless JSON authoring for Docs and Slides.
use super::*;
use serde_json::{Value, json};
use std::io::Read;

pub type Build = Result<(Vec<u8>, Value), String>;

pub fn color(s: &str) -> Result<u32, String> {
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Expected #RRGGBB, got {s}"));
    }
    u32::from_str_radix(&s[1..], 16).map_err(|e| e.to_string())
}

pub fn matrix(rows: Vec<Vec<Value>>, max_rows: usize) -> Result<Vec<String>, String> {
    let width = rows.first().map_or(0, Vec::len);
    if rows.len() > max_rows || !(1..=32).contains(&width) || rows.iter().any(|r| r.len() != width)
    {
        return Err(format!(
            "Expected rectangular rows, maximum {max_rows} x 32"
        ));
    }
    rows.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|v| match v {
                    Value::String(s) if !s.contains(['\n', '\t', '\r', '\u{2029}', '\u{fffc}']) => {
                        Ok(s)
                    }
                    Value::Null => Ok(String::new()),
                    Value::Bool(_) | Value::Number(_) => Ok(v.to_string()),
                    _ => Err("Expected single-line scalar cells".to_string()),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|v| v.join("\t"))
        })
        .collect()
}

mod merge;
const MAX: u64 = 32 * 1024 * 1024;
fn read(path: &Path) -> Result<Vec<u8>, String> {
    let reader: Box<dyn Read> = if path == Path::new("-") {
        Box::new(std::io::stdin())
    } else {
        Box::new(fs::File::open(path).map_err(|e| e.to_string())?)
    };
    let mut buf = vec![];
    reader
        .take(MAX + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > MAX {
        return Err("JSON exceeds 32 MiB".into());
    }
    Ok(buf)
}

// Resolve placeholders once, after parsing. Values cannot inject new operations.
type Env<'a> = std::collections::HashMap<&'a str, &'a Value>;
fn lookup<'a>(vars: &Env<'a>, key: &str) -> Result<&'a Value, String> {
    if let Some(v) = vars.get(key) {
        return Ok(*v);
    }
    let mut path = key.split('.');
    let first = path.next().unwrap_or_default();
    path.try_fold(
        vars.get(first)
            .copied()
            .ok_or_else(|| format!("Missing variable: {key}"))?,
        |v, k| v.get(k).ok_or_else(|| format!("Missing variable: {key}")),
    )
}
pub mod native;
fn truthy(value: &Value) -> bool {
    match value {
        Value::Bool(b) => *b,
        Value::Null => false,
        Value::Number(n) => n.as_f64() != Some(0.),
        Value::String(s) => !matches!(
            s.trim().to_lowercase().as_str(),
            "" | "0" | "false" | "no" | "falso"
        ),
        Value::Array(v) => !v.is_empty(),
        Value::Object(v) => !v.is_empty(),
    }
}
fn expand(plan: &[u8], vars: &[u8]) -> Result<Vec<u8>, String> {
    let ops: Vec<Value> = serde_json::from_slice(plan).map_err(|e| e.to_string())?;
    let vars: serde_json::Map<String, Value> =
        serde_json::from_slice(vars).map_err(|e| e.to_string())?;
    let mut remaining = MAX as usize;
    fn sub(v: &mut Value, vars: &Env, remaining: &mut usize) -> Result<(), String> {
        match v {
            Value::Array(items) => {
                for item in items {
                    sub(item, vars, remaining)?
                }
            }
            Value::Object(map) => {
                for (key, item) in map {
                    if key != "op" {
                        sub(item, vars, remaining)?
                    }
                }
            }
            Value::String(s) if s.contains("{{") => {
                let mut rest = s.as_str();
                let mut out = String::new();
                while let Some((before, tail)) = rest.split_once("{{") {
                    let (key, after) = tail.split_once("}}").ok_or("Unclosed variable")?;
                    let key = key.trim();
                    let value = lookup(vars, key)?;
                    let n = value
                        .as_str()
                        .map_or_else(|| value.to_string().len(), str::len);
                    *remaining = remaining
                        .checked_sub(n)
                        .ok_or("Expanded variables exceed 32 MiB")?;
                    if rest.len() == s.len() && before.is_empty() && after.is_empty() {
                        *v = value.clone();
                        return Ok(());
                    }
                    out.push_str(before);
                    match value {
                        Value::String(x) => out.push_str(x),
                        Value::Number(_) | Value::Bool(_) => out.push_str(&value.to_string()),
                        _ => return Err(format!("Expected scalar for {key}")),
                    }
                    rest = after;
                }
                out.push_str(rest);
                *s = out;
            }
            _ => {}
        }
        Ok(())
    }
    fn walk<'a>(
        ops: &'a [Value],
        env: &mut Env<'a>,
        out: &mut Vec<Value>,
        budget: &mut usize,
        steps: &mut usize,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 32 {
            return Err("Template nesting exceeds 32".into());
        }
        for op in ops {
            *steps = steps
                .checked_sub(1)
                .ok_or("Template exceeds 100000 steps")?;
            let name = op["op"].as_str().ok_or("Expected an operation name")?;
            if !matches!(name, "if" | "each") {
                let mut item = op.clone();
                let mut remaining = *budget;
                sub(&mut item, env, &mut remaining)?;
                *budget = budget
                    .checked_sub(item.to_string().len() + 1)
                    .ok_or("Expanded plan exceeds 32 MiB")?;
                out.push(item);
                continue;
            }
            let fields: &[&str] = if name == "if" {
                &["op", "var", "equals", "then", "else"]
            } else {
                &["op", "var", "as", "do"]
            };
            if op
                .as_object()
                .unwrap()
                .keys()
                .any(|k| !fields.contains(&k.as_str()))
            {
                return Err(format!("Unknown field in {name}"));
            }
            let key = op["var"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("Expected var")?;
            let value = lookup(env, key)?;
            if name == "if" {
                let yes = op["then"].as_array().ok_or("Expected then array")?;
                let no = op
                    .get("else")
                    .map(|v| v.as_array().ok_or("Expected else array"))
                    .transpose()?;
                let ok = if let Some(eq) = op.get("equals") {
                    value == eq
                } else {
                    truthy(value)
                };
                if let Some(body) = if ok { Some(yes) } else { no } {
                    walk(body, env, out, budget, steps, depth + 1)?
                }
            } else {
                let body = op["do"]
                    .as_array()
                    .filter(|a| !a.is_empty())
                    .ok_or("Expected nonempty do array")?;
                let alias = match op.get("as") {
                    None => "item",
                    Some(v) => v
                        .as_str()
                        .filter(|s| !s.is_empty() && !s.contains('.'))
                        .ok_or("Invalid loop alias")?,
                };
                for item in value
                    .as_array()
                    .ok_or_else(|| format!("Expected array: {key}"))?
                {
                    let prior = env.insert(alias, item);
                    walk(body, env, out, budget, steps, depth + 1)?;
                    if let Some(x) = prior {
                        env.insert(alias, x);
                    } else {
                        env.remove(alias);
                    }
                }
            }
        }
        Ok(())
    }
    let mut env = vars.iter().map(|(k, v)| (k.as_str(), v)).collect();
    let mut expanded = vec![];
    walk(
        &ops,
        &mut env,
        &mut expanded,
        &mut remaining,
        &mut 100000,
        0,
    )?;
    let bytes = serde_json::to_vec(&expanded).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX {
        return Err("Expanded plan exceeds 32 MiB".into());
    }
    Ok(bytes)
}

// Native document templates resolve all offsets against the original text.
pub fn slots(
    text: &str,
    vars: &serde_json::Map<String, Value>,
    budget: &mut usize,
) -> Result<Vec<(std::ops::Range<usize>, String)>, String> {
    let env = native::scope(vars);
    let mut hits = vec![];
    let mut cursor = 0;
    while let Some(open) = text[cursor..].find("{{") {
        let start = cursor + open;
        let rest = &text[start + 2..];
        let (key, _) = rest.split_once("}}").ok_or("Unclosed placeholder")?;
        cursor = start + key.len() + 4;
        if key.contains(['\n', '\t', '\r', '\u{fffc}', '\u{2029}']) {
            return Err("Placeholder crosses a boundary".into());
        }
        let key = key.trim();
        let value = match lookup(&env, key)? {
            Value::String(s) => s.clone(),
            v @ (Value::Bool(_) | Value::Number(_)) => v.to_string(),
            _ => return Err(format!("Expected scalar variable: {key}")),
        };
        if value.chars().any(char::is_control) || value.contains(['\u{fffc}', '\u{2029}']) {
            return Err(format!("Expected single-line text: {key}"));
        }
        *budget = budget
            .checked_sub(value.len())
            .ok_or("Expanded variables exceed 32 MiB")?;
        hits.push((start..cursor, value))
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_variables_are_single_pass() {
        let bytes = expand(
            br#"[{"op":"text","text":"Hello {{name}}","size":"{{n}}","rows":"{{rows}}"}]"#,
            br#"{"name":"a\"{{n}}","n":24,"rows":[[1,2]]}"#,
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            json!([{"op":"text","text":"Hello a\"{{n}}","size":24,"rows":[[1,2]]}])
        );
    }
    #[test]
    fn missing_and_invalid_variables() {
        for s in ["{{missing}}", "{{open", "hello {{rows}}"] {
            assert!(
                expand(
                    json!([{"op":"text","text":s}]).to_string().as_bytes(),
                    br#"{"rows":[]}"#
                )
                .is_err()
            );
        }
    }
}

pub fn dispatch(
    app: &str,
    schema: impl FnOnce() -> Value,
    build: impl Fn(Option<&Path>, &str, &[u8]) -> Build,
) {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if args.first().is_none_or(|v| v != "--headless") {
        return;
    }
    let help = format!(
        "helion {app} merge TEMPLATE DATA (--outdir DIR | --combined OUTPUT) [--name PATTERN] [--format EXT] [--sheet NAME | --index N] [--dry-run] [--json]\nhelion {app} render TEMPLATE VARS.json|- [-o COPY] [--dry-run] [--json]\nhelion {app} replace FILE QUERY TEXT [-o COPY] [--json] [--dry-run]\nhelion {app} schema | inspect FILE | find FILE QUERY\nhelion {app} create OUTPUT PLAN.json|- [--vars FILE] [--json] [--dry-run]\nhelion {app} batch INPUT PLAN.json|- [-o COPY] [--vars FILE] [--json] [--dry-run]"
    );
    let action = args.get(1).and_then(|x| x.to_str());
    if action == Some("merge") {
        if args.len() == 3 && args[2] == "--help" {
            println!("{help}");
            std::process::exit(0)
        }
        merge::dispatch(app, &args[2..], build)
    }
    if action == Some("schema") && args.len() == 2 {
        let mut schema = schema();
        schema["minItems"] = json!(1);
        let ops = schema["$defs"]["Op"]["oneOf"].as_array_mut().unwrap();
        let body = json!({"type":"array","items":{"$ref":"#/$defs/Op"}});
        ops.push(json!({"type":"object","additionalProperties":false,"required":["op","var","then"],"properties":{"op":{"const":"if"},"var":{"type":"string","minLength":1},"equals":{},"then":body,"else":body}}));
        let mut nonempty = body;
        nonempty["minItems"] = json!(1);
        ops.push(json!({"type":"object","additionalProperties":false,"required":["op","var","do"],"properties":{"op":{"const":"each"},"var":{"type":"string","minLength":1},"as":{"type":"string","minLength":1},"do":nonempty}}));
        schema["title"] = json!(format!("Helion {app} plan"));
        println!("{}", serde_json::to_string_pretty(&schema).unwrap());
        std::process::exit(0)
    }
    if !matches!(
        action,
        Some("replace" | "render" | "batch" | "create" | "inspect" | "find" | "schema")
    ) {
        if args.len() == 1 || args[1] == "--help" {
            println!("{help}")
        }
        return;
    }
    if args.len() == 3 && args[2] == "--help" {
        println!("{help}");
        std::process::exit(0)
    }
    let mut paths = vec![];
    let (mut json, mut dry, mut out) = (false, false, None);
    let mut vars = None;
    let mut iter = args[2..].iter();
    let fail = || -> ! {
        eprintln!("{help}");
        std::process::exit(2)
    };
    while let Some(arg) = iter.next() {
        match arg.to_str() {
            Some("--vars") if vars.is_none() => {
                vars = Some(PathBuf::from(
                    iter.next()
                        .filter(|v| !v.as_encoded_bytes().starts_with(b"--"))
                        .unwrap_or_else(|| fail()),
                ))
            }
            Some("--dry-run") if !dry => dry = true,
            Some("--json") if !json => json = true,
            Some("-o" | "--output") if out.is_none() => {
                out = Some(PathBuf::from(
                    iter.next()
                        .filter(|v| !v.as_encoded_bytes().starts_with(b"-"))
                        .unwrap_or_else(|| fail()),
                ))
            }
            Some("--") => {
                paths.extend(iter.map(PathBuf::from));
                break;
            }
            Some(v) if v.starts_with('-') && v != "-" => fail(),
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    let direct = matches!(action, Some("inspect" | "find"));
    if matches!(action, Some("render" | "replace")) && vars.is_some()
        || action == Some("schema")
        || paths.len()
            != match action {
                Some("inspect") => 1,
                Some("replace") => 3,
                _ => 2,
            }
        || direct && (vars.is_some() || out.is_some())
    {
        fail()
    }
    let file = &paths[0];
    if direct {
        dry = true;
        json = true
    }
    if vars.as_deref() == Some(Path::new("-")) && paths[1] == Path::new("-") {
        fail()
    }
    let create = action == Some("create");
    if (create || dry) && out.is_some() {
        fail()
    }
    let dest = if create {
        file.clone()
    } else {
        out.unwrap_or_else(|| {
            file.with_extension(format!(
                "edited.{}",
                file.extension().unwrap_or_default().to_string_lossy()
            ))
        })
    };
    let run = || -> Result<Value, String> {
        let buf = if action == Some("replace") {
            json!([{"op":"replace","query":paths[1].to_str().ok_or("Expected UTF-8 query")?,"with":paths[2].to_str().ok_or("Expected UTF-8 text")?}]).to_string().into_bytes()
        } else if action == Some("render") {
            let variables: serde_json::Map<String, Value> =
                serde_json::from_slice(&read(&paths[1])?).map_err(|e| e.to_string())?;
            json!([{"op":"render","variables":variables}])
                .to_string()
                .into_bytes()
        } else if direct {
            let op = if action == Some("inspect") {
                json!({"op":"inspect"})
            } else {
                json!({"op":"find","query":paths[1].to_str().ok_or("Expected UTF-8 query")?})
            };
            json!([op]).to_string().into_bytes()
        } else {
            let buf = read(&paths[1])?;
            if let Some(vars) = vars {
                expand(&buf, &read(&vars)?)?
            } else {
                buf
            }
        };
        let ext = dest
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let (bytes, summary) = build(
            (!create).then_some(file.as_path()),
            if direct {
                ""
            } else {
                if ext.is_empty() {
                    return Err("Expected output extension".into());
                }
                &ext
            },
            &buf,
        )?;
        if !dry {
            publish(&dest, &bytes)?
        }
        Ok(
            json!({"ok":true,"dry_run":dry,"output":(!dry).then(||dest.to_string_lossy()),"bytes":bytes.len(),"summary":summary}),
        )
    };
    match run() {
        Ok(report) => {
            if json || dry {
                println!("{report}")
            } else {
                println!("{}", dest.display())
            }
        }
        Err(e) => {
            if json {
                println!("{}", json!({"ok":false,"error":e,"output":null}))
            }
            eprintln!("helion {app}: {e}");
            std::process::exit(1)
        }
    }
    std::process::exit(0)
}

#[cfg(test)]
mod control_tests {
    use super::*;
    #[test]
    fn nested_scope_and_inactive_branches() {
        let plan = json!([{"op":"each","var":"groups","as":"g","do":[
          {"op":"if","var":"g.active","then":[
           {"op":"each","var":"g.members","as":"person","do":[{"op":"text","text":"{{g.name}} {{person}}"}]}
          ],"else":[{"op":"paragraph","text":"{{person}}"}]}
        ]}]);
        let vars = json!({"person":"outside","groups":[{"name":"A","active":true,"members":["one","two"]},{"active":"false"}]});
        let data = expand(plan.to_string().as_bytes(), vars.to_string().as_bytes()).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&data).unwrap(),
            json!([{"op":"text","text":"A one"},{"op":"text","text":"A two"},{"op":"paragraph","text":"outside"}])
        );
    }
    #[test]
    fn invalid_loop_is_an_error() {
        for plan in [
            json!([{"op":"each","var":"a","do":[]}]),
            json!([{"op":"each","var":"b","do":[{"op":"inspect"}]}]),
            json!([{"op":"if","var":"b","then":[],"typo":true}]),
        ] {
            assert!(expand(plan.to_string().as_bytes(), br#"{"a":[],"b":"str"}"#).is_err())
        }
    }
}
