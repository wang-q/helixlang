//! Format numbers and interpolate text.

use super::{Var, Vars, valid_name};

/// A number a caller computed, written as itself.
///
/// The shortest decimal that reads back as the same `f64`, so the lexer gives
/// the drawing — and any label it prints — the value the caller had. [`number`]
/// keeps six places, which is enough for a length and no use at all to a number
/// that is about to be rounded to two: `0.045` sits on one side of that tie or
/// the other depending on the bits past the sixth place.
pub(super) fn exact(n: f64) -> Result<String, String> {
    if !n.is_finite() {
        return Err("must be a finite number".to_string());
    }
    // `Display` for `f64` prints the shortest round-tripping decimal and never
    // an exponent, which is exactly what the lexer reads.
    let text = format!("{n}");
    Ok(if text == "-0" { "0".to_string() } else { text })
}

/// A length as the DSL writes it: plain decimal, no exponent, six places.
///
/// The lexer takes digits and one dot, so `1e-3` is not a number it can read.
/// Six places is finer than a logical pixel matters and coarse enough that a
/// coordinate computed from a division does not walk out to seventeen digits.
pub(super) fn number(n: f64) -> String {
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

/// A number as a sentence writes it: `digits` places after the point, trailing
/// zeroes dropped, and one place kept so a zero still reads `0.0` rather than
/// `0.` — which is what `fst::show` used to do in Rust.
///
/// Two places is the default because that is what a reader expects: `0.14` is a
/// reading, `0.1428571` is a number the reader has to round in their head.
/// A number at a fixed count of places, trailing zeros and all.
///
/// The counterpart of [`spell`], and the difference is the whole point: a
/// reading on a dial is `0.00`, not `0.0`, because a column of readings that
/// drops a zero per row is a column of different widths. A width is what
/// `spell` means; a dial is what this means.
pub fn placed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    format!("{:.*}", digits, value)
}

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

/// 图上共有几种"印法"，报错时整串说出来。
///
/// 每个名字对应一类量：`p` 是一个概率，`sci` 是一个期望次数，`si` 是一个计数，
/// `bases` 是一个以 Mb / Gb / Tb 计的量，`plain` 是一项普通测量值。这些不是内容，
/// 是"这个数印成什么样"的规则，所以归语言而不是调用方。`num`、`signed`、`tally`
/// 是三种"差额"：量出来的小数、带符号的份额、带符号的计数。`score` 与 `bits`
/// 是同一件事的两种位数：半位分与整位分。
pub const FORMATS: &str = "p/sci/si/bases/plain/num/signed/bits/score/tally";

/// 一个数按 `format=` 说的印法写出来。
///
/// 五种都比 `spell` 多知道一件事：这个数属于哪一类数量级。
///
/// - `p`：四舍五入到四位后去尾零；小于 `0.0001` 时四位会印成 `0`，那读起来
///   像"一个检验都没有"，所以改走指数（`1e-6`）。
/// - `sci`：`10^-3 ≤ |x| < 10^3` 平写，小数位按指数定（越小的数印得越细），范围外
///   `1.1e-6`。这是"一个期望次数"：`0.0034` 有三位有效数字，`1.1e-6` 不必。
/// - `si`：`1.2M`、`12k`——一个计数写短，只到千与百万。
/// - `bases`：`1.5 Tb`、`800 Mb`——按 Mb/Gb/Tb，整数不带 `.0`。
/// - `plain`：两位去尾零，整数不带点：`6`、`32.5`、`0.2`。一项测量值用它——
///   它不是 `p`，因为这里没有小到要换指数的那一类数，也不是 `spell`，因为
///   `6.0` 该读成 `6`。
/// - `num`：和 `plain` 同一件事，四位：一张表按概率加权相加出来的分数
///   （`0.0625`、`-0.5`、`0`）。两位会把这个数印成 `0.06`，而 `spell` 会把
///   整整一格（`-1`）印成 `-1.0`——它是量出来的，不是仪表读数。
/// - `signed`：三位，**符号常在**：`+0.250`、`-0.180`、`+0.000`。量出来的份额
///   用它：那个数"往哪边差"是它的一半意思，三位是份额的写法（`decimals=3` 的
///   正数没有加号，负号只在负的时候出现）。
/// - `score`：一位，**符号常在**：`+0.9`、`-2.1`、`+0.0`。一个对数几率分数用它：
///   看的是"比随机多多少"，所以符号是它的一半意思，而两位小数在这个量上没有
///   意义（分数本来就只有一位）。没有分数可印时那一格是文案里的 `-inf`，不经过
///   这里。
/// - `tally`：整数，**正号常在**：`+1`、`+0`、`-2`。一个计数之差用它："偏好哪
///   一边"比差多少更要说，而它没有小数位可留（`signed` 会把它印成 `+1.000`）。
///   零照 `{:+}` 的规矩印成 `+0`。
/// - `bits`：两位，**符号常在**：`+2.06`、`-0.26`、`+0.00`。一个以位计的分数用
///   它：一位太小、三位比它的来源更准，而符号是它的一半意思——这一列多给还是
///   少给。它与 `score` 是同一个意思的两种位数：`score` 是半位分，`bits` 是
///   整位分。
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
/// This is the same pass a `Var::Text` gets when it enters the figure, so a
/// sentence and the marks it talks about are spelled from one bag of values;
/// A caller that prints the same sentence outside a figure can call it directly.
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
        if !valid_name(name) {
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
