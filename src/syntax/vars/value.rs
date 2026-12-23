//! Variable values, fields and source literals.

use super::format::{exact, number};
use super::interpolate;
use crate::font::Font;
use std::collections::BTreeMap;

/// One row of a table: a value per field name.
///
/// The fields are read as `$name:field`; a record itself is never written into
/// a slot, because a slot holds one value and a row is several.
pub type Record = BTreeMap<String, Var>;

/// One value a figure may be given.
#[derive(Clone, Debug, PartialEq)]
pub enum Var {
    /// A typed HelixExpr input, including integers, nulls and nested arrays.
    Value(crate::expr::Value),
    /// A number: a coordinate component, a radius, a size — and the reading a
    /// sentence prints. Kept as `f64` so a value a caller computed is the value
    /// the language writes out: narrowing it to `f32` on the way in would move
    /// `0.495` to the far side of its own rounding and print one digit off.
    Num(f64),
    /// A point, written into a coordinate slot as `(x, y)`.
    Point(f32, f32),
    /// A run of text, written into a string slot already quoted.
    Text(String),
    /// A bare word: a colour name, `mono`, `solid` — anything that goes where
    /// the language writes an identifier rather than a string.
    Word(String),
    /// One row of a table, as the element of a [`Var::Records`] run.
    Record(Record),
    /// A run of numbers, one per copy of the statement.
    Nums(Vec<f32>),
    /// A run of points, one per copy of the statement.
    Points(Vec<(f32, f32)>),
    /// One polyline: the points of a single stroke, all written into one
    /// coordinate slot. Not a run — it does not repeat the statement, it fills
    /// it (`docs/HELIXLANG.md` §2.10).
    Polyline(Vec<(f32, f32)>),
    /// A run of strings, one per copy of the statement.
    Texts(Vec<String>),
    /// A run of bare words, one per copy of the statement.
    Words(Vec<String>),
    /// A run of rows, one per copy of the statement; a statement reads one
    /// field of the copy's row, as `$name:field`.
    Records(Vec<Record>),
}

/// The values a figure is compiled against, by name.
pub type Vars = BTreeMap<String, Var>;

/// A record built from `(field, value)` pairs.
///
/// The pairs are written at the call site, so a row reads as the list of fields
/// a statement will ask for (`("p1", …), ("p2", …)`) rather than as a sequence
/// of inserts whose order is the only thing tying a field to its name.
pub fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// The font's own numbers, bound in every figure whether the caller says so or
/// not.
///
/// A picture that sets a word on a line has to know how far that face's middle
/// sits above its baseline, and how wide a monospaced character is. Those are
/// facts about the font, not about the figure, and this crate is the one that
/// ships the table ([`crate::font`]) — so they are bound here rather than
/// carried through the caller's bag. All five are in **em**: multiply by the
/// size the statement is set at.
///
/// ```text
/// let row_line = $( $top_y - $mono_half * $text ) for $count;
/// let gutter = $( 5 * $mono_advance * $text + 2 * $gap );
/// ```
///
/// A `let` may not take one of these names (`bind` refuses a second
/// definition), which is the point: one metric, one definition, in the table
/// the renderer also reads. A caller that binds one of them anyway wins, which
/// is how a test pins a metric — never how a figure should lay out a page.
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

/// Variable names, for the "did you mean" hint. Borrowed so it costs nothing.
pub(super) fn names(vars: &Vars) -> Vec<&str> {
    vars.keys().map(String::as_str).collect()
}

impl Var {
    /// How many copies a statement mentioning this value becomes, or `None` for
    /// a scalar.
    pub(super) fn run_len(&self) -> Option<usize> {
        match self {
            Var::Nums(items) => Some(items.len()),
            Var::Points(items) => Some(items.len()),
            Var::Texts(items) => Some(items.len()),
            Var::Words(items) => Some(items.len()),
            Var::Records(items) => Some(items.len()),
            _ => None,
        }
    }

    /// Element `i` of a run; a scalar is the same value everywhere.
    pub(super) fn item(&self, i: usize) -> Option<Var> {
        match self {
            Var::Nums(items) => items.get(i).map(|n| Var::Num(f64::from(*n))),
            Var::Points(items) => items.get(i).map(|(x, y)| Var::Point(*x, *y)),
            Var::Texts(items) => items.get(i).cloned().map(Var::Text),
            Var::Words(items) => items.get(i).cloned().map(Var::Word),
            Var::Records(items) => items.get(i).cloned().map(Var::Record),
            scalar => Some(scalar.clone()),
        }
    }

    /// The figure source's spelling of this value.
    ///
    /// A number is written as a plain decimal the DSL's own lexer accepts. A
    /// text value is quoted, because `text` takes a string and the caller should
    /// not have to remember to bring the quotes. A text value's own `{name}`
    /// holes are filled here, with the same values the drawing reads
    /// ([`spell`]), so a sentence handed over as a template prints the numbers
    /// the figure has rather than a string some caller had to assemble.
    ///
    /// A number a caller computed is written **as itself** ([`exact`]), not at
    /// six places: the value may be printed rather than measured — `$gap`
    /// under a label — and how it rounds at two places depends on which side of
    /// the tie it sits, which six places forgets. Geometry narrows to `f32`
    /// after parsing, so the longer spelling costs the drawing nothing.
    pub(super) fn literal(&self, vars: &Vars) -> Result<String, String> {
        match self {
            Var::Value(_) => Err("Typed inputs require the expression parser".into()),
            Var::Num(n) => exact(*n),
            Var::Point(x, y) if !x.is_finite() || !y.is_finite() => {
                Err("Coordinates must be finite numbers".to_string())
            }
            Var::Point(x, y) => Ok(format!(
                "({}, {})",
                number(f64::from(*x)),
                number(f64::from(*y))
            )),
            Var::Text(text) => quoted(&interpolate(text, vars)?),
            Var::Word(word) => bare(word),
            Var::Polyline(points)
                if points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) =>
            {
                Err("Polyline coordinates must be finite numbers".to_string())
            }
            Var::Polyline(points) => Ok(points
                .iter()
                .map(|(x, y)| {
                    format!("({}, {})", number(f64::from(*x)), number(f64::from(*y)))
                })
                .collect::<Vec<_>>()
                .join(" ")),
            Var::Record(_) => {
                Err("is a record; write `$name:field` to select one field".to_string())
            }
            Var::Nums(_)
            | Var::Points(_)
            | Var::Texts(_)
            | Var::Words(_)
            | Var::Records(_) => Err(
                "is a run of values and can only appear in a statement that is repeated"
                    .to_string(),
            ),
        }
    }
}

/// Splits `$name:field` in two; a name with no colon has no field.
///
/// The colon lives in the reference, not in the variable's name, so a caller
/// binds `items` once and the file says which column of it this statement wants.
pub(super) fn split_field(name: &str) -> (&str, Option<&str>) {
    match name.split_once(':') {
        Some((base, field)) => (base, Some(field)),
        None => (name, None),
    }
}

pub(super) fn check_field_name(field: &str) -> Result<(), String> {
    if field.is_empty()
        || !field.starts_with(|c: char| c.is_alphabetic() || c == '_')
        || !field.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        Err(format!(
            "`{field}` is not a field name: field names must start with a letter or underscore and contain only letters, digits, and underscores"
        ))
    } else {
        Ok(())
    }
}

/// The value one reference names: the field of a record, or the value itself.
///
/// A field on something that is not a record, and a record named without a
/// field, are both mistakes the author should hear about at the `$` — the
/// alternative is printing a row's first column by accident.
pub(super) fn field_of(value: Var, field: Option<&str>) -> Result<Var, String> {
    if let Some(field) = field {
        check_field_name(field)?;
    }
    match (value, field) {
        (Var::Record(row), Some(field)) => row.get(field).cloned().ok_or_else(|| {
            let names: Vec<&str> = row.keys().map(String::as_str).collect();
            format!(
                "is a record with no `{field}` entry (available: {})",
                names.join(", ")
            )
        }),
        (Var::Record(_), None) => {
            Err("is a record; write `$name:field` to select one field".to_string())
        }
        (value, None) => Ok(value),
        (_, Some(field)) => Err(format!("is not a record and has no `:{field}`")),
    }
}

/// The row whose `key` is `key`, out of a table.
///
/// A table read by name rather than by position: the name is a word the caller
/// already carries (`$stage`), so which row it means is the drawing's question.
/// A miss lists the keys the table does have — the same courtesy [`field_of`]
/// shows for a misspelt field, and the reason a bracket does not quietly fall
/// back to the first row.
pub(super) fn named_row(value: &Var, key: &str) -> Result<Var, String> {
    let Var::Records(rows) = value else {
        return Err("is not a table; `[...]` cannot select rows from it".to_string());
    };
    let found = rows
        .iter()
        .find(|row| matches!(row.get("key"), Some(Var::Word(word) | Var::Text(word)) if word == key));
    match found {
        Some(row) => Ok(Var::Record(row.clone())),
        None => {
            let mut names: Vec<&str> = rows
                .iter()
                .filter_map(|row| match row.get("key") {
                    Some(Var::Word(word) | Var::Text(word)) => Some(word.as_str()),
                    _ => None,
                })
                .collect();
            if names.is_empty() {
                if let Some(index) = rows.iter().position(|row| row.contains_key("key"))
                {
                    return Err(format!(
                        "Row {} has a `key` that is not a word or text; rows cannot be selected by name",
                        index + 1
                    ));
                }
                return Err(
                    "This table has no `key` column; rows cannot be selected by name"
                        .to_string(),
                );
            }
            let total = names.len();
            names.truncate(8);
            let rest = if total > 8 {
                format!(" … ({total} rows total)")
            } else {
                String::new()
            };
            Err(format!(
                "Table has no row `{key}` (available: {}{rest})",
                names.join(", ")
            ))
        }
    }
}

/// A word as the DSL takes it: bare, and only what a key value may be.
///
/// A colour name and a hexadecimal colour both travel this way — `accent`,
/// `#6675942e` — which is why the check is about not breaking the statement
/// rather than about being an identifier.
pub(super) fn bare(word: &str) -> Result<String, String> {
    if word.is_empty() {
        return Err("is an empty word".to_string());
    }
    if word.chars().any(|c| " \t\n;=\"()".contains(c)) {
        return Err(
            "is not a word that can be written bare (like a color name or `mono`)"
                .to_string(),
        );
    }
    Ok(word.to_string())
}

/// A string as the DSL takes it: quoted, with no escapes.
pub(super) fn quoted(text: &str) -> Result<String, String> {
    // The lexer has no escapes: a quote or a newline inside the value would
    // end the string somewhere the author did not.
    if text.contains('"') {
        return Err("contains a quote; DSL strings cannot contain quotes".to_string());
    }
    if text.contains('\n') {
        return Err(
            "contains a line break; a text line must be a single line".to_string()
        );
    }
    Ok(format!("\"{text}\""))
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
            Var::Text(s) | Var::Word(s) => Text(s.as_str().into()),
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
