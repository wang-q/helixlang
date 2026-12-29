//! One table, read from tab-separated text.
//!
//! A figure is a picture of some numbers, and the numbers usually already exist
//! as a table somewhere. [`read`] builds [`Var::Records`], while the CLI uses
//! [`read_value`] to construct the equivalent expression input directly.
//! [`read_points`] keeps just two numeric columns for native callers.
//!
//! Three decisions are worth stating here, because they are what the reader will
//! hit first:
//!
//! * **Tab, not comma.** A text column holds sentences; sentences hold commas.
//!   CSV then needs quotes and escapes (RFC 4180) to tell a comma in a field
//!   from a comma between fields. A tab in a field is a typo, not prose.
//! * **The type is the column's, not the cell's.** If every cell of a column
//!   reads as a number, the column is numbers; otherwise it is text. A column
//!   that is *mostly* numbers and then has `n/a` is an error, not a text column:
//!   falling back to text would move the failure twenty lines away, to the first
//!   `@row:depth * 2` that meets a string.
//!   A nonzero literal too small for `f64` is also an error rather than zero.
//! * **No scaling, no fitting.** Imported numbers have no unit; the place they
//!   are used determines their meaning. Mapping `0..3.0 kb` onto `80..600 px`
//!   is the caller's business, not part of table import.
//!
//! Reading happens before `helixlang::compile_with`, so the compiler stays a
//! function of its source and its variables.

use crate::vars::{Record, Var};

/// A table that was read.
#[derive(Debug)]
pub struct Table {
    /// The header, in the order it was written. A `Record` is a map and would
    /// sort these; a diagnostic quotes them in the reader's order.
    pub columns: Vec<String>,
    /// An array of records with fields accessible as `@row:field`.
    pub rows: Var,
}

/// Where reading stopped.
///
/// `line` and `col` are what an editor needs to jump there: a character column,
/// counted from one, like every other diagnostic this crate emits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableError {
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

impl TableError {
    fn at(line: u32, col: u32, msg: impl Into<String>) -> Self {
        Self {
            line,
            col,
            msg: msg.into(),
        }
    }
}

impl std::fmt::Display for TableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.col, self.msg)
    }
}

/// How one column was read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Number,
    Text,
}

/// Reads one tab-separated table.
///
/// The first line that is neither blank nor a comment is the header. Blank lines
/// and lines starting with `#` are skipped anywhere; a line number in a
/// diagnostic is always the number in the file, so `sed -n '14p'` lands on the
/// cell the message names.
pub fn read(text: &str) -> Result<Table, TableError> {
    let text = normalize(text);
    let table = validated(&text)?;
    let rows = table
        .rows()
        .map(|cells| {
            let mut record = Record::new();
            for (i, name) in table.columns.iter().enumerate() {
                let value = match table.kinds[i] {
                    Kind::Number => Var::Num(number(cells[i]).unwrap()),
                    Kind::Text => Var::Text(cells[i].to_string()),
                };
                record.insert(name.clone(), value);
            }
            record
        })
        .collect();
    Ok(Table {
        columns: table.columns,
        rows: Var::Records(rows),
    })
}

/// Read the same expression rows as converting [`read`]'s records, without
/// allocating an intermediate map per row. Field order follows [`Record`].
pub fn read_value(text: &str) -> Result<crate::expr::Value, TableError> {
    use crate::expr::Value::{Float, List, Text};
    let text = normalize(text);
    let table = validated(&text)?;
    let mut order: Vec<_> = (0..table.columns.len()).collect();
    order.sort_unstable_by_key(|&i| &table.columns[i]);
    let keys: Vec<_> = table
        .columns
        .iter()
        .map(|name| Text(name.as_str().into()))
        .collect();
    let rows = table.rows().map(|cells| {
        let fields = order.iter().map(|&i| {
            let value = match table.kinds[i] {
                Kind::Number => Float(number(cells[i]).unwrap()),
                Kind::Text => Text(cells[i].into()),
            };
            List([keys[i].clone(), value].into())
        });
        List(fields.collect())
    });
    Ok(List(rows.collect()))
}

/// Select two numeric TSV columns in row order without building expression
/// records. All columns still undergo the same validation as [`read`].
pub fn read_points(text: &str, x: &str, y: &str) -> Result<Vec<(f64, f64)>, TableError> {
    let text = normalize(text);
    let table = validated(&text)?;
    let column = |name: &str| {
        let i = table
            .columns
            .iter()
            .position(|n| n == name)
            .ok_or_else(|| {
                TableError::at(table.header, 1, format!("Missing point column `{name}`"))
            })?;
        if table.kinds[i] != Kind::Number {
            return Err(TableError::at(
                table.first,
                cell_col(&table.cells, i),
                format!("Point column `{name}` must be numeric"),
            ));
        }
        Ok(i)
    };
    let (x, y) = (column(x)?, column(y)?);
    Ok(table
        .rows()
        .map(|cells| (number(cells[x]).unwrap(), number(cells[y]).unwrap()))
        .collect())
}

/// Equal-length, finite numeric columns shared by chart series and binning.
#[derive(Clone, Debug, PartialEq)]
pub struct Columns(
    pub(crate) std::sync::Arc<std::collections::BTreeMap<String, Vec<f64>>>,
);

impl Columns {
    /// Borrow a numeric column by its header.
    pub fn get(&self, name: &str) -> Option<&[f64]> {
        self.0.get(name).map(Vec::as_slice)
    }
}

/// Read a numeric TSV for use with [Var::Columns].
pub fn read_columns(text: &str) -> Result<Columns, TableError> {
    let text = normalize(text);
    let table = validated(&text)?;
    let mut columns = std::collections::BTreeMap::new();
    for (i, name) in table.columns.iter().enumerate() {
        if table.kinds[i] != Kind::Number {
            return Err(TableError::at(
                table.first,
                cell_col(&table.cells, i),
                format!("Column `{name}` must be numeric"),
            ));
        }
        columns.insert(
            name.clone(),
            table.rows().map(|row| number(row[i]).unwrap()).collect(),
        );
    }
    Ok(Columns(columns.into()))
}

// A single row-major buffer avoids one allocation per input line.
struct Validated<'a> {
    header: u32,
    first: u32,
    columns: Vec<String>,
    kinds: Vec<Kind>,
    cells: Vec<&'a str>,
}

impl<'a> Validated<'a> {
    fn rows(&self) -> std::slice::ChunksExact<'_, &'a str> {
        self.cells.chunks_exact(self.columns.len())
    }
}

fn normalize(text: &str) -> std::borrow::Cow<'_, str> {
    // Excel writes a byte-order mark; it is a fact about the encoding, not a
    // character in the first column's name.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // `str::lines` splits on `\n` only, so a file with bare `\r` endings would
    // read as one row holding every cell.
    if text.contains('\r') {
        std::borrow::Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

fn validated(text: &str) -> Result<Validated<'_>, TableError> {
    let mut header: Option<(u32, Vec<&str>)> = None;
    let mut lines = Vec::new();
    let mut body = Vec::new();
    for (index, row) in text.lines().enumerate() {
        let line = index as u32 + 1;
        if row.trim().is_empty() || row.trim_start().starts_with('#') {
            continue;
        }
        let cells = row.split('\t');
        match &header {
            None => header = Some((line, cells.collect())),
            Some((_, names)) => {
                let start = body.len();
                body.extend(cells);
                let count = body.len() - start;
                if count != names.len() {
                    return Err(TableError::at(
                        line,
                        1,
                        format!(
                            "This row has {} fields, but the header has {} columns ({})",
                            count,
                            names.len(),
                            names.join(", ")
                        ),
                    ));
                }
                lines.push(line);
            }
        }
    }

    let Some((header_line, names)) = header else {
        return Err(TableError::at(1, 1, "This table is empty"));
    };
    if body.is_empty() {
        return Err(TableError::at(
            header_line,
            1,
            "This table has only a header and no data rows",
        ));
    }

    let mut columns: Vec<String> = Vec::with_capacity(names.len());
    for (i, name) in names.iter().enumerate() {
        if !is_field(name) {
            return Err(TableError::at(
                header_line,
                cell_col(&names, i),
                format!(
                    "Column {} is named `{name}`, which is not an identifier: field names must match `[A-Za-z_][A-Za-z0-9_]*`; use `@row:field` inside `each @table as @row`",
                    i + 1
                ),
            ));
        }
        if let Some(seen) = columns.iter().position(|c| c == name) {
            return Err(TableError::at(
                header_line,
                cell_col(&names, i),
                format!(
                    "Header name `{name}` appears twice (columns {} and {})",
                    seen + 1,
                    i + 1
                ),
            ));
        }
        columns.push((*name).to_string());
    }

    let mut kinds: Vec<Kind> = Vec::with_capacity(columns.len());
    for (i, name) in columns.iter().enumerate() {
        let mut kind: Option<(Kind, u32)> = None;
        for (line, cells) in lines.iter().zip(body.chunks_exact(columns.len())) {
            let cell = cells[i];
            if overflow(cell) {
                return Err(TableError::at(
                    *line,
                    cell_col(cells, i),
                    format!(
                        "Value `{cell}` in column `{name}` exceeds the finite range"
                    ),
                ));
            }
            if underflow(cell) {
                return Err(TableError::at(
                    *line,
                    cell_col(cells, i),
                    format!(
                        "Value `{cell}` in column `{name}` is too small to represent as a nonzero number"
                    ),
                ));
            }
            let this = if number(cell).is_some() {
                Kind::Number
            } else {
                Kind::Text
            };
            match kind {
                None => kind = Some((this, *line)),
                Some((seen, seen_line)) if seen != this => {
                    let what = if cell.is_empty() {
                        "this cell is empty".to_string()
                    } else {
                        format!("this cell is `{cell}`")
                    };
                    return Err(TableError::at(
                        *line,
                        cell_col(cells, i),
                        format!(
                            "Column `{name}` mixes kinds: starting at line {seen_line} it is {}, {what}; a column must be all numbers or all text",
                            if seen == Kind::Number {
                                "numbers"
                            } else {
                                "text"
                            }
                        ),
                    ));
                }
                Some(_) => {}
            }
        }
        // Empty cells are text, so an all-empty column keeps empty strings.
        kinds.push(kind.map(|(k, _)| k).unwrap_or(Kind::Text));
    }

    Ok(Validated {
        header: header_line,
        first: lines[0],
        columns,
        kinds,
        cells: body,
    })
}

/// Accept only finite numbers as numeric cells.
fn number(cell: &str) -> Option<f64> {
    let value: f64 = cell.trim().parse().ok()?;
    value.is_finite().then_some(value)
}

/// Whether a nonzero numeric literal rounded to zero in the table's f64 type.
fn underflow(cell: &str) -> bool {
    let cell = cell.trim();
    cell.parse::<f64>() == Ok(0.0)
        && cell
            .split(['e', 'E'])
            .next()
            .is_some_and(|mantissa| mantissa.bytes().any(|b| matches!(b, b'1'..=b'9')))
}

/// Whether a numeric-looking literal parsed as an infinity instead of a value.
fn overflow(cell: &str) -> bool {
    let cell = cell.trim();
    cell.bytes().any(|byte| byte.is_ascii_digit())
        && cell.parse::<f64>().is_ok_and(|value| value.is_infinite())
}

/// A column name that can be written as `@row:name`.
fn is_field(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The character column a cell starts at, counted from one.
fn cell_col(cells: &[&str], i: usize) -> u32 {
    (cells[..i]
        .iter()
        .map(|cell| cell.chars().count() + 1)
        .sum::<usize>()
        + 1) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(table: &Table) -> &Vec<Record> {
        match &table.rows {
            Var::Records(rows) => rows,
            other => panic!("expected a list of records: {other:?}"),
        }
    }

    fn message(text: &str) -> TableError {
        read(text).expect_err("this table should not be readable")
    }

    #[test]
    fn one_row_becomes_one_record_and_one_column_one_field() {
        let table = read("pos\tdepth\n0\t12.5\n7.5\t14\n")
            .expect("this table should be readable");
        assert_eq!(table.columns, ["pos", "depth"]);
        let rows = rows(&table);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["pos"], Var::Num(0.0));
        assert_eq!(rows[1]["depth"], Var::Num(14.0));
    }

    #[test]
    fn a_column_of_words_stays_words() {
        let table = read("name\tvalue\nL01\t3\nL02\t4\n")
            .expect("this table should be readable");
        let rows = rows(&table);
        assert_eq!(rows[0]["name"], Var::Text("L01".into()));
        assert_eq!(rows[1]["name"], Var::Text("L02".into()));
    }

    #[test]
    fn a_number_in_a_column_of_words_is_an_error_not_a_fallback() {
        let err = message("name\nL01\n12\n");
        assert_eq!(err.line, 3);
        assert!(err.msg.contains("`name`"), "{}", err.msg);
        assert!(
            err.msg.contains("starting at line 2 it is text"),
            "{}",
            err.msg
        );
    }

    #[test]
    fn an_empty_cell_in_a_column_of_numbers_says_so() {
        let err = message("pos\tdepth\n0\t12\n1\t\n");
        assert_eq!(err.line, 3);
        assert!(err.msg.contains("this cell is empty"), "{}", err.msg);
        assert!(err.msg.contains("`depth`"), "{}", err.msg);
    }

    #[test]
    fn a_short_row_names_both_counts() {
        let err = message("pos\tdepth\n0\t12\t9\n");
        assert_eq!(err.line, 2);
        assert!(err.msg.contains("has 3 fields"), "{}", err.msg);
        assert!(err.msg.contains("2 columns"), "{}", err.msg);
    }

    #[test]
    fn a_header_that_is_not_an_identifier_is_refused() {
        let err = message("head.gap\tvalue\n1\t2\n");
        assert_eq!(err.line, 1);
        assert!(err.msg.contains("`head.gap`"), "{}", err.msg);
        assert_eq!(err.col, 1);
    }

    #[test]
    fn a_repeated_column_is_refused() {
        let err = message("pos\tpos\n1\t2\n");
        assert!(err.msg.contains("appears twice"), "{}", err.msg);
    }

    #[test]
    fn a_table_with_only_a_header_says_so() {
        assert!(message("pos\tdepth\n").msg.contains("only a header"));
        assert!(message("\n\n").msg.contains("is empty"));
    }

    #[test]
    fn an_overflowing_number_is_not_inferred_as_a_text_column() {
        let huge = "9".repeat(400);
        for value in ["1e400", &huge] {
            let error = message(&format!("value\n{value}\n"));
            assert_eq!((error.line, error.col), (2, 1));
            assert!(error.msg.contains("exceeds the finite range"), "{error}");
        }
    }

    #[test]
    fn words_with_digits_and_nonfinite_names_are_still_text() {
        let table = read("label\nP53\nH2O\nNaN marker\nInfinity\n")
            .expect("plain text must not be mistaken for numeric overflow");
        let rows = rows(&table);
        assert_eq!(rows[0]["label"], Var::Text("P53".into()));
        assert_eq!(rows[1]["label"], Var::Text("H2O".into()));
        assert_eq!(rows[2]["label"], Var::Text("NaN marker".into()));
        assert_eq!(rows[3]["label"], Var::Text("Infinity".into()));
    }

    #[test]
    fn a_mark_and_windows_line_ends_do_not_become_part_of_the_first_name() {
        let table = read("\u{feff}pos\tdepth\r\n0\t1\r\n")
            .expect("this table should be readable");
        assert_eq!(table.columns, ["pos", "depth"]);
        assert_eq!(rows(&table)[0]["depth"], Var::Num(1.0));
    }

    #[test]
    fn a_comment_and_a_blank_line_are_not_rows() {
        let table = read("# 位置与深度\npos\tdepth\n\n0\t1\n")
            .expect("this table should be readable");
        assert_eq!(rows(&table).len(), 1);
    }

    #[test]
    fn a_column_of_blanks_is_a_column_of_empty_words() {
        let table = read("a\tb\n1\t\n2\t\n").expect("this table should be readable");
        assert_eq!(rows(&table)[0]["b"], Var::Text(String::new()));
    }
}

#[cfg(test)]
mod underflow_regression {
    use super::*;
    #[test]
    fn tiny_nonzero_numbers_are_not_silently_read_as_zero() {
        for value in ["1e-400", "-1e-9999"] {
            let error = read(&format!("value\n{value}\n"))
                .expect_err("a nonzero value must not become zero");
            assert_eq!((error.line, error.col), (2, 1));
            assert!(error.msg.contains("is too small"), "{error}");
            assert!(error.msg.contains(value), "{error}");
        }
        let table = read("value\n-0\n0e-9999\n").expect("literal zero is valid");
        let Var::Records(rows) = table.rows else {
            panic!("records");
        };
        assert_eq!(rows[0]["value"], Var::Num(-0.0));
        assert_eq!(rows[1]["value"], Var::Num(0.0));
    }
}
