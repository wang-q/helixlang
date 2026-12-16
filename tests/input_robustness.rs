use std::panic::{AssertUnwindSafe, catch_unwind};

use helixlang::{Vars, compile_with};

const SEEDS: &[&str] = &[
    "rect (0,0) (80,40) fill=paper; line (0,0) (80,40) stroke=accent;",
    "group rotate=15 { point (0,0) name=a dot; edges (a.east) { (20,0); ++(10,0) angle=35; } }",
    "each $x in (10,20,30) { circle ($x,0) r=4; }",
    "paths fill=paper { rect (0,0) (40,20); circle (20,10) r=5; }",
];

const INSERTIONS: &[char] = &[
    ';', '{', '}', '(', ')', '[', ']', ',', '=', '+', '-', '|', '#', ':', '$', '"', ' ',
];

#[test]
fn bounded_source_mutations_return_results_without_panicking() {
    let mut checked = 0usize;

    for seed in SEEDS {
        let chars: Vec<char> = seed.chars().collect();
        let stride = (chars.len() / 24).max(1);

        for at in (0..=chars.len()).step_by(stride) {
            let truncated: String = chars[..at].iter().collect();
            check(&truncated);
            checked += 1;

            if at < chars.len() {
                let mut deleted = chars.clone();
                deleted.remove(at);
                check(&deleted.iter().collect::<String>());
                checked += 1;

                for replacement in INSERTIONS.iter().step_by(4) {
                    let mut changed = chars.clone();
                    changed[at] = *replacement;
                    check(&changed.iter().collect::<String>());
                    checked += 1;
                }
            }

            for insertion in INSERTIONS.iter().step_by(4) {
                let mut inserted = chars.clone();
                inserted.insert(at, *insertion);
                check(&inserted.iter().collect::<String>());
                checked += 1;
            }
        }
    }

    assert!(checked >= 500, "only {checked} mutation cases were checked");
}

fn check(source: &str) {
    let parse =
        catch_unwind(AssertUnwindSafe(|| helixlang::parse::parse_subset(source)));
    assert!(parse.is_ok(), "parser panicked for {source:?}");

    let compile = catch_unwind(AssertUnwindSafe(|| compile_with(source, &Vars::new())));
    assert!(compile.is_ok(), "compiler panicked for {source:?}");
}
