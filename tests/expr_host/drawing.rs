//! Compare production HXS with the standalone evaluator, including its optimized plan.
use helixexpr::{
    Kind,
    Value::{self, *},
    parse_with_functions,
};
use helixlang::{Font, Item, Var, Vars, compile_with, record};

#[test]
fn closures_cross_the_drawing_boundary_in_both_directions() {
    let setup = helixexpr::parse("10 as @base; (x => @x + @base) as @shift;")
        .unwrap()
        .bind(&[])
        .unwrap();
    let output = setup.eval_bindings(&[]).unwrap();
    assert_eq!(output.result, None);
    let vars =
        Vars::from([("shift".into(), Var::from(output.bindings["shift"].clone()))]);
    let figure = compile_with(
        "20 as @base; (x => @shift(@x) + @base) as @f;
         30 as @base; draw circle([@f(2),0],1);",
        &vars,
    )
    .unwrap();
    assert!(matches!(figure.items[0], Item::Circle { center, .. } if center.x == 32.));
    assert!(!figure.bindings.contains_key("shift"));

    let call = helixexpr::parse("@f(3)").unwrap().bind(&["f"]).unwrap();
    let f: &helixlang::expr::Value = &figure.bindings["f"];
    assert_eq!(call.eval(std::slice::from_ref(f)), Ok(Some(Int(33))));
}

#[test]
fn width_is_lazy_and_called_once() {
    let mut calls = 0;
    let mut width = |name: &str, args: &[Value]| {
        assert_eq!(name, "width");
        calls += 1;
        let [Text(label), Int(size)] = args else {
            return Err(Kind::Type);
        };
        Ok(Float(f64::from(Font::builtin().width(label, *size as f32))))
    };
    let tree =
        parse_with_functions("if(@flag,width(@label,10) | abs(),0)", &[("width", 2)])
            .unwrap();
    let p = tree.bind(&["flag", "label"]).unwrap();
    for q in [&p, &p.optimized()] {
        for flag in [true, false] {
            let result = q
                .eval_with(&[Bool(flag), Text("abc".into())], &mut width)
                .unwrap();
            assert_eq!(
                result.expect("width result"),
                if flag {
                    Float(f64::from(Font::builtin().width("abc", 10.)))
                } else {
                    Int(0)
                }
            );
        }
    }
    assert_eq!(calls, 2);
}

#[test]
fn original_expression_spans() {
    let vars = Vars::from([
        ("行".into(), Var::Record(record([("数", Var::Num(3.))]))),
        ("偏移".into(), Var::Num(2.)),
        ("label".into(), Var::Text("abc".into())),
    ]);
    for expr in [
        "@行:数 + @偏移",
        "@行:数 / @偏移",
        "width(@label,10)",
        "@行:数 - @行:数 + @偏移",
    ] {
        let src = format!(
            "draw point([0,0],'a');\n{expr} as @结果;\ndraw circle([@结果,0],1);"
        );
        let fig = compile_with(&src, &vars).unwrap();
        let x = standalone(expr, &vars).unwrap().as_f64().unwrap();
        assert_eq!(fig.number("结果"), Some(x));
        assert!(matches!(fig.items[0],Item::Circle{center,..} if center.x==x as f32));
    }
    for expr in [
        "@行:数 + @缺失",
        "@行:数 + item([1],3)",
        "int('中文') + 1",
        "max(@偏移,@行:数)++2",
    ] {
        let src = format!("draw point([0,0],'a');\ndraw circle([{expr}, 0],1);");
        let e = standalone(expr, &vars).unwrap_err();
        let d = &compile_with(&src, &vars).unwrap_err()[0];
        let col = 14 + expr[..e.span.start].chars().count() as u32;
        assert_eq!((d.line, d.col), (2, col), "{expr}: {d:?}");
    }
}

#[test]
fn separate_marker_instances() {
    let scale = helixexpr::parse("2 as @scale; size=>@size*@scale")
        .unwrap()
        .bind(&[])
        .unwrap();
    let radius = scale.capture(&[]).unwrap();
    let mut library = helixlang::Library::default();
    for (name, size) in [("small", 2), ("large", 4)] {
        let Int(r) = radius.call(Int(size)).unwrap() else {
            panic!("expected radius")
        };
        library
            .register_pic_with(
                name,
                include_str!("marker.hxs"),
                &Vars::from([("radius".into(), Var::Num(r as f64))]),
                Font::builtin(),
            )
            .unwrap();
    }
    for (first, second, radii) in [
        ("small", "large", [4., 8.]),
        ("large", "small", [8., 4.]),
        ("small", "small", [4., 4.]),
    ] {
        let source = format!(
            "draw usepic('{first}', at=[10,0], name='a'); draw usepic('{second}', at=[40,0], name='b');"
        );
        let fig = library
            .compile(&source, &Vars::new(), Font::builtin())
            .unwrap();
        assert!(fig.bindings.is_empty());
        for (i, item) in fig.items.iter().enumerate() {
            assert!(
                matches!(item,Item::Circle{center,r,..} if center.x==[10.,40.][i]&&*r==radii[i])
            );
        }
        assert_eq!(fig.items.len(), 2);
        assert!(helixlang::compile(&source).is_err());
    }
}

#[test]
fn nested_records_follow_hxs_key_order() {
    let child = Var::Record(record([("id", Var::Text("001".into()))]));
    let row = Var::Record(record([("子", child), ("a", Var::Num(2.))]));
    let inputs = [input(&row)];
    let fig = compile_with(
        "draw text([0,0],@r:子:id); draw text([0,10],lookup(@r,'子'):id);",
        &Vars::from([("r".into(), row)]),
    )
    .unwrap();
    assert!(
        matches!(&fig.items[..],[Item::Text{text:a,..},Item::Text{text:b,..}] if a=="001" && a==b)
    );
    let program = helixexpr::parse("[first(@r),@r:子:id,lookup(@r,'子'):id]")
        .unwrap()
        .bind(&["r"])
        .unwrap();
    for q in [&program, &program.optimized()] {
        assert_eq!(
            q.eval(&inputs),
            Ok(Some(List(
                [
                    List([Text("a".into()), Float(2.)].into()),
                    Text("001".into()),
                    Text("001".into()),
                ]
                .into()
            )))
        );
    }
}

#[test]
fn ordered_records() {
    let row =
        |x, id: &str| record([("位置", Var::Num(x)), ("id", Var::Text(id.into()))]);
    let rows = vec![row(2., "003"), row(1., "002"), row(1., "001")];
    let vars: Vars = [("rows".into(), Var::Records(rows))].into_iter().collect();
    let fig=compile_with("@rows | sort_by(r=>@r:位置) as @ordered; count(@ordered) as @n; each @ordered as @r { draw text([0,0],@r:id); }",&vars).unwrap();
    let ids = fig
        .items
        .iter()
        .map(|item| match item {
            Item::Text { text, .. } => Text(text.as_str().into()),
            _ => panic!("expected identifier"),
        })
        .collect::<Vec<_>>();
    let program = helixexpr::parse(
        "@rows | sort_by(r=>@r:位置) | map(r=>@r:id) as @sorted;
         [count(@sorted),first(@sorted),@sorted]",
    )
    .unwrap()
    .bind(&["rows"])
    .unwrap();
    let args = [input(&vars["rows"])];
    assert_eq!(fig.number("n"), Some(3.));
    assert_eq!(
        ids,
        [Text("002".into()), Text("001".into()), Text("003".into())]
    );
    assert_eq!(
        program.eval(&args),
        Ok(Some(List(
            [Int(3), ids[0].clone(), List(ids.into())].into()
        )))
    );
}

fn input(v: &Var) -> Value {
    let row = |r: &Vars| {
        List(
            r.iter()
                .map(|(k, v)| List([Text(k.clone().into()), input(v)].into()))
                .collect(),
        )
    };
    match v {
        Var::Value(value) => value.clone(),
        Var::Num(n) => Float(*n),
        Var::Text(s) => Text(s.as_str().into()),
        Var::Record(r) => row(r),
        Var::Records(rows) => List(rows.iter().map(row).collect()),
        _ => panic!("unsupported input"),
    }
}

// Recreate the drawing-only functions used by the independent reference program.
// Common functions, in particular the radian trigonometric functions, are untouched.
fn standalone(source: &str, vars: &Vars) -> Result<Value, helixexpr::Error> {
    let values: Vec<_> = vars.values().map(input).collect();
    let names: Vec<_> = vars.keys().map(String::as_str).collect();
    let program =
        parse_with_functions(source, &[("width", 2), ("rad", 1)])?.bind(&names)?;
    let mut host = |name: &str, args: &[Value]| match (name, args) {
        ("width", [Text(label), Int(size)]) => {
            Ok(Float(f64::from(Font::builtin().width(label, *size as f32))))
        }
        ("rad", [x]) => Ok(Float(
            x.as_f64()
                .filter(|v| v.is_finite())
                .ok_or(Kind::Domain)?
                .to_radians(),
        )),
        _ => Err(Kind::Type),
    };
    let result = program.eval_with(&values, &mut host);
    assert_eq!(
        result,
        program.optimized().eval_with(&values, &mut host),
        "{source}"
    );
    result.map(|v| v.expect("a value expression"))
}

#[test]
fn each_interpolation_and_units() {
    let local = "@x + 3";
    let position = "@偏移 * 2";
    let src = format!(
        "draw point([0,0],'a'); draw point([100,0],'b'); draw point(toward('a','b',60),'unit');\neach [2,5] as @x {{ {local} as @偏移; draw circle([{position},60],1); }}"
    );
    let fig = compile_with(&src, &Vars::new()).unwrap();
    let helixlang::Place::Point(unit) = fig.names["unit"] else {
        panic!("expected a point")
    };
    for (i, x) in [2., 5.].into_iter().enumerate() {
        let mut vars: Vars = [("x".into(), Var::Num(x))].into_iter().collect();
        let Float(offset) = standalone(local, &vars).unwrap() else {
            panic!("expected a number")
        };
        vars.insert("偏移".into(), Var::Num(offset));
        let Float(x) = standalone(position, &vars).unwrap() else {
            panic!("expected a coordinate")
        };
        let Item::Circle { center, .. } = fig.items[i] else {
            panic!("expected circle")
        };
        assert_eq!(center.x, x as f32);
        assert!((center.y - unit.x).abs() < 0.00001);
    }
}

#[test]
fn unit_circle_bindings() {
    let source = include_str!("../../docs/tutorials/01-a-unit-circle.hxs");
    let mut vars = Vars::new();
    let fig = compile_with(source, &vars).unwrap();
    let mut drawing = String::new();
    for line in source.lines() {
        // Evaluate the tutorial's top-level bindings one line at a time.
        let statement = line.split("//").next().unwrap().trim_end();
        let Some((expr, name)) = statement
            .strip_suffix(';')
            .and_then(|s| s.split_once(" as @"))
        else {
            drawing.push_str(line);
            drawing.push('\n');
            continue;
        };
        let value = if expr.starts_with("options(") {
            helixlang::execute_with(expr, &vars)
                .unwrap()
                .result
                .unwrap()
        } else {
            standalone(expr, &vars).unwrap()
        };
        assert_eq!(fig.bindings[name], value, "{line}");
        assert_eq!(fig.number(name), value.as_f64(), "{line}");
        vars.insert(name.into(), Var::Value(value));
    }
    assert_eq!(vars.keys().filter(|k| fig.number(k).is_some()).count(), 28);
    assert_eq!(vars.len(), 32);
    assert_eq!(fig.bindings["tanBase"], List([Int(380), Int(270)].into()));
    let actual = compile_with(&drawing, &vars).unwrap();
    assert_eq!(
        helixlang::svg::to_svg(&actual),
        helixlang::svg::to_svg(&fig)
    );
}

#[test]
fn truth_values_and_laziness_are_shared() {
    let vars = Vars::new();
    for (expr, expected) in [
        ("2 and -1", true),
        ("1 != 2", true),
        ("(1>2) and int('bad')", false),
    ] {
        assert_eq!(standalone(expr, &vars), Ok(Bool(expected)));
        let fig = compile_with(&format!("{expr} as @v;"), &vars).unwrap();
        assert_eq!(fig.bindings["v"], helixlang::expr::Value::Bool(expected));
        assert_eq!(fig.number("v"), None);
    }
    for expr in ["(2<3)*4", "2 && -1", "false or @unbound"] {
        let error = standalone(expr, &vars).unwrap_err();
        let diagnostic = &compile_with(&format!("{expr} as @n;"), &vars).unwrap_err()[0];
        assert_eq!(
            diagnostic.col as usize,
            expr[..error.span.start].chars().count() + 1,
            "{expr}: {diagnostic:?}"
        );
    }
}

#[test]
fn second_copy_reports_the_original_call() {
    let expr = "@宽 + item([10],@宽)";
    let prefix = "  draw circle([";
    let src = format!("each [0,2] as @宽 {{\n{prefix}{expr},0],1);\n}}");
    let diags = compile_with(&src, &Vars::new()).unwrap_err();
    assert_eq!(diags.len(), 1);
    let row = |n| Vars::from([("宽".into(), Var::Num(n))]);
    assert_eq!(standalone(expr, &row(0.)), Ok(Float(10.)));
    let e = standalone(expr, &row(2.)).unwrap_err();
    assert_eq!(e.kind, Kind::Bounds);
    let col = prefix.chars().count() + expr[..e.span.start].chars().count() + 1;
    assert_eq!((diags[0].line, diags[0].col), (2, col as u32));
}

#[test]
fn genomic_offsets_before_coordinate_conversion() {
    let rows = helixlang::table::read("position\n180000000\n180000003\n180000010\n")
        .unwrap()
        .rows;
    let vars: Vars = [
        ("rows".into(), rows),
        ("start".into(), Var::Num(180000000.)),
    ]
    .into();
    let fig = compile_with(
        "each @rows as @r { draw circle([@r:position - @start,0],1); }",
        &vars,
    )
    .unwrap();
    let positions = helixexpr::parse("map(@rows,r=>@r:position)")
        .unwrap()
        .bind(&["rows"])
        .unwrap()
        .eval(&[input(&vars["rows"])])
        .unwrap()
        .expect("positions");
    let p = helixexpr::parse("@positions | map(p => @p - @start)")
        .unwrap()
        .bind(&["positions", "start"])
        .unwrap();
    let xs = p.eval(&[positions, input(&vars["start"])]).unwrap();
    assert_eq!(xs, Some(List([Float(0.), Float(3.), Float(10.)].into())));
    assert_eq!(fig.items.len(), 3);
    for (item, x) in fig.items.iter().zip([0., 3., 10.]) {
        assert!(matches!(item,Item::Circle{center,..} if center.x==x));
    }
}

// tools/check_tva_expr.py reads the same file with tva's per-cell inference.
#[test]
fn table_inference_precedes_expression_binding() {
    let rows = helixlang::table::read(include_str!("inputs.tsv"))
        .unwrap()
        .rows;
    super::shared::check(
        input(&rows),
        [Float(1.), Text("".into()), Float(9007199254740992.)],
        Float(2.),
    );
}

#[test]
fn expression_boundary_preserves_opacity_and_math() {
    let vars: Vars = [("x".into(), Var::Num(3.))].into();
    let source = r#"draw line([0,0],[@x * 2,0], stroke=alpha('gap',0.55));
draw math([@x,10],"y=2x", size=12);"#;
    let old = compile_with(source, &vars).unwrap();
    let p = helixexpr::parse("@x * 2").unwrap().bind(&["x"]).unwrap();
    let Some(Float(end)) = p.eval(&[input(&vars["x"])]).unwrap() else {
        panic!("expected a coordinate")
    };
    let resolved = source.replace("@x * 2", &end.to_string());
    let new = compile_with(&resolved, &vars).unwrap();
    assert_eq!(helixlang::svg::to_svg(&old), helixlang::svg::to_svg(&new));
}

#[test]
fn standalone_host_can_opt_into_io_but_drawing_cannot() {
    use helixexpr::{parse_with_registry, standard};
    let source = "print(version(),width('abc',10))";
    assert!(helixlang::compile(&format!("{source} as @x;")).is_err());
    let p = parse_with_registry(source, |name| match name {
        "width" => Some(2..=2),
        _ => standard::arity(name),
    })
    .unwrap()
    .bind(&[])
    .unwrap();
    let width = f64::from(Font::builtin().width("abc", 10.));
    for q in [&p, &p.optimized()] {
        let mut output = String::new();
        let mut env = standard::Environment::new("drawing-test", |_, line| {
            output.push_str(line);
            Ok(())
        });
        let result = q.eval_with(&[], &mut |name, args| match (name, args) {
            ("width", [Text(s), Int(size)]) => {
                Ok(Float(f64::from(Font::builtin().width(s, *size as f32))))
            }
            _ => env.call(name, args),
        });
        drop(env);
        assert_eq!(result, Ok(Some(Float(width))));
        assert_eq!(output, format!("drawing-test {width}\n"));
    }
}

#[test]
fn adjacent_signs_in_arithmetic_and_paths() {
    for (src, want) in [
        ("1++2", 3),
        ("1 ++ 2", 3),
        ("1 + +2", 3),
        ("1+++2", 3),
        ("++2", 2),
        ("1--2", 3),
        ("1 -- 2", 3),
        ("--2", 2),
        ("1 - -2", 3),
    ] {
        let vars = Vars::new();
        let drawing = format!(
            "{src} as @x; draw circle([@x,0],1); draw line([0,0],advance([@x,0]),advance([0,1]));"
        );
        if let Some(at) = src.find("++").or_else(|| src.find("--")) {
            let error = standalone(src, &vars).unwrap_err();
            assert_eq!(
                (error.kind, error.span),
                (Kind::Syntax, at..at + 2),
                "{src}"
            );
            let d = &compile_with(&drawing, &vars).unwrap_err()[0];
            assert_eq!(d.col as usize, at + 1, "{src}: {d:?}");
            continue;
        }
        assert_eq!(standalone(src, &vars), Ok(Int(want)), "{src}");
        let fig = compile_with(&drawing, &vars).unwrap();
        let Item::Circle { center, .. } = fig.items[0] else {
            panic!("expected circle")
        };
        assert_eq!(center.x, want as f32, "{src}");
    }
}

#[test]
fn binding_terminator_is_outside_the_value_expression() {
    let rhs = "max(2,3)";
    let src = format!("{rhs} as @x; draw circle([@x,0],1);");
    let fig = compile_with(&src, &Vars::new()).unwrap();
    assert_eq!(fig.number("x"), Some(3.));
    assert_eq!(standalone(rhs, &Vars::new()), Ok(Int(3)));
    assert!(helixlang::compile("draw circle([max(2,3);,0],1);").is_err());
    for (source, expected) in [
        ("max(2,3)", Some(Int(3))),
        ("max(2,3);", None),
        ("max(2,3); null", Some(Null)),
    ] {
        let p = helixexpr::parse(source).unwrap().bind(&[]).unwrap();
        for q in [&p, &p.optimized()] {
            assert_eq!(q.returns_value(), expected.is_some());
            assert_eq!(q.eval(&[]), Ok(expected.clone()), "{source}");
        }
    }
}

#[test]
fn nested_arguments_stay_inside_their_coordinate() {
    let vars: Vars = [("宽".into(), Var::Num(5.))].into();
    let x = "max(@宽, min(8, 10))";
    let y = "min(6, max(2, @宽))";
    let src = format!("draw circle([{x},{y}],1);");
    let fig = compile_with(&src, &vars).unwrap();
    let Item::Circle { center, .. } = fig.items[0] else {
        panic!("expected circle")
    };
    assert_eq!((center.x, center.y), (8., 5.));
    assert_eq!(standalone(x, &vars), Ok(Int(8)));
    assert_eq!(standalone(y, &vars), Ok(Float(5.)));
    let raw = compile_with(
        "draw circle([len(q(abc,defg)), min(6,max(2,@宽))],1);",
        &vars,
    )
    .unwrap();
    assert_eq!(helixlang::svg::to_svg(&raw), helixlang::svg::to_svg(&fig));
    let p =
        helixexpr::parse("[['宽',@宽]] as @r; [len(q(abc,defg)), min(6,max(2,@r:宽))]")
            .unwrap()
            .bind(&["宽"])
            .unwrap();
    for q in [&p, &p.optimized()] {
        let Some(List(pair)) = q.eval(&[Float(5.)]).unwrap() else {
            panic!("expected coordinates")
        };
        let [Int(x), Float(y)] = pair.as_slice() else {
            panic!("unexpected coordinates {pair:?}")
        };
        assert_eq!((*x, *y), (8, 5.));
        let resolved =
            compile_with(&format!("draw circle([{x},{y}],1);"), &vars).unwrap();
        assert_eq!(
            helixlang::svg::to_svg(&fig),
            helixlang::svg::to_svg(&resolved)
        );
    }
}

#[test]
fn radians_and_explicit_degrees_agree_with_the_reference() {
    let vars: Vars = [("角".into(), Var::Num(90.))].into();
    for expr in [
        "sin(90)",
        "sin(@角)",
        "cos(0)",
        "tan(45)",
        "rad(45)",
        "45 | rad() | tan()",
        "@角 | rad() | tan()",
        "cos(rad(@角))",
        "sin(rad(@角))",
        "sin_deg(@角)",
    ] {
        let fig = compile_with(&format!("{expr} as @n;"), &vars).unwrap();
        let Float(n) = standalone(expr, &vars).unwrap() else {
            panic!("expected angle result")
        };
        assert_eq!(fig.number("n"), Some(n), "{expr}");
    }
    let p = helixexpr::parse("sin(90)").unwrap().bind(&[]).unwrap();
    assert_eq!(p.eval(&[]), Ok(Some(Float(90f64.sin()))));
}

#[test]
fn grouped_chinese_coordinate_reports_the_original_call() {
    let mut vars: Vars = [("宽".into(), Var::Num(2.))].into();
    let expr = "(@宽 + tan(rad(@角)))";
    let prefix = "  draw circle([";
    let src = format!("each [0,'bad'] as @角 {{\n{prefix}{expr},0],1);\n}}");
    let diagnostics = compile_with(&src, &vars).unwrap_err();
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].msg.contains("`rad` requires finite numbers"));
    vars.insert("角".into(), Var::Num(0.));
    assert_eq!(standalone(expr, &vars), Ok(Float(2.)));
    vars.insert("角".into(), Var::Text("bad".into()));
    let error = standalone(expr, &vars).unwrap_err();
    let at = expr.find("rad").unwrap();
    assert_eq!((error.kind, error.span), (Kind::Domain, at..at + 3));
    let col = prefix.chars().count() + expr[..at].chars().count() + 1;
    assert_eq!((diagnostics[0].line, diagnostics[0].col), (2, col as u32));
}

#[test]
fn profile_does_not_assign_external_work_to_a_same_named_file() {
    use helixlang::{
        WorkProfile, compile_with_loader_and_profile, execute_with_profile,
    };
    let external = |name: &str| {
        let f = helixexpr::parse("x => len(range(@x))")
            .unwrap()
            .with_source_id(name)
            .bind(&[])
            .unwrap()
            .eval(&[])
            .unwrap()
            .unwrap();
        Vars::from([("f".into(), Var::from(f))])
    };
    let mut profile = WorkProfile::default();
    let font = Font::builtin();
    let result =
        execute_with_profile("@f(1000)", &external("hxs"), font, &mut profile).unwrap();
    assert_eq!(result.result, Some(Int(1000)));
    assert!(profile.unattributed >= 1000);
    assert_eq!(profile.sites.len(), 1);
    let result = compile_with_loader_and_profile(
        "main.hxs",
        "import('lib.hxs') as @local; @local(2) + @f(1000)",
        &external("lib.hxs"),
        font,
        |name| Ok(name.into()),
        |_| Ok("x => len(range(@x))".into()),
        Some(&mut profile),
    )
    .unwrap();
    assert_eq!(result.execution().result, Some(Int(1002)));
    assert_eq!(profile.budgets, 1);
    assert!(profile.unattributed >= 1000);
    assert_eq!(profile.sites[&("lib.hxs".into(), 1, 6)].visits, 1);
    assert!(execute_with_profile("(", &Vars::new(), font, &mut profile).is_err());
    assert_eq!(profile.charged, 0);
    assert!(profile.sites.is_empty());
}
