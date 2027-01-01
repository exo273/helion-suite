use super::*;
use serde::Deserialize;
use std::io::Read;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
enum Op {
    Add {
        name: String,
    },
    Rename {
        name: String,
        to: String,
    },
    Duplicate {
        name: String,
        to: String,
    },
    Delete {
        name: String,
    },
    Write {
        at: String,
        rows: Vec<Vec<Value>>,
    },
    Fill {
        range: String,
        value: Value,
    },
    Clear {
        range: String,
    },
    Style {
        range: String,
        properties: serde_json::Map<String, Value>,
    },
    Get {
        range: String,
    },
}

pub(super) fn tabs(m: &Book) -> Value {
    Value::Array(
        m.get_worksheets_properties()
            .iter()
            .enumerate()
            .map(|(i, s)| json!({"index":i+1,"name":s.name,"state":s.state}))
            .collect(),
    )
}

fn check_name(m: &Book, name: &str, except: Option<u32>) -> Res<()> {
    if name.trim().is_empty()
        || name.encode_utf16().count() > 31
        || name.starts_with('\'')
        || name.ends_with('\'')
        || name.contains(['[', ']', '*', '?', ':', '/', '\\'])
        || name.chars().any(char::is_control)
        || sheet(m, name).is_ok_and(|s| Some(s) != except)
    {
        return Err(format!("Invalid or duplicate sheet name: {name}"));
    }
    Ok(())
}

fn style(m: &mut Book, b: &book::Area, props: &serde_json::Map<String, Value>) -> Res<()> {
    if props.is_empty() {
        return Err("Missing style properties".into());
    }
    for (key, v) in props {
        let text = v
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| v.to_string());
        let prop = match key.as_str() {
            "bold" => "font.b",
            "italic" => "font.i",
            "underline" => "font.u",
            "strike" => "font.strike",
            "wrap" => "alignment.wrap_text",
            "size" if text.parse::<u16>().is_ok_and(|n| (1..=409).contains(&n)) => "font.size",
            "color" | "fill"
                if text.len() == 7
                    && text.starts_with('#')
                    && text[1..].bytes().all(|x| x.is_ascii_hexdigit()) =>
            {
                if key == "color" {
                    "font.color"
                } else {
                    "fill.color"
                }
            }
            "align" => "alignment.horizontal",
            "format" if v.is_string() && !text.is_empty() => "num_fmt",
            _ => return Err(format!("Invalid style: {key}={text}")),
        };
        m.update_range_style(b, prop, &text)?;
    }
    Ok(())
}

fn put(m: &mut Book, s: u32, r: i32, c: i32, v: &Value) -> Res<()> {
    writable(m, s, r, c)?;
    let text = match v {
        Value::Null => {
            m.validate(s, r, c, "")?;
            return m.range_clear_contents(&book::area(s, r, c, 1, 1));
        }
        Value::String(x) => format!("'{x}"),
        Value::Number(n) => {
            let locale = ironcalc::base::locale::get_locale(&m.get_model().get_locale())?;
            n.to_string().replace('.', &locale.numbers.symbols.decimal)
        }
        Value::Bool(v) => v.to_string(),
        Value::Object(obj)
            if obj.len() == 1
                && obj
                    .get("formula")
                    .and_then(Value::as_str)
                    .is_some_and(|x| x.starts_with('=') && x.len() > 1) =>
        {
            formulas::translate(m, s, (r, c), obj["formula"].as_str().unwrap())
        }
        _ => return Err(format!("Invalid cell value at {}", addr(r, c))),
    };
    m.validate(s, r, c, v.as_str().unwrap_or(&text))?;
    m.set_user_input(s, r, c, &text)
}

fn apply(m: &mut Book, selected: Option<u32>, op: Op, reads: &mut Vec<Value>) -> Res<()> {
    match op {
        Op::Add { name } => {
            check_name(m, &name, None)?;
            let n = m.get_worksheets_properties().len();
            m.new_sheet()?;
            m.rename_sheet(n as u32, &name)
        }
        Op::Rename { name, to } => {
            let s = sheet(m, &name)?;
            check_name(m, &to, Some(s))?;
            m.rename_sheet(s, &to)
        }
        Op::Duplicate { name, to } => {
            let s = sheet(m, &name)?;
            check_name(m, &to, None)?;
            m.duplicate_sheet(s)?;
            m.rename_sheet(s + 1, &to)
        }
        Op::Delete { name } => {
            let s = sheet(m, &name)?;
            let visible = |m: &Book| {
                m.get_worksheets_properties()
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| w.state.eq_ignore_ascii_case("visible"))
                    .map(|(i, _)| i as u32)
                    .collect::<Vec<_>>()
            };
            if visible(m).iter().all(|&i| i == s) {
                return Err("Cannot delete last visible sheet".into());
            }
            m.delete_sheet(s)?;
            let next = visible(m)[0];
            m.set_selected_sheet(next)
        }
        Op::Clear { range } => edit(
            &Args {
                action: "clear".into(),
                args: vec![range],
                ..Default::default()
            },
            m,
            selected,
        ),
        Op::Style { range, properties } => {
            let b = bounds(m, selected, &range)?;
            style(m, &b, &properties)
        }
        Op::Get { range } => {
            let b = bounds(m, selected, &range)?;
            let mut cells = vec![];
            for r in b.row..b.row + b.height {
                for c in b.column..b.column + b.width {
                    cells.push(cell(m, b.sheet, r, c)?)
                }
            }
            reads.push(json!({"range":range,"cells":cells}));
            Ok(())
        }
        Op::Write { at, rows } => {
            let mut b = bounds(m, selected, &at)?;
            let width = rows.first().map_or(0, Vec::len);
            if b.width != 1
                || b.height != 1
                || width == 0
                || rows.iter().any(|row| row.len() != width)
            {
                return Err("Expected a starting cell and rectangular rows".into());
            }
            b.height = rows.len() as i32;
            b.width = width as i32;
            book::check(&b)?;
            m.pause_evaluation();
            for (i, row) in rows.iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    put(m, b.sheet, b.row + i as i32, b.column + j as i32, v)?
                }
            }
            m.resume_evaluation();
            Ok(())
        }
        Op::Fill { range, value } => {
            let b = bounds(m, selected, &range)?;
            m.pause_evaluation();
            for r in b.row..b.row + b.height {
                for c in b.column..b.column + b.width {
                    put(m, b.sheet, r, c, &value)?
                }
            }
            m.resume_evaluation();
            Ok(())
        }
    }
}

fn load(path: &str) -> Res<Vec<Op>> {
    let reader: Box<dyn Read> = if path == "-" {
        Box::new(std::io::stdin())
    } else {
        Box::new(std::fs::File::open(path).map_err(|e| e.to_string())?)
    };
    let mut buf = vec![];
    const MAX: u64 = 32 * 1024 * 1024;
    reader
        .take(MAX + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > MAX {
        return Err("Plan exceeds 32 MiB".into());
    }
    let ops: Vec<Op> = serde_json::from_slice(&buf).map_err(|e| e.to_string())?;
    if ops.is_empty() {
        return Err("Empty plan".into());
    }
    Ok(ops)
}

pub(super) fn execute(a: &Args, m: &mut Book, selected: Option<u32>) -> Res<Vec<Value>> {
    let p = &a.args;
    let ops = match a.action.as_str() {
        "batch" | "create" if !p.is_empty() => load(&p[0])?,
        "create" => vec![],
        "add" => vec![Op::Add { name: p[0].clone() }],
        "rename" => vec![Op::Rename {
            name: p[0].clone(),
            to: p[1].clone(),
        }],
        "duplicate" => vec![Op::Duplicate {
            name: p[0].clone(),
            to: p[1].clone(),
        }],
        "delete" => vec![Op::Delete { name: p[0].clone() }],
        "style" => {
            let mut properties = serde_json::Map::new();
            for pair in &p[1..] {
                let (k, v) = pair.split_once('=').ok_or("Expected key=value")?;
                if properties.insert(k.into(), json!(v)).is_some() {
                    return Err(format!("Repeated style {k}"));
                }
            }
            vec![Op::Style {
                range: p[0].clone(),
                properties,
            }]
        }
        _ => return Err(HELP.into()),
    };
    let mut reads = vec![];
    for (i, op) in ops.into_iter().enumerate() {
        apply(m, selected, op, &mut reads).map_err(|e| format!("Operation {}: {e}", i + 1))?;
        m.evaluate();
    }
    Ok(reads)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(m: &mut Book, op: Value) -> Res<()> {
        apply(m, None, serde_json::from_value(op).unwrap(), &mut vec![])?;
        m.evaluate();
        Ok(())
    }
    #[test]
    fn typed_matrix() {
        let mut m = book::empty();
        step(&mut m,json!({"op":"write","at":"B2","rows":[[false,2.5,"001",{"formula":"=C2*2"}],["=1+1",true,null,1]]})).unwrap();
        for (r, c, v) in [
            (2, 2, json!(false)),
            (2, 3, json!(2.5)),
            (2, 4, json!("001")),
            (2, 5, json!(5.0)),
            (3, 2, json!("=1+1")),
            (3, 3, json!(true)),
            (3, 4, Value::Null),
        ] {
            assert_eq!(cell(&m, 0, r, c).unwrap()["value"], v);
        }
    }
    #[test]
    fn invalid_plans() {
        let mut m = book::empty();
        for op in [
            json!({"op":"write","at":"B2","rows":[[1,2],[3]]}),
            json!({"op":"write","at":"XFD1","rows":[[1,2]]}),
            json!({"op":"fill","range":"B2","value":{"formula":"42"}}),
            json!({"op":"style","range":"B2","properties":{"color":"#FFF"}}),
            json!({"op":"delete","name":"Hoja1"}),
            json!({"op":"add","name":"bad/name"}),
        ] {
            assert!(step(&mut m, op).is_err());
        }
        assert!(
            serde_json::from_value::<Op>(json!({"op":"clear","range":"A1","typo":true})).is_err()
        );
    }
    #[test]
    fn rename_tracks_references() {
        let mut m = book::empty();
        step(&mut m, json!({"op":"add","name":"Data"})).unwrap();
        step(&mut m, json!({"op":"fill","range":"Data!A1:A3","value":4})).unwrap();
        step(
            &mut m,
            json!({"op":"fill","range":"A1","value":{"formula":"=SUM(Data!A1:A3)"}}),
        )
        .unwrap();
        step(&mut m, json!({"op":"rename","name":"Data","to":"Infos"})).unwrap();
        step(&mut m, json!({"op":"clear","range":"Infos!A1"})).unwrap();
        assert_eq!(cell(&m, 0, 1, 1).unwrap()["value"], json!(8.0));
    }
}
