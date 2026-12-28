//! Check the two edges of each filled run before serialization.
use helixlang::{
    Figure, Item, P, Paint, Seg, Style, Var, Vars, compile, compile_with, svg, table,
};

mod examples;
mod geometry;
mod inputs;
mod ordering;

fn polygons(fig: &Figure) -> Vec<(&[P], &Style)> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Line {
                pts,
                closed: true,
                style,
            } if style.fill.is_some() => Some((pts.as_slice(), style)),
            _ => None,
        })
        .collect()
}

fn point(p: P, x: f32, y: f32) {
    assert!(
        (p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001,
        "{p:?} != ({x},{y})"
    );
}

fn reject(src: &str, part: &str) {
    let ds = compile(src).expect_err(src);
    assert!(ds.iter().any(|d| d.msg.contains(part)), "{src}: {ds:?}");
}

fn topic(slug: &str) -> (String, Option<String>) {
    let page = include_str!("../../docs/charts/area.md");
    let (head, _) = page
        .split_once(&format!("<!-- fig {slug} -->"))
        .unwrap_or_else(|| panic!("missing {slug}"));
    let (before, program) = head.rsplit_once("```hxs\n").unwrap();
    let src = program.trim_end().strip_suffix("\n```").unwrap().to_owned();
    let table = before
        .lines()
        .last()
        .and_then(|line| line.strip_prefix("<!-- data ")?.strip_suffix(" -->"))
        .map(str::to_owned);
    (src, table)
}

fn records(name: &str, rows: &str) -> Vars {
    Vars::from([(name.into(), table::read(rows).unwrap().rows)])
}

fn draw(slug: &str) -> Figure {
    let (src, input) = topic(slug);
    let mut vars = Vars::new();
    if let Some(input) = input {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/charts");
        let (dir, name) = input.split_once('/').unwrap_or(("area", &input));
        let rows =
            std::fs::read_to_string(path.join(dir).join(format!("{name}.tsv"))).unwrap();
        vars = records(name, &rows);
    }
    compile_with(&src, &vars).unwrap_or_else(|d| panic!("{slug}: {d:?}"))
}
