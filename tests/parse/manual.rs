//! Compare the public manual and the compiler's own function registry.

use helixlang::{Font, Vars, parse::parse_subset};
use helixlang_engine::test_support::registry;

#[test]
fn sized_and_fitted_shapes_accept_their_full_coordinate_lists() {
    let source = "draw rect([0, 0], size=[20, 10], name='seed', fill='paper');\ndraw point([30, 30],'a');\ndraw point([60, 40],'b');\ndraw rect(['a','b'], fit=true, pad=2, stroke='accent');\ndraw circle('seed', fit=true, stroke='warm');\ndraw ellipse(['a','b'], fit=true, stroke='text');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = helixlang::compile(source).unwrap();
    let source = include_str!("../../figures/coverage.hxs");
    let vars: helixlang::Vars = [(
        "coverage".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([
                ("pos", helixlang::Var::Num(100.0)),
                ("depth", helixlang::Var::Num(60.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(300.0)),
                ("depth", helixlang::Var::Num(140.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(500.0)),
                ("depth", helixlang::Var::Num(90.0)),
            ]),
        ]),
    )]
    .into_iter()
    .collect();
    let _ = helixlang::compile_with(source, &vars).unwrap();
}

#[test]
fn parses_and_compiles_the_real_grammar_primer() {
    for source in [
        include_str!("../../figures/primer.hxs"),
        include_str!("../../figures/callout.hxs"),
        include_str!("../../figures/tree.hxs"),
        include_str!("../../docs/tutorials/02-a-petri-net.hxs"),
        include_str!("../../docs/tutorials/03-euclids-elements.hxs"),
        include_str!("../../docs/tutorials/03b-euclids-second.hxs"),
        include_str!("../../docs/tutorials/04-diagrams-as-simple-graphs.hxs"),
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        helixlang::compile(source).unwrap();
    }
    helixlang::compile(include_str!("../../figures/bars.hxs")).unwrap();
    helixlang::compile(include_str!("../../docs/tutorials/01-a-unit-circle.hxs"))
        .unwrap();
}

#[test]
fn every_documented_drawing_call_and_directive_compiles() {
    let manual = include_str!("../../docs/HELIXLANG.md");
    for (header, names, draw) in [
        ("| 构造函数 |", registry::constructors(), true),
        ("| 指令 |", helixlang::STATEMENTS.as_slice(), false),
    ] {
        let (_, table) = manual.split_once(header).expect(header);
        let mut missing: std::collections::HashSet<_> = names.iter().copied().collect();
        for row in table
            .lines()
            .skip(2)
            .take_while(|line| line.starts_with('|'))
        {
            let mut cells = row.split(" | ");
            let name = cells.next().unwrap().split('`').nth(1).unwrap();
            assert!(missing.remove(name), "unexpected or repeated row {name}");
            let code = cells.next().unwrap().trim_matches('`').replace(r"\|", "|");
            let setup = match name {
                "group" => "[circle([0,0],3)] as @items;",
                "meet" | "boolean" => {
                    "draw circle([20,20],10, name='a');
                                       draw circle([30,20],10, name='b');"
                }
                _ => "",
            };
            let source = if draw {
                assert!(code.starts_with(&format!("{name}(")), "{code}");
                format!("{setup} draw {code};")
            } else {
                assert!(code.starts_with(&format!("{name} ")), "{code}");
                format!("{setup} {code} draw circle([10,10],3);")
            };
            let mut library = helixlang::Library::default();
            if name == "usepic" {
                library
                    .register_pic("dot", "draw circle([0,0],3);")
                    .unwrap();
            }
            library
                .compile(&source, &Vars::new(), Font::builtin())
                .unwrap_or_else(|d| panic!("{source}: {d:?}"));
        }
        assert!(missing.is_empty(), "undocumented entries {missing:?}");
    }
}

#[test]
fn option_tables_match_the_drawing_tip_and_mark_keys() {
    use std::collections::BTreeSet;

    let manual = include_str!("../../docs/HELIXLANG.md");
    for (header, keys) in [
        ("| 键 | 取值 | 默认 |", helixlang::KEY_NAMES.as_slice()),
        (
            "| `tip` 的命名参数 |",
            registry::named_arguments("tip").unwrap(),
        ),
        (
            "| `mark` 的命名参数 |",
            registry::named_arguments("mark").unwrap(),
        ),
    ] {
        let (_, table) = manual.split_once(header).expect(header);
        let listed: BTreeSet<_> = table
            .lines()
            .skip(2)
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split('|')
                    .nth(1)
                    .unwrap()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(listed, keys.iter().copied().collect(), "{header}");
    }
}

fn check_index_signature(name: &str, signature: &str) {
    let (call, result) = signature.split_once(") → ").expect(signature);
    let (function, args) = call.split_once('(').expect(signature);
    assert_eq!(function, name, "{signature}");
    assert!(!result.trim().is_empty(), "{signature}");

    let arity = registry::arity(name).unwrap();
    let allowed = registry::named_arguments(name);
    let mut positional = 0;
    let mut named = false;
    for arg in args.split_terminator(',').map(str::trim) {
        if arg == "选项…" {
            assert!(allowed.is_some(), "{signature}");
            named = true;
        } else if let Some((key, value)) = arg.split_once('=') {
            assert!(
                allowed.is_some_and(|keys| keys.contains(&key)),
                "{signature}"
            );
            assert!(!value.is_empty(), "{signature}");
            named = true;
        } else {
            assert!(!named && !arg.is_empty(), "{signature}");
            if arg.ends_with('…') {
                assert!(arity.contains(&positional), "{signature}");
                assert_eq!(*arity.end(), usize::MAX, "{signature}");
            }
            positional += 1;
        }
    }
    assert!(arity.contains(&positional), "{signature}");
}

#[test]
fn function_index_covers_the_host_and_runs_each_example() {
    use std::collections::BTreeSet;

    let mut missing = registry::host_functions();
    let index = include_str!("../../docs/FUNCTIONS.md");
    let (navigation, _) = index.split_once("\n## ").unwrap();
    let links: Vec<_> = navigation
        .split("](#")
        .skip(1)
        .map(|link| link.split_once(')').unwrap().0)
        .collect();
    let headings: Vec<_> = index
        .lines()
        .filter_map(|s| s.strip_prefix("## ").or_else(|| s.strip_prefix("### ")))
        .map(|s| s.replace(' ', "-"))
        .collect();
    assert_eq!(links, headings, "index links should follow the task order");
    // The plot library has grouped signatures, checked in tests/standard_library.rs.
    let (host, plot) = index.split_once("\n## 绘图标准库\n").unwrap();
    for section in host.split("\n### ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap();
        assert!(body.contains("\n#### `"), "empty section {title}");
    }
    let count = missing.len();
    let mut library = helixlang::Library::default();
    library
        .register_pic("dot", "draw circle([0,0],3);")
        .unwrap();
    let intro = navigation
        .split_once("```hxs\n")
        .and_then(|(_, body)| body.split_once("\n```"))
        .expect("the function index starts with a drawing")
        .0;
    let source = helixlang::expr::embed::Source::new(intro);
    let words = registry::words(&source);
    let used: BTreeSet<_> = words
        .windows(2)
        .filter(|p| p[1] == "(" && missing.contains(p[0]))
        .map(|p| p[0])
        .collect();
    assert!(
        navigation.contains(&format!("{} 个函数画", used.len())),
        "{used:?}"
    );
    let out = library
        .execute(intro, &Vars::new(), Font::builtin())
        .unwrap();
    assert!(!out.figure.items.is_empty());
    helixlang::pdf::to_pdf(&out.figure).expect("starter drawing uses the bundled fonts");
    #[cfg(feature = "png")]
    helixlang::png::to_png(&out.figure, 2).expect("starter drawing renders to PNG");

    for entry in host.split("\n#### `").skip(1) {
        let (name, body) = entry.split_once("`\n").expect(entry);
        assert!(
            missing.remove(name),
            "unexpected or repeated function {name}"
        );
        let (signatures, body) = body
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|body| body.split_once("\n```\n"))
            .unwrap_or_else(|| panic!("missing signature for {name}"));
        assert!(!signatures.is_empty(), "empty signature for {name}");
        for signature in signatures.lines() {
            check_index_signature(name, signature);
        }
        let (description, examples) = body
            .split_once("```hxs\n")
            .unwrap_or_else(|| panic!("missing example for {name}"));
        assert!(
            !description.trim().is_empty(),
            "missing description for {name}"
        );
        for example in examples.split("```hxs\n") {
            let (code, _) = example.split_once("\n```").expect(name);
            let source = helixlang::expr::embed::Source::new(code);
            let words = registry::words(&source);
            assert!(
                words.windows(2).any(|p| p[0] == name && p[1] == "("),
                "missing call to {name} in {code}"
            );
            let out = library
                .execute(code, &Vars::new(), Font::builtin())
                .unwrap_or_else(|d| panic!("{name}: {code}: {d:?}"));
            assert!(
                out.result.is_some() || !out.figure.items.is_empty(),
                "{code}"
            );
        }
    }
    assert!(missing.is_empty(), "undocumented functions {missing:?}");
    assert!(
        index.contains(&format!("{count} 个宿主函数名")),
        "expected {count} functions"
    );
    for example in plot.split("```hxs\n").skip(1) {
        let (code, _) = example.split_once("\n```").unwrap();
        let out = library
            .execute(code, &Vars::new(), Font::builtin())
            .unwrap();
        assert!(
            out.result.is_some() || !out.figure.items.is_empty(),
            "{code}"
        );
    }
}
