// Excel AGGREGATE. Keep references until visibility and nested totals have
// been checked. Calculated arrays have values but no source row metadata.
use crate::{
    calc_result::CalcResult,
    cast::calc_result_to_array_node,
    expressions::{
        parser::{ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    functions::Function,
    model::Model,
};
use std::collections::HashMap;

fn nested(node: &Node) -> bool {
    use Node::*;
    match node {
        FunctionKind {
            kind: Function::Aggregate | Function::Subtotal,
            ..
        } => true,
        FunctionKind { args, .. } | NamedFunctionKind { args, .. } => args.iter().any(nested),
        UnaryKind { right, .. }
        | ImplicitIntersection { child: right, .. }
        | SpillRangeOperator { child: right } => nested(right),
        OpSumKind { left, right, .. }
        | OpProductKind { left, right, .. }
        | OpPowerKind { left, right }
        | OpConcatenateKind { left, right }
        | CompareKind { left, right, .. }
        | OpRangeKind { left, right } => nested(left) || nested(right),
        _ => false,
    }
}

impl Model<'_> {
    pub(crate) fn fn_aggregate(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let fail = |e| CalcResult::new_error(e, cell, "AGGREGATE".into());
        if !(3..=255).contains(&args.len()) {
            return fail(Error::VALUE);
        }
        let op = match self.get_number(&args[0], cell) {
            Ok(n) => n.trunc() as i32,
            Err(e) => return e,
        };
        let opts = match self.get_number(&args[1], cell) {
            Ok(n) => n.trunc() as i32,
            Err(e) => return e,
        };
        if !(1..=19).contains(&op) || !(0..=7).contains(&opts) || (op >= 14 && args.len() != 4) {
            return fail(Error::VALUE);
        }
        let mut numbers = Vec::new();
        let mut count = 0usize;
        let mut accept = |item: ArrayNode| -> Result<(), CalcResult> {
            match item {
                ArrayNode::Empty => return Ok(()),
                ArrayNode::Error(_) if opts & 2 != 0 => return Ok(()),
                ArrayNode::Error(e) if !matches!(op, 2 | 3) => return Err(fail(e)),
                ArrayNode::Number(n) => numbers.push(n),
                _ => {}
            }
            count += 1;
            Ok(())
        };
        let end = if op >= 14 { 3 } else { args.len() };
        for arg in &args[2..end] {
            match self.evaluate_node_with_reference(arg, cell) {
                CalcResult::Range { left, right } => {
                    if left.sheet != right.sheet {
                        return fail(Error::VALUE);
                    }
                    let sheet = left.sheet;
                    let Ok(ws) = self.workbook.worksheet(sheet) else {
                        return fail(Error::REF);
                    };
                    let (lo, hi) = (left.row.min(right.row), left.row.max(right.row));
                    let (a, b) = (left.column.min(right.column), left.column.max(right.column));
                    if lo < 1 || a < 1 {
                        return fail(Error::REF);
                    }
                    // Only visit populated rows for a long range such as A:A.
                    let rows: Box<dyn Iterator<Item = i32>> = if hi - lo > 4096 {
                        Box::new(
                            ws.sheet_data
                                .rows()
                                .into_iter()
                                .filter(move |r| (lo..=hi).contains(r)),
                        )
                    } else {
                        Box::new(lo..=hi)
                    };
                    let hidden: std::collections::HashSet<_> = ws
                        .rows
                        .iter()
                        .filter(|r| opts & 1 != 0 && r.hidden)
                        .map(|r| r.r)
                        .collect();
                    for row in rows {
                        if hidden.contains(&row) || self.is_filtered_out(sheet, row) {
                            continue;
                        }
                        let ws = &self.workbook.worksheets[sheet as usize];
                        let columns: Vec<_> = ws
                            .sheet_data
                            .cells_in_row_between(row, a, b)
                            .filter_map(|(col, c)| {
                                if opts < 4
                                    && c.get_formula().is_some_and(|idx| {
                                        nested(
                                            &self.parsed_formulas[sheet as usize][idx as usize].0,
                                        )
                                    })
                                {
                                    None
                                } else {
                                    Some(col)
                                }
                            })
                            .collect();
                        for column in columns {
                            let v = self.evaluate_cell(CellReferenceIndex { sheet, row, column });
                            if let Err(e) = accept(calc_result_to_array_node(v)) {
                                return e;
                            }
                        }
                    }
                }
                CalcResult::Array(array) => {
                    for v in array.into_iter().flatten() {
                        if let Err(e) = accept(v) {
                            return e;
                        }
                    }
                }
                v => {
                    if let Err(e) = accept(calc_result_to_array_node(v)) {
                        return e;
                    }
                }
            }
        }
        let k = if op >= 14 {
            if matches!(args[3], Node::EmptyArgKind) {
                return fail(Error::VALUE);
            }
            match self.get_number(&args[3], cell) {
                Ok(n) => n,
                Err(e) => return e,
            }
        } else {
            0.
        };
        match reduce(op, numbers, count, k) {
            Ok(v) if v.is_finite() => CalcResult::Number(v),
            Ok(_) => fail(Error::NUM),
            Err(e) => fail(e),
        }
    }
}

fn reduce(op: i32, mut data: Vec<f64>, count: usize, k: f64) -> Result<f64, Error> {
    let n = data.len();
    let len = n as f64;
    match op {
        1 | 9 => {
            if op == 1 && n == 0 {
                return Err(Error::DIV);
            }
            // Neumaier compensation protects small terms beside large amounts.
            let mut sum: f64 = 0.;
            let mut correction = 0.;
            for x in data {
                let t = sum + x;
                correction += if sum.abs() >= x.abs() {
                    (sum - t) + x
                } else {
                    (x - t) + sum
                };
                sum = t;
            }
            Ok((sum + correction) / if op == 1 { len } else { 1. })
        }
        2 => Ok(len),
        3 => Ok(count as f64),
        4 => Ok(data.into_iter().reduce(f64::max).unwrap_or(0.)),
        5 => Ok(data.into_iter().reduce(f64::min).unwrap_or(0.)),
        6 => Ok(data.into_iter().reduce(|a, b| a * b).unwrap_or(0.)),
        7 | 8 | 10 | 11 => {
            let sample = usize::from(matches!(op, 7 | 10));
            if n <= sample {
                return Err(Error::DIV);
            }
            let origin = data[0];
            let mean = data.iter().map(|x| x - origin).sum::<f64>() / len;
            let var = data
                .iter()
                .map(|x| (x - origin - mean).powi(2))
                .sum::<f64>()
                / (n - sample) as f64;
            Ok(if op < 10 { var.sqrt() } else { var })
        }
        13 => {
            let mut freq = HashMap::new();
            for &v in &data {
                *freq
                    .entry(if v == 0. { 0 } else { v.to_bits() })
                    .or_insert(0usize) += 1
            }
            let max = freq.values().max().copied().unwrap_or(0);
            if max < 2 {
                return Err(Error::NA);
            }
            data.into_iter()
                .find(|&v| freq[&if v == 0. { 0 } else { v.to_bits() }] == max)
                .ok_or(Error::NA)
        }
        14 | 15 => {
            let rank = k.trunc() as usize;
            if rank == 0 || rank > n {
                return Err(Error::NUM);
            }
            Ok(*data
                .select_nth_unstable_by(if op == 14 { n - rank } else { rank - 1 }, f64::total_cmp)
                .1)
        }
        12 | 16..=19 => {
            if n == 0 {
                return Err(Error::NUM);
            }
            let p = match op {
                12 => 0.5,
                17 | 19 => k.trunc() / 4.,
                _ => k,
            };
            if !(0.0..=1.0).contains(&p) {
                return Err(Error::NUM);
            }
            let pos = if op >= 18 {
                p * (len + 1.) - 1.
            } else {
                p * (len - 1.)
            };
            if pos < 0. || pos > len - 1. {
                return Err(Error::NUM);
            }
            data.sort_unstable_by(f64::total_cmp);
            let low = data[pos.floor() as usize];
            let high = data[pos.ceil() as usize];
            Ok(low + (high - low) * pos.fract())
        }
        _ => Err(Error::VALUE),
    }
}
