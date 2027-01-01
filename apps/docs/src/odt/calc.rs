// Numeric ODT table expressions only. No external references, scripts or I/O.
use super::*;
use std::ops::Range;
type Key = (usize, usize);
type ResultValue = Option<(f64, bool)>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Numeric {
    formula: String,
    raw: String,
    display: String,
}
impl Numeric {
    pub(super) fn set_result(&mut self, v: &str) {
        self.raw = v.into();
        self.display = v.into();
    }
    pub(super) fn read(n: Node) -> Option<Self> {
        if attr(n, "value-type") != "float" {
            return None;
        }
        let raw = attr(n, "value");
        if !raw.parse::<f64>().ok()?.is_finite() {
            return None;
        }
        Some(Self {
            formula: read_formula(n),
            raw: raw.into(),
            display: n
                .descendants()
                .filter(Node::is_text)
                .filter_map(|t| t.text())
                .collect(),
        })
    }
    pub(super) fn hint(&self) -> String {
        source_hint(&self.formula)
    }
    pub(super) fn xml(&self, text: &str) -> String {
        let converted = writer_formula(&self.formula);
        let expr = converted.as_deref().unwrap_or(&self.formula);
        let ns = if expr.starts_with("ooow:") {
            r#" xmlns:ooow="http://openoffice.org/2004/writer""#
        } else {
            ""
        };
        let formula = if self.formula.is_empty() {
            String::new()
        } else {
            format!(r#" table:formula="{}""#, esc(expr))
        };
        let v = if text != self.display && text.parse::<f64>().is_ok_and(f64::is_finite) {
            text
        } else {
            &self.raw
        };
        format!(
            r#"{ns}{formula} office:value-type="float" office:value="{}""#,
            esc(v)
        )
    }
}
// Writer lacks absolute markers and IF in text tables. Only lower numeric
// local expressions. Both sides are evaluated, so reject divisions and
// arbitrary function calls. Preserve the source for subsequent Docs edits.
const OPS: [(&str, &str, &str); 6] = [
    ("<>", "NEQ", "EQ"),
    (">=", "GEQ", "L"),
    ("<=", "LEQ", "G"),
    ("=", "EQ", "NEQ"),
    (">", "G", "LEQ"),
    ("<", "L", "GEQ"),
];
pub(super) fn writer_formula(formula: &str) -> Option<String> {
    let raw = formula.strip_prefix("of:=")?.trim();
    if !raw.is_ascii() || raw.len() > 4096 {
        return None;
    }
    let Some(args) = raw
        .get(..3)
        .filter(|s| s.eq_ignore_ascii_case("IF("))
        .and_then(|_| raw[3..].strip_suffix(')'))
    else {
        return simple_writer(raw);
    };
    let mut parts = args.split(';');
    let cond = parts.next()?.trim();
    let yes = parts.next()?.trim();
    let no = parts.next()?.trim();
    if parts.next().is_some() || args.contains(['/', '*']) {
        return None;
    }
    let (symbol, positive, negative) = OPS.into_iter().find(|(s, _, _)| cond.contains(s))?;
    let (left, right) = cond.split_once(symbol)?;
    fn operand(s: &str) -> Option<String> {
        let s = s.trim();
        if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
            return Some(s.into());
        }
        let key = s.strip_prefix("[.")?.strip_suffix(']')?;
        address(key)?;
        Some(format!("<{}>", key.replace('$', "").to_ascii_uppercase()))
    }
    fn branch(s: &str) -> Option<String> {
        if s.contains('(')
            && !(s.get(..4)?.eq_ignore_ascii_case("SUM(")
                && s.ends_with(')')
                && !s[4..].contains('('))
        {
            return None;
        }
        if s.bytes().all(|b| b.is_ascii_digit()) {
            return operand(s);
        }
        Some(simple_writer(s)?.strip_prefix("ooow:")?.into())
    }
    let (a, b) = (operand(left)?, operand(right)?);
    let (y, n) = (branch(yes)?, branch(no)?);
    let wrap = |v: &str| {
        if let Some(r) = v.strip_prefix("sum <") {
            format!("sum (<{r})")
        } else {
            v.to_owned()
        }
    };
    let (y, n) = (wrap(&y), wrap(&n));
    let result = format!("ooow:({a} {positive} {b})*({y})+({a} {negative} {b})*({n})");
    (result.len() <= 4096).then_some(result)
}
pub(super) fn source_hint(expr: &str) -> String {
    if expr.starts_with("of:=")
        && (expr.contains('$') || expr.to_ascii_uppercase().starts_with("OF:=IF("))
        && writer_formula(expr).is_some()
    {
        format!("<?helion-of {}?>", glib::base64_encode(expr.as_bytes()))
    } else {
        String::new()
    }
}
pub(super) fn read_formula(n: Node) -> String {
    let current = attr(n, "formula");
    if current.starts_with("ooow:")
        && let Some(pi) = n
            .children()
            .filter_map(|n| n.pi())
            .find(|p| p.target == "helion-of")
        && let Some(data) = pi.value.filter(|v| v.len() <= 5500 && v.is_ascii())
        && let Ok(source) = String::from_utf8(glib::base64_decode(data).to_vec())
        && writer_formula(&source).as_deref() == Some(current)
    {
        return source;
    }
    current.into()
}

fn simple_writer(raw: &str) -> Option<String> {
    fn local(s: &str) -> Option<String> {
        let s = s.strip_prefix('.')?;
        address(s)?;
        Some(s.replace('$', "").to_ascii_uppercase())
    }
    if let Some((f, args)) = raw.split_once('(') {
        let op = match f.trim().to_ascii_uppercase().as_str() {
            "SUM" => "sum",
            "AVERAGE" => "mean",
            "MIN" => "min",
            "MAX" => "max",
            _ => "",
        };
        if !op.is_empty()
            && !args.contains(['(', ';'])
            && args.contains(':')
            && args.ends_with("])")
        {
            let range = args
                .strip_suffix(')')?
                .trim()
                .strip_prefix('[')?
                .strip_suffix(']')?;
            let (a, b) = range.split_once(':')?;
            let (a, b) = (local(a)?, local(b)?);
            let (start, end) = (address(&a)?, address(&b)?);
            if start.0 > end.0 || start.1 > end.1 {
                return None;
            }
            return Some(format!("ooow:{op} <{a}:{b}>"));
        }
    }
    let mut s = raw;
    let mut out = String::from("ooow:");
    // Writer can silently flatten nested argument lists. Lower scalar
    // SUM to addition and refuse nested Writer aggregate calls.
    enum Group {
        Parenthesis,
        Sum,
        Aggregate,
    }
    let mut groups = Vec::new();
    let mut operand = true;
    let mut reference = false;
    while let Some(&c) = s.as_bytes().first() {
        match c {
            b'A'..=b'Z' | b'a'..=b'z' if operand && groups.len() < 32 => {
                let (name, args) = s.split_once('(')?;
                let name = name.trim().to_ascii_uppercase();
                if name == "SUM" && !args.split(')').next()?.contains(':') {
                    groups.push(Group::Sum);
                    out.push('(');
                } else {
                    if groups.iter().any(|g| matches!(g, Group::Aggregate)) {
                        return None;
                    }
                    out += match name.as_str() {
                        "SUM" => "sum (",
                        "AVERAGE" => "mean (",
                        "MIN" => "min (",
                        "MAX" => "max (",
                        _ => return None,
                    };
                    groups.push(Group::Aggregate);
                }
                s = args.trim_start();
                continue;
            }
            b';' if !operand => {
                out.push(match groups.last()? {
                    Group::Sum => '+',
                    Group::Aggregate => '|',
                    Group::Parenthesis => return None,
                });
                operand = true;
                s = s[1..].trim_start();
                continue;
            }
            b'[' if operand => {
                let (key, tail) = s[1..].split_once(']')?;
                if let Some((a, b)) = key.split_once(':') {
                    if !matches!(groups.last(), Some(Group::Aggregate))
                        || !out.ends_with('(')
                        || !tail.trim_start().starts_with(')')
                    {
                        return None;
                    }
                    let (a, b) = (local(a)?, local(b)?);
                    let (start, end) = (address(&a)?, address(&b)?);
                    if start.0 > end.0 || start.1 > end.1 {
                        return None;
                    }
                    out += &format!("<{a}:{b}>");
                } else {
                    out += &format!("<{}>", local(key)?);
                }
                s = tail.trim_start();
                operand = false;
                reference = true;
                continue;
            }
            b'0'..=b'9' if operand => {
                let n = s.bytes().take_while(u8::is_ascii_digit).count();
                out += &s[..n];
                s = s[n..].trim_start();
                operand = false;
                continue;
            }
            b'(' if operand && groups.len() < 32 => groups.push(Group::Parenthesis),
            b')' if !operand => {
                groups.pop()?;
            }
            b'+' | b'-' | b'*' | b'/' if !operand => operand = true,
            _ => return None,
        }
        out.push(c as char);
        s = s[1..].trim_start();
    }
    (groups.is_empty() && !operand && reference).then_some(out)
}

#[test]
fn writer_subset() {
    let nested = writer_formula("of:=SUM(MAX([.A1];[.B1]);MIN([.A1];[.B1]))").unwrap();
    assert_eq!(nested, "ooow:(max (<A1>|<B1>)+min (<A1>|<B1>))");
    let mut g = Grid::default();
    g.add((0, 0), 0..1, "6", "2", "2", "");
    g.add((0, 1), 2..3, "4", "4", "4", "");
    g.add((1, 0), 4..5, "0", "0", "0", &nested);
    assert_eq!(g.value((1, 0), 0, &mut 100), Some((10., true)));
    assert_eq!(
        writer_formula("of:=SUM([.A1:.B1])").as_deref(),
        Some("ooow:sum <A1:B1>")
    );
    assert_eq!(
        writer_formula("of:=([.A2]+[.B1])/2").as_deref(),
        Some("ooow:(<A2>+<B1>)/2")
    );
    for expr in [
        "of:=MAX(MIN([.A1];[.B1]);SUM([.A1:.B1]))",
        "of:=[Sheet.A1]",
        "of:=[.$$A$2]",
        "of:=IF([.A1]>0;1/[.A1];0)",
        "of:=SUM([.B3:.A1])",
        "of:=([.B1]/",
        "of:=BAD([.A1])",
        "of:=[.A1]2",
        "ooow:<A1>",
    ] {
        assert!(writer_formula(expr).is_none());
    }
}

struct Input<'a> {
    expr: &'a str,
    value: f64,
    changed: bool,
    range: Range<usize>,
}
#[derive(Default)]
pub(super) struct Grid<'a> {
    cells: HashMap<Key, Input<'a>>,
    // A pending or unsupported result must never feed a dependent expression.
    memo: HashMap<Key, ResultValue>,
}
impl<'a> Grid<'a> {
    pub(super) fn add(
        &mut self,
        key: Key,
        range: Range<usize>,
        current: &str,
        display: &str,
        raw: &str,
        expr: &'a str,
    ) {
        if display.parse::<f64>().ok() != raw.parse::<f64>().ok()
            || (!expr.is_empty() && current != display)
        {
            return;
        }
        if let Ok(value) = current.parse::<f64>()
            && value.is_finite()
        {
            self.cells.insert(
                key,
                Input {
                    expr,
                    value,
                    changed: current != display,
                    range,
                },
            );
        }
    }
    pub(super) fn observe(&mut self, key: Key, prev: Option<&str>, current: &str) {
        if let Some(c) = self.cells.get_mut(&key) {
            c.changed |= prev.is_some_and(|s| s != current);
        }
    }
    fn value(&mut self, key: Key, depth: usize, budget: &mut usize) -> ResultValue {
        *budget = budget.checked_sub(1)?;
        if depth > 32 {
            return None;
        }
        if let Some(v) = self.memo.get(&key) {
            return *v;
        }
        let cell = self.cells.get(&key)?;
        if cell.expr.is_empty() {
            return Some((cell.value, cell.changed));
        }
        let expr = cell.expr;
        self.memo.insert(key, None);
        let raw = expr
            .strip_prefix("of:=")
            .or_else(|| expr.strip_prefix("ooow:"))?;
        if raw.len() > 4096 || !raw.is_ascii() {
            return None;
        }
        let mut parser = Parser {
            rest: raw.trim(),
            grid: self,
            changed: false,
            skip: false,
            budget,
        };
        let v = parser.comparison(depth + 1)?;
        if !parser.rest.is_empty() || !v.is_finite() {
            return None;
        }
        let answer = Some((v, parser.changed));
        self.memo.insert(key, answer);
        answer
    }
    pub(super) fn collect(
        &mut self,
        changes: &mut Vec<(Range<usize>, String)>,
        budget: &mut usize,
    ) {
        let mut keys: Vec<_> = self
            .cells
            .iter()
            .filter(|(_, c)| !c.expr.is_empty())
            .map(|(k, _)| *k)
            .collect();
        keys.sort_unstable();
        for key in keys {
            if let Some((v, true)) = self.value(key, 0, budget) {
                changes.push((self.cells[&key].range.clone(), v.to_string()));
            }
        }
    }
}

fn address(s: &str) -> Option<Key> {
    let s = s.strip_prefix('.').unwrap_or(s);
    let s = s.strip_prefix('$').unwrap_or(s);
    let split = s.find(|c: char| !c.is_ascii_alphabetic())?;
    let (letters, digits) = s.split_at(split);
    let mut col = 0;
    for c in letters.bytes() {
        col = 26 * col + usize::from(c.to_ascii_uppercase() - b'A' + 1);
        if col > 512 {
            return None;
        }
    }
    let digits = digits.strip_prefix('$').unwrap_or(digits);
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let row = digits.parse::<usize>().ok()?;
    Some((row.checked_sub(1)?, col.checked_sub(1)?))
}
struct Parser<'s, 'g, 'a> {
    rest: &'s str,
    grid: &'g mut Grid<'a>,
    changed: bool,
    budget: &'g mut usize,
    skip: bool,
}
impl Parser<'_, '_, '_> {
    fn eat(&mut self, c: char) -> bool {
        if let Some(r) = self.rest.strip_prefix(c) {
            self.rest = r.trim_start();
            true
        } else {
            false
        }
    }
    fn reference(&mut self) -> Option<(Key, Key)> {
        let end = if self.eat('<') {
            '>'
        } else if self.eat('[') {
            ']'
        } else {
            return None;
        };
        let (refstr, tail) = self.rest.split_once(end)?;
        self.rest = tail.trim_start();
        let (a, b) = refstr.split_once(':').unwrap_or((refstr, refstr));
        let (a, b) = (address(a)?, address(b)?);
        (a.0 <= b.0 && a.1 <= b.1).then_some((a, b))
    }
    fn read(&mut self, key: Key, depth: usize) -> Option<f64> {
        if self.skip {
            return Some(0.);
        }
        let (v, changed) = self.grid.value(key, depth, self.budget)?;
        self.changed |= changed;
        Some(v)
    }
    // Comparisons bind less tightly than arithmetic. Keep Writer's
    // angle-bracket references distinct from OpenFormula comparisons.
    fn comparison(&mut self, depth: usize) -> Option<f64> {
        let x = self.expr(0, depth)?;
        for (op, word, _) in OPS {
            if let Some(tail) = self.rest.strip_prefix(op).or_else(|| {
                self.rest
                    .strip_prefix(word)
                    .filter(|v| v.starts_with(char::is_whitespace))
            }) {
                self.rest = tail.trim_start();
                let y = self.expr(0, depth)?;
                let b = match op {
                    "<>" => x != y,
                    ">=" => x >= y,
                    "<=" => x <= y,
                    "=" => x == y,
                    ">" => x > y,
                    _ => x < y,
                };
                return Some(u8::from(b) as f64);
            }
        }
        Some(x)
    }
    fn expr(&mut self, min: u8, depth: usize) -> Option<f64> {
        if depth > 32 {
            return None;
        }
        let mut x = if self.eat('(') {
            let v = self.comparison(depth + 1)?;
            self.eat(')').then_some(v)?
        } else if self.eat('-') {
            -self.expr(3, depth + 1)?
        } else if self.eat('+') {
            self.expr(3, depth + 1)?
        } else if self.rest.starts_with(['<', '[']) {
            let (a, b) = self.reference()?;
            if a != b {
                return None;
            }
            self.read(a, depth)?
        } else if self.rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            self.function(depth + 1)?
        } else {
            let len = self
                .rest
                .bytes()
                .take_while(|c| c.is_ascii_digit() || *c == b'.')
                .count();
            let n = self.rest[..len].parse::<f64>().ok()?;
            self.rest = self.rest[len..].trim_start();
            n
        };
        while let Some(op) = self.rest.chars().next() {
            let power = match op {
                '+' | '-' => 1,
                '*' | '/' => 2,
                _ => break,
            };
            if power < min {
                break;
            }
            self.eat(op);
            let y = self.expr(power + 1, depth + 1)?;
            if self.skip {
                x = 0.;
                continue;
            }
            x = match op {
                '+' => x + y,
                '-' => x - y,
                '*' => x * y,
                _ => x / y,
            };
            if !x.is_finite() {
                return None;
            }
        }
        x.is_finite().then_some(x)
    }
    fn function(&mut self, depth: usize) -> Option<f64> {
        if depth > 32 {
            return None;
        }
        let len = self
            .rest
            .bytes()
            .take_while(u8::is_ascii_alphabetic)
            .count();
        let op = self.rest[..len].to_ascii_uppercase();
        self.rest = self.rest[len..].trim_start();
        let parens = self.eat('(');
        if parens && op == "IF" {
            let condition = self.comparison(depth + 1)? != 0.;
            if !self.eat(';') {
                return None;
            }
            // Parse both branches but do not visit dependencies, expand
            // ranges or evaluate arithmetic in the unselected branch.
            let outer = self.skip;
            self.skip = outer || !condition;
            let yes = self.comparison(depth + 1)?;
            if !self.eat(';') {
                return None;
            }
            self.skip = outer || condition;
            let no = self.comparison(depth + 1)?;
            self.skip = outer;
            return self.eat(')').then_some(if condition { yes } else { no });
        }
        let mut values = vec![];
        loop {
            let saved = self.rest;
            if let Some((a, b)) = self.reference().filter(|(a, b)| a != b || !parens) {
                if self.skip {
                    values.push(0.)
                } else {
                    for row in a.0..=b.0 {
                        for col in a.1..=b.1 {
                            values.push(self.read((row, col), depth)?);
                        }
                    }
                }
            } else {
                if !parens {
                    return None;
                }
                self.rest = saved;
                values.push(self.comparison(depth + 1)?);
            }
            if !parens || !(self.eat(';') || self.eat('|')) {
                break;
            }
        }
        if parens && !self.eat(')') {
            return None;
        }
        let sum = || values.iter().sum::<f64>();
        Some(match op.as_str() {
            "AND" => u8::from(values.iter().all(|x| *x != 0.)) as f64,
            "OR" => u8::from(values.iter().any(|x| *x != 0.)) as f64,
            "NOT" if values.len() == 1 => u8::from(values[0] == 0.) as f64,
            "ROUND" if values.len() == 2 && values[1].fract() == 0. && values[1].abs() <= 15. => {
                let scale = 10f64.powi(values[1] as i32);
                (values[0] * scale).round() / scale
            }
            "SUM" => sum(),
            "MEAN" | "AVERAGE" => sum() / values.len() as f64,
            "COUNT" => values.len() as f64,
            "MIN" => values.into_iter().reduce(f64::min)?,
            "MAX" => values.into_iter().reduce(f64::max)?,
            "PRODUCT" => values.iter().product(),
            "ABS" if values.len() == 1 => values[0].abs(),
            _ => return None,
        })
    }
}

impl<'a> Grid<'a> {
    pub(super) fn number(&mut self, key: Key, range: Range<usize>, text: &str, n: &'a Numeric) {
        self.add(key, range, text, &n.display, &n.raw, &n.formula);
    }
}

#[test]
fn dependencies_ranges_and_guards() {
    let mut grid = Grid::default();
    grid.add((0, 0), 0..1, "6", "2", "2", "");
    grid.add((0, 1), 2..3, "4", "4", "4", "");
    for (r, expr, want) in [
        (1, "ooow:sum <A1:B1>", Some(10.)),
        (2, "of:=AVERAGE([.A1:.B1])*[.A2]", Some(50.)),
        (3, "ooow:(<A3>-<B1>)/2", Some(23.)),
        (4, "of:=MAX([.A1:.A4])-MIN([.A1:.A4])", Some(44.)),
        (5, "of:=PRODUCT([.A1:.B1])+ABS(-3)", Some(27.)),
        (6, "of:=COUNT([.A1:.B1])", Some(2.)),
        (7, "ooow:<A8>", None),
        (8, "of:=[.A1]/0", None),
        (9, "of:=SUM([Sheet2.A1:.B1])", None),
        (10, "ooow:<A8>+<A1>", None),
    ] {
        grid.add((r, 0), 4..5, "0", "0", "0", expr);
        assert_eq!(
            grid.value((r, 0), 0, &mut 1000),
            want.map(|n| (n, true)),
            "{expr}"
        );
    }
}

#[test]
fn changed_numeric_dependencies_survive_two_saves() {
    for (name, writer) in [
        ("writer", true),
        ("openformula", false),
        ("nested", false),
        ("absolute", false),
    ] {
        let (sum, derived) = if name == "nested" {
            (
                "of:=SUM(MAX([.A1];[.B1]);MIN([.A1];[.B1]))",
                "of:=AVERAGE([.A2];[.B1])",
            )
        } else if name == "absolute" {
            (
                "of:=IF([.$A$1]&gt;[.B$1];SUM([.$A1:.B$1]);[.B1]+[.$A$1])",
                "of:=([.$A$2]+[.B$1])/2",
            )
        } else if writer {
            ("ooow:sum &lt;A1:B1&gt;", "ooow:(&lt;A2&gt;+&lt;B1&gt;)/2")
        } else {
            ("of:=SUM([.A1:.B1])", "of:=([.A2]+[.B1])/2")
        };
        let table = format!(
            r#"<table:table table:name="Test" xmlns:ooow="http://openoffice.org/2004/writer"><table:table-column table:number-columns-repeated="2"/>
            <table:table-row><table:table-cell office:value-type="float" office:value="12"><text:p>12</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="30"><text:p>30</text:p></table:table-cell></table:table-row>
            <table:table-row><table:table-cell office:value-type="float" office:value="42" table:formula="{sum}"><text:p>42</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="36" table:formula="{derived}"><text:p>36</text:p></table:table-cell></table:table-row>
            </table:table>"#
        );
        for frame in [false, true] {
            let body = if frame {
                format!(
                    r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="10cm"><draw:text-box>{table}</draw:text-box></draw:frame></text:p>"#
                )
            } else {
                table.clone()
            };
            let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
            std::fs::write(
                &path,
                package(
                    "text",
                    content("text", "", &body),
                    &paper_styles(&Section::default(), "en-US"),
                    &[],
                )
                .unwrap(),
            )
            .unwrap();
            let mut doc = open(&path).unwrap();
            std::fs::remove_file(path).unwrap();
            let mut editor = crate::editor::Editor::new(doc.clone());
            for (input, total, mean) in
                [("106", "136", "83"), ("12", "42", "36"), ("10", "40", "35")]
            {
                editor.change(false, |s| {
                    s.anchor = 0;
                    s.pos = s.doc.text.split_whitespace().next().unwrap().len();
                    s.replace(input)
                });
                assert_eq!(
                    editor.now.doc.text.split_whitespace().collect::<Vec<_>>(),
                    [input, "30", total, mean]
                );
                assert_eq!(editor.now.pos, input.len());
            }
            editor.history(false);
            assert_eq!(editor.now.doc.text, doc.text);
            editor.history(true);
            assert!(editor.now.doc.text.ends_with("35"));
            doc.replace(0..2, "106", &doc.font(0));
            let first = exchange(&doc, &format!("{name}-{frame}-1.odt"));
            let mut second = exchange(&first, &format!("{name}-{frame}-2.odt"));
            assert_eq!(
                second.text.split_whitespace().collect::<Vec<_>>(),
                ["106", "30", "136", "83"]
            );
            second.replace(0..3, "10", &second.font(0));
            let edited = exchange(&second, &format!("{name}-{frame}-3.odt"));
            assert_eq!(
                edited.text.split_whitespace().collect::<Vec<_>>(),
                ["10", "30", "40", "35"]
            );
        }
    }
}

#[test]
fn live_result_before_input_tracks_caret_and_manual_override() {
    let mut d = Doc::default();
    d.replace(0..0, "4\t2", &Font::default());
    let mut row = crate::table::GridRow::default().normalized(2);
    for (cell, (v, f)) in row.cells.iter_mut().zip([("4", "of:=[.B1]*2"), ("2", "")]) {
        cell.numeric = Some(
            Numeric {
                raw: v.into(),
                display: v.into(),
                formula: f.into(),
            }
            .into(),
        );
    }
    d.paras[0].table = Some(row);
    let mut e = crate::editor::Editor::new(d);
    e.change(true, |s| {
        s.go(3, false);
        s.replace("0")
    });
    assert_eq!(e.now.doc.text, "40\t20");
    assert_eq!((e.now.pos, e.now.anchor), (5, 5));
    e.change(false, |s| {
        s.anchor = 0;
        s.pos = 2;
        s.replace("77")
    });
    e.change(false, |s| {
        s.go(5, false);
        s.replace("0")
    });
    assert_eq!(e.now.doc.text, "77\t200");
}

#[test]
fn conditional_and_mixed_references() {
    let mut g = Grid::default();
    g.add((0, 0), 0..1, "6", "2", "2", "");
    g.add((0, 1), 2..3, "4", "4", "4", "");
    for (i, (expr, want)) in [
        (
            "of:=IF(AND([.$A$1]>=6;[.B$1]<>0);ROUND(MAX(SUM([.$A1:.B$1]);3)/3;2);1/0)",
            Some(3.33),
        ),
        (
            "of:=IF(OR([.A1]<0;NOT([.B1]=4));[.A3];IF([.A1]>[.B1];[.$A$2];0))",
            Some(3.33),
        ),
        ("of:=IF([.A1]<=6;[.A4];1)", None),
        ("of:=IF([.A1]=6;1/0;2)", None),
        ("of:=IF([.A1]>0;1;)", None),
        ("of:=IF([.A1]>0;1;SUM([.A1:.A999999999]))", Some(1.)),
        ("of:=IF([.A1]>0;SUM([.A1:.B1]);0)", Some(10.)),
        ("of:=[.A+1]", None),
        ("of:=SUM(MAX([.A1];[.B1]);MIN([.A1];[.B1]))", Some(10.)),
    ]
    .into_iter()
    .enumerate()
    {
        let k = (i + 1, 0);
        g.add(k, 4..5, "0", "0", "0", expr);
        assert_eq!(g.value(k, 0, &mut 100), want.map(|v| (v, true)), "{expr}");
    }
}

#[test]
fn conditional_translation_checks_both_branches() {
    let of = "of:=IF([.$A$1]>[.B$1];SUM([.$A1:.B$1]);[.B1]-[.$A$1])";
    let formula = writer_formula(of).unwrap();
    for (a, expected) in [("106", 136.), ("10", 20.), ("30", 0.)] {
        let mut g = Grid::default();
        g.add((0, 0), 0..1, a, "2", "2", "");
        g.add((0, 1), 2..3, "30", "30", "30", "");
        g.add((1, 0), 4..5, "0", "0", "0", &formula);
        assert_eq!(g.value((1, 0), 0, &mut 200), Some((expected, true)));
    }
    let xml = format!(r#"<cell formula="ooow:1+2">{}</cell>"#, source_hint(of));
    assert_eq!(
        read_formula(Document::parse(&xml).unwrap().root_element()),
        "ooow:1+2"
    );
}
