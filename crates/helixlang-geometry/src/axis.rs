//! Axis positions and tick spacing shared by chart and terminal output.

/// Fraction along a validated linear axis, before output-specific rounding.
pub fn fraction(v: f64, [lo, hi]: [f64; 2]) -> f64 {
    (v - lo) / (hi - lo)
}
#[test]
fn euro_thresholds() {
    for (raw, want) in [(0.14, 0.1), (1.5, 2.), (3., 5.), (7., 10.), (20., 20.)] {
        assert_eq!(nice(raw), want);
    }
}

// TikZ datavisualization's "euro about strategy".
pub fn nice(raw: f64) -> f64 {
    let power = 10f64.powf(raw.log10().floor());
    let m = raw / power;
    power
        * if m < 1.5 {
            1.
        } else if m < 3. {
            2.
        } else if m < 7. {
            5.
        } else {
            10.
        }
}
