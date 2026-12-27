//! Numeric reductions that would otherwise visit every pair in a callback.
use crate::expr::Value::{self, Float, Int, List};
use std::cell::Cell;

#[derive(Default)]
pub(super) struct Statistics {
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

fn bin(v: &Value, edges: &[f64], i: usize) -> Result<usize, String> {
    let x = number(v, i)?;
    if x < edges[0] || x > edges[edges.len() - 1] {
        return Err(format!("Sample outside bin edges at row {}", i + 1));
    }
    Ok(edges[1..edges.len() - 1].partition_point(|&e| e <= x))
}

impl Statistics {
    pub fn counts(&self, args: &[Value]) -> Result<Value, String> {
        let xs = array(&args[0])?;
        let xe = array(&args[1])?;
        let second = match &args[2..] {
            [] => None,
            [y, edges] => Some((array(y)?, array(edges)?)),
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
        let xe = increasing(xe, 2)?;
        let mut counts = vec![0i64; w * h];
        if let Some((ys, ye)) = second {
            if xs.len() != ys.len() {
                return Err("Bin sample columns must have equal lengths".into());
            }
            let ye = increasing(ye, 2)?;
            for (i, (x, y)) in xs.iter().zip(ys).enumerate() {
                counts[bin(x, &xe, i)? + w * bin(y, &ye, i)?] += 1;
            }
        } else {
            for (i, x) in xs.iter().enumerate() {
                counts[bin(x, &xe, i)?] += 1;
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
        let h = args[2]
            .as_f64()
            .filter(|v| v.is_finite() && *v > 0.)
            .ok_or("Expected a finite positive bandwidth")?;
        if xs.is_empty() {
            return Err("A density requires at least one sample".into());
        }
        charge(&self.work, xs.len().saturating_mul(grid.len()), 10_000_000)?;
        charge(&self.cells, grid.len(), 100_000)?;
        let grid = increasing(grid, 1)?;
        let xs = xs
            .iter()
            .enumerate()
            .map(|(i, x)| number(x, i))
            .collect::<Result<Vec<_>, _>>()?;
        let mut result = Vec::with_capacity(grid.len());
        for t in grid {
            let sum = xs
                .iter()
                .map(|&x| {
                    let delta = t - x;
                    let z = if delta.is_finite() {
                        delta / h
                    } else {
                        t / h - x / h
                    };
                    (-0.5 * z * z).exp()
                })
                .sum::<f64>();
            let y = sum / (xs.len() as f64) / std::f64::consts::TAU.sqrt() / h;
            if !y.is_finite() {
                return Err("Non-finite density".into());
            }
            result.push(Float(y));
        }
        Ok(List(result.into()))
    }
}
