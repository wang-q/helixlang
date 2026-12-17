//! Readers for table and tree data.

pub mod newick;
pub mod table;

/// Fraction along a validated linear axis, before output-specific rounding.
pub(crate) fn fraction(v: f64, [lo, hi]: [f64; 2]) -> f64 {
    (v - lo) / (hi - lo)
}
