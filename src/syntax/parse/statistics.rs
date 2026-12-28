//! Numeric reductions that would otherwise visit every pair in a callback.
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

fn increasing(a: &[Value], min: usize) -> Result<Vec<f64>, String> {
    if a.len() < min {
        return Err(format!("Expected at least {min} ordered positions"));
    }
    let mut result = Vec::with_capacity(a.len());
    for (i, item) in a.iter().enumerate() {
        let x = number(item, i)?;
        if result.last().is_some_and(|&prev| x <= prev) {
            return Err(format!("Positions must increase at row {}", i + 1));
        }
        result.push(x);
    }
    Ok(result)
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

    pub fn counts(&self, args: &[Value]) -> Result<Value, String> {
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
        charge(&self.cells, w.saturating_mul(h), 100_000)?;
        charge(
            &self.work,
            xs.len()
                .saturating_mul(if second.is_some() { 2 } else { 1 }),
            10_000_000,
        )?;
        check_edges(xe)?;
        let mut counts = vec![0i64; w * h];
        if let Some((ys, ye)) = second {
            if xs.len() != ys.len() {
                return Err("Bin sample columns must have equal lengths".into());
            }
            check_edges(ye)?;
            for i in 0..xs.len() {
                counts[xs.bin(xe, i)? + w * ys.bin(ye, i)?] += 1;
            }
        } else {
            for i in 0..xs.len() {
                counts[xs.bin(xe, i)?] += 1;
            }
        }
        let row = |a: &[i64]| List(a.iter().copied().map(Int).collect());
        if second.is_some() {
            Ok(List(counts.chunks(w).map(row).collect()))
        } else {
            Ok(row(&counts))
        }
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
        let grid = increasing(grid, 1)?;
        let xs = samples(xs)?;
        if let Some((ys, gy, hy)) = second {
            let gy = increasing(gy, 1)?;
            let ys = samples(ys)?;
            // Combine the normalizer with both exponents before taking exp.
            // Opposite bandwidth scales can otherwise underflow an intermediate.
            let log_scale =
                -h.ln() - hy.ln() - std::f64::consts::TAU.ln() - (xs.len() as f64).ln();
            // Keep one row of vertical exponents.
            let mut rows = Vec::with_capacity(height);
            let mut weights = Vec::with_capacity(xs.len());
            for y in gy {
                weights.clear();
                weights.extend(ys.iter().map(|&v| log_kernel(y, v, hy)));
                let mut row = Vec::with_capacity(grid.len());
                for &t in &grid {
                    let density = xs
                        .iter()
                        .zip(&weights)
                        .map(|(&x, &w)| (log_scale + w + log_kernel(t, x, h)).exp())
                        .sum();
                    row.push(checked_density(density)?);
                }
                rows.push(List(row.into()));
            }
            return Ok(List(rows.into()));
        }
        let mut result = Vec::with_capacity(grid.len());
        for t in grid {
            let sum: f64 = xs.iter().map(|&x| log_kernel(t, x, h).exp()).sum();
            result.push(checked_density(
                sum / (xs.len() as f64) / std::f64::consts::TAU.sqrt() / h,
            )?);
        }
        Ok(List(result.into()))
    }
}

fn bandwidth(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .filter(|v| v.is_finite() && *v > 0.)
        .ok_or_else(|| "Expected a finite positive bandwidth".into())
}

fn samples(xs: &[Value]) -> Result<Vec<f64>, String> {
    xs.iter().enumerate().map(|(i, x)| number(x, i)).collect()
}

fn log_kernel(t: f64, x: f64, h: f64) -> f64 {
    let delta = t - x;
    let z = if delta.is_finite() {
        delta / h
    } else {
        t / h - x / h
    };
    -0.5 * z * z
}

fn checked_density(y: f64) -> Result<Value, String> {
    if y.is_finite() {
        Ok(Float(y))
    } else {
        Err("Non-finite density".into())
    }
}
