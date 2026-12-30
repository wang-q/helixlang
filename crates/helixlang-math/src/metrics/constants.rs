/// TeX math constants used by the layout engine, all in em units.
///
/// Values from Computer Modern / Latin Modern via KaTeX's `fontMetrics.ts`.
/// KaTeX provides three sets of values indexed by size:
///   [0] = textstyle (size >= 5, i.e. >= 9pt)
///   [1] = scriptstyle (size 3-4, i.e. 7-8pt)
///   [2] = scriptscriptstyle (size 1-2, i.e. 5-6pt)
#[derive(Debug, Clone, Copy)]
pub struct MathConstants {
    pub x_height: f64,
    pub quad: f64,
    pub num1: f64,
    pub num2: f64,
    pub num3: f64,
    pub denom1: f64,
    pub denom2: f64,
    pub sup1: f64,
    pub sup2: f64,
    pub sup3: f64,
    pub sub1: f64,
    pub sub2: f64,
    pub sup_drop: f64,
    pub sub_drop: f64,
    pub delim1: f64,
    pub delim2: f64,
    pub axis_height: f64,
    pub default_rule_thickness: f64,
    pub big_op_spacing1: f64,
    pub big_op_spacing2: f64,
    pub big_op_spacing3: f64,
    pub big_op_spacing4: f64,
    pub big_op_spacing5: f64,
    pub pt_per_em: f64,
    pub double_rule_sep: f64,
}

impl MathConstants {
    /// mu is 1/18 of a quad (em).
    pub fn css_em_per_mu(&self) -> f64 {
        self.quad / 18.0
    }
}

/// Three sets of TeX math constants, indexed by size (0=text, 1=script, 2=scriptscript).
/// Exact values from KaTeX's `fontMetrics.ts` sigmasAndXis table.
pub static MATH_CONSTANTS_BY_SIZE: [MathConstants; 3] = [
    // [0] textstyle (size index >= 5, >= 9pt) — from cmsy10
    MathConstants {
        x_height: 0.431,
        quad: 1.0,
        num1: 0.677,
        num2: 0.394,
        num3: 0.444,
        denom1: 0.686,
        denom2: 0.345,
        sup1: 0.413,
        sup2: 0.363,
        sup3: 0.289,
        sub1: 0.150,
        sub2: 0.247,
        sup_drop: 0.386,
        sub_drop: 0.050,
        delim1: 2.390,
        delim2: 1.010,
        axis_height: 0.250,
        default_rule_thickness: 0.04,
        big_op_spacing1: 0.111,
        big_op_spacing2: 0.166,
        big_op_spacing3: 0.2,
        big_op_spacing4: 0.6,
        big_op_spacing5: 0.1,
        pt_per_em: 10.0,
        double_rule_sep: 0.2,
    },
    // [1] scriptstyle (size index 3-4, 7-8pt) — from cmsy7
    MathConstants {
        x_height: 0.431,
        quad: 1.171,
        num1: 0.732,
        num2: 0.384,
        num3: 0.471,
        denom1: 0.752,
        denom2: 0.344,
        sup1: 0.503,
        sup2: 0.431,
        sup3: 0.286,
        sub1: 0.143,
        sub2: 0.286,
        sup_drop: 0.353,
        sub_drop: 0.071,
        delim1: 1.700,
        delim2: 1.157,
        axis_height: 0.250,
        default_rule_thickness: 0.049,
        big_op_spacing1: 0.111,
        big_op_spacing2: 0.166,
        big_op_spacing3: 0.2,
        big_op_spacing4: 0.611,
        big_op_spacing5: 0.143,
        pt_per_em: 10.0,
        double_rule_sep: 0.2,
    },
    // [2] scriptscriptstyle (size index 1-2, 5-6pt) — from cmsy5
    MathConstants {
        x_height: 0.431,
        quad: 1.472,
        num1: 0.925,
        num2: 0.387,
        num3: 0.504,
        denom1: 1.025,
        denom2: 0.532,
        sup1: 0.504,
        sup2: 0.404,
        sup3: 0.294,
        sub1: 0.200,
        sub2: 0.400,
        sup_drop: 0.494,
        sub_drop: 0.100,
        delim1: 1.980,
        delim2: 1.420,
        axis_height: 0.250,
        default_rule_thickness: 0.049,
        big_op_spacing1: 0.111,
        big_op_spacing2: 0.166,
        big_op_spacing3: 0.2,
        big_op_spacing4: 0.611,
        big_op_spacing5: 0.143,
        pt_per_em: 10.0,
        double_rule_sep: 0.2,
    },
];

/// Get math constants for a given size index (0=text, 1=script, 2=scriptscript).
pub fn get_global_metrics(size_index: usize) -> &'static MathConstants {
    &MATH_CONSTANTS_BY_SIZE[size_index.min(2)]
}
