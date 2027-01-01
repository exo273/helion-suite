// DOLLAR, FIXED, NUMBERVALUE, PROPER, REPLACE, ARRAYTOTEXT

use crate::{
    calc_result::CalcResult,
    cast::array_node_to_string,
    expressions::{
        parser::{ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    model::Model,
};

use super::common::broadcast_text;
use crate::number_format::parse_finite_number;

fn format_thousands(s: &str, group: &str) -> String {
    let mut result = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push_str(group);
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// Formats a non-negative f64 with the given decimal places and optional thousands separator.
/// Returns the formatted string without sign.
impl<'a> Model<'a> {
    fn format_abs(
        &self,
        value: f64,
        decimals: i32,
        thousands: bool,
        cell: CellReferenceIndex,
    ) -> Result<String, CalcResult> {
        if !(-308..=127).contains(&decimals) {
            return Err(CalcResult::new_error(
                Error::NUM,
                cell,
                "Decimal places out of range".into(),
            ));
        }
        let factor = 10f64.powi(decimals.abs());
        let rounded = if decimals < 0 {
            (value / factor).round() * factor
        } else if (value * factor).is_finite() {
            (value * factor).round() / factor
        } else {
            value
        };
        if !rounded.is_finite() {
            return Err(CalcResult::new_error(Error::NUM, cell, "Overflow".into()));
        }
        let digits = format!("{:.*}", decimals.max(0) as usize, rounded);
        let (integer, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let symbols = &self.text_number_locale().numbers.symbols;
        let mut out = if thousands {
            format_thousands(integer, &symbols.group)
        } else {
            integer.to_string()
        };
        if !fraction.is_empty() {
            out.push_str(&symbols.decimal);
            out.push_str(fraction);
        }
        Ok(out)
    }

    /// DOLLAR(number, [decimals]) — Formats a number as a dollar currency string.
    /// Negative numbers use parentheses: ($1,234.57)
    pub(crate) fn fn_dollar(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.is_empty() || args.len() > 2 {
            return CalcResult::new_args_number_error(cell);
        }
        let input = self.evaluate_node_in_context(&args[0], cell);
        let value = if let CalcResult::String(ref text) = input {
            use crate::formatter::format::parse_formatted_number;
            let parsed = parse_formatted_number(text, &["$", "€"], self.text_number_locale());
            match parsed {
                Ok((v, _)) => v,
                Err(_) => match self.cast_to_number(input, cell) {
                    Ok(v) => v,
                    Err(e) => return e,
                },
            }
        } else {
            match self.cast_to_number(input, cell) {
                Ok(v) => v,
                Err(e) => return e,
            }
        };
        let decimals = if args.len() == 2 {
            match self.get_number(&args[1], cell) {
                Ok(f) => f.floor() as i32,
                Err(e) => return e,
            }
        } else {
            2
        };
        let formatted = match self.format_abs(value.abs(), decimals, true, cell) {
            Ok(s) => s,
            Err(e) => return e,
        };
        let result = if value < 0.0 {
            format!("(${})", formatted)
        } else {
            format!("${}", formatted)
        };
        CalcResult::String(result)
    }

    /// FIXED(number, [decimals], [no_commas]) — Formats a number as text with fixed decimal places.
    pub(crate) fn fn_fixed(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.is_empty() || args.len() > 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let value = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };
        let decimals = if args.len() >= 2 {
            match self.get_number(&args[1], cell) {
                Ok(f) => f.floor() as i32,
                Err(e) => return e,
            }
        } else {
            2
        };
        let no_commas = if args.len() == 3 {
            match self.get_boolean(&args[2], cell) {
                Ok(b) => b,
                Err(e) => return e,
            }
        } else {
            false
        };
        let use_thousands = !no_commas;
        let formatted = match self.format_abs(value.abs(), decimals, use_thousands, cell) {
            Ok(s) => s,
            Err(e) => return e,
        };
        let result = if value < 0.0 {
            format!("-{}", formatted)
        } else {
            formatted
        };
        CalcResult::String(result)
    }

    /// NUMBERVALUE(text, [decimal_separator], [group_separator])
    /// Converts text to a number using the given separators.
    pub(crate) fn fn_numbervalue(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.is_empty() || args.len() > 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.get_string(&args[0], cell) {
            Ok(s) => s,
            Err(e) => return e,
        };
        let symbols = &self.text_number_locale().numbers.symbols;
        let mut separators = [symbols.decimal.clone(), symbols.group.clone()];
        for (separator, arg) in separators.iter_mut().zip(args.iter().skip(1)) {
            if !matches!(arg, Node::EmptyArgKind) {
                *separator = match self.get_string(arg, cell) {
                    Ok(v) => v.chars().take(1).collect(),
                    Err(e) => return e,
                };
            }
        }
        let [decimal_sep, group_sep] = separators;
        if decimal_sep.is_empty() || decimal_sep == group_sep {
            return CalcResult::new_error(Error::VALUE, cell, "Invalid separators".to_string());
        }
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let trimmed = compact.as_str();
        if trimmed.is_empty() {
            return CalcResult::Number(0.0);
        }
        if (!group_sep.is_empty()
            && trimmed
                .split_once(&decimal_sep)
                .is_some_and(|(_, frac)| frac.contains(&group_sep)))
            || (decimal_sep != "." && group_sep != "." && trimmed.contains('.'))
        {
            return CalcResult::new_error(
                Error::VALUE,
                cell,
                "Invalid separator position".to_string(),
            );
        }

        // Handle percentage suffix
        let (trimmed, pct_count) = {
            let mut t = trimmed;
            let mut count = 0u32;
            while t.ends_with('%') {
                t = &t[..t.len() - 1];
                count += 1;
            }
            (t.trim_end(), count)
        };

        if trimmed.is_empty() {
            return CalcResult::new_error(Error::VALUE, cell, "Empty string".to_string());
        }

        // Remove group separators, replace decimal separator with '.'
        let cleaned = trimmed.replace(&group_sep, "");
        let cleaned = cleaned.replace(&decimal_sep, ".");

        // Reject if more than one '.' after replacement
        if cleaned.matches('.').count() > 1 {
            return CalcResult::new_error(
                Error::VALUE,
                cell,
                "Multiple decimal separators".to_string(),
            );
        }

        match parse_finite_number(&cleaned) {
            Some(mut v) => {
                for _ in 0..pct_count {
                    v /= 100.0;
                }
                CalcResult::Number(v)
            }
            None => CalcResult::new_error(Error::VALUE, cell, "Cannot parse number".to_string()),
        }
    }

    /// PROPER(text) — Converts text to title case (first letter of each word uppercase).
    pub(crate) fn fn_proper(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.apply_text_unary(args, cell, proper_case)
    }

    /// REPLACE(old_text, start_num, num_chars, new_text)
    /// Replaces num_chars characters starting at start_num (1-indexed) with new_text.
    /// If any of the arguments is an array it works element by element.
    pub(crate) fn fn_replace(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }
        let old_text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let start_num = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let num_chars = match self.text_arg(&args[2], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let new_text = match self.text_arg(&args[3], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        broadcast_text(
            cell,
            &[&old_text, &start_num, &num_chars, &new_text],
            |i, j| {
                replace_element(
                    old_text.elem(i, j),
                    self.text_number(start_num.elem(i, j)),
                    self.text_number(num_chars.elem(i, j)),
                    new_text.elem(i, j),
                )
            },
        )
    }
}

/// Computes a single REPLACE result from one element of each argument.
fn replace_element(
    old_text: &ArrayNode,
    start_num: Result<f64, Error>,
    num_chars: Result<f64, Error>,
    new_text: &ArrayNode,
) -> Result<ArrayNode, Error> {
    let old_text = array_node_to_string(old_text)?;
    let start_num = start_num?.floor();
    if start_num < 1.0 {
        return Err(Error::VALUE);
    }
    let num_chars = num_chars?.floor();
    if num_chars < 0.0 {
        return Err(Error::VALUE);
    }
    let new_text = array_node_to_string(new_text)?;

    let chars: Vec<char> = old_text.chars().collect();
    let len = chars.len();
    // start_num is 1-indexed; clamp to valid range
    let start = (start_num as usize - 1).min(len);
    let end = start.saturating_add(num_chars as usize).min(len);
    let result: String = chars[..start]
        .iter()
        .copied()
        .chain(new_text.chars())
        .chain(chars[end..].iter().copied())
        .collect();
    Ok(ArrayNode::String(result))
}

fn proper_case(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut capitalize_next = true;
    for c in s.chars() {
        if c.is_alphabetic() {
            if capitalize_next {
                result.extend(c.to_uppercase());
                capitalize_next = false;
            } else {
                result.extend(c.to_lowercase());
            }
        } else {
            result.push(c);
            capitalize_next = true;
        }
    }
    result
}
