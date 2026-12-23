//! Numeric labels and explicit formatting helpers for Rust callers.

use super::{Var, Vars};

fn number(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_string();
    }
    let text = format!("{n:.6}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    // `-0.000000` trims to `-0`, which is the same point and worse to read;
    // a value that rounded away entirely leaves nothing behind.
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Print exactly `digits` places after the decimal point.
pub fn placed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    format!("{:.*}", digits, value)
}

/// Trim trailing zeroes while retaining a fractional digit when requested.
pub fn spell(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    let mut text = format!("{:.*}", digits, value);
    // Keep at least one place after the point: `0.40` shortens to `0.4`, and
    // `0.00` to `0.0`.
    let keep = text.find('.').map(|dot| dot + 2).unwrap_or(text.len());
    while text.len() > keep && text.ends_with('0') {
        text.pop();
    }
    text
}

/// Recognized `format=` values in numeric labels.
pub const FORMATS: &str = "p/sci/si/bases/plain/num/signed/bits/score/tally";

/// Format a number using one of the named drawing formats in [FORMATS].
pub fn printed(value: f64, form: &str) -> String {
    match form {
        "p" => {
            if !value.is_finite() {
                return number(value);
            }
            if value < 0.0001 {
                return format!("{value:.0e}");
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "plain" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.2}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "num" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "signed" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.3}", value.abs())
        }
        "score" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.1}", value.abs())
        }
        "bits" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.2}", value.abs())
        }
        "tally" => {
            if !value.is_finite() {
                return number(value);
            }
            let whole = value.round();
            if whole < 0.0 {
                format!("{whole:.0}")
            } else {
                format!("+{whole:.0}")
            }
        }
        "sci" => {
            if !value.is_finite() {
                return "0".to_owned();
            }
            if value == 0.0 {
                return "0".to_owned();
            }
            let magnitude = value.abs();
            let sign = if value.is_sign_negative() { "-" } else { "" };
            let exponent = magnitude.log10().floor() as i32;
            if (-3..=2).contains(&exponent) {
                let places = (2 - exponent).max(0) as usize;
                let mut text = format!("{magnitude:.places$}");
                while text.ends_with('0') {
                    text.pop();
                }
                if text.ends_with('.') {
                    text.pop();
                }
                format!("{sign}{text}")
            } else {
                format!("{sign}{:.1}e{exponent}", magnitude / 10f64.powi(exponent))
            }
        }
        "si" => {
            if !value.is_finite() {
                return number(value);
            }
            let magnitude = value.abs();
            let sign = if value < 0.0 { "-" } else { "" };
            if magnitude >= 1_000_000.0 {
                format!("{sign}{:.1}M", magnitude / 1e6)
            } else if magnitude >= 1_000.0 {
                format!("{sign}{:.0}k", magnitude / 1e3)
            } else {
                spell(value, 0)
            }
        }
        "bases" => {
            if !value.is_finite() {
                return number(value);
            }
            let magnitude = value.abs();
            let sign = if value < 0.0 { "-" } else { "" };
            let (scaled, unit) = if magnitude >= 1e12 {
                (magnitude / 1e12, "Tb")
            } else if magnitude >= 1e9 {
                (magnitude / 1e9, "Gb")
            } else {
                (magnitude / 1e6, "Mb")
            };
            // A whole number keeps no decimal: `2 Gb`, not `2.0 Gb`.
            let text = if (scaled - scaled.round()).abs() < 1e-9 {
                format!("{:.0}", scaled.round())
            } else {
                format!("{scaled:.1}")
            };
            format!("{sign}{text} {unit}")
        }
        _ => spell(value, 2),
    }
}

/// Fills the `{name}` holes in a sentence from `vars`.
///
/// A hole is `{name}` — a number two places after the point, a text as it
/// stands — or `{name:digits}` for another count of places (`{index:0}` for a
/// whole number, `{ratio:3}` for a finer reading). A hole may also name one of
/// `FORMATS` instead of a count (`{p:p}`, `{hits:sci}`), because a sentence about
/// a p-value reads the same numbers the line beside it prints. Text values are
/// inserted as they stand: a sentence may name another sentence, and the inner
/// one is not opened a second time.
///
/// This is an explicit Rust helper. HXS uses HelixExpr's `fmt`, and all input
/// strings remain literal when passed to the drawing.
pub fn interpolate(text: &str, vars: &Vars) -> Result<String, String> {
    if !text.contains('{') {
        return Ok(text.to_owned());
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Err("has an unclosed `{`".to_string());
        };
        let hole = &after[..close];
        let (name, spec) = match hole.split_once(':') {
            Some((name, spec)) if FORMATS.split('/').any(|known| known == spec) => {
                (name, Some(Spec::Form(spec)))
            }
            Some((name, spec)) if spec.starts_with('.') => {
                let digits: usize = spec[1..].parse().map_err(|_| {
                    format!("has a `{{{hole}}}` hole that must give a digit count or a format name ({})", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!(
                        "has a `{{{hole}}}` hole; at most six digits are allowed"
                    ));
                }
                (name, Some(Spec::Fixed(digits)))
            }
            Some((name, spec)) => {
                let digits: usize = spec.parse().map_err(|_| {
                    format!("has a `{{{hole}}}` hole that must give a digit count or a format name ({})", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!(
                        "has a `{{{hole}}}` hole; at most six digits are allowed"
                    ));
                }
                (name, Some(Spec::Digits(digits)))
            }
            None => (hole, None),
        };
        if !name.starts_with(|c: char| c.is_alphabetic() || c == '_')
            || !name.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            return Err(format!(
                "has a `{{{name}}}` hole that is not a variable name"
            ));
        }
        match vars.get(name) {
            Some(Var::Num(n)) => {
                if !n.is_finite() {
                    return Err(format!(
                        "has a `{{{name}}}` hole that must be a finite number"
                    ));
                }
                out.push_str(&match spec {
                    Some(Spec::Form(form)) => printed(*n, form),
                    Some(Spec::Fixed(digits)) => placed(*n, digits),
                    Some(Spec::Digits(digits)) => spell(*n, digits),
                    None => spell(*n, 2),
                });
            }
            Some(Var::Text(text)) | Some(Var::Word(text)) => out.push_str(text),
            Some(_) => {
                return Err(format!(
                    "has a `{{{name}}}` hole that holds a run; a sentence accepts only one number or one text line"
                ));
            }
            None => {
                return Err(format!(
                    "needs `{{{name}}}`, which the supplied values do not contain"
                ));
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// How a sentence's hole writes the number it names: a count of places, or one
/// of the four forms above.
enum Spec<'a> {
    /// `{x:2}` — at most this many places; trailing zeros drop.
    Digits(usize),
    /// `{x:.2}` — exactly this many; a dial reads `0.00`.
    Fixed(usize),
    Form(&'a str),
}
