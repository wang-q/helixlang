//! Feed the public conformance programs through the production drawing host.
use helixexpr::{Value, ast, parse};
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

fn same_value(expected: &Value, actual: &Value, src: &str) {
    match (expected, actual) {
        (Value::Float(a), Value::Float(b)) if a.is_nan() && b.is_nan() => {}
        (Value::Float(a), Value::Float(b)) => {
            assert_eq!(a.to_bits(), b.to_bits(), "{src}");
        }
        // Functions from two runs have distinct identities. Compare calls instead.
        (Value::Lambda(a), Value::Lambda(b)) => {
            assert_eq!(a.arity(), b.arity(), "{src}");
            let args = vec![Value::Int(3); a.arity()];
            assert_eq!(a.call(args.clone()), b.call(args), "{src}");
        }
        (Value::List(a), Value::List(b)) => {
            assert_eq!(a.len(), b.len(), "{src}");
            for (left, right) in a.iter().zip(b.iter()) {
                same_value(left, right, src);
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
        let actual = execute(src).expect(src);
        assert!(!actual.has_drawing(), "{src}");
        assert!(compile(src).expect(src).items.is_empty(), "{src}");
        assert_eq!(expected.bindings.len(), actual.bindings().len(), "{src}");
        for (name, value) in &expected.bindings {
            same_value(value, &actual.bindings()[name], src);
        }
        match (&expected.result, &actual.result) {
            (Some(a), Some(b)) => same_value(a, b, src),
            (None, None) => {}
            _ => panic!("result presence differs for {src}"),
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
            let parsed = parse_subset(&format!("circle ({value},0) r=1;"));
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
            let stmts = parse_subset(&format!("text (0,0) {value};")).expect(&value);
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
        // An incomplete expression can fail at a different token in a drawing.
        let (prefix, src, suffix) = if stage == "语法" {
            ("  ", format!("{src};"), "")
        } else {
            ("  circle ({", src.to_owned(), "},0) r=1;")
        };
        let drawing = format!("// 中文\n{prefix}{src}{suffix}");
        check_error(&src, &drawing, 2, prefix.chars().count());
    }
    assert_eq!(count, 184);
}
