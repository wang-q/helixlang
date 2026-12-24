//! Golden files: what the writer puts on disk, frozen.
//!
//! `svg::to_svg` is a pure function of the IR, so any change in its bytes is a
//! change in what a browser shows. Either the language grew, or the writer
//! drifted — both deserve a diff in the review rather than a quiet new output.
//!
//! Seven samples, seven jobs: `tree.hxs` is the layout (Newick → coordinates),
//! `primer.hxs` is the writer (every statement once, both `math` forms, a turned
//! `group`), `bars.hxs` is a data box — `grid`, bars on top of it, ticks
//! outside — and `callout.hxs` is the annotation: boxes sized with `size=`, a
//! frame fitted around them, leaders routed with `xy`, rounded with `corner=`,
//! labelled with `lerp`, no elbow of it written as a number. `coverage.hxs` is
//! the fifth and the first one with data: its points are `figures/coverage.tsv`,
//! read here the same way `hxs --data` reads them. `splicing.hxs` covers repeated
//! decorations on straight and curved paths. `cube.hxs` checks perspective,
//! face order and culling. Regenerate after a
//! *deliberate* change and read the diff:
//!
//! ```text
//! cargo run -p helixlang --bin hxs -- figures/tree.hxs \
//!     -o tests/golden/tree.svg
//! cargo run -p helixlang --bin hxs -- figures/coverage.hxs \
//!     --data figures/coverage.tsv -o tests/golden/coverage.svg
//! ```
//!
//! Line endings are not normalised here: `.gitattributes` pins `eol=lf`, so the
//! bytes on disk are the bytes this test compares.

use std::path::{Path, PathBuf};

use helixlang::{Vars, compile_with, svg};

fn check(name: &str, source: &str, golden: &str) {
    check_with(name, source, &Vars::new(), golden);
}

fn check_with(name: &str, source: &str, vars: &Vars, golden: &str) {
    let figure = match compile_with(source, vars) {
        Ok(figure) => figure,
        Err(diags) => {
            let message = diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            panic!("{name}.hxs 编不过：\n{message}");
        }
    };
    let got = svg::to_svg(&figure);
    assert!(
        got == golden,
        "{name}.svg 变了（{}）：\n{}\n\n确认是有意的改动之后，用 hxs 重出这一份基准。",
        name,
        first_difference(&got, golden)
    );
}

/// The first line that differs, with a little context, clipped so that one
/// formula's path data does not fill the terminal.
fn first_difference(got: &str, want: &str) -> String {
    let got_lines: Vec<&str> = got.lines().collect();
    let want_lines: Vec<&str> = want.lines().collect();
    for index in 0..got_lines.len().max(want_lines.len()) {
        let (a, b) = (got_lines.get(index), want_lines.get(index));
        if a == b {
            continue;
        }
        let clip = |line: Option<&&str>| match line {
            Some(line) => line.chars().take(120).collect::<String>(),
            None => "<没有这一行>".to_string(),
        };
        return format!(
            "第 {} 行\n  现在：{}\n  基准：{}",
            index + 1,
            clip(a),
            clip(b)
        );
    }
    "内容相同，只有结尾不同".to_string()
}

#[test]
fn tree_matches_its_golden() {
    check(
        "tree",
        include_str!("../figures/tree.hxs"),
        include_str!("golden/tree.svg"),
    );
}

#[test]
fn primer_matches_its_golden() {
    check(
        "primer",
        include_str!("../figures/primer.hxs"),
        include_str!("golden/primer.svg"),
    );
}

#[test]
fn bars_matches_its_golden() {
    check(
        "bars",
        include_str!("../figures/bars.hxs"),
        include_str!("golden/bars.svg"),
    );
}

#[test]
fn callout_matches_its_golden() {
    check(
        "callout",
        include_str!("../figures/callout.hxs"),
        include_str!("golden/callout.svg"),
    );
}

/// The first sample with a table behind it: read the `.tsv` the same way
/// `hxs --data` does, then compile. A figure whose data is a file the test
/// cannot find is a figure whose baseline can never be regenerated.
#[test]
fn coverage_matches_its_golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("figures").join("coverage.tsv"))
        .expect("读不了 figures/coverage.tsv");
    let table = helixlang::table::read(&text).expect("coverage.tsv 应该读得出来");
    let mut vars = Vars::new();
    vars.insert("coverage".to_string(), table.rows);
    check_with(
        "coverage",
        include_str!("../figures/coverage.hxs"),
        &vars,
        include_str!("golden/coverage.svg"),
    );
}

/// A sample without a golden is a sample nobody compares, and a golden without
/// a sample is a file that can never be regenerated. Keep the two sets equal.
#[test]
fn every_figure_has_a_golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let figures = stems(&root.join("figures"), "hxs");
    let goldens = stems(&root.join("tests").join("golden"), "svg");
    assert_eq!(
        figures, goldens,
        "figures/ 与 tests/golden/ 要一一对应：新样例先用 hxs 出一份 .svg 基准"
    );
}

/// A table next to a figure is not a figure; the set above must not see it.
#[test]
fn a_table_is_not_a_sample() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let figures = stems(&root.join("figures"), "hxs");
    assert!(figures.contains(&PathBuf::from("coverage")));
    assert!(!figures.contains(&PathBuf::from("coverage.tsv")));
}

fn stems(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("读不了 {}：{e}", dir.display()))
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != extension {
                return None;
            }
            Some(PathBuf::from(path.file_stem()?))
        })
        .collect();
    names.sort();
    names
}

#[test]
fn splicing() {
    check(
        "splicing",
        include_str!("../figures/splicing.hxs"),
        include_str!("golden/splicing.svg"),
    );
}

#[test]
fn cube() {
    check(
        "cube",
        include_str!("../figures/cube.hxs"),
        include_str!("golden/cube.svg"),
    );
}
