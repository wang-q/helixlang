//! Feed the public conformance programs through the production drawing host.
use helixexpr::{Value, ast, parse};
use helixlang::{
    ast::{Coord, Stmt},
    compile,
    parse::parse_subset,
};

fn cases() -> impl Iterator<Item = (String, &'static str)> {
    include_str!("../../helix-expr/docs/spec/cases.md")
        .lines()
        .filter_map(|row| row.strip_prefix("| `"))
        .map(|row| {
            let (source, columns) = row.split_once("` | ").expect(row);
            let (stage, _) = columns.split_once(" | ").expect(row);
            (source.replace(r"\|", "|"), stage)
        })
}

#[test]
fn programs_keep_their_values_and_types() {
    let mut count = 0;
    for (src, _) in cases().filter(|(_, s)| *s == "结果") {
        count += 1;
        let tree = parse(&src).unwrap();
        let plan = tree.bind(&[]).unwrap();
        let Some(expected) = plan.eval(&[]).unwrap() else {
            assert!(compile(&src).expect(&src).items.is_empty(), "{src}");
            continue;
        };
        let terminated = format!("{src};");
        assert!(compile(&terminated).expect(&src).items.is_empty(), "{src}");
        // Group a single expression so a pipeline that already has an `as`
        // can be observed without adding another binding to the same pipeline.
        let single = ast::parse(&src).unwrap().statements().is_empty();
        let statement = if single {
            format!("({src})")
        } else {
            src.clone()
        };
        let fig =
            compile(&format!("// 中文\n  {statement}\nas @__result;")).expect(&src);
        let actual = &fig.bindings["__result"];
        match (&expected, actual) {
            (Value::Float(a), Value::Float(b)) if a.is_nan() && b.is_nan() => {}
            (Value::Float(a), Value::Float(b)) => {
                assert_eq!(a.to_bits(), b.to_bits(), "{src}");
            }
            _ => assert_eq!(&expected, actual, "{src}"),
        }
        // A multi-statement program must occupy a single drawing value position.
        let value = if single { src } else { format!("{{{src}}}") };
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
    assert_eq!(count, 202);
}

#[test]
fn errors_keep_their_kind_and_source_location() {
    let mut count = 0;
    for (src, stage) in cases().filter(|(_, s)| *s != "结果") {
        count += 1;
        // Include the exact terminator when testing syntax. The first error in
        // an incomplete expression can move when another token follows it.
        // Braces keep the whole evaluation under one work budget.
        let (prefix, src, suffix) = if stage == "语法" {
            ("  ", format!("{src};"), "")
        } else {
            ("  circle ({", src, "},0) r=1;")
        };
        let err = parse(&src)
            .and_then(|p| p.bind(&[]))
            .and_then(|p| p.eval(&[]))
            .expect_err(&src);
        let drawing = format!("// 中文\n{prefix}{src}{suffix}");
        let diags = compile(&drawing).expect_err(&src);
        let col = prefix.chars().count() + src[..err.span.start].chars().count() + 1;
        let d = &diags[0];
        assert_eq!((d.line, d.col), (2, col as u32), "{src}: {diags:?}");
        let token = &src[err.span];
        assert!(
            d.msg.contains(&format!("({:?})", err.kind))
                && (token.is_empty() || d.msg.contains(&format!("`{token}`"))),
            "{src}: {diags:?}"
        );
    }
    assert_eq!(count, 184);
}
