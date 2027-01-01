use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Number(u64),
    Text(String),
    Bool(bool),
    Blank,
}
fn key(a: &A, cell: CellReferenceIndex) -> Result<Key, CalcResult> {
    Ok(match a {
        A::Number(n) => {
            let bits = if *n == 0. { 0 } else { n.to_bits() };
            Key::Number(if bits >> 63 == 0 {
                bits ^ (1 << 63)
            } else {
                !bits
            })
        }
        A::String(s) => Key::Text(s.to_uppercase()),
        A::Boolean(b) => Key::Bool(*b),
        A::Empty => Key::Blank,
        A::Error(e) => return Err(err(cell, e.clone())),
    })
}
impl Model<'_> {
    pub(super) fn group_table(
        &mut self,
        pivot: bool,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> Outcome {
        let bad = || err(cell, Error::VALUE);
        let unsupported = || err(cell, Error::NIMPL);
        let vi = if pivot { 2 } else { 1 };
        let start = vi + 2;
        if args.len() < start || args.len() > if pivot { 11 } else { 8 } {
            return Err(CalcResult::new_args_number_error(cell));
        }
        let rows = self.bounded_array(&args[0], cell)?;
        let cols = if pivot {
            self.bounded_array(&args[1], cell)?
        } else {
            vec![vec![A::Empty]; rows.len()]
        };
        let data = self.bounded_array(&args[vi], cell)?;
        let n = data.len();
        if n == 0 || rows.len() != n || cols.len() != n {
            return Err(bad());
        }
        if rows.iter().chain(&data).chain(&cols).any(|r| r.len() != 1) {
            return Err(unsupported());
        }
        let lambda = if matches!(
            args[vi + 1],
            Node::LambdaDefKind { .. } | Node::DefinedNameKind(_)
        ) {
            let result = self.evaluate_node_in_context(&args[vi + 1], cell);
            if !matches!(result, CalcResult::Lambda(_)) {
                return Err(unsupported());
            }
            Some(result)
        } else {
            None
        };
        let f = match &args[vi + 1] {
            _ if lambda.is_some() => Some(Function::Lambda),
            Node::NamedVariableKind { name, .. } => self
                .language
                .functions
                .lookup(name)
                .or_else(|| get_default_language().functions.lookup(name)),
            _ => None,
        }
        .ok_or_else(unsupported)?;
        if !matches!(
            f,
            Function::Lambda
                | Function::Sum
                | Function::Average
                | Function::Count
                | Function::Counta
                | Function::Max
                | Function::Min
                | Function::Median
                | Function::Product
        ) {
            return Err(unsupported());
        }
        let opt = |i| args.get(i).filter(|v| !matches!(v, Node::EmptyArgKind));
        let mut integer = |i, default| -> Result<i32, CalcResult> {
            if let Some(a) = opt(i) {
                let v = self.get_number(a, cell)?;
                if v.fract() != 0. {
                    return Err(bad());
                }
                Ok(v as i32)
            } else {
                Ok(default)
            }
        };
        let auto =
            if n > 1 && matches!(data[0][0], A::String(_)) && matches!(data[1][0], A::Number(_)) {
                1
            } else {
                0
            };
        let headers = integer(start, auto)?;
        if !(0..=3).contains(&headers) {
            return Err(bad());
        }
        let rt = integer(start + 1, 1)?;
        let rs = integer(start + 2, 1)?;
        let ct = if pivot { integer(7, 1)? } else { 0 };
        let cs = if pivot { integer(8, 1)? } else { 1 };
        if !(-1..=1).contains(&rt)
            || !(-1..=1).contains(&ct)
            || !matches!(rs, 1 | -1)
            || !matches!(cs, 1 | -1)
            || opt(if pivot { 10 } else { 7 }).is_some()
        {
            return Err(unsupported());
        }
        let mask = opt(if pivot { 9 } else { 6 })
            .map(|a| self.bounded_array(a, cell))
            .transpose()?;
        if mask
            .as_ref()
            .is_some_and(|m| m.len() != n || m.iter().any(|r| r.len() != 1))
        {
            return Err(bad());
        }
        let mut row_names = BTreeMap::new();
        let mut col_names = BTreeMap::new();
        let mut groups: BTreeMap<(Option<Key>, Option<Key>), Vec<Vec<A>>> = BTreeMap::new();
        for i in (headers % 2) as usize..n {
            if let Some(m) = &mask {
                match &m[i][0] {
                    A::Boolean(false) | A::Number(0.) | A::Empty => continue,
                    A::Boolean(true) | A::Number(_) => (),
                    A::Error(e) => return Err(err(cell, e.clone())),
                    _ => return Err(bad()),
                }
            }
            let r = key(&rows[i][0], cell)?;
            let c = key(&cols[i][0], cell)?;
            row_names
                .entry(r.clone())
                .or_insert_with(|| rows[i][0].clone());
            col_names
                .entry(c.clone())
                .or_insert_with(|| cols[i][0].clone());
            for rk in [Some(r), None].into_iter().take(1 + usize::from(rt != 0)) {
                for ck in [Some(c.clone()), None]
                    .into_iter()
                    .take(1 + usize::from(ct != 0))
                {
                    groups
                        .entry((rk.clone(), ck))
                        .or_default()
                        .push(data[i].clone());
                }
            }
        }
        if row_names.is_empty() {
            return Err(err(cell, Error::CALC));
        }
        if (row_names.len() + 2).saturating_mul(col_names.len() + 2) > 250000 {
            return Err(err(cell, Error::SPILL));
        }
        let order = |map: BTreeMap<Key, A>, sort, total| {
            let mut ordered = map
                .into_iter()
                .map(|(k, v)| (Some(k), v))
                .collect::<Vec<_>>();
            if sort < 0 {
                ordered.reverse()
            }
            let item = (None, A::String("Total".into()));
            if total == 1 {
                ordered.push(item)
            } else if total == -1 {
                ordered.insert(0, item)
            }
            ordered
        };
        let mut out = vec![];
        let row_keys = order(row_names, rs, rt);
        let col_keys = order(col_names, cs, ct);
        if pivot || headers >= 2 {
            let mut line = vec![match headers {
                3 => rows[0][0].clone(),
                2 => A::String("Field1".into()),
                _ => A::String(String::new()),
            }];
            if pivot {
                line.extend(col_keys.iter().map(|(_, a)| a.clone()))
            } else {
                line.push(if headers == 3 {
                    data[0][0].clone()
                } else {
                    A::String(f.to_localized_name(self.language))
                })
            }
            out.push(line);
        }
        for (rk, name) in row_keys {
            let mut line = vec![name];
            for (ck, _) in &col_keys {
                let Some(values) = groups.remove(&(rk.clone(), ck.clone())) else {
                    line.push(A::String(String::new()));
                    continue;
                };
                let result = if let Some(l) = &lambda {
                    self.call_lambda_with_values(l.clone(), vec![CalcResult::Array(values)], cell)
                } else {
                    self.evaluate_function(&f, &[Node::ArrayKind(values)], cell)
                };
                line.push(match result {
                    CalcResult::Number(v) => A::Number(v),
                    CalcResult::Error { error, .. } => A::Error(error),
                    _ => return Err(unsupported()),
                });
            }
            out.push(line)
        }
        Ok(CalcResult::Array(out))
    }

    pub(super) fn pivot_value(&mut self, args: &[Node], cell: CellReferenceIndex) -> Outcome {
        if args.len() < 2 || args.len() % 2 != 0 {
            return Err(CalcResult::new_args_number_error(cell));
        }
        let missing = || err(cell, Error::REF);
        let measure = self.get_string(&args[0], cell)?.to_uppercase();
        let anchor = self.get_reference(&args[1], cell)?.left;
        let table = self
            .summaries
            .get(&anchor.sheet)
            .cloned()
            .ok_or_else(missing)?;
        let bottom = table.top + table.height - 1;
        let right = table.left + table.width - 1;
        if !(table.top..=bottom).contains(&anchor.row)
            || !(table.left..=right).contains(&anchor.column)
        {
            return Err(missing());
        }
        let stride = table.measures.len() as i32;
        let mi = table
            .measures
            .iter()
            .position(|(_, name, _)| name.as_ref().is_some_and(|n| n.to_uppercase() == measure))
            .or_else(|| {
                table
                    .measures
                    .iter()
                    .position(|(field, _, _)| field.to_uppercase() == measure)
            })
            .ok_or_else(missing)?;
        if (table.width - 1) % stride != 0 {
            return Err(missing());
        }
        let mut seen = BTreeSet::new();
        let mut wanted = vec![None; table.levels.len()];
        let mut c = None;
        for pair in args[2..].chunks_exact(2) {
            let k = self.get_string(&pair[0], cell)?.to_uppercase();
            let v = self.get_string(&pair[1], cell)?.to_uppercase();
            if !seen.insert(k.clone()) {
                return Err(missing());
            }
            if let Some(idx) = table
                .levels
                .iter()
                .position(|name| name.to_uppercase() == k)
            {
                wanted[idx] = Some(v);
            } else if table.column.as_ref().is_some_and(|s| s.to_uppercase() == k) {
                c = Some(v)
            } else {
                return Err(missing());
            }
        }
        let pos = |row, column| CellReferenceIndex {
            sheet: anchor.sheet,
            row,
            column,
        };
        let header = table.top + table.headers - 1;
        let last = bottom - i32::from(table.totals);
        let depth = wanted.iter().take_while(|v| v.is_some()).count();
        if wanted[depth..].iter().any(Option::is_some) {
            return Err(missing());
        }
        let ri = if depth == 0 {
            if !table.totals {
                return Err(missing());
            }
            bottom
        } else {
            let mut path = Vec::new();
            let mut found = None;
            for i in header + 1..=last {
                let role = if table.levels.len() == 1 {
                    -1
                } else {
                    *table
                        .layout
                        .get((i - header - 1) as usize)
                        .ok_or_else(missing)?
                };
                if role >= 0 {
                    let len = role as usize / 16 + 1;
                    if len == depth
                        && role as usize % 16 == table.measures[mi].2
                        && path.get(..len) == Some(&wanted[..depth])
                    {
                        found = Some(i);
                        break;
                    }
                    continue;
                }
                let level = if role == -1 {
                    table.levels.len() - 1
                } else {
                    role.unsigned_abs() as usize - 2
                };
                path.truncate(level);
                let val = self.evaluate_cell(pos(i, table.left));
                path.push(Some(
                    self.cast_to_string(val, cell)?.trim_start().to_uppercase(),
                ));
                if role == -1 && path == wanted {
                    found = Some(i);
                    break;
                }
            }
            found.ok_or_else(missing)?
        };
        let ci = if let Some(col) = c {
            let mut found = None;
            for i in
                (table.left + 1..=right - stride * i32::from(table.totals)).step_by(stride as usize)
            {
                let val = self.evaluate_cell(pos(header, i));
                let label = self.cast_to_string(val, cell)?.to_uppercase();
                if label == col || (stride > 1 && label.starts_with(&format!("{col} · "))) {
                    found = Some(i);
                    break;
                }
            }
            found.ok_or_else(missing)?
        } else if table.column.is_none() {
            table.left + 1
        } else if table.totals {
            right - stride + 1
        } else {
            return Err(missing());
        } + mi as i32;
        let result = self.evaluate_cell(pos(ri, ci));
        if matches!(result, CalcResult::EmptyCell) {
            return Err(missing());
        }
        Ok(result)
    }
}
