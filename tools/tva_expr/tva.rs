mod shared;
use helixexpr::Value::*;
use tva::libs::expr::{eval_expr, runtime::value::Value as T};

fn association_row(names: &[String], fields: &[String]) -> helixexpr::Value {
    assert_eq!(names.len(), fields.len());
    List(
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                // A name alone would always select the first duplicate.
                let value = eval_expr(format!("@{}", i + 1), fields, None).unwrap();
                List([Text(name.clone().into()), convert(value)].into())
            })
            .collect(),
    )
}

#[test]
fn duplicate_columns_keep_their_own_values_and_source_order() {
    let names = ["z", "x", "z"].map(String::from);
    let fields = ["", "2", "3"].map(String::from);
    let inputs = [association_row(&names, &fields)];
    let program = helixexpr::parse("[@r:z,lookup(@r,'z'),assoc(@r,'z'),@r]")
        .unwrap()
        .bind(&["r"])
        .unwrap();
    let first = List([Text("z".into()), Null].into());
    let expected = List(
        [
            Null,
            Null,
            first.clone(),
            List(
                [
                    first,
                    List([Text("x".into()), Int(2)].into()),
                    List([Text("z".into()), Int(3)].into()),
                ]
                .into(),
            ),
        ]
        .into(),
    );
    for q in [&program, &program.optimized()] {
        assert_eq!(q.eval(&inputs), Ok(Some(expected.clone())));
    }
}

#[test]
fn table_inference_precedes_expression_binding() {
    let fields = |s: &str| s.split('\t').map(String::from).collect::<Vec<_>>();
    let mut lines = include_str!("inputs.tsv").lines();
    let names = fields(lines.next().unwrap());
    let rows = lines
        .map(|line| association_row(&names, &fields(line)))
        .collect();
    shared::check(List(rows), [Int(1), Null, Int(9007199254740993)], Int(2));
}

#[test]
fn rebind_columns_and_carry_the_total_across_files() {
    let expr = helixexpr::parse("@price*2 as @price; [@price,@total+@price]").unwrap();
    let mut total = 0;
    for (headers, fields) in [
        (["price", "id"], ["100", "007"]),
        (["id", "price"], ["008", "110"]),
    ] {
        let names = headers.map(String::from);
        let row = fields.map(String::from);
        let T::Int(price) = eval_expr("@price * 2", &row, Some(&names)).unwrap() else {
            panic!("expected integer price")
        };
        let program = expr.bind(&[headers[0], headers[1], "total"]).unwrap();
        let [a, b] = fields.map(|s| Int(s.parse().unwrap()));
        let args = [a, b, Int(total)];
        let result = program.eval(&args).unwrap().expect("price and total");
        assert_eq!(program.optimized().eval(&args), Ok(Some(result.clone())));
        assert_eq!(result, List([Int(price), Int(total + price)].into()));
        let List(values) = result else { unreachable!() };
        let Int(next) = values[1] else { unreachable!() };
        total = next;
    }
    assert_eq!(total, 420);
}

fn convert(value: T) -> helixexpr::Value {
    match value {
        T::Int(i) => Int(i),
        T::Float(f) => Float(f),
        T::DateTime(dt) => DateTime(dt),
        T::Bool(b) => Bool(b),
        T::String(s) => Text(s.into()),
        T::Null => Null,
        T::List(items) => List(items.into_iter().map(convert).collect()),
        other => panic!("unexpected value {other:?}"),
    }
}

#[test]
fn shared_functions_match_tva_on_common_inputs() {
    for source in [
        "abs(-1)",
        "filter([1,2],x=>@x>1)",
        "first([])",
        "fmt('%(1:08b)',42)",
        "fmt('%(:.2)',3.125)",
        "if(true,2,3)",
        "join([1,2],',')",
        "last([1,2])",
        "len([1,2])",
        "str:lower('AB')",
        "map([1,2],x=>@x+1)",
        "max(3,5,1)",
        "min(3,5,1)",
        "range(1,4)",
        "reduce([1,2],0,(s,x)=>@s+@x)",
        "reverse([1,2])",
        "slice([1,2,3],1,end=3)",
        "sort([3,1,2])",
        "sort_by([3,1,2],x=>@x)",
        "str:split('a,b',',')",
        "sqrt(4)",
        "str:trim(' x ')",
        "str:upper('ab')",
        "int('003')",
        "float('1.25')",
        "ceil(-2.7)",
        "floor(-2.7)",
        "round(-2.5)",
        "sin(1)",
        "cos(1)",
        "tan(1)",
        "pow(2.0,3)",
        "exp(1)",
        "ln(2)",
        "log10(100)",
        "default(1,9)",
        "default(null,9)",
        "str:base64('中文')",
        "str:unbase64('5Lit5paH')",
        "str:md5('abc')",
        "str:sha256('abc')",
        "str:regex_match('a12','[0-9]+')",
        "str:regex_extract('a12','a([0-9]+)',group=1)",
        "str:regex_replace('a12','([0-9]+)','<$1>')",
        "date:parse('2024-02-29 01:02:03','%F %T')",
        "date:format(date:from_rfc3339('2024-02-29T01:02:03Z'),'%F')",
        "type(1)",
        "is_null(null)",
        "is_bool(true)",
        "is_int(1)",
        "is_float(1.5)",
        "is_string('001')",
        "is_list([])",
        "is_numeric('001')",
        "unique([2,1,2,3])",
        "contains([1,2],2)",
        "str:contains('abc','b')",
        "str:starts_with('abc','ab')",
        "str:ends_with('abc','bc')",
        "str:wordcount('one two')",
        "str:len('上海')",
        "str:substr('abc',1,length=2)",
        "str:truncate('hello world',5)",
        "str:replace('abc','b','B')",
        "take([1,2,3],2)",
        "drop([1,2,3],1)",
        "nth([1],2)",
        "replace_nth([1],0,4)",
        "is_empty([])",
        "concat([1],[2])",
        "flatten([[1],2])",
        "zip([1,2],[3])",
        "grouped([1,2,3],2)",
        "partition([1,2,3],x=>@x>1)",
        "flat_map([1,2],x=>[@x,@x])",
        "take_while([1,2,1],x=>@x<2)",
        "filter_index([1,2,3],x=>@x>1)",
    ] {
        let expected = convert(
            eval_expr(
                tva_source(source).replace("@x", "x").replace("@s", "s"),
                &[],
                None,
            )
            .unwrap(),
        );
        let p = helixexpr::parse(source).unwrap().bind(&[]).unwrap();
        for program in [&p, &p.optimized()] {
            assert_eq!(
                program.eval(&[]).unwrap().expect(source),
                expected,
                "{source}"
            );
        }
    }
}

// Restore the TVA spellings used by these fixtures. The substitutions are
// limited to the test inputs, never applied to a user's program.
fn tva_source(source: &str) -> String {
    let original = match source {
        "pow(2, 10)" => "2 ** 10",
        "pow(2, 3)" => "2 ** 3",
        "3 | first([pow(_,2)])" => "3 | first([_ ** 2])",
        "2 | first([pow(_,3)])" => "2 | first([_ ** 3])",
        "pow(2, pow(3, 2))" => "2 ** 3 ** 2",
        "pow(2, 3 * 3)" => "2 ** (3 ** 2)",
        "2 * pow(3, 2)" => "2 * 3 ** 2",
        "pow(@1, @2)" => "@1 ** @2",
        "pow(0, 3)" => "0 ** 3",
        "pow(2, 64)" => "2 ** 64",
        "pow(2, -1)" => "2 ** (-1)",
        "pow('abc', 2)" => "'abc' ** 2",
        "3.7 | range(0,_)" => "range(3.7)",
        "str:len('中文')" => "len('中文')",
        "date:from_rfc3339('not-a-datetime')" => "strftime('not-a-datetime','%Y-%m-%d')",
        _ => source,
    };
    let mut old = original
        .replace("str:len(", "char_len(")
        .replace("str:", "")
        .replace("date:parse(", "strptime(")
        .replace("date:format(", "strftime(")
        .replace(
            "date:from_rfc3339('2024-03-15T14:30:00Z') | strftime(",
            "strftime('2024-03-15T14:30:00Z',",
        )
        .replace(
            "date:from_rfc3339('2024-02-29T01:02:03Z')",
            "'2024-02-29T01:02:03Z'",
        );
    for key in ["length=", "group=", "step=", "end=", "suffix="] {
        old = old.replace(key, "");
    }
    if old.contains("str(") {
        let scalar = regex::Regex::new(r"\bstr\((@?\w+)\)").unwrap();
        old = scalar.replace_all(&old, "$1").into_owned();
    }
    for op in ["eq", "ne", "lt", "le", "gt", "ge"] {
        if original.contains(&format!("str:{op}(")) {
            let (start, args) = old.split_once(&format!("{op}(")).unwrap();
            let (lhs, rest) = args.split_once(',').unwrap();
            let (rhs, tail) = rest.rsplit_once(')').unwrap();
            old = if let Some(rhs) = rhs.strip_suffix(")]") {
                format!("{start}{lhs} {op} {rhs}])")
            } else {
                format!("{start}{lhs} {op} {rhs}{tail}")
            };
            break;
        }
    }
    old
}

// The host check stages both fixture modules from the locked HelixExpr crate.
mod tva_cases;

// The public evaluator can differ from tva's internal value and folding tests.
fn legacy_result(source: &str) -> Option<Result<helixexpr::Value, ()>> {
    if let Some(("min" | "max", args)) = source.split_once('(') {
        let date = "strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S')";
        if args == format!("{date},{date})") || args == "x=>@x,x=>@x)" {
            return Some(Ok(Null));
        }
        if args == format!("{date},5,x=>@x)") {
            return Some(Ok(Int(5)));
        }
    }
    Some(match source {
        // TVA coerced text, Booleans and null in scalar functions, returned
        // floating powers and used truthiness for default.
        "abs(null)" | "round(null)" | "ceil(null)" | "floor(null)" | "sqrt(null)"
        | "pow(null, 2)" | "pow(2, null)" | "sin(null)" | "cos(null)" | "tan(null)"
        | "ln(null)" | "log10(null)" | "exp(null)" | "trim(null)" | "upper(null)"
        | "lower(null)" => Ok(Null),
        "abs(true)" | "round(true)" | "max(true, false)" | "ceil(true)"
        | "floor(true)" => Ok(Int(1)),
        "abs(false)" | "round(false)" | "min(true, false)" | "ceil(false)"
        | "floor(false)" | "abs(\"0\")" | "default(false,0)" | "abs('0')"
        | "abs('-0')" => Ok(Int(0)),
        "min(\"10\", \"5\")" => Ok(Int(5)),
        "min(3, 1.5, \"2\")" => Ok(Float(1.5)),
        "max(\"10\", \"5\")" | "max('10','5')" => Ok(Int(10)),
        "sqrt(true)" | "pow(5, 0)" | "pow(true,true)" | "exp('0')" => Ok(Float(1.0)),
        "sqrt(false)" | "pow(0, 5)" | "ln(true)" | "log10(true)" | "sin('0')"
        | "tan(false)" => Ok(Float(0.0)),
        "exp(true)" => Ok(Float(std::f64::consts::E)),
        "abs(\"-42\")" => Ok(Int(42)),
        "abs(\"-3.14\")" => Ok(Float(3.14)),
        "ceil(\"3.2\")" | "round(\"3.7\")" => Ok(Int(4)),
        "floor(\"3.7\")" | "round(\"3.2\")" => Ok(Int(3)),
        "sqrt(\"16\")" => Ok(Float(4.0)),
        "trim(123)" | "upper(123)" | "lower(123)" => Ok(Text("123".into())),
        "trim(true)" => Ok(Text("true".into())),
        "default(0,999)" => Ok(Int(999)),
        "default(0.0,999.0)" => Ok(Float(999.0)),
        "default('','fallback')" => Ok(Text("fallback".into())),
        "default([],'empty')" => Ok(Text("empty".into())),
        "default(0,20)" => Ok(Int(20)),
        "pow(5,1)" => Ok(Float(5.0)),
        "pow(-2,4)" => Ok(Float(16.0)),
        "pow(-2,3)" => Ok(Float(-8.0)),
        "pow(2,3)" | "pow('2','3')" => Ok(Float(8.0)),
        "round('1.5e2')" => Ok(Int(150)),
        "ceil('1.1e2')" => Ok(Int(110)),
        "floor('1.9e2')" => Ok(Int(190)),
        "abs('42.0')" => Ok(Float(42.0)),
        "abs('-1.5e10')" => Ok(Float(15000000000.0)),
        "sqrt('1e4')" => Ok(Float(100.0)),
        "pow('1e2',2)" => Ok(Float(10000.0)),
        "log10('100')" => Ok(Float(2.0)),
        "partition([1],x=>@x)" => {
            Ok(List([List([].into()), List([Int(1)].into())].into()))
        }
        "partition([true,1,false],x=>@x)" => Ok(List(
            [
                List([Bool(true)].into()),
                List([Int(1), Bool(false)].into()),
            ]
            .into(),
        )),
        "regex_extract('abc','(a)(b)',1.49)" => Ok(Text("a".into())),
        "regex_extract('abc','(a)(b)',1.5)" => Ok(Text("b".into())),
        "nth([10,20,30],1.4)" => Ok(Int(20)),
        "contains(null,1)" => Ok(Bool(false)),
        "take(null,2)" => Ok(Text("nu".into())),
        "drop(null,2)" => Ok(Text("ll".into())),
        "min([1,2],5)" => Ok(Int(5)),
        "min([1],[])" | "max([1],[])" => Ok(Null),
        "truncate('hello world',8.7)" => Ok(Text("hello ...".into())),
        "take('hello',2.5)" => Ok(Text("hel".into())),
        "take('hello',-1)" => Ok(Text("".into())),
        "drop('hello',2.5)" => Ok(Text("lo".into())),
        "drop('hello',-1)" => Ok(Text("hello".into())),
        "len('中文')" => Ok(Int(6)),
        "take([1,2,3],2.5)" => Ok(List(vec![1, 2, 3].into_iter().map(Int).collect())),
        "take([1,2,3],-1)" => Ok(List(vec![].into_iter().map(Int).collect())),
        "drop([1,2,3,4],2.5)" => Ok(List(vec![4].into_iter().map(Int).collect())),
        "drop([1,2,3],-1)" => Ok(List(vec![1, 2, 3].into_iter().map(Int).collect())),
        "range(3.7)" => Ok(List(vec![0, 1, 2, 3].into_iter().map(Int).collect())),
        "range(1.2,4)" => Ok(List(vec![1, 2, 3].into_iter().map(Int).collect())),
        "range(0,3.7)" => Ok(List(vec![0, 1, 2, 3].into_iter().map(Int).collect())),
        "range(0,10,2.5)" => Ok(List(vec![0, 3, 6, 9].into_iter().map(Int).collect())),
        "range(2.7,5.2)" => Ok(List(vec![3, 4].into_iter().map(Int).collect())),
        "grouped([1,2,3],0)" => Ok(List(
            [
                List([Int(1)].into()),
                List([Int(2)].into()),
                List([Int(3)].into()),
            ]
            .into(),
        )),
        "1++2" => Ok(Text("12".into())),
        "nth([10,20,30],1.7)" => Ok(Int(30)),
        "slice([1,2,3,4],1.2,3.7)" => Ok(List([Int(2), Int(3), Int(4)].into())),
        "10 % 0" | "sqrt(-4.0)" | "10 / 0" | "ln(0.0)" | "log10(-1.0)" => Err(()),
        "5 == 5.0" => Ok(Bool(false)),
        "2 ** 10" => Ok(Float(1024.0)),
        "2 ** 3" | "2 | first([_ ** 3])" => Ok(Float(8.0)),
        "3 | first([_ ** 2])" => Ok(Float(9.0)),
        "concat(\"\",null)" | "fmt(\"%()\",null)" => Ok(Text("null".into())),
        "strptime('2024-03-15 14:30:00 +05:00','%Y-%m-%d %H:%M:%S %z')" => {
            Ok(DateTime("2024-03-15T14:30:00Z".parse().unwrap()))
        }
        "sort(['10',2,'1'])" => {
            Ok(List([Text("1".into()), Text("10".into()), Int(2)].into()))
        }
        "concat(123,[])" => Ok(Text("123[]".into())),
        _ => return None,
    })
}

// Check both command paths before relying on a legacy evaluator result as
// a migration baseline. A constant expression still needs a physical row.
fn check_legacy_cli(source: &str, line: &str, names: &[String], expected: Option<&T>) {
    use std::io::Write;
    use std::process::Command;
    let line = if line.is_empty() { "10" } else { line };
    let headers = if names.is_empty() {
        (1..=line.split('\t').count())
            .map(|i| format!("c{i}"))
            .collect::<Vec<_>>()
    } else {
        names.to_vec()
    };
    let expected = expected.map(|v| match v {
        T::List(items) if items.is_empty() => "[]".into(),
        T::List(items) => items
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\t"),
        _ => v.to_string(),
    });
    for file in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tva"));
        cmd.arg("expr").arg(format!("-E={source}"));
        let output = if file {
            let mut input = tempfile::NamedTempFile::new().unwrap();
            writeln!(input, "{}\n{line}", headers.join("\t")).unwrap();
            cmd.arg("-H").arg(input.path()).output().unwrap()
        } else {
            if !names.is_empty() {
                cmd.arg("-n").arg(names.join(","));
            }
            cmd.args(["-r", &line.replace('\t', ",")]).output().unwrap()
        };
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            output.status.code(),
            Some(i32::from(expected.is_none())),
            "{source} file={file}: {stdout} {stderr}"
        );
        if let Some(want) = &expected {
            assert!(stderr.is_empty(), "{source} file={file}: {stderr}");
            let mut lines = stdout.lines();
            if file {
                let expr = tva::libs::expr::parser::parse(source).unwrap();
                assert_eq!(
                    lines.next(),
                    Some(expr.header_names(&headers).join("\t").as_str()),
                    "{source}"
                );
            }
            // Inline rows trim each field before evaluation. Files retain spaces.
            let want = match (file, line, source) {
                (false, "  Alice  ", "@name.upper()") => "ALICE",
                (false, "  Alice  ", r#""hello".concat(@name)"#) => "helloAlice",
                (false, "  Alice  ", "@name.substr(0, 5)") => "Alice",
                _ => want,
            };
            let data = lines.collect::<Vec<_>>();
            assert_eq!(data, [want], "{source} file={file}");
        } else {
            assert!(
                stderr.starts_with("Error:"),
                "{source} file={file}: {stderr}"
            );
        }
    }
}

#[test]
fn compare_regressions() {
    let mut differences = 0;
    let mut rejected = 0;
    let mut diagnostics = String::new();
    tva_cases::run(|expression, expected| {
        let program = helixexpr::parse(expression).and_then(|p| p.bind(&[]));
        let current = program
            .and_then(|p| p.eval(&[]))
            .map(|v| v.expect(expression));
        let original = tva_source(expression);
        let source = original.as_str();
        let legacy = if source.contains("(a,x)=>") {
            source.replace("@a", "a").replace("@x", "x")
        } else if source.contains("x=>") {
            source.replace("@x", "x")
        } else {
            source.to_owned()
        };
        let result = eval_expr(&legacy, &[], None);
        let previous = legacy_result(source);
        if previous.is_some() {
            check_legacy_cli(&legacy, "", &[], result.as_ref().ok());
            let actual = current.as_ref().map_err(|e| e.kind);
            if !matches!((&actual, &expected), (Ok(Float(a)), Ok(Float(b))) if a.is_nan() && b.is_nan())
            {
                assert_eq!(actual, expected.as_ref().map_err(|&kind| kind), "{source}");
            }
        }
        if let (Err(old), Err(e)) = (&result, &current) {
            record(&mut diagnostics, expression, "", old, e.kind, &e.span);
        }
        let old = result.map(convert).map_err(|_| ());
        if current.is_err() && old.is_err() {
            rejected += 1;
        }
        let current = current.map_err(|_| ());
        if let Some(legacy) = previous {
            assert_eq!(old, legacy, "{source}");
            assert_ne!(current, old, "{source}");
            differences += 1;
        } else if let (Ok(Float(a)), Ok(Float(b))) = (&current, &old) {
            assert!(
                a == b || a.is_nan() && b.is_nan() || (a - b).abs() < 1e-10,
                "{source}"
            );
        } else {
            assert_eq!(current, old, "{source}");
        }
    });
    assert_eq!(diagnostics, include_str!("errors-cases.tsv"));
    assert_eq!((differences, rejected), (127, 195));
}

#[test]
fn clock_belongs_to_tva() {
    assert!(matches!(eval_expr("now()", &[], None), Ok(T::DateTime(_))));
    assert!(helixexpr::parse("now()").is_err());
    assert!(helixexpr::parse("date:now()").is_err());
}

#[test]
fn conditional_on_numeric_columns() {
    let row = ["10".to_owned(), "5".to_owned()];
    let legacy =
        eval_expr("if(@1 > @2, 'greater', 'less or equal')", &row, None).unwrap();
    let expected = Text("greater".into());
    assert_eq!(convert(legacy), expected);
    let p = helixexpr::parse("if(@a > @b, 'greater', 'less or equal')")
        .unwrap()
        .bind(&["a", "b"])
        .unwrap();
    for program in [&p, &p.optimized()] {
        assert_eq!(program.eval(&[Int(10), Int(5)]), Ok(Some(expected.clone())));
    }
}

#[test]
fn numeric_table_fields() {
    for (name, field) in [
        ("abs", "-5"),
        ("abs", "-3.14"),
        ("round", "3.7"),
        ("round", "3.2"),
        ("int", "3.14"),
        ("int", "42"),
        ("float", "42"),
        ("ceil", "3.2"),
        ("floor", "3.9"),
        ("sqrt", "16"),
    ] {
        let row = [field.to_owned()];
        let value = convert(eval_expr("@1", &row, None).unwrap());
        let expected = convert(eval_expr(format!("{name}(@1)"), &row, None).unwrap());
        let src = format!("{name}(@field)");
        let p = helixexpr::parse(&src).unwrap().bind(&["field"]).unwrap();
        for q in [&p, &p.optimized()] {
            assert_eq!(
                q.eval(std::slice::from_ref(&value)),
                Ok(Some(expected.clone())),
                "{src} {field}"
            );
        }
    }
}

mod tva_rows;

#[test]
fn compare_row_expressions() {
    let mut diagnostics = String::new();
    let mut counts = [0; 3];
    tva_rows::run(|headers, inputs, cases| {
        let Text(line) = &inputs[0] else {
            unreachable!()
        };
        let fields = if inputs.len() == 1 {
            vec![]
        } else {
            line.split('\t').map(String::from).collect::<Vec<_>>()
        };
        let names = headers.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let blank = vec![""; fields.len()];
        for (i, want) in inputs.iter().enumerate().skip(1) {
            assert_eq!(
                convert(eval_expr(format!("@{i}"), &fields, None).unwrap()),
                *want,
                "{line}"
            );
        }
        for (src, expected) in cases {
            let source = *src;
            // Only lambda parameters in this fixture lose the prefix in tva.
            let original = tva_source(source);
            let legacy = if source.contains("=>") {
                original
                    .replace("@acc", "acc")
                    .replace("@x", "x")
                    .replace("@s", "s")
            } else {
                original.clone()
            };
            let result =
                eval_expr(&legacy, &fields, (!names.is_empty()).then_some(&names));
            let actual = helixexpr::parse(source)
                .and_then(|e| {
                    e.bind_row(if names.is_empty() { &blank } else { headers }, &[])
                })
                .and_then(|p| p.eval(inputs))
                .map(|v| v.expect(source))
                .map_err(|e| (e.kind, e.span));
            if !matches!((&actual, expected),(Ok(Float(a)),Ok(Float(b))) if a.is_nan()&&b.is_nan())
            {
                assert_eq!(&actual, expected, "{source} on {line}");
            }
            if let (Err(old), Err((kind, span))) = (&result, &actual) {
                record(&mut diagnostics, source, line, old, *kind, span);
            }
            let current = actual.map_err(|_| ());
            let different = match (original.as_str(), line.as_str()) {
                ("5%0" | "5.5%0.0" | "1/0" | "1.0/0.0", "") | ("@1 / @2", "10\t0") => {
                    Some(Err(()))
                }
                ("1 | pow(_,2)", "") => Some(Ok(Float(1.0))),
                ("1 | pow(2,_)", "") => Some(Ok(Float(2.0))),
                ("1+2 | pow(_,2+1)" | "pow(1+2,2+1)", "") => Some(Ok(Float(27.0))),
                ("map([1], x => @x | pow(_, 2))", "") => {
                    Some(Ok(List([Float(1.0)].into())))
                }
                ("@price | pow(_,2)", "10\t3") => Some(Ok(Float(100.0))),
                ("@price | pow(2,_)", "10\t3") => Some(Ok(Float(1024.0))),
                ("2 ** 3 ** 2", "") => Some(Ok(Float(512.0))),
                ("2 ** (3 ** 2)", "") => Some(Ok(Float(512.0))),
                ("2 * 3 ** 2", "") => Some(Ok(Float(18.0))),
                ("@1 ** @2", "10\t5") => Some(Ok(Float(100000.0))),
                ("1 + + 2", "") => Some(Err(())),
                ("0 ** 3", "") => Some(Ok(Float(0.0))),
                ("[1]==[1.0]", "") => Some(Ok(Bool(false))),
                ("sort([[],[1]])", "") => {
                    Some(Ok(List([List([Int(1)].into()), List([].into())].into())))
                }
                ("sort([null,1])", "") => Some(Ok(List([Int(1), Null].into()))),
                ("fmt('%()',null)", "") => Some(Ok(Text("null".into()))),
                ("fmt('%()',[1,2,3])", "") => Some(Ok(Text("[list]".into()))),
                ("--5", "") => Some(Ok(Int(5))),
                (r#""hello".upper()"#, "") => Some(Ok(Text("HELLO".into()))),
                (r#""hello".replace("l", "x")"#, "") => Some(Ok(Text("hexxo".into()))),
                (r#""hello".upper().len()"# | r#""hello".upper().trim().len()"#, "") => {
                    Some(Ok(Int(5)))
                }
                ("[1, 2, 3].len()" | "(1+2).abs()", "") => Some(Ok(Int(3))),
                ("'abc' | first([_.replace('b',_)])", "") => {
                    Some(Ok(Text("aabcc".into())))
                }
                ("(1+2).pow(2+1)", "") => Some(Ok(Float(27.0))),
                ("@name.upper()", "  Alice  ") => Some(Ok(Text("  ALICE  ".into()))),
                (r#""hello".concat(@name)"#, "  Alice  ") => {
                    Some(Ok(Text("hello  Alice  ".into())))
                }
                ("@name.trim().upper()", "  Alice  ") => Some(Ok(Text("ALICE".into()))),
                ("@name.trim()", "  Alice  ") => Some(Ok(Text("Alice".into()))),
                ("@name.substr(0, 5)", "  Alice  ") => Some(Ok(Text("  Ali".into()))),
                ("@name | substr(0, 5)", "  Alice  ") => Some(Err(())),
                ("@price.abs()", "10\t3") => Some(Ok(Int(10))),
                ("@price.abs() + @qty", "10\t3") => Some(Ok(Int(13))),
                ("1 | pow(2,3)", "") => Some(Ok(Float(8.0))),
                ("[1,2] | join(',')", "") => Some(Err(())),
                ("@1 == 1.0", "1") => Some(Ok(Bool(false))),
                ("@1 > 9007199254740992.0", "9007199254740993") => Some(Ok(Bool(false))),
                ("map([1], x => @x+@1)", "10\t3") => Some(Err(())),
                ("@1abc", "10\t3") => Some(Ok(Int(10))),
                ("1+2 | pow(2+1)", "") => Some(Err(())),
                _ => None,
            };
            if different.is_some() {
                check_legacy_cli(&legacy, line, &names, result.as_ref().ok());
            }
            let old = result.map(convert).map_err(|_| ());
            if let Some(previous) = different {
                assert_eq!(old, previous, "{source}");
                assert_ne!(current, old, "{source}");
                counts[2] += 1;
            } else {
                assert_eq!(old, current, "{source} on {line}");
                counts[usize::from(old.is_err())] += 1;
            }
        }
    });
    assert_eq!(diagnostics, include_str!("errors-rows.tsv"));
    assert_eq!(counts, [403, 55, 47]);
}

#[test]
fn tva_host_registry() {
    use helixexpr::{
        Kind, parse_with_registry,
        standard::{Environment, arity},
    };
    let registry = tva::libs::expr::functions::global_registry();
    for name in [
        "now", "cwd", "env", "version", "platform", "print", "eprint",
    ] {
        let f = registry.get(name).unwrap();
        let qualified = if name == "now" { "date:now" } else { name };
        assert_eq!(arity(qualified), Some(f.min_arity..=f.max_arity), "{name}");
    }
    for source in [
        "print()",
        "eprint()",
        "cwd(1)",
        "version(1,2)",
        "platform(1)",
        "env()",
        "env(1,2)",
        "date:now(1)",
    ] {
        assert_eq!(
            parse_with_registry(source, arity).unwrap_err().kind,
            Kind::Arity
        );
    }
    for source in [
        "env('HELIXEXPR_MISSING_TEST_VAR')",
        "env('')",
        "env('CARGO_PKG_NAME')",
        "env('NO SUCH KEY!')",
        "env(1)",
        "env(1.5)",
        "env(true)",
        "env(null)",
        "env([])",
        "env(now())",
        "cwd()",
        "version()",
        "platform()",
        "type(now())",
        "type(cwd())",
        "type(version())",
        "type(platform())",
        "type(env('HELIXEXPR_MISSING_TEST_VAR'))",
        "print('hello')",
        "print('a',1,true)",
        "print(42)",
        "print(3.14)",
        "print(false)",
        "print(null)",
        "print([1,2,3])",
        "print(null,0,-1.5,true,'end')",
        r"print('a\tb\nc')",
        "print([[1],[2]])",
        "eprint('warning')",
        "eprint('x',1,true)",
        "eprint(null,1.5,[2])",
        "print(eprint('first'),42)",
    ] {
        let expected = eval_expr(source, &[], None)
            .map(convert)
            .map_err(|_| Kind::Type);
        let expression = source.replace("now()", "date:now()");
        let p = parse_with_registry(&expression, arity)
            .unwrap()
            .bind(&[])
            .unwrap();
        for q in [&p, &p.optimized()] {
            let mut environment =
                Environment::new(env!("CARGO_PKG_VERSION"), |_, _| Ok(()));
            let actual = q
                .eval_with(&[], &mut |name, args| environment.call(name, args))
                .map(|v| v.expect(source))
                .map_err(|e| e.kind);
            assert_eq!(actual, expected, "{source}");
        }
    }
}

#[test]
fn projected_table_evaluation() {
    use std::hint::black_box;
    use std::time::Instant;
    use tva::libs::expr::{
        parser,
        runtime::{EvalContext, eval},
    };
    let data = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/xlsx/rocauc.result.tsv"
    ));
    let mut lines = data.lines();
    let headers = lines.next().unwrap().split('\t').collect::<Vec<_>>();
    let names = headers
        .iter()
        .copied()
        .map(String::from)
        .collect::<Vec<_>>();
    let rows = lines
        .map(|line| line.split('\t').map(String::from).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2168);
    let source = "@rocauc * 100 + 1";
    let tree = parser::parse(source).unwrap();
    let p = helixexpr::parse(source)
        .unwrap()
        .bind_row(&headers, &[])
        .unwrap()
        .optimized();
    assert_eq!(p.input_indices(), [4]);
    let mut inputs = vec![Null; headers.len() + 1];
    let legacy = |row: &[String]| {
        let mut ctx = EvalContext::with_headers(row, &names);
        convert(eval(&tree, &mut ctx).unwrap())
    };
    let mut current = |row: &[String]| {
        for &i in p.input_indices() {
            let s = &row[i - 1];
            inputs[i] = if let Ok(n) = s.parse::<i64>() {
                Int(n)
            } else {
                Float(s.parse().unwrap())
            };
        }
        p.eval(&inputs).unwrap().expect(source)
    };
    for row in &rows {
        assert_eq!(current(row), legacy(row), "{row:?}");
    }
    if !cfg!(debug_assertions) {
        let measure = |run: &mut dyn FnMut(&[String]) -> helixexpr::Value| {
            let mut times = [std::time::Duration::ZERO; 9];
            for t in &mut times {
                let start = Instant::now();
                for _ in 0..50 {
                    for row in &rows {
                        black_box(run(black_box(row)));
                    }
                }
                *t = start.elapsed();
            }
            times.sort();
            times[4]
        };
        eprintln!(
            "108400 rows, median of nine runs: tva {:?}, helixexpr {:?}",
            measure(&mut { legacy }),
            measure(&mut current)
        );
    }
}

#[test]
fn initialize_only_top_level_accumulators() {
    use helixexpr::{Session, parse};
    let sum = parse("default(@__sum,0)+@value as @__sum").unwrap();
    let mut session = Session::new(&sum, &["value"], &[]).unwrap();
    for (i, (n, expected)) in [(10, 10), (20, 30), (30, 60)].into_iter().enumerate() {
        let result = session
            .eval(&n.to_string(), &[Int(n)], i as i64 + 1, "<inline>")
            .unwrap()
            .expect("sum");
        assert_eq!(result, Int(expected));
        assert_eq!(session.get("__sum"), Some(&result));
    }
    let source = "default(@__smu,0)+@value as @__sum; 1 as @__count; 2 as @__count";
    let expr = parse(source).unwrap();
    let err = Session::new(&expr, &["value"], &[]).err().unwrap();
    assert_eq!(err.kind, helixexpr::Kind::UnknownName);
    assert_eq!(&source[err.span], "@__smu");
}

#[test]
fn rejected_rows_still_contribute_across_files() {
    let expr =
        helixexpr::parse("default(@__sum,0)+@value as @__sum; @__sum >= 30").unwrap();
    let mut session = helixexpr::Session::new(&expr, &["value", "id"], &[]).unwrap();
    for (i, n) in [10, 20].into_iter().enumerate() {
        let keep = session
            .eval(
                &format!("{n}\tx"),
                &[Int(n), Text("x".into())],
                i as i64 + 1,
                "a.tsv",
            )
            .unwrap();
        assert_eq!(keep, Some(Bool(i == 1)));
    }
    session.rebind(&["id", "value"]).unwrap();
    assert_eq!(
        session.eval("x\t30", &[Text("x".into()), Int(30)], 3, "b.tsv"),
        Ok(Some(Bool(true)))
    );
    assert_eq!(session.get("__sum"), Some(&Int(60)));
}

fn record(
    out: &mut String,
    source: &str,
    line: &str,
    old: &tva::libs::expr::ExprError,
    kind: helixexpr::Kind,
    span: &std::ops::Range<usize>,
) {
    use std::fmt::Write;
    let debug = format!("{old:?}");
    let category = debug
        .split(['(', ')', ' ', '{'])
        .take(2)
        .collect::<Vec<_>>()
        .join("/");
    let location = match old {
        tva::libs::expr::ExprError::Parse(
            tva::libs::expr::parser::ParseError::Pest(e),
        ) => format!("{:?}", e.location),
        _ => String::from("-"),
    };
    writeln!(
        out,
        "{source:?}\t{line:?}\t{category}\t{location}\t{kind:?}\t{span:?}\t{:?}",
        &source[span.clone()]
    )
    .unwrap();
}
