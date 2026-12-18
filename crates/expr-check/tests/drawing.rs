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
        parse_with_functions("if(flag,width(label,10) | abs(),0)", &[("width", 2)])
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
            (Err(diags), Err(e)) => {
                assert_eq!(e.kind, Kind::DivisionByZero);
                let col = "let 结果 = ".chars().count()
                    + expr[..e.span.start].chars().count()
                    + 1;
                assert_eq!((diags[0].line, diags[0].col), (2, col as u32));
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn separate_marker_instances() {
    let scale = helix_expr::parse("let scale=2; size=>size*scale")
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
fn ordered_records() {
    let row =
        |x, id: &str| record([("位置", Var::Num(x)), ("id", Var::Text(id.into()))]);
    let rows = vec![row(2., "003"), row(1., "002"), row(1., "001")];
    let vars: Vars = [("rows".into(), Var::Records(rows.clone()))]
        .into_iter()
        .collect();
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
    let keys = rows
        .iter()
        .map(|r| match r["位置"] {
            Var::Num(x) => Float(x),
            _ => panic!("expected key"),
        })
        .collect();
    let names = rows
        .iter()
        .map(|r| match &r["id"] {
            Var::Text(s) => Text(s.clone()),
            _ => panic!("expected identifier"),
        })
        .collect();
    let program=helix_expr::parse("let order = sort_by([0,1,2], i=>item(keys,i)); let sorted = map(order,i=>item(names,i)); [count(sorted),first(sorted),sorted]").unwrap().bind(&["keys","names"]).unwrap();
    let args = [List(keys), List(names)];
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

// Restrict this adapter to numeric and text references in already validated HXS.
// Map both ends of each emitted token back to the original UTF-8 byte offsets.
fn hxs_eval(source: &str, vars: &Vars) -> Result<Value, helix_expr::Error> {
    helixlang::calc_syntax::parse(source).unwrap();
    let mut mapped = String::new();
    let mut offsets = vec![0];
    let mut values = Vec::new();
    let mut names = Vec::new();
    let mut chars = source.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if ch == '$' && chars.peek().is_some_and(|(_, c)| *c == '(') {
            *offsets.last_mut().unwrap() = start + 1;
            continue;
        }
        if ch != '$' {
            mapped.push(ch);
            offsets.extend(start + 1..=start + ch.len_utf8());
            continue;
        }
        while chars
            .next_if(|(_, c)| c.is_alphanumeric() || matches!(c, '_' | ':'))
            .is_some()
        {}
        let end = chars.peek().map_or(source.len(), |x| x.0);
        let name = &source[start + 1..end];
        let v = if let Some((row, field)) = name.split_once(':') {
            let Var::Record(r) = &vars[row] else {
                panic!("expected a row")
            };
            &r[field]
        } else {
            &vars[name]
        };
        values.push(match v {
            Var::Num(n) => Float(*n),
            Var::Text(s) => Text(helixlang::interpolate(s, vars).unwrap()),
            _ => panic!("unsupported input"),
        });
        let key = format!("_{}", values.len());
        offsets.extend(std::iter::repeat_n(start, key.len() - 1));
        offsets.push(end);
        mapped.push_str(&key);
        names.push(key);
    }
    let names = names.iter().map(String::as_str).collect::<Vec<_>>();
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
    for expr in ["(2 < 3) * 4", "2 && -1"] {
        assert_eq!(
            helix_expr::parse(&expr.replace("&&", "and"))
                .unwrap()
                .bind(&[])
                .unwrap()
                .eval(&[])
                .unwrap_err()
                .kind,
            Kind::Type
        );
    }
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
    let error = hxs_eval(expr, &row(0.)).unwrap_err();
    assert_eq!(error.kind, Kind::DivisionByZero);
    assert_eq!(&expr[error.span.clone()], "/");
    let col = prefix.chars().count() + expr[..error.span.start].chars().count() + 1;
    assert_eq!((diags[0].line, diags[0].col), (2, col as u32));
}
