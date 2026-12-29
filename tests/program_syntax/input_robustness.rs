use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{fs, path::Path};

use helixlang::{Var, Vars, compile_with, record, table};

const SEEDS: &[&str] = &[
    "options(width=3) as @s; draw [1,2] | circle(4,style=@s) | with(shadow=false);",
    "draw chart([0,0],[120,80],x_axis=options(grid=true)) | line(x=[0,1],y=[2,3]);",
    "map([1,2], x => [@x, pow(@x,2)]) as @pts; draw line(@pts);",
    "each [[1,'a'], [2,'文']] as [@x,@s] { draw text([@x,0],@s); }",
    "1 as @x; draw circle([{2 as @n; @n+@x},0],str:len(q(a,b)));",
    "draw rect([0,0],[80,40], fill='paper'); draw line([0,0],[80,40], stroke='accent');",
    "draw group(rotate=15) { draw circle([0,0],3, name='a'); draw edges(anchor('a','east'),[[20,0],arm(advance([10,0]), angle=35)]); }",
    "each [10,20,30] as @x { draw circle([@x,0],4); }",
    "draw paths(fill='paper') { draw rect([0,0],[40,20]); draw circle([20,10],5); }",
    "draw point([1+2,0],'p'); draw text([0,10],\"label\", size=12);",
    "draw math([0,0],\"x^2\", size=12); draw row([0,20],[\"a\", math(\"b^2\")]);",
    "draw circle([0,0],3) | label(['north','caption']); draw grid([0,0],[20,20],10);",
    "draw line([0,0],hv(advance([5,6])),relative(polar(90,3)), name='p'); draw text(on_path('p',0.3),'A');",
    "draw circle([0,0], text='a', split=math('b', size=9)) | label(['east',math('c')]);",
    "draw rect([0,0], size=[8,4], fill=[alpha('warm',0.4),'accent']) | pin([30,text('x')]);",
    "draw { [1,2] as @p; group(at=@p) } { draw text([4,5],'字', bg=true); }",
    "draw point([5,6],'a'); draw line([0,0],lerp('a',xy('a',[1,2]),0.5));",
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

    assert_eq!(checked, 5904, "the systematic mutation corpus changed");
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
            "{}draw circle([0,0],1);{}",
            "draw group() { ".repeat(depth),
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
    let source = format!("each [{values}] as @x {{ draw circle([@x,0],1); }}");
    let figure =
        compile_with(&source, &Vars::new()).expect("large expansion should compile");
    assert_eq!(figure.items.len(), 4096);
}

#[test]
fn large_polyline_compiles_every_vertex() {
    let points = (0..4096)
        .map(|x| format!("[{x},0]"))
        .collect::<Vec<_>>()
        .join(",");
    let figure = compile_with(&format!("draw line({points});"), &Vars::new())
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
    let figure = compile_with("each @items as @r { draw circle([@r:x,0],1); }", &vars)
        .expect("large record run should compile");
    assert_eq!(figure.items.len(), 4096);
}

#[test]
fn large_zigzag_path_compiles_all_teeth() {
    let points = (0..8192)
        .map(|x| format!("[{x},0]"))
        .collect::<Vec<_>>()
        .join(",");
    let figure =
        compile_with(&format!("draw line({points}, zigzag=true);"), &Vars::new())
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
        let source = include_str!("../../figures/coverage.hxs");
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
