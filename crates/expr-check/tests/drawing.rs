//! Exercise the same expression slices with the drawing compiler and the prototype.
use helix_expr::{
    Kind,
    Value::{self, *},
    parse_with_functions,
};
use helixlang::{Font, Item, Var, Vars, compile_with, record};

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
                result,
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
    let vars: Vars = [
        ("行".into(), Var::Record(record([("数", Var::Num(3.))]))),
        ("偏移".into(), Var::Num(2.)),
        ("label".into(), Var::Text("abc".into())),
    ]
    .into_iter()
    .collect();
    for expr in [
        "$行:数 + $偏移",
        "$行:数 / $偏移",
        "$行:数 / 0",
        "width($label,10)",
        "$行:数 - $行:数 + $偏移",
    ] {
        let src =
            format!("point (0,0) name=a;\nlet 结果 = {expr};\ncircle ($结果,0) r=1;");
        let old = compile_with(&src, &vars);
        let new = hxs_eval(expr, &vars);
        match (old, new) {
            (Ok(fig), Ok(Float(x))) => {
                assert_eq!(fig.number("结果"), Some(x));
                assert!(
                    matches!(fig.items[0],Item::Circle{center,..} if center.x==x as f32)
                );
            }
            (Err(diags), Ok(Float(x))) => {
                assert_eq!(x, f64::INFINITY);
                assert_eq!(diags[0].msg, "Division by zero");
                let col = "let 结果 = ".chars().count()
                    + expr[..expr.find('/').unwrap()].chars().count()
                    + 1;
                assert_eq!((diags[0].line, diags[0].col), (2, col as u32));
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn separate_marker_instances() {
    let scale = helix_expr::parse("2 as @scale; size=>@size*@scale")
        .unwrap()
        .bind(&[])
        .unwrap();
    let radius = scale.capture(&[]).unwrap();
    let mut library = helixlang::Library::default();
    for (name, size) in [("small", 2), ("large", 4)] {
        let Int(r) = radius.call(Int(size)).unwrap() else {
            panic!("expected radius")
        };
        let body = helixlang::substitute_with(
            include_str!("marker.hxs"),
            &[("radius".into(), Var::Num(r as f64))]
                .into_iter()
                .collect(),
            Font::builtin(),
        )
        .unwrap();
        library.register_pic(name, &body).unwrap();
    }
    for (first, second, radii) in [
        ("small", "large", [4., 8.]),
        ("large", "small", [8., 4.]),
        ("small", "small", [4., 4.]),
    ] {
        let source = format!(
            "usepic {first} at=(10,0) name=a; usepic {second} at=(40,0) name=b;"
        );
        let fig = library
            .compile(&source, &Vars::new(), Font::builtin())
            .unwrap();
        assert!(fig.number("scale").is_none());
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
    let inputs = [input(&row, &Vars::new())];
    let program = helix_expr::parse("[first(@r),@r:子:id,lookup(@r,'子'):id]")
        .unwrap()
        .bind(&["r"])
        .unwrap();
    for q in [&program, &program.optimized()] {
        assert_eq!(
            q.eval(&inputs),
            Ok(List(vec![
                List(vec![Text("a".into()), Float(2.)]),
                Text("001".into()),
                Text("001".into()),
            ]))
        );
    }
}

#[test]
fn ordered_records() {
    let row =
        |x, id: &str| record([("位置", Var::Num(x)), ("id", Var::Text(id.into()))]);
    let rows = vec![row(2., "003"), row(1., "002"), row(1., "001")];
    let vars: Vars = [("rows".into(), Var::Records(rows))].into_iter().collect();
    let fig=compile_with("let ordered=sort($rows,位置); let n=count($ordered); let first=item($ordered,0); text (0,0) $first:id;",&vars).unwrap();
    let Var::Records(sorted) = &fig.lets["ordered"] else {
        panic!("expected records")
    };
    let ids = sorted
        .iter()
        .map(|r| match &r["id"] {
            Var::Text(s) => Text(s.clone()),
            _ => panic!("expected identifier"),
        })
        .collect::<Vec<_>>();
    let program = helix_expr::parse(
        "@rows | sort_by(r=>@r:位置) | map(r=>@r:id) as @sorted;
         [count(@sorted),first(@sorted),@sorted]",
    )
    .unwrap()
    .bind(&["rows"])
    .unwrap();
    let args = [input(&vars["rows"], &vars)];
    assert_eq!(fig.number("n"), Some(3.));
    assert_eq!(
        ids,
        [Text("002".into()), Text("001".into()), Text("003".into())]
    );
    assert_eq!(
        program.eval(&args),
        Ok(List(vec![Int(3), ids[0].clone(), List(ids)]))
    );
}

fn input(v: &Var, vars: &Vars) -> Value {
    let row = |r: &Vars| {
        List(
            r.iter()
                .map(|(k, v)| List(vec![Text(k.clone()), input(v, vars)]))
                .collect(),
        )
    };
    match v {
        Var::Num(n) => Float(*n),
        Var::Text(s) => Text(helixlang::interpolate(s, vars).unwrap()),
        Var::Record(r) => row(r),
        Var::Records(rows) => List(rows.iter().map(row).collect()),
        _ => panic!("unsupported input"),
    }
}

// Only the dollar before a group changes the byte offsets of later tokens.
fn hxs_eval(source: &str, vars: &Vars) -> Result<Value, helix_expr::Error> {
    helixlang::calc_syntax::parse(source).unwrap();
    let mut mapped = String::new();
    let mut offsets = vec![0];
    let values: Vec<_> = vars.values().map(|v| input(v, vars)).collect();
    let names: Vec<_> = vars.keys().map(String::as_str).collect();
    for (start, ch) in source.char_indices() {
        if ch == '$' && source[start..].starts_with("$(") {
            *offsets.last_mut().unwrap() = start + 1;
            continue;
        }
        mapped.push(if ch == '$' { '@' } else { ch });
        offsets.extend(start + 1..=start + ch.len_utf8());
    }
    parse_with_functions(&mapped, &[("width", 2), ("sin", 1), ("cos", 1), ("tan", 1)])
        .and_then(|tree| tree.bind(&names))
        .and_then(|p| {
            let mut host = |name: &str, args: &[Value]| match (name, args) {
                ("width", [Text(s), Int(size)]) => {
                    Ok(Float(f64::from(Font::builtin().width(s, *size as f32))))
                }
                ("sin", [Float(x)]) => Ok(Float(x.to_radians().sin())),
                ("cos", [Float(x)]) => Ok(Float(x.to_radians().cos())),
                ("tan", [Float(x)]) => {
                    let (s, c) = x.to_radians().sin_cos();
                    if c.abs() < 1e-6 {
                        Err(Kind::Domain)
                    } else {
                        Ok(Float(s / c))
                    }
                }
                _ => Err(Kind::Type),
            };
            let result = p.eval_with(&values, &mut host);
            assert_eq!(
                result,
                p.optimized().eval_with(&values, &mut host),
                "{source}"
            );
            result
        })
        .map_err(|mut e| {
            e.span = offsets[e.span.start]..offsets[e.span.end];
            e
        })
}

#[test]
fn each_interpolation_and_units() {
    let src = "point (0,0) name=a; point (100,0) name=b; point (a ! 1cm ! b) name=unit;\neach $x in (2), (5) { let 偏移=$( $x + 3 ); circle ($( $偏移 * 2 ),60) r=1; }";
    let fig = compile_with(src, &Vars::new()).unwrap();
    let helixlang::Place::Point(unit) = fig.names["unit"] else {
        panic!("expected a point")
    };
    let mut expressions = src
        .split("$(")
        .skip(1)
        .map(|s| s.split_once(')').unwrap().0);
    let local = expressions.next().unwrap();
    let position = expressions.next().unwrap();
    for (i, x) in [2., 5.].into_iter().enumerate() {
        let mut vars: Vars = [("x".into(), Var::Num(x))].into_iter().collect();
        let Float(offset) = hxs_eval(local, &vars).unwrap() else {
            panic!("expected a number")
        };
        vars.insert("偏移".into(), Var::Num(offset));
        let Float(x) = hxs_eval(position, &vars).unwrap() else {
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
    let source = include_str!("../../../docs/tutorials/01-a-unit-circle.hxs");
    let mut vars = Vars::new();
    let fig = compile_with(source, &vars).unwrap();
    for line in source.lines().filter_map(|line| line.strip_prefix("let ")) {
        let (name, rhs) = line.split_once(" = ").unwrap();
        let expr = rhs.split_once(';').unwrap().0;
        let value = match hxs_eval(expr, &vars).unwrap() {
            Int(i) => i as f64,
            Float(x) => x,
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(fig.number(name), Some(value), "{line}");
        vars.insert(name.into(), Var::Num(value));
    }
    assert_eq!(vars.len(), 28);
}

#[test]
fn numeric_truth_and_eager_operands_are_host_rules() {
    let vars = Vars::new();
    let fig = compile_with("let n=(2 < 3) * 4; let f=2 && -1;", &vars).unwrap();
    assert_eq!(fig.number("n"), Some(4.));
    assert_eq!(fig.number("f"), Some(1.));
    let eval = |expr: &str| {
        helix_expr::parse(expr)
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval(&[])
    };
    assert_eq!(eval("(2 < 3) * 4").unwrap_err().kind, Kind::Type);
    assert_eq!(eval("2 and -1"), Ok(Bool(true)));
    let expr = "(1 > 2) && (1 / 0 > 0)";
    assert!(
        compile_with(&format!("let x={expr};"), &vars).unwrap_err()[0]
            .msg
            .contains("Division by zero")
    );
    assert_eq!(
        helix_expr::parse(&expr.replace("&&", "and"))
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval(&[]),
        Ok(Bool(false))
    );
}

#[test]
fn second_copy_reports_the_original_operator() {
    let expr = "$宽 + 10 / $宽";
    let prefix = "  circle ($( ";
    let src = format!("each $宽 in (2), (0) {{\n{prefix}{expr} ),0) r=1;\n}}");
    let diags = compile_with(&src, &Vars::new()).unwrap_err();
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].msg, "Division by zero");
    let row = |n| [("宽".into(), Var::Num(n))].into_iter().collect();
    assert_eq!(hxs_eval(expr, &row(2.)), Ok(Float(7.)));
    assert_eq!(hxs_eval(expr, &row(0.)), Ok(Float(f64::INFINITY)));
    let col =
        prefix.chars().count() + expr[..expr.find('/').unwrap()].chars().count() + 1;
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
    let fig =
        compile_with("circle ($( $rows:position - $start ),0) r=1;", &vars).unwrap();
    let positions = helix_expr::parse("map(@rows,r=>@r:position)")
        .unwrap()
        .bind(&["rows"])
        .unwrap()
        .eval(&[input(&vars["rows"], &vars)])
        .unwrap();
    let p = helix_expr::parse("@positions | map(p => @p - @start)")
        .unwrap()
        .bind(&["positions", "start"])
        .unwrap();
    let xs = p.eval(&[positions, input(&vars["start"], &vars)]).unwrap();
    assert_eq!(xs, List(vec![Float(0.), Float(3.), Float(10.)]));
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
    shared::check(
        input(&rows, &Vars::new()),
        [Float(1.), Text(String::new()), Float(9007199254740992.)],
        Float(2.),
    );
}

mod shared;

#[test]
fn expression_boundary_preserves_opacity_and_math() {
    let vars: Vars = [("x".into(), Var::Num(3.))].into();
    let source = r#"line (0,0) ($( $x * 2 ),0) stroke=gap@0.55;
math ($x,10) "y=2x" size=12;"#;
    let old = compile_with(source, &vars).unwrap();
    let p = helix_expr::parse("@x * 2").unwrap().bind(&["x"]).unwrap();
    let Float(end) = p.eval(&[input(&vars["x"], &vars)]).unwrap() else {
        panic!("expected a coordinate")
    };
    let resolved = source.replace("$( $x * 2 )", &end.to_string());
    let new = compile_with(&resolved, &vars).unwrap();
    assert_eq!(helixlang::svg::to_svg(&old), helixlang::svg::to_svg(&new));
}

#[test]
fn drawing_host_can_combine_standard_and_geometry_functions() {
    use helix_expr::{parse_with_registry, standard};
    let source = "print(version(),width('abc',10))";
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
        assert_eq!(result, Ok(Float(width)));
        assert_eq!(output, format!("drawing-test {width}\n"));
    }
}

#[test]
fn consecutive_pluses_in_arithmetic_and_paths() {
    for (src, want) in [
        ("1++2", 3),
        ("1 ++ 2", 3),
        ("1 + +2", 3),
        ("1+++2", 3),
        ("++2", 2),
    ] {
        let vars = Vars::new();
        assert_eq!(hxs_eval(src, &vars), Ok(Int(want)), "{src}");
        let drawing =
            format!("let x = {src}; circle ($x,0) r=1; line (0,0) ++($x,0) ++(0,1);");
        let fig = compile_with(&drawing, &vars).unwrap();
        let Item::Circle { center, .. } = fig.items[0] else {
            panic!("expected circle")
        };
        assert_eq!(center.x, want as f32, "{src}");
    }
}
