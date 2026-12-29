//! Numeric reductions that would otherwise visit every pair in a callback.
use super::graphic::entry;
use crate::expr::Value::{self, Float, Int, List};
use std::cell::Cell;
use std::cmp::Ordering;

#[derive(Default)]
pub(super) struct Statistics {
    tables: crate::Vars,
    cells: Cell<usize>,
    work: Cell<usize>,
}

fn charge(counter: &Cell<usize>, cost: usize, limit: usize) -> Result<(), String> {
    let total = counter.get().saturating_add(cost);
    if total > limit {
        return Err(format!(
            "Statistical computation exceeds the shared limit of {limit}"
        ));
    }
    counter.set(total);
    Ok(())
}

fn array(v: &Value) -> Result<&[Value], String> {
    match v {
        List(a) => Ok(a),
        _ => Err("Expected a numeric array".into()),
    }
}

fn number(v: &Value, i: usize) -> Result<f64, String> {
    v.as_f64()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("Expected a finite number at row {}", i + 1))
}

// Preserve the original integers for comparisons, including mixed numeric pairs.
fn check_edges(edges: &[Value]) -> Result<(), String> {
    for (i, edge) in edges.iter().enumerate() {
        number(edge, i)?;
        if i > 0 && edges[i - 1].compare(edge) != Some(Ordering::Less) {
            return Err(format!("Positions must increase at row {}", i + 1));
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Samples<'a> {
    Array(&'a [Value]),
    Column(&'a [f64]),
}

// Neumaier summation also preserves a small residual when two large values
// of opposite sign cancel. Reject overflow at the row that caused it.
#[derive(Clone, Copy, Default)]
struct Sum {
    value: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, samples: Samples<'_>, i: usize) -> Result<bool, String> {
        let v = match samples {
            Samples::Column(a) => a[i],
            Samples::Array(a) => {
                let v = number(&a[i], i)?;
                if let Int(integer) = a[i] {
                    self.correction += (i128::from(integer) - v as i128) as f64;
                }
                v
            }
        };
        let sum = self.value + v;
        self.correction += if self.value.abs() >= v.abs() {
            (self.value - sum) + v
        } else {
            (v - sum) + self.value
        };
        if !(sum + self.correction).is_finite() {
            return Err(format!("Non-finite bin sum at row {}", i + 1));
        }
        self.value = sum;
        Ok(v < 0.)
    }
}

fn grid<T>(
    data: &[T],
    width: usize,
    matrix: bool,
    convert: impl Fn(&T) -> Value,
) -> Value {
    let row = |values: &[T]| List(values.iter().map(&convert).collect());
    if matrix {
        List(data.chunks(width).map(row).collect())
    } else {
        row(data)
    }
}

impl Samples<'_> {
    fn len(self) -> usize {
        match self {
            Self::Array(a) => a.len(),
            Self::Column(c) => c.len(),
        }
    }

    fn bin(self, edges: &[Value], i: usize) -> Result<usize, String> {
        let v = match self {
            Self::Array(a) => {
                number(&a[i], i)?;
                &a[i]
            }
            Self::Column(c) => &Float(c[i]),
        };
        if v.compare(&edges[0]) == Some(Ordering::Less)
            || v.compare(&edges[edges.len() - 1]) == Some(Ordering::Greater)
        {
            return Err(format!("Sample outside bin edges at row {}", i + 1));
        }
        Ok(edges[1..edges.len() - 1]
            .partition_point(|e| e.compare(v) != Some(Ordering::Greater)))
    }
}

impl Statistics {
    pub fn new(inputs: &crate::Vars) -> Self {
        // Columns share the original allocation. Only their names enter expressions.
        let tables = inputs
            .iter()
            .filter(|(_, value)| matches!(value, crate::Var::Columns(..)))
            .map(|(name, table)| (name.clone(), table.clone()))
            .collect();
        Self {
            tables,
            ..Self::default()
        }
    }

    pub fn bins(
        &self,
        args: &[Value],
        weights: Option<&Value>,
    ) -> Result<Value, String> {
        let (table, pairs) = if args.len() % 2 == 1 {
            let Value::Text(name) = &args[0] else {
                return Err(
                    "Expected a numeric table name before the column and bin edges"
                        .into(),
                );
            };
            let Some(crate::Var::Columns(id, table)) = self.tables.get(name.as_ref())
            else {
                return Err(format!(
                    "Unknown numeric table `{name}`. Register it with --columns."
                ));
            };
            if id != name.as_ref() {
                return Err("Numeric table name must match its input key".into());
            }
            (Some(table), &args[1..])
        } else {
            (None, args)
        };
        let samples = |v| {
            let Some(table) = table else {
                return array(v).map(Samples::Array);
            };
            let Value::Text(column) = v else {
                return Err("Expected a numeric column name".into());
            };
            let values = table
                .0
                .get(column.as_ref())
                .ok_or_else(|| format!("Missing numeric column `{column}`"))?;
            if values.len() > 1_000_000 {
                return Err("Numeric binning tables cannot exceed 1000000 rows".into());
            }
            Ok(Samples::Column(values))
        };
        let xs = samples(&pairs[0])?;
        let weights = weights.map(samples).transpose()?;
        let xe = array(&pairs[1])?;
        let second = match &pairs[2..] {
            [] => None,
            [y, edges] => Some((samples(y)?, array(edges)?)),
            _ => return Err("Expected one or two pairs of samples and bin edges".into()),
        };
        let w = xe.len().saturating_sub(1);
        let h = second.map_or(1, |(_, e)| e.len().saturating_sub(1));
        if w == 0 || h == 0 {
            return Err("Expected at least two bin edges per dimension".into());
        }
        let extra = usize::from(weights.is_some());
        charge(
            &self.cells,
            w.saturating_mul(h).saturating_mul(1 + extra),
            100_000,
        )?;
        charge(
            &self.work,
            xs.len()
                .saturating_mul(1 + usize::from(second.is_some()) + extra),
            10_000_000,
        )?;
        check_edges(xe)?;
        if weights.is_some_and(|ws| xs.len() != ws.len())
            || second.is_some_and(|(ys, _)| xs.len() != ys.len())
        {
            return Err("Bin sample columns must have equal lengths".into());
        }
        if let Some((_, ye)) = second {
            check_edges(ye)?;
        }
        let mut counts = vec![0i64; w * h];
        let mut sums = weights.map(|ws| (ws, vec![Sum::default(); w * h]));
        let mut negative = None;
        for i in 0..xs.len() {
            let mut k = xs.bin(xe, i)?;
            if let Some((ys, ye)) = second {
                k += w * ys.bin(ye, i)?;
            }
            counts[k] += 1;
            if let Some((ws, values)) = &mut sums
                && values[k].add(*ws, i)?
            {
                negative.get_or_insert(i + 1);
            }
        }
        let count = grid(&counts, w, second.is_some(), |&c| Int(c));
        let Some((_, values)) = sums else {
            return Ok(count);
        };
        let sum = grid(&values, w, second.is_some(), |s| {
            Float(s.value + s.correction)
        });
        Ok(List(
            [
                entry("count", count),
                entry("sum", sum),
                entry("x_edges", pairs[1].clone()),
                entry("y_edges", pairs.get(3).cloned().unwrap_or(Value::Null)),
                entry(
                    "negative_row",
                    negative.map_or(Value::Null, |i| Int(i as i64)),
                ),
            ]
            .into(),
        ))
    }

    pub fn kde(&self, args: &[Value]) -> Result<Value, String> {
        let xs = array(&args[0])?;
        let grid = array(&args[1])?;
        let h = bandwidth(&args[2])?;
        if xs.is_empty() {
            return Err("A density requires at least one sample".into());
        }
        let second = match &args[3..] {
            [] => None,
            [y, positions, width] => {
                let ys = array(y)?;
                if ys.len() != xs.len() {
                    return Err("Density sample columns must have equal lengths".into());
                }
                Some((ys, array(positions)?, bandwidth(width)?))
            }
            _ => {
                return Err(
                    "Expected one or two sets of samples, positions and bandwidth"
                        .into(),
                );
            }
        };
        let height = second.map_or(1, |(_, g, _)| g.len());
        if grid.is_empty() || height == 0 {
            return Err("Expected at least one density position per dimension".into());
        }
        let cells = grid.len().saturating_mul(height);
        charge(&self.work, xs.len().saturating_mul(cells), 10_000_000)?;
        charge(&self.cells, cells, 100_000)?;
        check_edges(grid)?;
        check_samples(xs)?;
        if let Some((ys, gy, hy)) = second {
            check_edges(gy)?;
            check_samples(ys)?;
            // Combine the normalizer with both exponents before taking exp.
            // Opposite bandwidth scales can otherwise underflow an intermediate.
            let log_scale =
                -h.ln() - hy.ln() - std::f64::consts::TAU.ln() - (xs.len() as f64).ln();
            // Keep one row of vertical exponents.
            let mut rows = Vec::with_capacity(height);
            let mut weights = Vec::with_capacity(xs.len());
            for y in gy {
                weights.clear();
                weights.extend(ys.iter().map(|v| log_kernel(y, v, hy)));
                let mut row = Vec::with_capacity(grid.len());
                for t in grid {
                    let terms = xs
                        .iter()
                        .zip(&weights)
                        .map(|(x, &w)| log_scale + w + log_kernel(t, x, h));
                    row.push(density(terms, 0., |sum| sum)?);
                }
                rows.push(List(row.into()));
            }
            return Ok(List(rows.into()));
        }
        let n = xs.len() as f64;
        let normal = std::f64::consts::TAU.sqrt();
        let log_scale = -h.ln() - normal.ln() - n.ln();
        let mut result = Vec::with_capacity(grid.len());
        for t in grid {
            let terms = xs.iter().map(|x| log_kernel(t, x, h));
            result.push(density(terms, log_scale, |sum| sum / n / normal / h)?);
        }
        Ok(List(result.into()))
    }
}

fn bandwidth(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .filter(|v| v.is_finite() && *v > 0.)
        .ok_or_else(|| "Expected a finite positive bandwidth".into())
}

fn check_samples(xs: &[Value]) -> Result<(), String> {
    for (i, x) in xs.iter().enumerate() {
        number(x, i)?;
    }
    Ok(())
}

fn log_kernel(t: &Value, x: &Value, h: f64) -> f64 {
    let delta = crate::chart::difference(t, x);
    let z = if delta.is_finite() {
        delta / h
    } else {
        t.as_f64().unwrap() / h - x.as_f64().unwrap() / h
    };
    -0.5 * z * z
}

// Accumulate tiny tails relative to the largest term so far. Once a term
// leaves ample room for division by n, resume ordinary summation at shift
// zero. This keeps the original rounding and visits each sample only once.
fn density(
    terms: impl Iterator<Item = f64>,
    log_scale: f64,
    normalize: impl FnOnce(f64) -> f64,
) -> Result<Value, String> {
    let mut shift = f64::NEG_INFINITY;
    let mut sum = 0.;
    for term in terms {
        if term == f64::NEG_INFINITY {
            continue;
        }
        if shift < 0. && term > shift {
            let next = if term > 0.5 * f64::MIN_POSITIVE.ln() {
                0.
            } else {
                term
            };
            sum *= (shift - next).exp();
            shift = next;
        }
        sum += (term - shift).exp();
    }
    let y = if shift == 0. {
        normalize(sum)
    } else {
        (sum.ln() + shift + log_scale).exp()
    };
    if y.is_finite() {
        Ok(Float(y))
    } else {
        Err("Non-finite density".into())
    }
}
