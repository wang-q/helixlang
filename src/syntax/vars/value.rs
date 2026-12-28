//! Typed inputs for the drawing host.

use crate::font::Font;
use std::collections::BTreeMap;

/// One table row. HXS reads fields with `@row:field`.
pub type Record = BTreeMap<String, Var>;

/// Convenient Rust inputs. [crate::expr::Value] preserves the full set of types.
/// Collections become arrays. Iterate explicitly with `each`.
#[derive(Clone, Debug, PartialEq)]
pub enum Var {
    /// A HelixExpr value, including exact integers, nulls and nested arrays.
    Value(crate::expr::Value),
    /// A numeric table for scatter, area or bin counts. Its name is the input key.
    /// Expressions receive the name as text.
    Columns(String, crate::table::Columns),
    /// A double-precision number.
    Num(f64),
    /// A point, available as `[x,y]`.
    Point(f32, f32),
    /// Literal text. The figure can call `fmt` to compose a label.
    Text(String),
    /// Text for a drawing keyword such as a palette name.
    Word(String),
    /// An association list with one pair per field, in key order.
    Record(Record),
    /// Single-precision numbers, converted individually to floats.
    Nums(Vec<f32>),
    /// An array of points.
    Points(Vec<(f32, f32)>),
    /// Equivalent to [Self::Points]. The position determines how it is drawn.
    Polyline(Vec<(f32, f32)>),
    /// An array of literal strings.
    Texts(Vec<String>),
    /// An array of strings, such as palette names.
    Words(Vec<String>),
    /// An array of association lists.
    Records(Vec<Record>),
}

/// Named host inputs without the `@` prefix.
pub type Vars = BTreeMap<String, Var>;

/// Build one table row from fields.
pub fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// Default font metrics in em, visible unless shadowed by an input or binding.
pub fn font_vars() -> Vars {
    font_vars_of(Font::builtin())
}

/// [`font_vars`] in a face the caller brought: a figure set in another font
/// reads that font's ascent and half-line, not the built-in one's.
pub fn font_vars_of(font: &Font) -> Vars {
    use crate::font::Face;
    let mut vars = Vars::new();
    for (name, value) in [
        ("ui_ascent", Face::Ui.ascent(font)),
        ("ui_half", Face::Ui.half(font)),
        ("mono_ascent", Face::Mono.ascent(font)),
        ("mono_half", Face::Mono.half(font)),
        ("mono_advance", Face::Mono.advance(font, '0')),
    ] {
        vars.insert(name.to_string(), Var::Num(f64::from(value)));
    }
    vars
}

impl From<crate::expr::Value> for Var {
    fn from(value: crate::expr::Value) -> Self {
        Var::Value(value)
    }
}

impl From<&Var> for crate::expr::Value {
    fn from(var: &Var) -> Self {
        use crate::expr::Value::{Float, List, Text};
        let point =
            |&(x, y): &(f32, f32)| List([Float(x.into()), Float(y.into())].into());
        let row = |fields: &Record| {
            List(
                fields
                    .iter()
                    .map(|(key, value)| {
                        List([Text(key.as_str().into()), Self::from(value)].into())
                    })
                    .collect(),
            )
        };
        match var {
            Var::Value(value) => value.clone(),
            Var::Num(n) => Float(*n),
            Var::Columns(s, _) | Var::Text(s) | Var::Word(s) => Text(s.as_str().into()),
            Var::Point(x, y) => point(&(*x, *y)),
            Var::Record(fields) => row(fields),
            Var::Nums(values) => List(values.iter().map(|&n| Float(n.into())).collect()),
            Var::Texts(values) | Var::Words(values) => {
                List(values.iter().map(|s| Text(s.as_str().into())).collect())
            }
            Var::Points(points) | Var::Polyline(points) => {
                List(points.iter().map(point).collect())
            }
            Var::Records(rows) => List(rows.iter().map(row).collect()),
        }
    }
}

/// Read a drawing input as an association list. As in HelixExpr field access,
/// the first matching key wins and every entry must be a text-keyed pair.
pub(crate) fn field<'a>(
    row: &'a crate::expr::Value,
    key: &str,
) -> Option<&'a crate::expr::Value> {
    use crate::expr::Value::{List, Text};
    let List(fields) = row else { return None };
    let mut found = None;
    for pair in fields {
        let List(pair) = pair else { return None };
        let [Text(k), value] = pair.as_slice() else {
            return None;
        };
        if found.is_none() && k.as_str() == key {
            found = Some(value);
        }
    }
    found
}
