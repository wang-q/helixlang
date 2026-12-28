//! Inspect the observations, connections and labels before SVG serialization.
use helixlang::{Figure, Item, P, Vars, compile, compile_with, table};
use std::{fs, path::Path};

mod color;
mod interpolation;
mod missing;
mod order;
mod statistics;
mod width;

fn read(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/charts")
        .join(file);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn example(slug: &str) -> String {
    read("line.md")
        .split_once(&format!("<!-- fig {slug} -->"))
        .unwrap_or_else(|| panic!("missing {slug}"))
        .0
        .rsplit_once("```hxs\n")
        .unwrap()
        .1
        .trim_end()
        .strip_suffix("\n```")
        .unwrap()
        .to_owned()
}

fn tsv(name: &str) -> String {
    read(&format!("line/{name}.tsv"))
}

fn data(name: &str, rows: &str) -> Vars {
    Vars::from([(name.into(), table::read(rows).unwrap().rows)])
}

fn plot(slug: &str, name: &str) -> Figure {
    compile_with(&example(slug), &data(name, &tsv(name)))
        .unwrap_or_else(|e| panic!("{slug}: {e:?}"))
}

fn lines(fig: &Figure, min: usize) -> Vec<&[P]> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                pts, closed: false, ..
            } if pts.len() >= min => Some(pts.as_slice()),
            _ => None,
        })
        .collect()
}

fn labels(fig: &Figure) -> impl Iterator<Item = (&str, P)> {
    fig.items.iter().filter_map(|item| match item {
        Item::Text { text, pos, .. } => Some((text.as_str(), *pos)),
        _ => None,
    })
}

fn point(p: P, x: f32, y: f32) {
    assert!(
        (p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001,
        "{p:?} != ({x}, {y})"
    );
}

#[cfg(feature = "png")]
#[test]
fn clipped_overlays_keep_one_set_of_terminal_labels() {
    use helixlang::terminal::{Options, render};
    let grid = Options {
        cols: 240,
        rows: 150,
        ..Default::default()
    };
    for (slug, table, label) in [
        ("missing-year", None, "9500"),
        ("median", Some("daily"), "Median"),
        (
            "envelope",
            Some("bounds"),
            "Minutes since first observation",
        ),
    ] {
        let fig = match table {
            Some(name) => plot(slug, name),
            None => compile(&example(slug)).unwrap(),
        };
        let preview = render(&fig, &grid).unwrap_or_else(|e| panic!("{slug}: {e}"));
        assert_eq!(preview.matches(label).count(), 1, "{slug}");
        let full = preview.matches('⣿').count();
        assert!(
            full < usize::from(grid.cols) * usize::from(grid.rows) / 2,
            "{slug}"
        );
    }
}
