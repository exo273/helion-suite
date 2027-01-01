// Structural sentinels are whole paragraphs/slides. Inline sentinels are tokens
// within one text field. User values never enter the parser.
use super::{Env, MAX, Value, lookup, truthy};
use std::ops::Range;
type Res<T> = Result<T, String>;
pub struct Budget {
    bytes: usize,
    steps: usize,
    pub count: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            bytes: MAX as usize,
            steps: 100_000,
            count: 0,
        }
    }
}
impl Budget {
    pub fn charge(&mut self, n: usize) -> Res<()> {
        self.bytes = self
            .bytes
            .checked_sub(n)
            .ok_or("Native template exceeds 32 MiB")?;
        Ok(())
    }
    fn step(&mut self) -> Res<()> {
        self.steps = self
            .steps
            .checked_sub(1)
            .ok_or("Native template exceeds 100000 steps")?;
        Ok(())
    }
}
pub type Scope<'a> = std::collections::HashMap<&'a str, &'a Value>;
pub fn scope(v: &serde_json::Map<String, Value>) -> Scope<'_> {
    v.iter().map(|(k, v)| (k.as_str(), v)).collect()
}
pub fn marker(s: &str) -> bool {
    let s = s.trim();
    let Some(t) = s.strip_prefix("{{").and_then(|x| x.strip_suffix("}}")) else {
        return false;
    };
    !t.contains("}}") && (t.trim().starts_with(['#', '/']) || t.trim() == "else")
}
enum Node<'a> {
    Emit(usize),
    If(&'a str, Option<&'a str>, Vec<Node<'a>>, Vec<Node<'a>>),
    Each(&'a str, &'a str, Vec<Node<'a>>),
}
fn parse<'a>(parts: &[&'a str], at: &mut usize, depth: usize) -> Res<(Vec<Node<'a>>, &'a str)> {
    if depth > 32 {
        return Err("Native template nesting exceeds 32".into());
    }
    let mut nodes = vec![];
    while *at < parts.len() {
        let i = *at;
        *at += 1;
        let s = parts[i].trim();
        if !marker(s) {
            nodes.push(Node::Emit(i));
            continue;
        }
        let tag = s[2..s.len() - 2].trim();
        if matches!(tag, "else" | "/each" | "/if") {
            return Ok((nodes, tag));
        }
        if let Some(cond) = tag.strip_prefix("#if ") {
            let (key, eq) = cond.split_once("==").map_or((cond.trim(), None), |(k, v)| {
                (k.trim(), Some(v.trim().trim_matches('"')))
            });
            if key.is_empty() {
                return Err("Missing condition".into());
            }
            let (yes, mut close) = parse(parts, at, depth + 1)?;
            let mut no = vec![];
            if close == "else" {
                (no, close) = parse(parts, at, depth + 1)?;
            }
            if close != "/if" {
                return Err(format!("Expected {{{{/if}}}} after item {}", i + 1));
            }
            nodes.push(Node::If(key, eq, yes, no))
        } else if let Some(expr) = tag.strip_prefix("#each ") {
            let words = expr.split_whitespace().collect::<Vec<_>>();
            let (key, alias) = match words.as_slice() {
                [v] => (*v, "item"),
                [v, "as", a] if !a.contains('.') => (*v, *a),
                _ => return Err("Expected #each rows as item".into()),
            };
            let (body, close) = parse(parts, at, depth + 1)?;
            if close != "/each" || body.is_empty() {
                return Err(format!("Expected nonempty each block at item {}", i + 1));
            }
            nodes.push(Node::Each(key, alias, body))
        } else {
            return Err(format!("Invalid native directive {tag}"));
        }
    }
    Ok((nodes, ""))
}
type Emit<'a> = dyn FnMut(usize, &Scope, &mut Budget) -> Res<()> + 'a;
fn run<'a>(nodes: &[Node<'a>], env: &mut Env<'a>, budget: &mut Budget, emit: &mut Emit) -> Res<()> {
    for node in nodes {
        budget.step()?;
        match node {
            Node::Emit(i) => emit(*i, env, budget)?,
            Node::If(key, eq, yes, no) => {
                let value = lookup(env, key)?;
                let ok = match eq {
                    None => truthy(value),
                    Some(expected) => match value {
                        Value::String(s) => s == expected,
                        _ => value.to_string() == *expected,
                    },
                };
                run(if ok { yes } else { no }, env, budget, emit)?
            }
            Node::Each(key, alias, body) => {
                let list = lookup(env, key)?
                    .as_array()
                    .ok_or_else(|| format!("Expected array: {key}"))?;
                for item in list {
                    let old = env.insert(alias, item);
                    run(body, env, budget, emit)?;
                    if let Some(v) = old {
                        env.insert(alias, v);
                    } else {
                        env.remove(alias);
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn blocks(
    parts: &[&str],
    env: &Scope,
    budget: &mut Budget,
    mut emit: impl FnMut(usize, &Scope, &mut Budget) -> Res<()>,
) -> Res<()> {
    let (nodes, end) = parse(parts, &mut 0, 0)?;
    if !end.is_empty() {
        return Err(format!("Unexpected {end}"));
    }
    if nodes.iter().all(|n| matches!(n, Node::Emit(_))) {
        for i in 0..parts.len() {
            budget.step()?;
            emit(i, env, budget)?;
        }
        return Ok(());
    }
    run(&nodes, &mut env.clone(), budget, &mut emit)
}
pub fn inline(
    s: &str,
    env: &Scope,
    budget: &mut Budget,
    mut write: impl FnMut(Range<usize>, Option<&str>) -> Res<()>,
) -> Res<()> {
    let mut parts = vec![];
    let mut at = 0;
    while let Some(delta) = s[at..].find("{{") {
        let start = at + delta;
        if start > at {
            parts.push(&s[at..start])
        }
        let rest = &s[start + 2..];
        let end = rest.find("}}").ok_or("Unclosed placeholder")?;
        if rest[..end].contains(['\n', '\t', '\r', '\u{fffc}', '\u{2029}']) {
            return Err("Placeholder crosses a boundary".into());
        }
        at = start + end + 4;
        parts.push(&s[start..at]);
        if parts.len() > 100_000 {
            return Err("Too many template tokens".into());
        }
    }
    if at < s.len() {
        parts.push(&s[at..])
    }
    let mut offset = 0;
    let ranges = parts
        .iter()
        .map(|p| {
            let start = offset;
            offset += p.len();
            start..offset
        })
        .collect::<Vec<_>>();
    blocks(&parts, env, budget, |i, vars, b| {
        let p = parts[i];
        let range = ranges[i].clone();
        if !p.starts_with("{{") {
            b.charge(p.len())?;
            return write(range, None);
        }
        let key = p[2..p.len() - 2].trim();
        let v = lookup(vars, key)?;
        let scalar;
        let value = match v {
            Value::String(t) => t.as_str(),
            Value::Bool(_) | Value::Number(_) => {
                scalar = v.to_string();
                &scalar
            }
            _ => return Err(format!("Expected scalar variable: {key}")),
        };
        if value.chars().any(char::is_control) || value.contains(['\u{fffc}', '\u{2029}']) {
            return Err("Expected single-line value".into());
        }
        b.charge(value.len())?;
        b.count += 1;
        write(range, Some(value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn render(text: &str, vars: Value) -> Res<String> {
        let mut out = String::new();
        inline(
            text,
            &scope(vars.as_object().unwrap()),
            &mut Budget::default(),
            |r, v| {
                out.push_str(v.unwrap_or(&text[r]));
                Ok(())
            },
        )?;
        Ok(out)
    }
    #[test]
    fn lazy_shadowed_and_single_pass() {
        let vars =
            json!({"item":"root","people":[{"list":["{{item}}","ñ"],"vip":true},{"vip":"no"}]});
        let text = "{{#each people}}{{#if item.vip}}{{#each item.list}}[{{item}}]{{/each}}{{else}}skip{{/if}}{{/each}} {{item}}";
        assert_eq!(render(text, vars).unwrap(), "[{{item}}][ñ]skip root");
    }
    #[test]
    fn reject_malformed_or_excessive() {
        for s in [
            "{{else}}",
            "{{/if}}",
            "{{#if ok}}",
            "{{#if ok}}{{else}}{{else}}{{/if}}",
            "{{#each x as a.b}}x{{/each}}",
            "{{#if ok}}x{{/each}}",
            "{{#each x}}{{/each}}",
        ] {
            assert!(render(s, json!({"ok":true,"x":[]})).is_err(), "{s}");
        }
        let s = format!("{}x{}", "{{#if ok}}".repeat(33), "{{/if}}".repeat(33));
        assert!(render(&s, json!({"ok":true})).is_err());
        let mut b = Budget {
            steps: 3,
            ..Budget::default()
        };
        let vars = json!({"x":[1,2,3]});
        assert!(
            inline(
                "{{#each x}}x{{/each}}",
                &scope(vars.as_object().unwrap()),
                &mut b,
                |_, _| Ok(())
            )
            .is_err()
        );
    }
}
