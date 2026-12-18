//! 算式：`let` 与 `$( … )` 里的 `+ - * / min max clamp abs round floor ceil`，
//! 以及 `sin cos tan atan2 sqrt ln log10 exp width`。
//!
//! 这门语言仍然是数据。算式**在解析前**就折成一个数：`$( 62 + 20 )` 到了语法树里
//! 只有 `82`，到了 IR 里还是 `82`，SVG 里也是 `82`。所以三道代价都不存在——
//! 字体子集扫到的仍是字面量（不扫算式，算式里本来也只有数），诊断仍指向作者写的
//! 那一行那一列，`svg(ir)` 与读入端仍一一对应。
//!
//! Expressions produce numbers, including comparisons and logical operators.
//! Variable lookup is supplied by the caller; expressions do not control which
//! statements are drawn. See `docs/HELIXLANG.md` §2.9.1 and §2.9.3.
//!
//! 角度一律是**度**：`wedge from=` 是度，`rotate=` 是度，`sin`/`cos` 收的也是度，
//! `atan2` 还的也是度。作者不该为了一个圆的切分去记 6.283。算式内部按 `f64` 求三角，
//! 折回 `f32` 时整角（30°、45°、60°）就落回 0.5、0.7071、0.866 这些该有的数上。

use std::fmt;

use crate::font::Font;

/// 一处算式错误：`at` 是算式里的第几个字符（从 0 起）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fail {
    /// 出错的字符位置。
    pub at: usize,
    /// 错在哪儿，以及该写什么。
    pub msg: String,
}

impl Fail {
    fn new(at: usize, msg: impl Into<String>) -> Self {
        Self {
            at,
            msg: msg.into(),
        }
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

/// 把 `src` 折成一个数。`lookup` 收 `$名字` 与位置，它决定这个名字是几，或者为什么
/// 不是数——一个算式自己不知道 `$bar_width` 是多少，也不该知道。`words` 是同一件事
/// 对一句话那一侧的答法：`width( $copy:label, $size )` 要的是那句话本身，不是它的值。
pub fn eval(
    src: &str,
    font: &Font,
    lookup: &mut dyn FnMut(&str, usize) -> Result<f32, String>,
    words: &mut dyn FnMut(&str, usize) -> Result<String, String>,
) -> Result<f32, Fail> {
    evaluate(
        src,
        font,
        &mut |name, pos| lookup(name, pos).map(f64::from),
        words,
    )
    .map(|value| value as f32)
}

fn evaluate(
    src: &str,
    font: &Font,
    lookup: &mut dyn FnMut(&str, usize) -> Result<f64, String>,
    words: &mut dyn FnMut(&str, usize) -> Result<String, String>,
) -> Result<f64, Fail> {
    let mut parser = Parser {
        chars: src.chars().collect(),
        pos: 0,
        font,
        lookup,
        words,
    };
    let value = parser.value()?;
    parser.space();
    if parser.pos < parser.chars.len() {
        let rest: String = parser.chars[parser.pos..].iter().take(12).collect();
        return Err(Fail::new(
            parser.pos,
            format!("The expression ends here, but more follows: `{rest}`"),
        ));
    }
    finite(value, 0)
}

// Keep byte offsets throughout evaluation. The caller converts a failure
// to a character column once, at the boundary with the expansion pass.
pub(crate) fn evaluate_tree(
    src: &str,
    tree: &crate::calc_syntax::Located<'_>,
    font: &Font,
    lookup: &dyn Fn(&str) -> Result<f64, String>,
    words: &dyn Fn(&str) -> Result<String, String>,
) -> Result<f64, Fail> {
    use crate::calc_syntax::Located::*;
    let eval = |node| evaluate_tree(src, node, font, lookup, words);
    let (at, value) = match tree {
        Number(at, text) => (
            *at,
            text.parse()
                .map_err(|_| Fail::new(*at, format!("`{text}` is not a number")))?,
        ),
        Variable(at, name) => (*at, lookup(name).map_err(|msg| Fail::new(*at, msg))?),
        Unary(op, inner) => {
            let x = eval(inner)?;
            return Ok(if *op == '-' { -x } else { x });
        }
        Chain(at, first, rest) => {
            let mut x = eval(first)?;
            for ((offset, op), rhs) in rest {
                let y = eval(rhs)?;
                x = match *op {
                    "+" => x + y,
                    "-" => x - y,
                    "*" => x * y,
                    "/" if y == 0. => {
                        return Err(Fail::new(*offset, "Division by zero"));
                    }
                    "/" => x / y,
                    "<" => truth(x < y),
                    "<=" => truth(x <= y),
                    ">" => truth(x > y),
                    ">=" => truth(x >= y),
                    "==" => truth(x == y),
                    "!=" => truth(x != y),
                    "&&" => truth(x != 0. && y != 0.),
                    "||" => truth(x != 0. || y != 0.),
                    _ => unreachable!(),
                };
            }
            (*at, x)
        }
        Call(at, name, args) => {
            if name.starts_with('_') {
                return Err(Fail::new(*at, "`_` cannot appear in an expression"));
            }
            let args = args.iter().map(eval).collect::<Result<Vec<_>, _>>()?;
            (*at, function(name, &args, *at)?)
        }
        Width(at, start, name, size) => {
            if !src[..*start].ends_with('$') {
                let dollar = src[..*start].rfind('$').unwrap();
                return Err(Fail::new(dollar + 1, "`$` must be followed by a name"));
            }
            let text = words(name).map_err(|msg| Fail::new(*start, msg))?;
            let size = eval(size)?;
            (*at, measure(font, &text, size, *at)?)
        }
    };
    finite(value, at)
}

fn finite(value: f64, at: usize) -> Result<f64, Fail> {
    if (value as f32).is_finite() {
        Ok(value)
    } else {
        Err(Fail::new(
            at,
            "The expression did not produce a finite number",
        ))
    }
}

/// 全部函数名，报错时整串说出来。
///
/// `sin`/`cos` 收度、`atan2` 还度，与 `wedge from=`、`rotate=` 同一个单位；`sqrt` 与
/// `abs` 是长度那一类。`ln`/`log10`/`exp` 是对数轴那一类：一条按十进位等距的轴，
/// 位置是 `log10` 之后才成比例，图上没有第二条式子能替代它。`width` 是唯一收
/// **一句话**的函数：一行字接着另一行字画时，起点等于前一句的宽。
/// Unsupported function names are rejected with this list of supported names.
const FUNCTIONS: &str =
    "min/max/clamp/abs/round/floor/ceil/sin/cos/tan/atan2/sqrt/ln/log10/exp/width";

/// 递归下降：`value` 管或，`and` 管与，`cmp` 管比较，`sum` 管加减，`term` 管乘除，
/// `unary` 管负号，`primary` 管数与括号。
///
/// 比较与逻辑是**给值位置用的**：`fill = pick( $a > $b, match, miss );` 里的条件
/// 就是一条算式。它们只产出 0 与 1（§2.9.3），所以"真"不是一个新的类型，是一个数。
struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    font: &'a Font,
    lookup: &'a mut dyn FnMut(&str, usize) -> Result<f64, String>,
    words: &'a mut dyn FnMut(&str, usize) -> Result<String, String>,
}

impl Parser<'_> {
    fn space(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.space();
        self.chars.get(self.pos).copied()
    }

    /// `||`：两臂都已被求值（没有副作用，所以不必短路），真为 1。
    fn value(&mut self) -> Result<f64, Fail> {
        let mut out = self.and()?;
        while self.peek() == Some('|') && self.chars.get(self.pos + 1) == Some(&'|') {
            self.pos += 2;
            let rhs = self.and()?;
            out = truth(out != 0.0 || rhs != 0.0);
        }
        Ok(out)
    }

    /// `&&`：真为 1。
    fn and(&mut self) -> Result<f64, Fail> {
        let mut out = self.cmp()?;
        while self.peek() == Some('&') && self.chars.get(self.pos + 1) == Some(&'&') {
            self.pos += 2;
            let rhs = self.cmp()?;
            out = truth(out != 0.0 && rhs != 0.0);
        }
        Ok(out)
    }

    /// 一次比较，`< <= > >= == !=`。只认一次：`a < b < c` 后面剩下 `< c`，会
    /// 报"算式在这里就结束了"，而不是悄悄拿 0/1 再比一次。
    fn cmp(&mut self) -> Result<f64, Fail> {
        let out = self.sum()?;
        let next = self.chars.get(self.pos + 1).copied();
        let (mut op, mut width) = match self.peek() {
            Some('<') => ("<", 1),
            Some('>') => (">", 1),
            Some('=') if next == Some('=') => ("==", 2),
            Some('!') if next == Some('=') => ("!=", 2),
            _ => return Ok(out),
        };
        if width == 1 && self.chars.get(self.pos + 1) == Some(&'=') {
            op = match op {
                "<" => "<=",
                _ => ">=",
            };
            width = 2;
        }
        self.pos += width;
        let rhs = self.sum()?;
        Ok(truth(match op {
            "<" => out < rhs,
            "<=" => out <= rhs,
            ">" => out > rhs,
            ">=" => out >= rhs,
            "==" => out == rhs,
            _ => out != rhs,
        }))
    }

    fn sum(&mut self) -> Result<f64, Fail> {
        let at = self.pos;
        let mut out = self.term()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    out += self.term()?;
                }
                Some('-') => {
                    self.pos += 1;
                    out -= self.term()?;
                }
                _ => return finite(out, at),
            }
        }
    }

    fn term(&mut self) -> Result<f64, Fail> {
        let at = self.pos;
        let mut out = self.unary()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    out *= self.unary()?;
                }
                Some('/') => {
                    let at = self.pos;
                    self.pos += 1;
                    let rhs = self.unary()?;
                    if rhs == 0.0 {
                        return Err(Fail::new(at, "Division by zero"));
                    }
                    out /= rhs;
                }
                _ => return finite(out, at),
            }
        }
    }

    fn unary(&mut self) -> Result<f64, Fail> {
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Ok(-self.unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.unary()
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<f64, Fail> {
        let at = self.pos;
        // `$( … )` is a group: it may wrap a whole expression, here or in a
        // `let`, and it costs nothing extra to read it as one.
        if self.chars.get(self.pos) == Some(&'$')
            && self.chars.get(self.pos + 1) == Some(&'(')
        {
            self.pos += 1;
        }
        let value = match self.peek() {
            Some('(') => {
                self.pos += 1;
                let value = self.value()?;
                if self.peek() != Some(')') {
                    return Err(Fail::new(at, "Unclosed parenthesis"));
                }
                self.pos += 1;
                Ok(value)
            }
            Some('$') => {
                self.pos += 1;
                let name = self.name();
                if name.is_empty() {
                    return Err(Fail::new(at, "`$` must be followed by a name"));
                }
                (self.lookup)(&name, at).map_err(|msg| Fail::new(at, msg))
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() => self.call(),
            Some(c) => Err(Fail::new(
                at,
                format!("`{c}` cannot appear in an expression"),
            )),
            None => Err(Fail::new(at, "Incomplete expression")),
        };
        finite(value?, at)
    }

    /// `width( $一句话, 字号 )`：这一行的宽，按字体表算，不是估的。
    ///
    /// 第一个参数是一句话，不是数，所以它不走 `value()`：这里只认 `$名字`
    /// （`$copy:label` 这种带冒号的也是一个名字），由 `words` 取出那句话。
    /// 一句话接着另一句话画时，后一句的起点就是前一句的宽加上一个缝——
    /// 那是版面里唯一一个"只有字体知道"的数。
    fn width_of_a_line(&mut self, at: usize) -> Result<f64, Fail> {
        let opening = self.pos;
        if self.peek() != Some('$') {
            return Err(Fail::new(
                opening,
                "`width`'s first argument must be a text line, written as `$name` (for example `$copy:label`)",
            ));
        }
        self.pos += 1;
        let name_at = self.pos;
        let name = self.name();
        if name.is_empty() {
            return Err(Fail::new(name_at, "`$` must be followed by a name"));
        }
        let text =
            (self.words)(&name, name_at).map_err(|msg| Fail::new(name_at, msg))?;
        if self.peek() != Some(',') {
            return Err(Fail::new(
                at,
                "`width` takes two arguments: a text line and its font size",
            ));
        }
        self.pos += 1;
        let size = self.value()?;
        if self.peek() != Some(')') {
            return Err(Fail::new(
                at,
                "`width` takes only a text line and a font size",
            ));
        }
        self.pos += 1;
        measure(self.font, &text, size, at)
    }

    fn name(&mut self) -> String {
        let mut name = String::new();
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
        {
            name.push(self.chars[self.pos]);
            self.pos += 1;
        }
        // `$loci:p1` — the field of a row — is one name here; which value that
        // is, the caller decides, the same split the substitution pass makes.
        if self.chars.get(self.pos) == Some(&':') {
            let mut field = String::new();
            let mut k = self.pos + 1;
            while k < self.chars.len()
                && (self.chars[k].is_alphanumeric() || self.chars[k] == '_')
            {
                field.push(self.chars[k]);
                k += 1;
            }
            if !field.is_empty() {
                name.push(':');
                name.push_str(&field);
                self.pos = k;
            }
        }
        name
    }

    fn number(&mut self) -> Result<f64, Fail> {
        let at = self.pos;
        let mut text = String::new();
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
        {
            text.push(self.chars[self.pos]);
            self.pos += 1;
        }
        text.parse()
            .map_err(|_| Fail::new(at, format!("`{text}` is not a number")))
    }

    fn call(&mut self) -> Result<f64, Fail> {
        let at = self.pos;
        let name = self.name();
        if self.peek() != Some('(') {
            return Err(Fail::new(
                at,
                format!(
                    "`{name}` is not a variable or function in this expression; write `${name}` for a variable, or a function: {}",
                    FUNCTIONS
                ),
            ));
        }
        self.pos += 1;
        if name == "width" {
            return self.width_of_a_line(at);
        }
        let mut args = Vec::new();
        loop {
            args.push(self.value()?);
            match self.peek() {
                Some(',') => self.pos += 1,
                Some(')') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(Fail::new(
                        at,
                        format!("Unclosed parenthesis in `{name}(`"),
                    ));
                }
            }
        }
        function(&name, &args, at)
    }
}

fn measure(font: &Font, text: &str, size: f64, at: usize) -> Result<f64, Fail> {
    if size < 0.0 {
        return Err(Fail::new(at, "`width`'s font size must be nonnegative"));
    }
    if text.contains(['\n', '\r']) {
        return Err(Fail::new(
            at,
            "`width` measures only a single line and cannot contain line breaks",
        ));
    }
    Ok(f64::from(crate::font::Face::Ui.width(
        font,
        crate::font::Cut::Plain,
        text,
        size as f32,
    )))
}

fn function(name: &str, args: &[f64], at: usize) -> Result<f64, Fail> {
    let wanted = match name {
        "min" | "max" | "atan2" => 2,
        "clamp" => 3,
        "abs" | "round" | "floor" | "ceil" | "sin" | "cos" | "tan" | "sqrt" => 1,
        "ln" | "log10" | "exp" => 1,
        _ => {
            return Err(Fail::new(
                at,
                format!(
                    "No function named `{name}`; available functions are {}",
                    FUNCTIONS
                ),
            ));
        }
    };
    if args.len() != wanted {
        let noun = if wanted == 1 { "argument" } else { "arguments" };
        return Err(Fail::new(
            at,
            format!("`{name}` expects {wanted} {noun}, but got {}", args.len()),
        ));
    }
    Ok(match name {
        "min" => {
            if args[0].total_cmp(&args[1]).is_gt() {
                args[1]
            } else {
                args[0]
            }
        }
        "max" => {
            if args[0].total_cmp(&args[1]).is_lt() {
                args[1]
            } else {
                args[0]
            }
        }
        "clamp" => {
            let (value, low, high) = (args[0], args[1], args[2]);
            if low > high {
                return Err(Fail::new(
                    at,
                    "`clamp` lower bound is greater than its upper bound",
                ));
            }
            if value < low {
                low
            } else if value > high {
                high
            } else {
                value
            }
        }
        "abs" => args[0].abs(),
        "round" => args[0].round(),
        "floor" => args[0].floor(),
        "ceil" => args[0].ceil(),
        "sin" => degrees(args[0]).sin(),
        "cos" => degrees(args[0]).cos(),
        // 正切只在 `|cos|` 还量得出来时有定义。`degrees(90).cos()` 是 6e-17，
        // 那不是"没有定义"的信号，直接除会得到一个 1.6e16 的数是更坏的结果：
        // 它一路写进 SVG，`viewBox` 跟着炸，图缩成一个点，编译器一声不响。
        // 1e-6 是**输出精度**的界，不是数学的界——过了它，切线已经有一百万
        // 像素长，比任何画布大三个数量级。
        "tan" => {
            let (sin, cos) = (degrees(args[0]).sin(), degrees(args[0]).cos());
            if cos.abs() < 1e-6 {
                return Err(Fail::new(
                    at,
                    format!(
                        "`tan` is undefined near odd multiples of 90°: |cos| at {}° is below 1e-6",
                        args[0]
                    ),
                ));
            }
            sin / cos
        }
        "atan2" => {
            let (y, x) = (args[0], args[1]);
            if y == 0.0 && x == 0.0 {
                return Err(Fail::new(at, "`atan2` at the origin has no direction"));
            }
            y.atan2(x).to_degrees()
        }
        "sqrt" => {
            let radicand = args[0];
            if radicand < 0.0 {
                return Err(Fail::new(at, "`sqrt` cannot take a negative number"));
            }
            radicand.sqrt()
        }
        "ln" | "log10" => {
            let value = args[0];
            if value <= 0.0 {
                return Err(Fail::new(
                    at,
                    format!("`{name}` cannot be applied to zero or a negative number"),
                ));
            }

            if name == "ln" {
                value.ln()
            } else {
                value.log10()
            }
        }
        _ => {
            let out = args[0].exp();
            if !(out as f32).is_finite() {
                return Err(Fail::new(
                    at,
                    "`exp` overflowed: the value is too large to draw",
                ));
            }
            out
        }
    })
}
/// 一个判断的结果：真是 1，假是 0。
///
/// 这门语言没有布尔类型，也不需要一个：真值只用在两个地方——乘上一个数
/// （`0.07 * ( $kept > 0 )` 是"有保留才有底色"），或者交给 `pick` 选一个值。
/// 两种用法都只认"是不是零"，所以 1 与 0 就够了。
fn truth(holds: bool) -> f64 {
    if holds { 1.0 } else { 0.0 }
}

fn degrees(value: f64) -> f64 {
    value.to_radians()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 不算变量的算式：运算符优先级、括号、负号、函数。
    fn plain(src: &str) -> Result<f32, Fail> {
        let mut no_number = |name: &str, _: usize| {
            Err::<f32, String>(format!("No value was given for `$` variable `{name}`"))
        };
        let mut no_text = |name: &str, _: usize| {
            Err::<String, String>(format!(
                "No value was given for `$` variable `{name}`"
            ))
        };
        eval(src, Font::builtin(), &mut no_number, &mut no_text)
    }

    #[test]
    fn overflow_cannot_be_hidden_by_a_finite_outer_result() {
        let huge = "300000000000000000000000000000000000000";
        for expression in [
            format!("{huge} + {huge} > 0"),
            format!("{huge} * 2 == 0"),
            format!("min({huge} * 2, 1)"),
            format!("clamp({huge} * 2, 0, 1)"),
            format!("1 || {huge} * 2"),
            format!("0 && {huge} * 2"),
            format!("min(({huge} * 2) * 0, 1)"),
            format!("atan2({huge} * 2, 1)"),
            format!("1 / (2 / {huge} / {huge})"),
            format!("1 / {huge}0"),
            format!("min({huge}0, 1)"),
        ] {
            assert!(plain(&expression).is_err(), "{expression}");
        }
        assert_eq!(plain(&format!("{huge} / {huge}")).unwrap(), 1.0);
        assert_eq!(plain("min(8 * 2, 1)").unwrap(), 1.0);
    }

    /// 比较产出 1 与 0，逻辑收的也是同一个真值：图里没有布尔，只有一个数。
    #[test]
    fn a_comparison_is_one_or_zero() {
        assert_eq!(plain("2 < 3").unwrap(), 1.0);
        assert_eq!(plain("2 > 3").unwrap(), 0.0);
        assert_eq!(plain("3 <= 3").unwrap(), 1.0);
        assert_eq!(plain("3 >= 4").unwrap(), 0.0);
        assert_eq!(plain("3 == 3").unwrap(), 1.0);
        assert_eq!(plain("3 != 3").unwrap(), 0.0);
        // 比较比四则低：两边先算完再比。
        assert_eq!(plain("1 + 1 == 2").unwrap(), 1.0);
        assert_eq!(plain("2 * 3 > 5").unwrap(), 1.0);
        assert_eq!(plain("-1 < 0").unwrap(), 1.0);
        // Both operands are evaluated, including errors on the right.
        assert_eq!(plain("1 < 2 && 2 < 3").unwrap(), 1.0);
        assert_eq!(plain("1 < 2 && 3 < 2").unwrap(), 0.0);
        assert_eq!(plain("1 < 2 || 3 < 2").unwrap(), 1.0);
        assert_eq!(plain("1 > 2 || 3 > 4").unwrap(), 0.0);
        // 真值就是一个数：可以乘、可以当条件。
        assert_eq!(plain("0.07 * (4 > 0)").unwrap(), 0.07);
        assert_eq!(plain("0.07 * (0 > 0)").unwrap(), 0.0);
    }

    /// 比较不连写：`a < b < c` 是作者的笔误，不是"再比一次"。
    #[test]
    fn a_comparison_does_not_chain() {
        let fail = plain("1 < 2 < 3").unwrap_err();
        assert!(fail.msg.contains("more follows"), "{}", fail.msg);
    }

    #[test]
    fn arithmetic_folds_the_way_a_reader_writes_it() {
        assert_eq!(plain("(1600 - 62 - 74 - 92) / 2").unwrap(), 686.0);
        assert_eq!(plain("2 + 3 * 4").unwrap(), 14.0);
        assert_eq!(plain("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(plain("-3 + 1").unwrap(), -2.0);
        assert_eq!(plain("2 - -3").unwrap(), 5.0);
        assert_eq!(plain(" 7 ").unwrap(), 7.0);
        assert_eq!(plain("0.5 * 4").unwrap(), 2.0);
    }

    #[test]
    fn the_functions_are_the_ones_a_layout_needs() {
        assert_eq!(plain("max(80, 30)").unwrap(), 80.0);
        assert_eq!(plain("min(80, 30)").unwrap(), 30.0);
        assert_eq!(plain("clamp(4, 16, 30)").unwrap(), 16.0);
        assert_eq!(plain("clamp(40, 16, 30)").unwrap(), 30.0);
        assert_eq!(plain("clamp(20, 16, 30)").unwrap(), 20.0);
        assert_eq!(plain("round(2.6)").unwrap(), 3.0);
        assert_eq!(plain("round(1.5)").unwrap(), 2.0);
        assert_eq!(plain("round(-1.5)").unwrap(), -2.0);
        assert_eq!(plain("round(0.5)").unwrap(), 1.0);
        assert_eq!(plain("round(-0.5)").unwrap(), -1.0);
        assert_eq!(plain("floor(2.6)").unwrap(), 2.0);
        assert_eq!(plain("ceil(2.2)").unwrap(), 3.0);
        assert_eq!(plain("abs(-2.5)").unwrap(), 2.5);
        assert_eq!(plain("max(80, 30) + 1").unwrap(), 81.0);
    }

    #[test]
    fn zero_signs_follow_the_builtin_function_results() {
        for (expression, negative) in [
            ("abs(-0)", false),
            ("min(-0, 0)", true),
            ("min(0, -0)", true),
            ("max(-0, 0)", false),
            ("max(0, -0)", false),
            ("clamp(-0, 0, 1)", true),
            ("round(-0.2)", true),
            ("floor(-0)", true),
            ("ceil(-0.2)", true),
        ] {
            let value = plain(expression).unwrap();
            assert_eq!(
                value.to_bits() == (-0.0f32).to_bits(),
                negative,
                "{expression}: {value:?}"
            );
        }
    }

    #[test]
    fn a_name_comes_from_the_caller_and_nowhere_else() {
        let mut vars = std::collections::BTreeMap::new();
        vars.insert("left", 100.0f32);
        vars.insert("width", 24.0f32);
        let mut no_text = |name: &str, _: usize| {
            Err::<String, String>(format!("No text line named `{name}`"))
        };
        let value = eval(
            "($left - 4) / $width",
            Font::builtin(),
            &mut |name, _| {
                vars.get(name).copied().ok_or_else(|| {
                    format!("No value was given for `$` variable `{name}`")
                })
            },
            &mut no_text,
        )
        .unwrap();
        assert_eq!(value, 4.0);
    }

    #[test]
    fn a_mistake_says_where_and_what_to_write() {
        assert_eq!(plain("1 / 0").unwrap_err().at, 2);
        assert!(plain("1 / 0").unwrap_err().msg.contains("Division by zero"));
        assert!(
            plain("2 +")
                .unwrap_err()
                .msg
                .contains("Incomplete expression")
        );
        assert!(
            plain("(2 + 3")
                .unwrap_err()
                .msg
                .contains("Unclosed parenthesis")
        );
        assert!(plain("2 3").unwrap_err().msg.contains("more follows"));
        assert!(
            plain("clamp(1, 2)")
                .unwrap_err()
                .msg
                .contains("expects 3 arguments")
        );
        assert!(
            plain("clamp(1, 3, 2)")
                .unwrap_err()
                .msg
                .contains("lower bound")
        );
        assert!(
            plain("asin(45)")
                .unwrap_err()
                .msg
                .contains("No function named `asin`")
        );
        assert!(
            plain("sin(1, 2)")
                .unwrap_err()
                .msg
                .contains("expects 1 argument")
        );
        assert!(plain("sqrt(-1)").unwrap_err().msg.contains("negative"));
        assert!(plain("atan2(0, 0)").unwrap_err().msg.contains("origin"));
        assert!(plain("width * 2").unwrap_err().msg.contains("`$width`"));
        assert!(plain("2 # 3").unwrap_err().msg.contains("more follows"));
    }

    /// 一句话的宽出自字体表：一个汉字一格，因此两个字在 13.5 上正好 27；
    /// 拉丁字母按各自的宽，所以同一句话不能用"字数乘字号"去估。
    #[test]
    fn a_line_is_as_wide_as_its_face_says() {
        let mut words = |name: &str, _: usize| -> Result<String, String> {
            match name {
                "copy:label" => Ok("空位".to_string()),
                "copy:word" => Ok("free".to_string()),
                "copy:multiline" => Ok("first\nsecond".to_string()),
                other => Err(format!("No text line named `{other}`")),
            }
        };
        let mut no_number = |name: &str, _: usize| {
            Err::<f32, String>(format!("No value was given for `$` variable `{name}`"))
        };
        let mut width =
            |src: &str| eval(src, Font::builtin(), &mut no_number, &mut words);

        assert_eq!(width("width( $copy:label, 13.5 )").unwrap(), 27.0);
        assert_eq!(width("width( $copy:label, 0 )").unwrap(), 0.0);
        assert!(
            width("width( $copy:label, -1 )")
                .unwrap_err()
                .msg
                .contains("nonnegative")
        );
        assert!(
            width("width( $copy:multiline, 13.5 )")
                .unwrap_err()
                .msg
                .contains("single line")
        );
        let free = width("width( $copy:word, 13.5 )").unwrap();
        assert!((free - 22.572).abs() < 0.01, "{free}");
        // 它是个数，能和别的数一起用：后一句从前一句的右边起。
        let after = width("width( $copy:label, 13.5 ) + 18").unwrap();
        assert_eq!(after, 45.0);
        // 第一个参数必须是一句话，第二个必须是字号。
        assert!(
            width("width( 13.5, 13.5 )")
                .unwrap_err()
                .msg
                .contains("must be a text line")
        );
        assert!(
            width("width( $copy:label )")
                .unwrap_err()
                .msg
                .contains("two arguments")
        );
        assert!(
            width("width( $copy:label, 13.5, 2 )")
                .unwrap_err()
                .msg
                .contains("only a text line")
        );
        assert!(
            width("width( $copy:missing, 13.5 )")
                .unwrap_err()
                .msg
                .contains("No text line")
        );
    }

    /// 角度是度：一个圆的切分写在图里时，作者数的是 90、45、5.625，不是 1.5708。
    #[test]
    fn the_angles_are_degrees_and_the_whole_ones_come_back_whole() {
        assert_eq!(plain("sin(30)").unwrap(), 0.5);
        assert_eq!(plain("cos(60)").unwrap(), 0.5);
        assert_eq!(plain("sin(90)").unwrap(), 1.0);
        assert_eq!(plain("sin(-90)").unwrap(), -1.0);
        assert_eq!(plain("atan2(1, 1)").unwrap(), 45.0);
        assert_eq!(plain("atan2(0, -1)").unwrap(), 180.0);
        assert_eq!(plain("atan2(-1, 0)").unwrap(), -90.0);
        assert_eq!(plain("sqrt(9)").unwrap(), 3.0);
        assert_eq!(plain("sqrt(2)").unwrap(), std::f32::consts::SQRT_2);
        assert!(
            (plain("cos(45)").unwrap() - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6
        );
        // 一个圆的半径与角度一起用：`$radius` 乘上它就该落在圆周上。
        let mut vars = std::collections::BTreeMap::new();
        vars.insert("r", 100.0f32);
        let mut no_text = |name: &str, _: usize| {
            Err::<String, String>(format!("No text line named `{name}`"))
        };
        let x = eval(
            "$r * sin(90)",
            Font::builtin(),
            &mut |name, _| {
                vars.get(name).copied().ok_or_else(|| {
                    format!("No value was given for `$` variable `{name}`")
                })
            },
            &mut no_text,
        )
        .unwrap();
        assert_eq!(x, 100.0);
    }

    /// 正切在 90° 的奇数倍上没有定义，而 `cos` 在那儿不是 0，是 6e-17。阈值因此
    /// 只能按"这个数还能不能当坐标"定，不能按数学：过了界，切线有一百万像素长，
    /// `viewBox` 跟着炸，图缩成一个点。
    #[test]
    fn the_tangent_refuses_the_poles_and_keeps_the_rest() {
        assert_eq!(plain("tan(0)").unwrap(), 0.0);
        assert_eq!(plain("tan(45)").unwrap(), 1.0);
        assert_eq!(plain("tan(135)").unwrap(), -1.0);
        assert_eq!(plain("tan(-45)").unwrap(), -1.0);
        // 89.99° 已经出了画布，但它是一个算得出来的数，不拦。角度按 `f32` 进来
        // （89.98999786…），所以是 5728，不是纸上算的 5729.6。
        let slope = plain("tan(89.99)").unwrap();
        assert!((5728.0..5730.0).contains(&slope), "{slope}");
        for pole in ["tan(90)", "tan(270)", "tan(-90)", "tan(450)"] {
            let fail = plain(pole).unwrap_err();
            assert!(fail.msg.contains("undefined"), "{pole}: {}", fail.msg);
            assert!(fail.msg.contains("|cos|"), "{pole}: {}", fail.msg);
        }
    }
}
