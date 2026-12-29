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

fn with_public_budget(src: &str) -> Result<helixlang::Execution, Vec<helixlang::Diag>> {
    helixlang::WorkOptions {
        limit: 1_000_000,
        profile: None,
    }
    .execute(src, &helixlang::Vars::new(), helixlang::Font::builtin())
}

const DRAWING: &str = "\ndraw circle([0,0],1);\n";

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
            match (call, b.call(args)) {
                (Ok(left), Ok(right)) => same_value(&left, &right, src, inserted),
                (left, right) => assert_eq!(left, right, "{src}"),
            }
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
        check_program(src);
    }
    assert_eq!(count, 346);
}

fn check_program(src: &str) {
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

#[test]
fn probability_calls_keep_bindings_and_samples_across_drawings() {
    check_program(
        r#"dist:normal_sample(12,42,sd=2,mean=10) as @xs;
        dist:normal_quantile as @q;
        stat:one_sample_t_test(@xs,confidence=0.9,mu=10) as @test;
        [@q(0.025,upper_tail=true,sd=2,mean=10),0.5 | dist:normal_quantile(sd=2 as @s,mean=@s+8),
         @xs==take(dist:normal_sample(20,42,mean=10,sd=2),12),@test:p_value,
         stat:adjust_p([null,0.01,0.1],method="BH"),map([0.25,0.5,0.75],@q)]"#,
    );
}

#[test]
fn probability_errors_keep_their_kind_location_and_work_limit() {
    for src in [
        "if(false,dist:normal_sample(3),1)",
        "dist:normal_quantile(0.5,sd=1,sd=2)",
        "dist:normal_quantile(0.5,mean=null)",
        "dist:normal_cdf(1,lower_tail=false)",
        "dist:t_quantile(0,0)",
        "map([0.5,-1,0.9],dist:normal_quantile)",
        "stat:quantile([1,2],-1)",
        "count(dist:normal_sample(20000,42))",
    ] {
        check_error(src, src, 1, 0);
        check_error(src, &format!("{DRAWING}{src}"), 3, 0);
    }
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
        let call = if expected.as_f64().is_some() {
            format!("circle([{value},0],1)")
        } else if matches!(expected, Value::Text(_)) {
            format!("text([0,0],{value})")
        } else {
            continue;
        };
        let parsed = parse_subset(&format!("draw {call};"));
        // The constructor is part of the same public evaluation budget as
        // the arguments. Check limits against an identical registered call.
        let public =
            helixexpr::parse_with_functions(&call, &[("circle", 2), ("text", 2)])
                .unwrap()
                .bind(&[])
                .unwrap()
                .eval_with(&[], &mut |_, _| Ok(Value::Null));
        if let Err(e) = public {
            assert_eq!(e.kind, helixexpr::Kind::Limit, "{call}");
            assert!(
                with_public_budget(&format!("draw {call};")).unwrap_err()[0]
                    .msg
                    .contains("(Limit)"),
                "{call}"
            );
            // A scalar directive evaluates the original expression on its own.
            if let Some(number) = expected.as_f64() {
                let scalar = parse_subset(&format!("layer {value};")).expect(&value);
                assert!(
                    matches!(&scalar[..], [Stmt::Layer { n, .. }] if *n as f64 == number)
                );
            } else if let Value::Text(s) = expected {
                let out = helixlang::execute(&format!("draw circle([0,0],1); {value}"))
                    .expect(&value);
                assert_eq!(out.result, Some(Value::Text(s)));
            }
            continue;
        }
        if let Some(number) = expected.as_f64() {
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
            let stmts = parsed.expect(&value);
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
    let diags = with_public_budget(drawing).expect_err(src);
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
            ("  draw {", src.to_owned(), "};")
        };
        let drawing = format!("// 中文\n{prefix}{src}{suffix}");
        check_error(&src, &drawing, 2, prefix.chars().count());
    }
    assert_eq!(count, 327);
}
