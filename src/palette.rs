//! The names a figure may use for colours.
//!
//! These are HelixLang's own defaults, so a figure written against them renders
//! the same with `hxs` alone. A consumer that draws the IR sees resolved sRGB
//! values; it can map them onto its own theme without consulting this table.

use crate::ir::Rgba;

/// Looks a palette name up.
pub fn get(name: &str) -> Option<Rgba> {
    let c = match name {
        "bg" => Rgba::rgb(0.016, 0.024, 0.039),
        "accent" => Rgba::rgb(0.45, 0.85, 1.0),
        "warm" => Rgba::rgb(1.0, 0.72, 0.38),
        "text" => text(),
        "text_secondary" => Rgba::rgb(0.72, 0.77, 0.86),
        "text_dim" => Rgba::rgb(0.50, 0.55, 0.65),
        "paper" => Rgba::with_alpha(0.93, 0.95, 0.97, 0.95),
        "match" => Rgba::rgb(0.42, 0.95, 0.68),
        "miss" => Rgba::rgb(1.0, 0.55, 0.45),
        "gap" => Rgba::rgb(0.52, 0.58, 0.70),
        "neutral" => Rgba::rgb(0.075, 0.095, 0.130),
        // 一格还空着：常数，不是判据（`table` 与网格的底）。
        "unfilled" => Rgba::rgb(0.045, 0.055, 0.072),
        "positive" => Rgba::rgb(0.10, 0.50, 0.58),
        "negative" => Rgba::rgb(0.52, 0.20, 0.25),
        "cold" => Rgba::rgb(0.09, 0.13, 0.20),
        "hot" => Rgba::rgb(0.95, 0.58, 0.30),
        "track" => Rgba::with_alpha(0.45, 0.85, 1.0, 0.16),
        "border" => Rgba::with_alpha(0.7, 0.85, 1.0, 0.16),
        // 四个碱基的色相，次序是 U、C、A、G：一格是哪个碱基，说的就是这一支色。
        "base_u" => Rgba::rgb(0.62, 0.45, 0.92),
        "base_c" => Rgba::rgb(0.35, 0.62, 0.95),
        "base_a" => Rgba::rgb(0.95, 0.60, 0.30),
        "base_g" => Rgba::rgb(0.35, 0.80, 0.52),
        // 一组分类的色相，按名字里的类别分：一格属于哪一类，说的就是这一支色。
        "group_nonpolar" => Rgba::rgb(0.90, 0.74, 0.36),
        "group_polar" => Rgba::rgb(0.38, 0.76, 0.80),
        "group_acidic" => Rgba::rgb(0.92, 0.48, 0.42),
        "group_basic" => Rgba::rgb(0.56, 0.56, 0.96),
        // 一个色相往"亮一点"那边走时混进去的近白。不是纯白：一族三档明度混的就是它。
        "lift" => Rgba::rgb(0.98, 0.99, 1.0),
        "none" => return None,
        _ => return None,
    };
    Some(c)
}

/// The body ink, for the places that need a colour rather than a name.
///
/// `color=` defaults to it on `text` / `math`, and so does the ink a statement
/// gets when it writes none of its own (`docs/HELIXLANG.md` §2.3, 默认墨). One
/// definition, so a change of theme moves both.
pub fn text() -> Rgba {
    Rgba::rgb(0.95, 0.97, 1.0)
}

/// Every name `get` accepts, in the order `docs/HELIXLANG.md` lists them.
pub const NAMES: [&str; 28] = [
    "bg",
    "accent",
    "warm",
    "text",
    "text_secondary",
    "text_dim",
    "paper",
    "match",
    "miss",
    "gap",
    "neutral",
    "unfilled",
    "positive",
    "negative",
    "cold",
    "hot",
    "track",
    "border",
    "base_u",
    "base_c",
    "base_a",
    "base_g",
    "group_nonpolar",
    "group_polar",
    "group_acidic",
    "group_basic",
    "lift",
    "none",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// `NAMES` is what the compiler's "did you mean" hints and the docs page
    /// list, so it has to be the whole accepted set: a name in `get` but not
    /// here is a colour nobody can discover, and a name here that `get` drops
    /// is dead documentation.
    ///
    /// The colour *values* are this crate's defaults; this only checks that the
    /// list and the lookup agree.
    #[test]
    fn every_listed_name_resolves_and_none_of_them_repeat() {
        let mut seen = std::collections::HashSet::new();
        for name in NAMES {
            assert!(seen.insert(name), "`{name}` appears twice in NAMES");
            if name == "none" {
                assert!(
                    get(name).is_none(),
                    "`none` means \"draw nothing\" and must not have a color"
                );
            } else {
                assert!(
                    get(name).is_some(),
                    "`{name}` is listed in NAMES but `get` does not resolve it"
                );
            }
        }
    }
}
