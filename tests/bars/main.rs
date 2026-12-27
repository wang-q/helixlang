//! Check data positions independently of the SVG snapshots in the manual.
use helixlang::{Figure, Item, P, Vars, compile, compile_with, table};
use std::{fs, path::Path};

mod horizontal;
mod intervals;
mod scales;
mod style;
mod vertical;
mod widths;

fn doc(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join(path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn example(page: &str, slug: &str) -> String {
    let text = doc(&format!("{page}.md"));
    let (before, _) = text
        .split_once(&format!("<!-- fig {slug} -->"))
        .unwrap_or_else(|| panic!("{page}: missing {slug}"));
    before
        .rsplit_once("```hxs\n")
        .unwrap()
        .1
        .trim_end()
        .strip_suffix("\n```")
        .unwrap()
        .to_owned()
}

fn data(name: &str, tsv: &str) -> Vars {
    Vars::from([(name.into(), table::read(tsv).unwrap().rows)])
}

fn topic(name: &str, slug: &str) -> Figure {
    let source = example(&format!("topics/{name}"), slug);
    let vars = data(name, &doc(&format!("topics/{name}.tsv")));
    compile_with(&source, &vars).unwrap_or_else(|e| panic!("{slug}: {e:?}"))
}

// Legend swatches are also closed paths, but start outside the plot.
fn bars(fig: &Figure, width: f32) -> Vec<(P, P)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                pts, closed: true, ..
            } if pts[0].x <= width => Some((pts[0], pts[2])),
            _ => None,
        })
        .collect()
}

fn texts(fig: &Figure) -> Vec<&str> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn text_positions(fig: &Figure, label: &str) -> impl Iterator<Item = P> {
    fig.items.iter().filter_map(move |item| match item {
        Item::Text { pos, text, .. } if text == label => Some(*pos),
        _ => None,
    })
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

fn corners((a, b): (P, P), x0: f32, y0: f32, x1: f32, y1: f32) {
    close(a.x, x0);
    close(a.y, y0);
    close(b.x, x1);
    close(b.y, y1);
}

fn population(by_total: bool) -> Vec<(String, Vec<u32>)> {
    let mut states = Vec::<(String, Vec<u32>)>::new();
    for row in doc("topics/population.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let state = fields[0];
        let n = fields[2].parse::<u32>().unwrap();
        if let Some((_, ages)) = states.iter_mut().find(|(s, _)| s == state) {
            ages.push(n);
        } else {
            states.push((state.to_owned(), vec![n]));
        }
    }
    assert_eq!(states.len(), 52);
    assert!(states.iter().all(|(_, ages)| ages.len() == 9));
    states.sort_by_key(|(_, ages)| {
        std::cmp::Reverse(if by_total {
            ages.iter().sum()
        } else {
            *ages.iter().max().unwrap()
        })
    });
    states
}

// Hand-placed rectangles start with a single full-page background.
fn rects(fig: &Figure) -> Vec<(P, P)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, max, .. } => Some((*min, *max)),
            _ => None,
        })
        .skip(1)
        .collect()
}

fn redraw(name: &str, slug: &str, tsv: &str) -> Figure {
    compile_with(&example(&format!("topics/{name}"), slug), &data(name, tsv))
        .unwrap_or_else(|ds| panic!("{slug}: {ds:?}"))
}

fn reject(name: &str, slug: &str, tsv: &str, part: &str) {
    let ds = compile_with(&example(&format!("topics/{name}"), slug), &data(name, tsv))
        .unwrap_err();
    assert!(
        ds.iter().any(|d| d.msg.contains(part)),
        "{slug}: {part} missing from {ds:?}"
    );
}
