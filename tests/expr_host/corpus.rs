//! Feed the public conformance programs through the production drawing host.
use helixexpr::{Value, ast, embed::Source, parse};
use helixlang::{
    ast::{Coord, Stmt},
    compile, execute,
    parse::parse_subset,
};

// tools/check_expr_hosts.py checks these inputs against the locked crate's handbook.
fn cases() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("cases.tsv")
        .lines()
        .map(|row| row.split_once('\t').expect(row))
}

const DRAWING: &str = "\ncircle [0,0] r=1;\n";

fn same_value(expected: &Value, actual: &Value, src: &str, inserted: Option<usize>) {
    match (expected, actual) {
        (Value::Float(a), Value::Float(b)) if a.is_nan() && b.is_nan() => {}
        (Value::Float(a), Value::Float(b)) => {
            assert_eq!(a.to_bits(), b.to_bits(), "{src}");
        }
        // Functions from two runs have distinct identities. Compare calls instead.
        (Value::Lambda(a), Value::Lambda(b)) => {
            assert_eq!(a.arity(), b.arity(), "{src}");
            let args = vec![Value::Int(3); a.arity()];
            let call = a.call(args.clone()).map_err(|mut error| {
                if inserted.is_some_and(|at| at <= error.span.start) {
                    error.span.start += DRAWING.len();
                    error.span.end += DRAWING.len();
                }
                error
            });
            assert_eq!(call, b.call(args), "{src}");
        }
        (Value::List(a), Value::List(b)) => {
            assert_eq!(a.len(), b.len(), "{src}");
            for (left, right) in a.iter().zip(b.iter()) {
                same_value(left, right, src, inserted);
            }
        }
        _ => assert_eq!(expected, actual, "{src}"),
    }
}

#[test]
fn original_programs_keep_their_values_types_and_bindings() {
    let mut count = 0;
    for (src, _) in cases().filter(|(_, s)| *s == "结果") {
        count += 1;
        let expected = parse(src)
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval_bindings(&[])
            .unwrap();
        let compare = |program: &str, inserted: Option<usize>| {
            let actual = execute(program).expect(program);
            let drawn = inserted.is_some();
            assert_eq!(actual.has_drawing(), drawn, "{program}");
            assert_eq!(actual.figure.items.len(), usize::from(drawn), "{program}");
            assert_eq!(
                expected.bindings.len(),
                actual.bindings().len(),
                "{program}"
            );
            for (name, value) in &expected.bindings {
                same_value(value, &actual.bindings()[name], program, inserted);
            }
            match (&expected.result, &actual.result) {
                (Some(a), Some(b)) => same_value(a, b, program, inserted),
                (None, None) => {}
                _ => panic!("result presence differs for {program}"),
            }
        };
        compare(src, None);
        assert!(compile(src).expect(src).items.is_empty(), "{src}");
        // Insert a drawing at every complete statement boundary, including
        // the beginning. The public parser excludes semicolons inside blocks.
        let source = Source::new(src);
        let ends = source.tokens().filter_map(|(at, word)| {
            (word == ";" && ast::parse(&src[..=at]).is_ok()).then_some(at + 1)
        });
        for at in std::iter::once(0).chain(ends) {
            let (before, after) = src.split_at(at);
            compare(&format!("{before}{DRAWING}{after}"), Some(at));
        }
    }
    assert_eq!(count, 202);
}

#[test]
fn drawing_slots_keep_their_number_and_text_values() {
    for (src, _) in cases().filter(|(_, s)| *s == "结果") {
        let Some(expected) = parse(src).unwrap().bind(&[]).unwrap().eval(&[]).unwrap()
        else {
            continue;
        };
        let single = ast::parse(src).unwrap().statements().is_empty();
        // A multi-statement program must occupy a single drawing value position.
        let value = if single {
            src.to_owned()
        } else {
            format!("{{{src}}}")
        };
        if let Some(number) = expected.as_f64() {
            let point = format!("[{value},0]");
            let parsed = parse_subset(&format!("circle {point} r=1;"));
            // Constructing the list itself consumes the public evaluation budget.
            // At the limit, check the same source both as a list and as a scalar.
            if let Err(e) = parse(&point).unwrap().bind(&[]).unwrap().eval(&[]) {
                assert_eq!(e.kind, helixexpr::Kind::Limit, "{point}");
                assert!(parsed.unwrap_err()[0].msg.contains("(Limit)"), "{point}");
                let scalar =
                    parse_subset(&format!("circle [0,0] r={value};")).expect(&value);
                assert!(
                    matches!(&scalar[..], [Stmt::Circle { r:Some(r), .. }] if *r==number as f32)
                );
                continue;
            }
            let x = number as f32;
            if x.is_finite() {
                let stmts = parsed.expect(&value);
                assert!(
                    matches!(&stmts[..], [Stmt::Circle { pts, .. }]
                    if matches!(&pts[..], [Coord::Abs(n, _)] if n.to_bits()==x.to_bits())),
                    "{value}: {stmts:?}"
                );
            } else {
                assert!(parsed.is_err(), "{value}");
            }
        } else if let Value::Text(s) = expected {
            let stmts = parse_subset(&format!("text [0,0] {{{value}}};")).expect(&value);
            assert!(
                matches!(&stmts[..], [Stmt::Text {text, ..}] if text == s.as_str()),
                "{value}: {stmts:?}"
            );
        }
    }
}

fn check_error(src: &str, drawing: &str, line: u32, indent: usize) {
    let err = parse(src)
        .and_then(|p| p.bind(&[]))
        .and_then(|p| p.eval(&[]))
        .expect_err(src);
    let diags = compile(drawing).expect_err(src);
    let col = indent + src[..err.span.start].chars().count() + 1;
    let d = &diags[0];
    assert_eq!((d.line, d.col), (line, col as u32), "{src}: {diags:?}");
    let token = &src[err.span];
    assert!(
        d.msg.contains(&format!("({:?})", err.kind))
            && (token.is_empty() || d.msg.contains(&format!("`{token}`"))),
        "{src}: {diags:?}"
    );
}

#[test]
fn original_and_embedded_errors_keep_their_kind_and_location() {
    let mut count = 0;
    for (src, stage) in cases().filter(|(_, s)| *s != "结果") {
        count += 1;
        check_error(src, src, 1, 0);
        check_error(src, &format!("{DRAWING}{src}"), 3, 0);
        // An incomplete expression can fail at a different token in a drawing.
        let (prefix, src, suffix) = if stage == "语法" {
            ("  ", format!("{src};"), "")
        } else {
            ("  circle [0,0] r={", src.to_owned(), "};")
        };
        let drawing = format!("// 中文\n{prefix}{src}{suffix}");
        check_error(&src, &drawing, 2, prefix.chars().count());
    }
    assert_eq!(count, 184);
}
