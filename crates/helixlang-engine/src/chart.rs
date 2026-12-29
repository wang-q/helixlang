//! Numeric chart axes.

pub(crate) use helixlang_figure::axis::{fraction, nice};

/// Subtract validated numbers without merging adjacent integers above 2^53.
pub(crate) fn difference(v: &crate::expr::Value, origin: &crate::expr::Value) -> f64 {
    use crate::expr::Value::{Float, Int};
    let mixed = |i: i64, f: f64| {
        let rounded = i as f64;
        (rounded - f) + (i128::from(i) - rounded as i128) as f64
    };
    match (v, origin) {
        (Int(x), Int(y)) => (i128::from(*x) - i128::from(*y)) as f64,
        (Float(x), Float(y)) => x - y,
        (Int(x), Float(y)) => mixed(*x, *y),
        (Float(x), Int(y)) => -mixed(*y, *x),
        _ => unreachable!("validated chart values"),
    }
}
