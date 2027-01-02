mod batch;
mod records;
use crate::{
    book::{self, Book, CellValue, Res, addr},
    diagnostics, files, formulas, ods,
};
use ironcalc::base::{
    expressions::types::CellReferenceIndex,
    types::{Cell, FormulaValue, SpillValue},
};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    ffi::OsString,
    path::{Path, PathBuf},
};

const HELP: &str = r#"helion sheets create OUTPUT.xlsx [PLAN.json|-]
helion sheets records FILE [--sheet NAME | --index N]
helion sheets tabs FILE [--json]
helion sheets add FILE NAME | delete FILE NAME
helion sheets rename FILE NAME NEW | duplicate FILE NAME NEW
helion sheets style FILE RANGE bold=true fill=#235690 color=#FFFFFF [-o COPY]
helion sheets batch FILE PLAN.json|- [-o COPY] [--dry-run] [--json]
helion sheets get INPUT A1[:B2] [--raw | --formula]
helion sheets set INPUT A1 VALUE [B2 VALUE ...] [--literal | --english] [-o COPY]
helion sheets clear INPUT A1[:B2] [-o COPY]
helion sheets recalc INPUT [-o COPY]
helion sheets formulas INPUT [--range A1:B9]
helion sheets validate INPUT [--range A1:B9] [--strict]
Use --sheet NAME or --index N (from 1), or 'Sheet name!A1'. Reports scan all sheets by default.
Use --json for structured output. --dry-run evaluates changes without saving. Changes use a fresh XLSX or ODS file. --strict blocks writes with issues.
set and clear reject new calculation errors unless --allow-errors is supplied.
Validation exits 3 for errors or strict warnings. Formula input uses sheet syntax or --english."#;

#[derive(Default)]
struct Args {
    action: String,
    input: PathBuf,
    output: Option<PathBuf>,
    sheet: Option<String>,
    index: Option<usize>,
    range: Option<String>,
    args: Vec<String>,
    json: bool,
    raw: bool,
    formula: bool,
    literal: bool,
    english: bool,
    strict: bool,
    allow_errors: bool,
    dry_run: bool,
}
fn string(x: &OsString) -> Res<String> {
    x.clone().into_string().map_err(|_| "Expected UTF-8".into())
}
impl Args {
    fn parse(argv: &[OsString]) -> Res<Self> {
        let mut a = Self {
            action: string(&argv[0])?,
            ..Default::default()
        };
        let mut positional = false;
        let mut seen = HashSet::new();
        let mut input = None;
        let mut iter = argv[1..].iter();
        while let Some(arg) = iter.next() {
            let k = arg.to_str().unwrap_or("");
            if positional || (!k.starts_with("--") && k != "-o") {
                if input.is_none() {
                    input = Some(PathBuf::from(arg))
                } else {
                    a.args.push(string(arg)?)
                }
                continue;
            }
            if k == "--" {
                positional = true;
                continue;
            }
            let key = if k == "-o" { "--output" } else { k };
            if !seen.insert(key) {
                return Err(format!("Repeated {key}"));
            }
            let mut next = || {
                iter.next()
                    .filter(|s| !s.as_encoded_bytes().starts_with(b"--") && !s.is_empty())
                    .ok_or_else(|| format!("Value required for {key}"))
            };
            match key {
                "--output" => a.output = Some(next()?.into()),
                "--index" => {
                    a.index = Some(
                        string(next()?)?
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| i.checked_sub(1))
                            .ok_or("Expected a positive sheet number")?,
                    )
                }
                "--sheet" => a.sheet = Some(string(next()?)?),
                "--range" => a.range = Some(string(next()?)?),
                "--json" => a.json = true,
                "--raw" => a.raw = true,
                "--formula" => a.formula = true,
                "--literal" => a.literal = true,
                "--english" => a.english = true,
                "--dry-run" => a.dry_run = true,
                "--strict" => a.strict = true,
                "--allow-errors" => a.allow_errors = true,
                _ => return Err(format!("Unknown option {key}")),
            }
        }
        a.input = input.ok_or("Expected input file")?;
        let writing = !matches!(
            a.action.as_str(),
            "records" | "tabs" | "get" | "validate" | "formulas"
        );
        let report = matches!(a.action.as_str(), "validate" | "formulas");
        let valid = match a.action.as_str() {
            "set" => !a.args.is_empty() && a.args.len() % 2 == 0,
            "style" => a.args.len() >= 2,
            "rename" | "duplicate" => a.args.len() == 2,
            "create" => {
                a.args.len() <= 1
                    && a.output.is_none()
                    && matches!(extension(&a.input).as_str(), "xlsx" | "ods")
            }
            "add" | "delete" | "batch" | "get" | "clear" => a.args.len() == 1,
            _ => a.args.is_empty(),
        };
        if !valid
            || a.sheet.is_some() && a.index.is_some()
            || a.range.is_some() && !report
            || a.dry_run && (!writing || a.output.is_some())
            || a.output.is_some() && !writing
            || !matches!(
                a.action.as_str(),
                "records" | "get" | "set" | "clear" | "validate" | "formulas" | "style"
            ) && (a.sheet.is_some() || a.index.is_some())
            || a.raw && a.formula
            || (a.raw || a.formula) && a.action != "get"
            || a.literal && a.english
            || (a.literal || a.english) && a.action != "set"
            || a.allow_errors && (!matches!(a.action.as_str(), "set" | "clear") || a.strict)
            || a.strict && !(writing || a.action == "validate")
        {
            return Err(HELP.into());
        }
        Ok(a)
    }
    fn destination(&self) -> Res<PathBuf> {
        if self.action == "create" {
            return Ok(self.input.clone());
        }
        if let Some(p) = &self.output {
            return Ok(p.clone());
        }
        let mut name = self.input.file_stem().ok_or("Missing filename")?.to_owned();
        name.push(if self.action == "recalc" {
            ".recalculated"
        } else {
            ".edited"
        });
        name.push(if extension(&self.input) == "ods" {
            ".ods"
        } else {
            ".xlsx"
        });
        Ok(self.input.with_file_name(name))
    }
}
fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}
pub fn dispatch() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if !args.first().is_some_and(|x| x == "--headless") {
        return;
    }
    if args.len() == 1 || args[1] == "--help" {
        println!("{HELP}");
        return;
    }
    if !matches!(
        args[1].to_str(),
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
    ) {
        return;
    }
    if args.len() == 3 && args[2] == "--help" {
        println!("{HELP}");
        std::process::exit(0)
    }
    let a = Args::parse(&args[1..]).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let status = run(&a).unwrap_or_else(|e| {
        if a.json {
            println!("{}", json!({"ok":false,"error":e,"output":null}));
        }
        eprintln!("helion sheets: {e}");
        1
    });
    std::process::exit(status)
}
fn sheet(m: &Book, name: &str) -> Res<u32> {
    let name = if name.len() > 1 && name.starts_with('\'') && name.ends_with('\'') {
        name[1..name.len() - 1].replace("''", "'")
    } else {
        name.to_owned()
    };
    m.get_model()
        .workbook
        .worksheets
        .iter()
        .position(|s| s.name.to_lowercase() == name.to_lowercase())
        .map(|i| i as u32)
        .ok_or_else(|| format!("Sheet not found: {name}"))
}
fn bounds(m: &Book, selected: Option<u32>, refstr: &str) -> Res<book::Area> {
    let (s, part) = if let Some((name, r)) = refstr.rsplit_once('!') {
        let s = sheet(m, name)?;
        if selected.is_some_and(|n| n != s) {
            return Err("Conflicting sheet selectors".into());
        }
        (s, r)
    } else {
        (selected.unwrap_or(0), refstr)
    };
    let (from, to) = part.split_once(':').unwrap_or((part, part));
    let parse = |v: &str| {
        let v = v.strip_prefix('$').unwrap_or(v);
        let mut text = v.to_owned();
        if let Some(i) = v.find('$')
            && i > 0
            && v[..i].bytes().all(|c| c.is_ascii_alphabetic())
            && v[i + 1..].starts_with(|c: char| c.is_ascii_digit())
        {
            text.remove(i);
        }
        book::parse(&text).ok_or_else(|| format!("Invalid address: {refstr}"))
    };
    let (r, c) = parse(from)?;
    let (last, end) = parse(to)?;
    let a = book::area(s, r, c, last - r + 1, end - c + 1);
    book::check(&a)?;
    Ok(a)
}
fn cell(m: &Book, s: u32, r: i32, c: i32) -> Res<Value> {
    let model = m.get_model();
    let ws = &model.workbook.worksheets[s as usize];
    let raw = match model.get_cell_value_by_index(s, r, c)? {
        CellValue::None => Value::Null,
        CellValue::Boolean(b) => json!(b),
        CellValue::Number(n) => json!(n),
        CellValue::String(t) => json!(t),
    };
    Ok(
        json!({"sheet":ws.name,"address":addr(r,c),"value":raw,"display":m.get_formatted_cell_value(s,r,c)?,"formula":model.get_cell_formula(s,r,c)?,"error":model.get_cell_type(s,r,c)?==ironcalc::base::types::CellType::ErrorValue}),
    )
}
fn read(a: &Args, m: &Book, selection: Option<u32>) -> Res<()> {
    let area = bounds(m, selection, &a.args[0])?;
    let mut cells = vec![];
    let mut tsv = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .from_writer(std::io::stdout());
    for r in area.row..area.row + area.height {
        let mut row = vec![];
        for c in area.column..area.column + area.width {
            let s = area.sheet;
            if a.json {
                cells.push(cell(m, s, r, c)?);
                continue;
            }
            let text = if a.formula {
                m.get_model().get_cell_formula(s, r, c)?.unwrap_or_default()
            } else if a.raw {
                match m.get_model().get_cell_value_by_index(s, r, c)? {
                    CellValue::None => String::new(),
                    CellValue::String(t) => t,
                    CellValue::Number(n) => n.to_string(),
                    CellValue::Boolean(b) => b.to_string(),
                }
            } else {
                m.get_formatted_cell_value(s, r, c)?
            };
            if area.width == 1 && area.height == 1 {
                println!("{text}");
                return Ok(());
            }
            row.push(text)
        }
        if !a.json {
            tsv.write_record(row).map_err(|e| e.to_string())?
        }
    }
    if a.json {
        println!("{}", json!({"cells":cells}))
    } else {
        tsv.flush().map_err(|e| e.to_string())?
    }
    Ok(())
}
#[derive(Default)]
struct Report {
    count: usize,
    formulas: Vec<Value>,
    issues: Vec<Value>,
    errors: HashSet<(u32, i32, i32, String)>,
}
fn scan(m: &Book, selected: Option<u32>, range: Option<&book::Area>, list: bool) -> Res<Report> {
    let model = m.get_model();
    let mut report = Report::default();
    for (i, ws) in model.workbook.worksheets.iter().enumerate() {
        let s = i as u32;
        if selected.is_some_and(|n| n != s) || range.is_some_and(|a| a.sheet != s) {
            continue;
        }
        let mut entries = ws
            .sheet_data
            .cells()
            .filter(|(r, c, _)| {
                range.is_none_or(|a| {
                    *r >= a.row
                        && *r < a.row + a.height
                        && *c >= a.column
                        && *c < a.column + a.width
                })
            })
            .filter_map(|(r, c, x)| {
                let notice = model.notices.get(&CellReferenceIndex {
                    sheet: s,
                    row: r,
                    column: c,
                });
                if !x.has_formula()
                    && notice.is_none()
                    && x.get_type() != ironcalc::base::types::CellType::ErrorValue
                {
                    return None;
                }
                Some((r, c, x, notice))
            })
            .collect::<Vec<_>>();
        entries.sort_unstable_by_key(|(r, c, ..)| (*r, *c));
        for (r, c, x, notice) in entries {
            if x.has_formula() {
                report.count += 1;
                if list {
                    report.formulas.push(cell(m, s, r, c)?)
                }
            }
            let error = match x.as_ref() {
                Cell::CellFormula {
                    v: FormulaValue::Error { ei, d },
                    ..
                }
                | Cell::ArrayFormula {
                    v: FormulaValue::Error { ei, d },
                    ..
                } => Some((ei.to_string(), d.o.as_str(), d.m.as_str())),
                Cell::SpillCell {
                    v: SpillValue::Error(ei),
                    ..
                }
                | Cell::ErrorCell { ei, .. } => Some((ei.to_string(), "", "")),
                _ => None,
            };
            if let Some((code, origin, message)) = error {
                report.errors.insert((ws.sheet_id, r, c, code.clone()));
                report.issues.push(json!({"sheet":ws.name,"address":addr(r,c),"severity":"error","code":code,"origin":origin,"message":message,"formula":model.get_cell_formula(s,r,c)?}));
            }
            if let Some(f) = notice {
                let key = f.to_localized_name(ironcalc::base::language::get_default_language());
                let code = if diagnostics::provider(&key) {
                    "external"
                } else if key.starts_with("FORECAST.ETS") {
                    "estimate"
                } else {
                    "unsupported"
                };
                report.issues.push(json!({"sheet":ws.name,"address":addr(r,c),"severity":"warning","code":code,"message":diagnostics::reason(f),"formula":model.get_cell_formula(s,r,c)?}));
            }
        }
    }
    Ok(report)
}
fn writable(m: &Book, s: u32, r: i32, c: i32) -> Res<()> {
    if m.get_model().get_merged_cells(s)?.iter().any(|g| {
        r >= g.row
            && r <= g.last_row()
            && c >= g.column
            && c <= g.last_column()
            && (r, c) != (g.row, g.column)
    }) {
        return Err(format!(
            "{}: edit the top-left cell of the merged range",
            addr(r, c)
        ));
    }
    if m.get_model().workbook.worksheets[s as usize]
        .cell(r, c)
        .is_some_and(|cell| matches!(cell.as_ref(), Cell::SpillCell { .. }))
    {
        return Err(format!("{}: edit the array formula anchor", addr(r, c)));
    }
    Ok(())
}
// Detect an outer function specific to the English catalog. Ambiguous formulas
// keep workbook syntax unless the caller explicitly selects English.
fn english_function(formula: &str) -> bool {
    use ironcalc::base::{Function, language::get_language};
    static NAMES: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
    let Some((name, _)) = formula.strip_prefix('=').and_then(|s| s.split_once('(')) else {
        return false;
    };
    let names = NAMES.get_or_init(|| {
        let en = get_language("en").unwrap();
        let es = get_language("es").unwrap();
        let local: HashSet<_> = Function::into_iter()
            .map(|f| f.to_localized_name(es))
            .collect();
        Function::into_iter()
            .map(|f| f.to_localized_name(en))
            .filter(|n| !local.contains(n))
            .collect()
    });
    names.contains(&name.trim().to_uppercase())
}
fn edit(a: &Args, m: &mut Book, selected: Option<u32>) -> Res<()> {
    if a.action == "clear" {
        let b = bounds(m, selected, &a.args[0])?;
        for r in b.row..b.row + b.height {
            for c in b.column..b.column + b.width {
                writable(m, b.sheet, r, c)?;
                m.validate(b.sheet, r, c, "")?;
            }
        }
        return m.range_clear_contents(&b);
    }
    for pair in a.args.chunks_exact(2) {
        let area = bounds(m, selected, &pair[0])?;
        if area.width != 1 || area.height != 1 {
            return Err("set expects a cell, not a range".into());
        }
        let (s, r, c) = (area.sheet, area.row, area.column);
        writable(m, s, r, c)?;
        let text = &pair[1];
        let input = if a.literal {
            format!("'{text}")
        } else if text.starts_with('=') && (a.english || english_function(text)) {
            formulas::translate(m, s, (r, c), text)
        } else if a.english && text.contains('.') && text.parse::<f64>().is_ok_and(f64::is_finite) {
            let locale = ironcalc::base::locale::get_locale(&m.get_model().get_locale())?;
            text.replace('.', &locale.numbers.symbols.decimal)
        } else {
            text.clone()
        };
        m.validate(s, r, c, if a.literal { text } else { &input })?;
        m.set_user_input(s, r, c, &input)?;
    }
    Ok(())
}
fn save(m: &Book, p: &Path) -> Res<()> {
    let bytes = match extension(p).as_str() {
        "xlsx" => book::encode_named(
            m,
            p.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Book.xlsx"),
        )?,
        "ods" => ods::encode(m)?,
        _ => return Err("Use a new XLSX or ODS file for workbook changes".into()),
    };
    helion_core::cli::publish(p, &bytes)
}
fn run(a: &Args) -> Res<i32> {
    if a.action == "records" {
        println!("{}", records::read(a)?);
        return Ok(0);
    }
    let mut m = if a.action == "create" {
        book::empty()
    } else {
        files::import(&a.input, &|_| Ok(()))?
    };
    if a.action == "tabs" {
        if a.json {
            println!("{}", batch::tabs(&m))
        } else {
            for (i, w) in m.get_worksheets_properties().iter().enumerate() {
                println!("{}\t{}\t{}", i + 1, w.name, w.state)
            }
        }
        return Ok(0);
    }
    let names = m.get_worksheets_properties();
    let selected = match (&a.sheet, a.index) {
        (Some(name), _) => Some(sheet(&m, name)?),
        (_, Some(i)) if i < names.len() => Some(i as u32),
        (_, Some(_)) => return Err("Sheet not found".into()),
        _ => None,
    };
    m.evaluate();
    if a.action == "get" {
        read(a, &m, selected)?;
        return Ok(0);
    }
    let range = a
        .range
        .as_ref()
        .map(|r| bounds(&m, selected, r))
        .transpose()?;
    let editing = !matches!(a.action.as_str(), "validate" | "formulas" | "recalc");
    let mut reads = vec![];
    let mut before = HashSet::new();
    if editing {
        if !a.allow_errors {
            before = scan(&m, None, None, false)?.errors
        }
        if matches!(a.action.as_str(), "set" | "clear") {
            edit(a, &mut m, selected)?;
            m.evaluate();
        } else {
            reads = batch::execute(a, &mut m, selected)?;
        }
    }
    let mut report = scan(
        &m,
        if editing { None } else { selected },
        range.as_ref(),
        a.action == "formulas",
    )?;
    if a.action == "formulas" {
        if a.json {
            println!(
                "{}",
                json!({"count":report.count,"formulas":report.formulas})
            )
        } else {
            let mut tsv = csv::WriterBuilder::new()
                .delimiter(b'\t')
                .from_writer(std::io::stdout());
            for item in report.formulas {
                tsv.write_record(
                    ["sheet", "address", "formula", "display"]
                        .map(|k| item[k].as_str().unwrap_or("")),
                )
                .map_err(|e| e.to_string())?;
            }
            tsv.flush().map_err(|e| e.to_string())?;
        }
        return Ok(0);
    }
    // Import notices concern the full workbook, not an individual range.
    if (selected.is_none() && range.is_none()) || editing {
        for (code, message) in [
            ("regional", m.number_warning.as_ref()),
            ("pivot", m.pivot_warning.as_ref()),
        ] {
            if let Some(message) = message {
                report.issues.push(json!({"severity":"warning","code":code,"message":message,"sheet":"Workbook","address":""}));
            }
        }
    }
    let errors = report.errors.len();
    let warnings = report.issues.len() - errors;
    let failed = (a.strict && !report.issues.is_empty())
        || (a.action == "validate" && errors > 0)
        || (editing && !a.allow_errors && !report.errors.is_subset(&before));
    let mut output = None;
    let mut compatibility = m
        .compatibility
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    if m.macros.is_some() || extension(&a.input) == "xlsm" {
        compatibility.push("Macros are not preserved in exported copies".into())
    }
    let mut changed = vec![];
    if a.action == "set" {
        for pair in a.args.chunks_exact(2) {
            let b = bounds(&m, selected, &pair[0])?;
            let v = cell(&m, b.sheet, b.row, b.column)?;
            if !a.json && a.dry_run {
                println!("{} = {}", pair[0], v["display"].as_str().unwrap_or(""))
            }
            changed.push(v);
        }
    }
    if !failed && a.action != "validate" && !a.dry_run {
        let path = a.destination()?;
        save(&m, &path)?;
        output = Some(path);
    }
    if a.json {
        println!(
            "{}",
            json!({"reads":reads,"sheets":batch::tabs(&m),"cells":changed,"dry_run":a.dry_run,"ok":!failed,"formulas":report.count,"errors":errors,"warnings":warnings,"issues":report.issues,"output":output,"compatibility":compatibility})
        )
    } else {
        for read in reads {
            println!("{read}")
        }
        for item in report.issues {
            eprintln!(
                "{}!{} {} {} {}",
                item["sheet"].as_str().unwrap_or(""),
                item["address"].as_str().unwrap_or(""),
                item["severity"].as_str().unwrap_or(""),
                item["code"].as_str().unwrap_or(""),
                item["message"].as_str().unwrap_or("")
            )
        }
        for message in compatibility {
            eprintln!("Compatibility: {message}")
        }
        println!(
            "{} formulas, {errors} errors, {warnings} warnings",
            report.count
        );
        if let Some(p) = output {
            println!("{}", p.display())
        }
    }
    Ok(if failed { 3 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(words: &[&str]) -> Args {
        Args::parse(&words.iter().map(OsString::from).collect::<Vec<_>>()).unwrap()
    }
    #[test]
    fn references_and_bounds() {
        let mut m = book::empty();
        m.new_sheet().unwrap();
        m.rename_sheet(1, "L' Origen").unwrap();
        let a = bounds(&m, None, "'L'' Origen'!$A$1:b2").unwrap();
        assert_eq!(
            (a.sheet, a.row, a.column, a.width, a.height),
            (1, 1, 1, 2, 2)
        );
        for bad in [
            "A0",
            "XFE1",
            "A1048577",
            "B2:A1",
            "Missing!A1",
            "A1:XFD1048576",
            "A1:B2:C3",
            "AA$$1",
        ] {
            assert!(bounds(&m, None, bad).is_err(), "{bad}")
        }
        assert!(bounds(&m, Some(0), "L' Origen!A1").is_err());
    }
    #[test]
    fn cross_sheet_edits_recalculate_after_reopen() {
        let mut m = book::empty();
        m.rename_sheet(0, "Base").unwrap();
        m.new_sheet().unwrap();
        m.rename_sheet(1, "Total").unwrap();
        let a = args(&[
            "set",
            "x.xlsx",
            "Base!A1",
            "3",
            "Total!C2",
            "=Base!A1*4",
            "Total!D2",
            "=C2+1",
        ]);
        edit(&a, &mut m, None).unwrap();
        let mut copy = book::decode(&book::encode(&m).unwrap()).unwrap();
        assert_eq!(cell(&copy, 1, 2, 4).unwrap()["value"], 13.0);
        edit(&args(&["set", "x.xlsx", "A1", "5"]), &mut copy, None).unwrap();
        copy.evaluate();
        let second = book::decode(&book::encode(&copy).unwrap()).unwrap();
        assert_eq!(cell(&second, 1, 2, 4).unwrap()["value"], 21.0);
        assert_eq!(scan(&second, Some(1), None, true).unwrap().count, 2);
    }
    #[test]
    fn merged_spilled_and_validated_cells() {
        let mut m = book::empty();
        m.merge_cells(&book::area(0, 1, 1, 1, 2)).unwrap();
        assert!(writable(&m, 0, 1, 2).is_err());
        assert!(writable(&m, 0, 1, 1).is_ok());
        edit(&args(&["set", "x", "A2", "=SEQUENCE(3)"]), &mut m, None).unwrap();
        assert!(writable(&m, 0, 3, 1).is_err());
        let rule = crate::validation::source(&m, 0, "A2:A4").unwrap();
        m.set_rule(&book::area(0, 1, 3, 1, 1), Some(rule));
        assert!(edit(&args(&["set", "x", "C1", "42"]), &mut m, None).is_err());
    }
    #[test]
    fn recalculation_replaces_stale_xlsx_cache() {
        use std::io::{Cursor, Read, Write};
        let mut m = book::empty();
        edit(
            &args(&["set", "x", "A1", "25", "B1", "=A1*4"]),
            &mut m,
            None,
        )
        .unwrap();
        let mut src = zip::ZipArchive::new(Cursor::new(book::encode(&m).unwrap())).unwrap();
        let mut dst = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let xml = "xl/worksheets/sheet1.xml";
        for i in 0..src.len() {
            let mut f = src.by_index(i).unwrap();
            if f.name().unwrap() == xml {
                let mut text = String::new();
                f.read_to_string(&mut text).unwrap();
                assert!(text.contains("<v>100</v>"));
                dst.start_file(xml, zip::write::SimpleFileOptions::default())
                    .unwrap();
                dst.write_all(text.replace("<v>100</v>", "<v>999</v>").as_bytes())
                    .unwrap();
            } else {
                dst.raw_copy_file(f).unwrap()
            }
        }
        let mut copy = book::decode(&dst.finish().unwrap().into_inner()).unwrap();
        copy.evaluate();
        let mut reopened = zip::ZipArchive::new(Cursor::new(book::encode(&copy).unwrap())).unwrap();
        let mut text = String::new();
        reopened
            .by_name(xml)
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert!(text.contains("<f>A1*4</f><v>100</v>"));
    }
    #[test]
    fn propagated_error_keeps_unicode_origin() {
        for name in ["Лист1", "Φύλλο1", "Аркуш1"] {
            let mut m = book::empty();
            m.rename_sheet(0, name).unwrap();
            edit(
                &args(&["set", "x", "A1", "=1/0", "A2", "=A1+1", "A3", "=A2+1"]),
                &mut m,
                None,
            )
            .unwrap();
            let report = scan(&m, None, None, true).unwrap();
            let issue = report.issues.iter().find(|v| v["address"] == "A3").unwrap();
            assert_eq!(issue["origin"], format!("{name}!A1"));
        }
    }

    #[test]
    fn error_codes_and_origin() {
        let mut m = book::empty();
        edit(
            &args(&[
                "set",
                "x",
                "A1",
                "=1/0",
                "A2",
                "=A1+1",
                "B1",
                "=B1",
                "C1",
                "=INDEX(A1:A2,8)",
                "D1",
                "=1+",
                "E1",
                "=UNKNOWNFUNCTION(1)",
            ]),
            &mut m,
            None,
        )
        .unwrap();
        let r = scan(&m, None, None, true).unwrap();
        for code in ["#DIV/0!", "#REF!", "#CIRC!", "#ERROR!", "#NAME?"] {
            assert!(r.issues.iter().any(|v| v["code"] == code), "{code}")
        }
        assert_eq!(
            r.issues.iter().find(|v| v["address"] == "A2").unwrap()["origin"],
            "Hoja1!A1"
        )
    }
}
