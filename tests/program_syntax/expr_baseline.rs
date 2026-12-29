//! Expression and drawing precision at the public compiler boundary.
use helixlang::{
    Font, Item, Var, Vars, compile, compile_with,
    expr::{self, Value},
};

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
            "item(@values,0) as @v; {position} - 180000000 as @a;
             @position - @start as @b; @v - @start as @c; draw circle([@local,0],1);"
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
fn public_functions_and_types_survive_binding() {
    for source in [
        "sin(90)",
        "sin_deg(90)",
        "10 / 3",
        "1 < 2",
        "false and int('bad')",
        "1 or int('bad')",
        "9007199254740993",
        "null",
        "{1;}",
        "'001'",
        "''",
        "[null, [1, true], 'abc']",
        "map([1,2,3], x => pow(@x,2))",
        "if(true, 3, (2 as @hidden))",
        "zip([1],[2,3])",
    ] {
        let program = expr::parse(source).unwrap().bind(&[]).unwrap();
        let expected = program.eval(&[]).unwrap().unwrap();
        assert_eq!(
            Some(&expected),
            program.optimized().eval(&[]).unwrap().as_ref()
        );
        let fig = compile(&format!("{source} as @result;")).unwrap();
        assert_eq!(fig.bindings.get("result"), Some(&expected), "{source}");
        assert_eq!(fig.number("result"), expected.as_f64());
        assert_eq!(fig.bindings.len(), 1);
    }
    for old in [
        "let r = 10;",
        "draw circle([$x, 0],1);",
        "draw circle([$(2 + 3),0],2);",
        "each $x in [1,2] { circle [$x,0] r=1; }",
        "1++2 as @a;",
        "1--2 as @a;",
    ] {
        assert!(compile(old).is_err(), "{old}");
    }
}

#[test]
fn text_is_literal_until_explicitly_formatted() {
    let vars = Vars::from([
        ("label".into(), Var::Text("001 {position:0}".into())),
        ("position".into(), Var::Num(180000003.0)),
    ]);
    let figure = compile_with(
        r#"
        width(@label,10) as @measured;
        draw text([0,0],@label);
        draw text([0,20],fmt("001 %(@position:.0)"));
        draw text([0,40],"$10 {value}");
    "#,
        &vars,
    )
    .unwrap();
    let expected = Font::builtin().width("001 {position:0}", 10.);
    assert_eq!(figure.number("measured"), Some(f64::from(expected)));
    let labels = figure
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(labels, ["001 {position:0}", "001 180000003", "$10 {value}"]);
}

#[test]
fn hxs_expression_inputs() {
    let vars = Vars::from([("label".into(), Var::Text("abc".into()))]);
    let fig = compile_with(
        "draw point([0,0],'a'); draw point([100,0],'b'); draw point(toward('a','b',60),'unit');
        width(@label,10) as @宽;
        each [2,5] as @x { @x+3 as @偏移; draw circle([@偏移*2,60],1); }",
        &vars,
    )
    .unwrap();
    assert!(
        matches!(fig.names.get("unit"),Some(helixlang::Place::Point(p)) if (p.x - 60.).abs() < 0.00001)
    );
    assert_eq!(
        fig.number("宽"),
        Some(f64::from(Font::builtin().width("abc", 10.)))
    );
    let centers: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Circle { center, .. } => Some((center.x, center.y)),
            _ => None,
        })
        .collect();
    assert_eq!(centers, [(10., 60.), (16., 60.)]);
    assert!(!fig.bindings.contains_key("偏移"));
}

#[test]
fn unit_circle_matches_direct_evaluation() {
    let source = include_str!("../../docs/tutorials/01-a-unit-circle.hxs");
    let fig = compile(source).unwrap();
    let rad = 30f64.to_radians();
    for (name, expected) in [
        ("theta", rad),
        ("cx", 250.),
        ("cy", 270.),
        ("px", 250. + 130. * rad.cos()),
        ("py", 270. + 130. * rad.sin()),
        ("tx", 380.),
        ("ty", 270. + 130. * rad.tan()),
    ] {
        assert!(
            (fig.number(name).unwrap() - expected).abs() < 1e-10,
            "{name}"
        );
    }
}

#[test]
fn expression_character_positions() {
    for (expression, token, message) in [
        ("@宽 + int('bad')", "int", "Type"),
        ("@宽 + @未知", "@未知", "未知"),
        ("@宽 + width(@标题,-1)", "width", "nonnegative"),
        ("@宽 + width(@未知,10)", "@未知", "未知"),
        ("1 or (@宽 / @未知)", "@未知", "未知"),
    ] {
        let src = format!("2 as @宽;\n{expression} as @结果;");
        let diag = &compile_with(
            &src,
            &Vars::from([("标题".into(), Var::Text("abc".into()))]),
        )
        .unwrap_err()[0];
        let col = expression.split_once(token).unwrap().0.chars().count() + 1;
        assert_eq!(
            (diag.line, diag.col),
            (2, col as u32),
            "{expression}: {diag}"
        );
        assert!(diag.msg.contains(message), "{diag}");
    }
}

#[test]
fn arithmetic_is_narrowed_only_when_drawn() {
    let fig = compile(
        "(3e38 * 2) * 0 as @x; 3e38 + 3e38 as @large;
        (@large - 3e38) as @y; draw circle([@x,0],1);",
    )
    .unwrap();
    assert_eq!(fig.number("x"), Some(0.));
    assert_eq!(fig.number("y"), Some(3e38));
    assert!(compile("draw circle([3e38 + 3e38, 0],1);").is_err());
    let fig = compile("1/0 as @inf; sqrt(-1) as @bad;").unwrap();
    assert!(fig.number("inf").unwrap().is_infinite());
    assert!(fig.number("bad").unwrap().is_nan());
    assert!(compile("1/0 as @x; draw circle([@x,0],1);").is_err());
}

#[test]
fn host_inputs_and_inner_scopes_are_not_drawing_exports() {
    let vars = Vars::from([("x".into(), Value::Int(4).into())]);
    let source =
        "@x+1 as @x; draw group() { 8 as @x; @x*2 as @y; draw circle([@y,0],2); }
        draw circle([@x,0],3);";
    for _ in 0..2 {
        let figure = compile_with(source, &vars).unwrap();
        assert_eq!(figure.bindings.len(), 1);
        assert_eq!(figure.bindings["x"], Value::Int(5));
        assert_eq!(vars["x"], Var::Value(Value::Int(4)));
        assert!(
            matches!(figure.items.as_slice(), [Item::Circle{center:a,..},Item::Circle{center:b,..}] if a.x == 16. && b.x == 5.)
        );
    }
}

#[test]
fn integer_labels_preserve_digits_through_formatting_and_layout() {
    let vars = Vars::from([("n".into(), Value::Int(9_007_199_254_740_993).into())]);
    for (expr, format, want) in [
        ("@n", "", "9007199254740993.0"),
        ("9007199254740993", "| with(decimals=0)", "9007199254740993"),
        ("@n+2", "| with(fixed=3)", "9007199254740995.000"),
        (
            "-@n",
            "| with(fixed=0, pad=17, prefix='N')",
            "N-09007199254740993",
        ),
        ("@n", "| with(format='plain')", "9007199254740993"),
        ("@n", "| with(format='num')", "9007199254740993"),
        ("@n", "| with(format='p')", "9007199254740993"),
        ("@n", "| with(format='bits')", "+9007199254740993.00"),
        ("@n", "| with(format='signed')", "+9007199254740993.000"),
        ("-@n", "| with(format='score')", "-9007199254740993.0"),
        ("@n", "| with(format='tally')", "+9007199254740993"),
        (
            "9223372036854775807",
            "| with(decimals=0)",
            "9223372036854775807",
        ),
        (
            "-9223372036854775808",
            "| with(decimals=0)",
            "-9223372036854775808",
        ),
        ("1e100", "| with(format='sci')", "1.0e100"),
    ] {
        let src = format!("draw text([0,0],{{{expr}}}) {format};");
        let fig = compile_with(&src, &vars).unwrap();
        let [Item::Text { text, .. }] = fig.items.as_slice() else {
            panic!("{src}")
        };
        assert_eq!(text, want, "{src}");
    }
    let fig = compile_with("draw math([0,0],@n, decimals=0);", &vars).unwrap();
    assert!(matches!(&fig.items[0],Item::Math{latex,..} if latex=="9007199254740993"));
}

#[test]
fn label_type_errors_name_the_expression_value() {
    for (src, message) in [
        ("[1,2]", "list"),
        ("null", "null"),
        ("true", "bool"),
        ("1/0", "finite"),
        ("sqrt(-1)", "finite"),
    ] {
        let source = format!("draw text([0,0],{src});");
        let error = &compile(&source).unwrap_err()[0];
        assert_eq!((error.line, error.col), (1, 6), "{src}: {error}");
        assert!(error.msg.contains(message), "{src}: {error}");
    }
}

#[test]
fn state_transitions_keep_their_text_and_color_when_iterating_rows() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills/helixlang/templates/ex-stress-05-states.hxs");
    let source = std::fs::read_to_string(path).unwrap();
    let fig = compile(&source).unwrap();
    for (label, x, y, ink) in [
        ("提交", 240., 262., "accent"),
        ("退回", 240., 152., "miss"),
        ("通过", 402., 216., "warm"),
    ] {
        let hits = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text {
                    text, pos, color, ..
                } if text == label => Some((*pos, *color)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            hits,
            [(
                helixlang::P::new(x, y),
                helixlang::palette::get(ink).unwrap()
            )],
            "{label}"
        );
    }
}
