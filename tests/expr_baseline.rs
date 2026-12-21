//! HXS behavior at the scalar and drawing precision boundaries.
use helixlang::{Item, Var, Vars, compile, compile_with};

#[test]
fn coordinates_before_and_after_normalization() {
    let mut vars = Vars::new();
    vars.insert("start".into(), Var::Num(180000000.0));
    for (offset, rounded) in [(0., 0.), (3., 0.), (10., 16.)] {
        let position = 180000000.0 + offset;
        vars.insert("position".into(), Var::Num(position));
        vars.insert("values".into(), Var::Nums(vec![position as f32]));
        vars.insert("local".into(), Var::Num(position - 180000000.0));
        let src = format!(
            "let v=item($values,0); let a={position} - 180000000; let b=$position - $start; let c=$v - $start; circle ($local,0) r=1;"
        );
        let fig = compile_with(&src, &vars).unwrap();
        assert_eq!(fig.number("c"), Some(rounded));
        for name in ["a", "b"] {
            assert_eq!(fig.number(name), Some(offset));
        }
        let Item::Circle { center, .. } = &fig.items[0] else {
            panic!("expected a circle")
        };
        assert_eq!(center.x, offset as f32);
    }
}

#[test]
fn host_semantics() {
    let fig = compile("let angle=sin(90); let ratio=10/3;").unwrap();
    assert_eq!(fig.number("angle"), Some(1.));
    assert_eq!(fig.number("ratio"), Some(10.0 / 3.));
    assert!(
        compile("let flag=0 && (1 / 0);")
            .unwrap_err()
            .iter()
            .any(|e| e.to_string().to_lowercase().contains("zero"))
    );
}

#[test]
fn formatted_inputs_keep_digits() {
    let vars: Vars = [
        ("label".into(), Var::Text("001 {position:0}".into())),
        ("position".into(), Var::Num(180000003.0)),
    ]
    .into_iter()
    .collect();
    let figure = compile_with("let measured=width($label,10);", &vars).unwrap();
    let expected = helixlang::font::Font::builtin().width("001 180000003", 10.);
    assert_eq!(figure.number("measured"), Some(f64::from(expected)));
}

// Same two rows and offsets as helix-expr/tests/hosts/inputs.rs.
#[test]
fn hxs_expression_inputs() {
    let vars: Vars = [("label".into(), Var::Text("abc".into()))]
        .into_iter()
        .collect();
    let fig=compile_with("point (0,0) name=a; point (100,0) name=b; point (a ! 1cm ! b) name=unit;\nlet 宽=width($label,10);\neach $x in (2), (5) { let 偏移=$( $x + 3 ); circle ($( $偏移 * 2 ),60) r=1; }",&vars).unwrap();
    assert!(
        matches!(fig.names.get("unit"),Some(helixlang::Place::Point(p)) if (p.x - 60.).abs() < 0.00001)
    );
    assert_eq!(
        fig.number("宽"),
        Some(f64::from(
            helixlang::font::Font::builtin().width("abc", 10.)
        ))
    );
    let centers: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| {
            if let Item::Circle { center, .. } = i {
                Some((center.x, center.y))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(centers, [(10., 60.), (16., 60.)]);
}

#[test]
fn unit_circle_matches_direct_evaluation() {
    let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
    let fig = compile(source).unwrap();
    for line in source.lines().filter_map(|line| line.strip_prefix("let ")) {
        let (name, rhs) = line.split_once(" = ").unwrap();
        let expr = rhs.split_once(';').unwrap().0;
        let value = helixlang::calc::eval(
            expr,
            helixlang::Font::builtin(),
            &mut |key, _| Ok(fig.number(key).unwrap() as f32),
            &mut |_, _| unreachable!(),
        )
        .unwrap();
        assert!(
            (fig.number(name).unwrap() as f32 - value).abs() < 0.0001,
            "{name}"
        );
    }
}

#[test]
fn expression_character_positions() {
    for (expr, token, message) in [
        ("$宽 + $( 1 / 0 )", "/", "Division by zero"),
        ("$宽 + sqrt(-1)", "sqrt", "negative"),
        ("$宽 + $未知", "$未知", "未知"),
        ("$宽 + width($标题,-1)", "width", "nonnegative"),
        ("$宽 + width($未知,10)", "未知", "未知"),
        ("1 || ($宽 / 0)", "/", "Division by zero"),
    ] {
        let prefix = "let 结果 = ";
        let src = format!("let 宽=2;\n{prefix}{expr};");
        let diag = &compile_with(
            &src,
            &[("标题".into(), Var::Text("abc".into()))]
                .into_iter()
                .collect(),
        )
        .unwrap_err()[0];
        let col = prefix.chars().count()
            + expr.split_once(token).unwrap().0.chars().count()
            + 1;
        assert_eq!((diag.line, diag.col), (2, col as u32), "{expr}: {diag}");
        assert!(diag.msg.contains(message), "{diag}");
    }
}

#[test]
fn arithmetic_range_is_checked_per_level() {
    let huge = "300000000000000000000000000000000000000";
    for expr in [
        format!("{huge} * 2 * 0"),
        format!("{huge} + {huge} - {huge}"),
    ] {
        assert!(compile(&format!("let x={expr};")).is_ok(), "{expr}");
    }
    for expr in [
        format!("({huge} * 2) * 0"),
        format!("({huge} + {huge}) - {huge}"),
    ] {
        assert!(
            compile(&format!("let x={expr};")).unwrap_err()[0]
                .msg
                .contains("finite"),
            "{expr}"
        );
    }
}
