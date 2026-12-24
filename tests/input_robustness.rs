use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{fs, path::Path};

use helixlang::{Var, Vars, compile_with, record, table};

const SEEDS: &[&str] = &[
    "map([1,2], x => [@x, @x**2]) as @pts; line @pts;",
    "each [[1,'a'], [2,'文']] as [@x,@s] { text [@x,0] @s; }",
    "1 as @x; circle [{2 as @n; @n+@x},0] r=len(q(a,b));",
    "rect [0,0] [80,40] fill=paper; line [0,0] [80,40] stroke=accent;",
    "group rotate=15 { circle [0,0] r=3 name=a; edges anchor('a','east') { [20,0]; advance([10,0]) angle=35; } }",
    "each [10,20,30] as @x { circle [@x,0] r=4; }",
    "paths fill=paper { rect [0,0] [40,20]; circle [20,10] r=5; }",
    "point [1+2,0] name=p; text [0,10] \"label\" size=12;",
    "math [0,0] \"x^2\" size=12; row [0,20] { \"a\"; math \"b\"; }",
    "circle [0,0] r=3 label=['north','caption']; grid [0,0] [20,20] step=10;",
    "line [0,0] hv advance([5,6]) relative(polar(90,3)) name=p; text on_path('p',0.3) 'A';",
    "rect [0,0] size=[8,4] fill=[alpha('warm',0.4),'accent'] pin={position=30 text='x'};",
    "point [5,6] name=a; line [0,0] lerp('a',xy('a',[1,2]),0.5);",
];

const INSERTIONS: &[char] = &[
    ';', '{', '}', '(', ')', '[', ']', ',', '=', '+', '-', '|', '#', ':', '$', '"', ' ',
];

#[test]
fn bounded_source_mutations_return_results_without_panicking() {
    let mut checked = 0usize;

    for seed in SEEDS {
        compile_with(seed, &Vars::new()).expect(seed);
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

    assert_eq!(checked, 4668, "the systematic mutation corpus changed");
}

#[test]
fn fixed_seed_combinations_of_source_edits_return_results_without_panicking() {
    let mut state = 0x6a09_e667_f3bc_c909_u64;
    let mut checked = 0usize;

    for seed in SEEDS {
        let original: Vec<char> = seed.chars().collect();
        for _ in 0..48 {
            let mut chars = original.clone();
            let edits = (next(&mut state) % 3 + 1) as usize;
            for _ in 0..edits {
                let at = (next(&mut state) as usize) % (chars.len() + 1);
                match next(&mut state) % 3 {
                    0 if !chars.is_empty() => {
                        chars.remove(at.min(chars.len() - 1));
                    }
                    1 if chars.len() < 256 => {
                        let token =
                            INSERTIONS[next(&mut state) as usize % INSERTIONS.len()];
                        chars.insert(at, token);
                    }
                    _ if at < chars.len() => {
                        let token =
                            INSERTIONS[next(&mut state) as usize % INSERTIONS.len()];
                        chars[at] = token;
                    }
                    _ => {}
                }
            }
            check(&chars.iter().collect::<String>());
            checked += 1;
        }
    }

    assert_eq!(checked, SEEDS.len() * 48);
}

#[test]
fn bounded_table_mutations_return_results_without_panicking() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("figures/coverage.tsv"),
    )
    .expect("coverage table should exist");
    let chars: Vec<char> = text.chars().collect();
    // Keep 68 distinct mutation sites as the data file changes precision.
    const SITES: usize = 68;
    assert!(chars.len() >= SITES);
    let mut checked = 0usize;

    for site in 0..SITES {
        let at = site * (chars.len() - 1) / (SITES - 1);
        let truncated: String = chars[..at].iter().collect();
        check_table_and_compile(&truncated);
        checked += 1;

        let mut deleted = chars.clone();
        deleted.remove(at);
        check_table_and_compile(&deleted.iter().collect::<String>());
        checked += 1;

        for replacement in ['\t', '\n', '#', '-', '.', 'x'] {
            let mut changed = chars.clone();
            changed[at] = replacement;
            check_table_and_compile(&changed.iter().collect::<String>());
            checked += 1;
        }
    }

    assert_eq!(checked, 544, "the TSV mutation corpus changed");
}

#[test]
fn deeply_nested_blocks_are_rejected_before_the_parser_stack_overflows() {
    let nested = |depth: usize| {
        format!(
            "{}circle [0,0] r=1;{}",
            "group { ".repeat(depth),
            "} ".repeat(depth)
        )
    };

    let supported = nested(8);
    assert!(compile_with(&supported, &Vars::new()).is_ok());

    let excessive = nested(17);
    let errors = compile_with(&excessive, &Vars::new()).unwrap_err();
    assert!(errors[0].msg.contains("maximum depth of 16"), "{errors:?}");
    assert!(errors[0].line > 0 && errors[0].col > 0);
}

#[test]
fn large_each_expansion_compiles_every_statement() {
    let values = (0..4096)
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let source = format!("each [{values}] as @x {{ circle [@x,0] r=1; }}");
    let figure =
        compile_with(&source, &Vars::new()).expect("large expansion should compile");
    assert_eq!(figure.items.len(), 4096);
}

#[test]
fn large_polyline_compiles_every_vertex() {
    let points = (0..4096)
        .map(|x| format!("[{x},0]"))
        .collect::<Vec<_>>()
        .join(" ");
    let figure = compile_with(&format!("line {points};"), &Vars::new())
        .expect("large polyline should compile");
    let helixlang::Item::Line { pts, .. } = &figure.items[0] else {
        panic!("straight polyline should remain a line");
    };
    assert_eq!(pts.len(), 4096);
}

#[test]
fn large_record_run_compiles_every_row() {
    let rows = (0..4096)
        .map(|x| record([("x", Var::Num(f64::from(x)))]))
        .collect();
    let vars = Vars::from([(String::from("items"), Var::Records(rows))]);
    let figure = compile_with("each @items as @r { circle [@r:x,0] r=1; }", &vars)
        .expect("large record run should compile");
    assert_eq!(figure.items.len(), 4096);
}

#[test]
fn large_zigzag_path_compiles_all_teeth() {
    let points = (0..8192)
        .map(|x| format!("[{x},0]"))
        .collect::<Vec<_>>()
        .join(" ");
    let figure = compile_with(&format!("line {points} zigzag;"), &Vars::new())
        .expect("large zigzag path should compile");
    let helixlang::Item::Line { pts, .. } = &figure.items[0] else {
        panic!("zigzag should compile to a line");
    };
    assert_eq!(pts.len(), 779);
}

fn check_table_and_compile(text: &str) {
    let parsed = catch_unwind(AssertUnwindSafe(|| table::read(text)));
    assert!(parsed.is_ok(), "table reader panicked for {text:?}");
    if let Ok(Ok(table)) = parsed {
        let vars = Vars::from([(String::from("coverage"), table.rows)]);
        let source = include_str!("../figures/coverage.hxs");
        let compiled = catch_unwind(AssertUnwindSafe(|| compile_with(source, &vars)));
        assert!(
            compiled.is_ok(),
            "compiler panicked for mutated table {text:?}"
        );
    }
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn check(source: &str) {
    let parse =
        catch_unwind(AssertUnwindSafe(|| helixlang::parse::parse_subset(source)));
    assert!(parse.is_ok(), "parser panicked for {source:?}");

    let compile = catch_unwind(AssertUnwindSafe(|| compile_with(source, &Vars::new())));
    assert!(compile.is_ok(), "compiler panicked for {source:?}");
}
