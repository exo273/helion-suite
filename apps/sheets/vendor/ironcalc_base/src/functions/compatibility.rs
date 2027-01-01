use super::*;
use crate::expressions::parser::ArrayNode as A;
mod groups;

pub(super) fn lookup(name: &str, es: bool) -> Option<Function> {
    match name {
        "GROUPBY" => Some(Function::Groupby),
        "AGRUPARPOR" if es => Some(Function::Groupby),
        "PIVOTBY" => Some(Function::Pivotby),
        "PIVOTARPOR" if es => Some(Function::Pivotby),
        "GETPIVOTDATA" => Some(Function::Getpivotdata),
        "IMPORTARDATOSDINAMICOS" if es => Some(Function::Getpivotdata),
        "EUROCONVERT" => Some(Function::Euroconvert),
        "BAHTTEXT" => Some(Function::Bahttext),
        "TEXTOBAHT" if es => Some(Function::Bahttext),
        "DBCS" => Some(Function::Dbcs),
        "JIS" => Some(Function::Jis),
        "PHONETIC" => Some(Function::Phonetic),
        "FONETICO" if es => Some(Function::Phonetic),
        "FILTERXML" => Some(Function::Filterxml),
        "XMLFILTRO" if es => Some(Function::Filterxml),
        "ENTITY" => Some(Function::Entity),
        "ENTIDAD" if es => Some(Function::Entity),
        "FIELDVALUE" => Some(Function::Fieldvalue),
        "VALORCAMPO" if es => Some(Function::Fieldvalue),
        "FORMATNUMBER" => Some(Function::Formatnumber),
        "FORMATONUMERO" | "FORMATONÚMERO" if es => Some(Function::Formatnumber),
        "IMAGE" => Some(Function::Image),
        "IMAGEN" if es => Some(Function::Image),
        "WEBSERVICE" => Some(Function::Webservice),
        "SERVICIOWEB" if es => Some(Function::Webservice),
        "STOCKHISTORY" => Some(Function::Stockhistory),
        "HISTORIALCOTIZACIONES" if es => Some(Function::Stockhistory),
        "TRANSLATE" => Some(Function::Translate),
        "TRADUCIR" if es => Some(Function::Translate),
        "DETECTLANGUAGE" => Some(Function::Detectlanguage),
        "DETECTARIDIOMA" if es => Some(Function::Detectlanguage),
        "CUBEKPIMEMBER" => Some(Function::Cubekpimember),
        "MIEMBROKPICUBO" if es => Some(Function::Cubekpimember),
        "CUBEMEMBER" => Some(Function::Cubemember),
        "MIEMBROCUBO" if es => Some(Function::Cubemember),
        "CUBEMEMBERPROPERTY" => Some(Function::Cubememberproperty),
        "PROPIEDADMIEMBROCUBO" if es => Some(Function::Cubememberproperty),
        "CUBERANKEDMEMBER" => Some(Function::Cuberankedmember),
        "MIEMBRORANGOCUBO" if es => Some(Function::Cuberankedmember),
        "CUBESET" => Some(Function::Cubeset),
        "CONJUNTOCUBO" if es => Some(Function::Cubeset),
        "CUBESETCOUNT" => Some(Function::Cubesetcount),
        "RECUENTOCONJUNTOCUBO" if es => Some(Function::Cubesetcount),
        "CUBEVALUE" => Some(Function::Cubevalue),
        "VALORCUBO" if es => Some(Function::Cubevalue),
        "CALL" => Some(Function::Call),
        "LLAMAR" if es => Some(Function::Call),
        "REGISTER.ID" => Some(Function::RegisterId),
        "ID.REGISTRO" if es => Some(Function::RegisterId),
        "RTD" => Some(Function::Rtd),
        "RDTR" if es => Some(Function::Rtd),
        _ => None,
    }
}
type Outcome = Result<CalcResult, CalcResult>;
fn err(cell: CellReferenceIndex, e: Error) -> CalcResult {
    CalcResult::new_error(e, cell, "Invalid or unsupported formula arguments".into())
}
fn number(v: f64, cell: CellReferenceIndex) -> Outcome {
    if v.is_finite() {
        Ok(CalcResult::Number(v))
    } else {
        Err(err(cell, Error::NUM))
    }
}
fn rate(code: &str) -> Option<(f64, i32)> {
    Some(match code {
        "EUR" => (1., 2),
        "ATS" => (13.7603, 2),
        "BEF" | "LUF" => (40.3399, 0),
        "DEM" => (1.95583, 2),
        "ESP" => (166.386, 0),
        "FRF" => (6.55957, 2),
        "IEP" => (0.787564, 2),
        "ITL" => (1936.27, 0),
        "NLG" => (2.20371, 2),
        "PTE" => (200.482, 0),
        "FIM" => (5.94573, 2),
        "GRD" => (340.750, 0),
        "SIT" => (239.640, 2),
        _ => return None,
    })
}
fn thai(n: u64) -> String {
    let words = [
        "",
        "หนึ่ง",
        "สอง",
        "สาม",
        "สี่",
        "ห้า",
        "หก",
        "เจ็ด",
        "แปด",
        "เก้า",
    ];
    let mut out = if n >= 1_000_000 {
        format!("{}ล้าน", thai(n / 1_000_000))
    } else {
        String::new()
    };
    for (i, unit) in ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"]
        .iter()
        .enumerate()
        .rev()
    {
        let d = (n / 10u64.pow(i as u32) % 10) as usize;
        if d == 0 {
            continue;
        }
        out.push_str(match (d, i) {
            (1, 0) if n > 1 => "เอ็ด",
            (1, 1) => "",
            (2, 1) => "ยี่",
            _ => words[d],
        });
        out.push_str(unit);
    }
    out
}
fn wide(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::new();
    let mut kana = String::new();
    for c in text.chars() {
        if ('\u{ff61}'..='\u{ff9f}').contains(&c) {
            kana.push(c);
            continue;
        }
        out.extend(kana.nfkc());
        kana.clear();
        out.push(match c {
            ' ' => '　',
            '!'..='~' => char::from_u32(c as u32 + 0xfee0).unwrap_or(c),
            _ => c,
        });
    }
    out.extend(kana.nfkc());
    out
}
fn xml(text: &str, path: &str, cell: CellReferenceIndex) -> Outcome {
    use sxd_xpath::{Context, Factory, Value};
    let invalid = || err(cell, Error::VALUE);
    if text.len() > 131072
        || path.len() > 1024
        || text.contains("<!DOCTYPE")
        || path.matches('(').count() > 64
        || path.matches('[').count() > 64
    {
        return Err(invalid());
    }
    let package = sxd_document::parser::parse(text).map_err(|_| invalid())?;
    let expr = Factory::new()
        .build(path)
        .map_err(|_| invalid())?
        .ok_or_else(invalid)?;
    match expr
        .evaluate(&Context::new(), package.as_document().root())
        .map_err(|_| invalid())?
    {
        Value::Nodeset(nodes) if nodes.size() > 0 => {
            let mut rows = nodes
                .document_order()
                .into_iter()
                .map(|n| vec![A::String(n.string_value())])
                .collect::<Vec<_>>();
            if rows.len() == 1 {
                if let A::String(t) = rows[0].remove(0) {
                    return Ok(CalcResult::String(t));
                }
            }
            Ok(CalcResult::Array(rows))
        }
        Value::Number(v) => number(v, cell),
        Value::Boolean(b) => Ok(CalcResult::Boolean(b)),
        Value::String(t) => Ok(CalcResult::String(t)),
        _ => Err(invalid()),
    }
}
impl Model<'_> {
    // Check dimensions before expanding full-column and full-sheet references.
    pub(super) fn bounded_array(
        &mut self,
        node: &Node,
        cell: CellReferenceIndex,
    ) -> Result<Vec<Vec<A>>, CalcResult> {
        let result = self.evaluate_node_in_context(node, cell);
        if let CalcResult::Range { left, right } = &result {
            let size = (i64::from(right.row) - i64::from(left.row) + 1)
                * (i64::from(right.column) - i64::from(left.column) + 1);
            if left.sheet != right.sheet || !(1..=250000).contains(&size) {
                return Err(err(cell, Error::NUM));
            }
        }
        self.result_to_array(result, cell)
    }

    pub(crate) fn rich_value(
        &mut self,
        kind: &Function,
        args: &[Node],
        cell: CellReferenceIndex,
        store: bool,
    ) -> Outcome {
        if *kind == Function::Formatnumber {
            if !(1..=2).contains(&args.len()) {
                return Err(CalcResult::new_args_number_error(cell));
            }
            let n = self.get_number(&args[0], cell)?;
            if let Some(node) = args.get(1) {
                let fmt = self.get_string(node, cell)?;
                if fmt.len() > 255
                    || crate::formatter::format::format_number(n, &fmt, self.locale)
                        .error
                        .is_some()
                {
                    return Err(err(cell, Error::VALUE));
                }
                if store {
                    self.preferred_format.insert(cell, fmt);
                }
            }
            return number(n, cell);
        }
        let (name, fields) = self.entity(args, cell)?;
        if store {
            self.fields.insert(cell, fields);
        }
        Ok(CalcResult::String(name))
    }
    fn entity(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> Result<(String, std::collections::HashMap<String, CalcResult>), CalcResult> {
        if !(3..=253).contains(&args.len()) || args.len() % 2 == 0 {
            return Err(CalcResult::new_args_number_error(cell));
        }
        let name = self.get_string(&args[0], cell)?;
        let mut fields = std::collections::HashMap::new();
        for pair in args[1..].chunks_exact(2) {
            let keys = self.bounded_array(&pair[0], cell)?;
            let mut vals = self.bounded_array(&pair[1], cell)?;
            let mut names = keys.into_iter().flatten().collect::<Vec<_>>();
            if names.len() == 1 && vals.iter().map(Vec::len).sum::<usize>() > 1 {
                let key = crate::cast::array_node_to_string(&names.remove(0))
                    .map_err(|e| err(cell, e))?
                    .to_uppercase();
                if key.is_empty() || fields.insert(key, CalcResult::Array(vals)).is_some() {
                    return Err(err(cell, Error::VALUE));
                }
                continue;
            }
            if names.len() != vals.iter().map(Vec::len).sum::<usize>() {
                return Err(err(cell, Error::VALUE));
            }
            for (key, v) in names.into_iter().zip(vals.drain(..).flatten()) {
                let key = crate::cast::array_node_to_string(&key)
                    .map_err(|e| err(cell, e))?
                    .to_uppercase();
                let val = match v {
                    A::Number(n) => CalcResult::Number(n),
                    A::String(s) => CalcResult::String(s),
                    A::Boolean(b) => CalcResult::Boolean(b),
                    A::Empty => CalcResult::EmptyCell,
                    A::Error(e) => return Err(err(cell, e)),
                };
                if key.is_empty() || fields.insert(key, val).is_some() {
                    return Err(err(cell, Error::VALUE));
                }
            }
        }
        Ok((name, fields))
    }
    pub(super) fn compatibility(
        &mut self,
        kind: &Function,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> Outcome {
        use Function::*;
        let bad = || err(cell, Error::VALUE);
        match kind {
            Groupby | Pivotby => self.group_table(*kind == Pivotby, args, cell),
            Getpivotdata => self.pivot_value(args, cell),
            Entity | Formatnumber => self.rich_value(kind, args, cell, false),
            Fieldvalue if args.len() == 2 => {
                let key = self.get_string(&args[1], cell)?.to_uppercase();
                if let Node::FunctionKind { kind: Entity, args } = &args[0] {
                    return self.entity(args, cell)?.1.remove(&key).ok_or_else(bad);
                }
                let addr = self.get_reference(&args[0], cell)?.left;
                let result = self.evaluate_cell(addr);
                if result.is_error() {
                    return Err(result);
                }
                self.fields
                    .get(&addr)
                    .and_then(|fields| fields.get(&key))
                    .cloned()
                    .ok_or_else(bad)
            }
            Filterxml if args.len() == 2 => xml(
                &self.get_string(&args[0], cell)?,
                &self.get_string(&args[1], cell)?,
                cell,
            ),
            Dbcs | Jis if args.len() == 1 => {
                Ok(CalcResult::String(wide(&self.get_string(&args[0], cell)?)))
            }
            Phonetic if args.len() == 1 => {
                let range = self.get_reference(&args[0], cell)?;
                let mut out = String::new();
                for (i, row) in self.bounded_array(&args[0], cell)?.into_iter().enumerate() {
                    for (j, v) in row.into_iter().enumerate() {
                        let text =
                            crate::cast::array_node_to_string(&v).map_err(|e| err(cell, e))?;
                        let source = self.workbook.worksheets[range.left.sheet as usize]
                            .cell(range.left.row + i as i32, range.left.column + j as i32);
                        let runs = match source.as_deref() {
                            Some(crate::types::Cell::SharedString { si, .. }) => {
                                self.phonetics.get(si)
                            }
                            _ => None,
                        };
                        if let Some(runs) = runs {
                            let units = text.encode_utf16().collect::<Vec<_>>();
                            let mut at = 0;
                            for (start, end, reading) in runs {
                                if *start < at || *end <= *start || *end > units.len() {
                                    return Err(bad());
                                }
                                out.push_str(
                                    &String::from_utf16(&units[at..*start]).map_err(|_| bad())?,
                                );
                                out.push_str(reading);
                                at = *end;
                            }
                            out.push_str(&String::from_utf16(&units[at..]).map_err(|_| bad())?);
                        } else {
                            out.push_str(&text)
                        }
                    }
                }
                Ok(CalcResult::String(out))
            }
            Bahttext if args.len() == 1 => {
                let n = self.get_number(&args[0], cell)?;
                if n.abs() >= 1e13 {
                    return Err(err(cell, Error::NUM));
                }
                let cents = crate::number_format::to_precision(n.abs() * 100., 15).round() as u64;
                let mut out = String::new();
                if cents == 0 {
                    out.push_str("ศูนย์")
                } else if n < 0. {
                    out.push_str("ลบ")
                }
                if cents >= 100 || cents == 0 {
                    out.push_str(&thai(cents / 100));
                    out.push_str("บาท");
                }
                if cents % 100 == 0 {
                    out.push_str("ถ้วน")
                } else {
                    out.push_str(&thai(cents % 100));
                    out.push_str("สตางค์");
                }
                Ok(CalcResult::String(out))
            }
            Euroconvert if (3..=5).contains(&args.len()) => {
                let n = self.get_number(&args[0], cell)?;
                let source = self.get_string(&args[1], cell)?.to_uppercase();
                let target = self.get_string(&args[2], cell)?.to_uppercase();
                let (from, _) = rate(&source).ok_or_else(bad)?;
                let (to, digits) = rate(&target).ok_or_else(bad)?;
                let full = args.len() >= 4 && self.get_boolean(&args[3], cell)?;
                let mut eur = n / from;
                if let Some(precision) = args.get(4) {
                    let p = self.get_number(precision, cell)?;
                    if p < 3. || p.fract() != 0. {
                        return Err(bad());
                    }
                    if p < 16. && source != "EUR" {
                        eur = crate::number_format::to_precision(eur, p as usize);
                    }
                }
                let factor = 10f64.powi(digits);
                number(
                    if source == target {
                        n
                    } else if full {
                        eur * to
                    } else {
                        crate::number_format::to_precision(eur * to * factor, 15).round() / factor
                    },
                    cell,
                )
            }
            Dbcs | Jis | Bahttext | Euroconvert | Filterxml | Phonetic | Fieldvalue => {
                Err(CalcResult::new_args_number_error(cell))
            }
            _ => Err(CalcResult::new_error(
                Error::NIMPL,
                cell,
                format!("{} requires an external provider", kind.to_xlsx_string()),
            )),
        }
    }
}
