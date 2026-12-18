#[path = "mod.rs"]
mod shared;
use helix_expr::Value::*;
use tva::libs::expr::{eval_expr, runtime::value::Value as T};

#[test]
fn table_inference_precedes_expression_binding() {
    let fields = |s: &str| s.split('\t').map(String::from).collect::<Vec<_>>();
    let mut lines = include_str!("../inputs.tsv").lines();
    let names = fields(lines.next().unwrap());
    let rows = lines
        .map(|line| {
            let row = fields(line);
            Record(
                names
                    .iter()
                    .map(|name| {
                        let v = match eval_expr(format!("@{name}"), &row, Some(&names))
                            .unwrap()
                        {
                            T::Int(i) => Int(i),
                            T::Float(x) => Float(x),
                            T::String(s) => Text(s),
                            T::Null => Null,
                            other => panic!("unexpected input {other:?}"),
                        };
                        (name.clone(), v)
                    })
                    .collect(),
            )
        })
        .collect();
    shared::check(List(rows), [Int(1), Null, Int(9007199254740993)], Int(2));
}

#[test]
fn rebind_columns_and_carry_the_total_across_files() {
    let expr = helix_expr::parse("@price*2 as @price; [@price,@total+@price]").unwrap();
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
        let result = program.eval(&args).unwrap();
        assert_eq!(program.optimized().eval(&args), Ok(result.clone()));
        assert_eq!(result, List(vec![Int(price), Int(total + price)]));
        let List(values) = result else { unreachable!() };
        let Int(next) = values[1] else { unreachable!() };
        total = next;
    }
    assert_eq!(total, 420);
}

fn convert(value: T) -> helix_expr::Value {
    match value {
        T::Int(i) => Int(i),
        T::Float(f) => Float(f),
        T::DateTime(dt) => DateTime(dt),
        T::Bool(b) => Bool(b),
        T::String(s) => Text(s),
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
        "lower('AB')",
        "map([1,2],x=>@x+1)",
        "max(3,5,1)",
        "min(3,5,1)",
        "range(1,4)",
        "reduce([1,2],0,(s,x)=>@s+@x)",
        "reverse([1,2])",
        "slice([1,2,3],1,3)",
        "sort([3,1,2])",
        "sort_by([3,1,2],x=>@x)",
        "split('a,b',',')",
        "sqrt(4)",
        "trim(' x ')",
        "upper('ab')",
        "int('003')",
        "float('1.25')",
        "ceil(-2.7)",
        "floor(-2.7)",
        "round(-2.5)",
        "sin(1)",
        "cos(1)",
        "tan(1)",
        "pow(2,3)",
        "exp(1)",
        "ln(2)",
        "log10(100)",
        "default(0,9)",
        "default(null,9)",
        "base64('中文')",
        "unbase64('5Lit5paH')",
        "md5('abc')",
        "sha256('abc')",
        "regex_match('a12','[0-9]+')",
        "regex_extract('a12','a([0-9]+)',1)",
        "regex_replace('a12','([0-9]+)','<$1>')",
        "strptime('2024-02-29 01:02:03','%F %T')",
        "strftime('2024-02-29T01:02:03Z','%F')",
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
        "contains('abc','b')",
        "starts_with('abc','ab')",
        "ends_with('abc','bc')",
        "wordcount('one two')",
        "char_len('中文')",
        "substr('abc',1,2)",
        "truncate('hello world',5)",
        "replace('abc','b','B')",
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
            eval_expr(source.replace("@x", "x").replace("@s", "s"), &[], None).unwrap(),
        );
        let p = helix_expr::parse(source).unwrap().bind(&[]).unwrap();
        for program in [&p, &p.optimized()] {
            assert_eq!(program.eval(&[]).unwrap(), expected, "{source}");
        }
    }
}

#[path = "../../../helix-expr/tests/fixtures/tva_cases.rs"]
mod cases;

// The public evaluator can differ from tva's internal value and folding tests.
fn legacy_result(source: &str) -> Option<Result<helix_expr::Value, ()>> {
    Some(match source {
        "min(null,5,[],3)" => Ok(Int(3)),
        "min([1,2],5)" | "max([1,2],5)" => Ok(Int(5)),
        "min([1],[])" | "max([1],[])" | "min(x=>@x,x=>@x)" | "max(x=>@x,x=>@x)" => {
            Ok(Null)
        }
        "float('inf')" | "exp(1000.0)" => Ok(Float(f64::INFINITY)),
        "float('-inf')" => Ok(Float(f64::NEG_INFINITY)),
        "5 == 5.0" => Ok(Bool(false)),
        "2 ** 10" => Ok(Float(1024.0)),
        "2 ** 3" | "2 | first([_ ** 3])" => Ok(Float(8.0)),
        "3 | first([_ ** 2])" => Ok(Float(9.0)),
        "\"apple\" < \"banana\"" | "\"zebra\" > \"apple\"" => Err(()),
        "\"\" ++ null" => Ok(Text("null".into())),
        "strptime('2024-03-15 14:30:00 +05:00','%Y-%m-%d %H:%M:%S %z')" => {
            Ok(DateTime("2024-03-15T14:30:00Z".parse().unwrap()))
        }
        "sort(['10',2,'1'])" => {
            Ok(List(vec![Text("1".into()), Text("10".into()), Int(2)]))
        }
        "concat(123,[])" => Ok(Text("123[]".into())),
        "min(strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'),5,x=>@x)"
        | "max(strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'),5,x=>@x)" => {
            Ok(Int(5))
        }
        "min(strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'),strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'))"
        | "max(strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'),strptime('2024-03-15 14:30:00','%Y-%m-%d %H:%M:%S'))" => {
            Ok(Null)
        }
        _ => return None,
    })
}

// Check both command paths before relying on a legacy evaluator result as
// a migration baseline. A constant expression still needs a physical row.
fn check_legacy_cli(source: &str, line: &str, expected: Option<&T>) {
    use std::io::Write;
    use std::process::Command;
    let line = if line.is_empty() { "10" } else { line };
    let headers = (1..=line.split('\t').count())
        .map(|i| format!("c{i}"))
        .collect::<Vec<_>>();
    let expected = expected.map(|v| match v {
        T::List(items) => items
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\t"),
        _ => v.to_string(),
    });
    for file in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tva"));
        cmd.args(["expr", "-E", source]);
        let output = if file {
            let mut input = tempfile::NamedTempFile::new().unwrap();
            writeln!(input, "{}\n{line}", headers.join("\t")).unwrap();
            cmd.arg("-H").arg(input.path()).output().unwrap()
        } else {
            cmd.args(["-r", &line.replace('\t', ",")]).output().unwrap()
        };
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            output.status.success(),
            expected.is_some(),
            "{source} file={file}: {stdout} {stderr}"
        );
        if let Some(want) = &expected {
            let mut lines = stdout.lines();
            if file {
                let expr = tva::libs::expr::parser::parse(source).unwrap();
                assert_eq!(
                    lines.next(),
                    Some(expr.header_names(&headers).join("\t").as_str()),
                    "{source}"
                );
            }
            let data = lines.collect::<Vec<_>>();
            assert_eq!(data, [want], "{source} file={file}");
        } else {
            assert!(!stderr.is_empty(), "{source} file={file}");
        }
    }
}

#[test]
fn compare_regressions() {
    let mut differences = 0;
    let mut rejected = 0;
    cases::run(|source, _| {
        let program = helix_expr::parse(source).and_then(|p| p.bind(&[]));
        let current = program.and_then(|p| p.eval(&[])).map_err(|e| e.kind);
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
            check_legacy_cli(&legacy, "", result.as_ref().ok());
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
            assert!((a - b).abs() < 1e-10, "{source}");
        } else {
            assert_eq!(current, old, "{source}");
        }
    });
    assert_eq!((differences, rejected), (26, 198));
}

#[test]
fn clock_belongs_to_tva() {
    assert!(matches!(eval_expr("now()", &[], None), Ok(T::DateTime(_))));
    assert!(helix_expr::parse("now()").is_err());
}

#[test]
fn conditional_on_numeric_columns() {
    let row = ["10".to_owned(), "5".to_owned()];
    let legacy =
        eval_expr("if(@1 > @2, 'greater', 'less or equal')", &row, None).unwrap();
    let expected = Text("greater".into());
    assert_eq!(convert(legacy), expected);
    let p = helix_expr::parse("if(@a > @b, 'greater', 'less or equal')")
        .unwrap()
        .bind(&["a", "b"])
        .unwrap();
    for program in [&p, &p.optimized()] {
        assert_eq!(program.eval(&[Int(10), Int(5)]), Ok(expected.clone()));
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
        let p = helix_expr::parse(&src).unwrap().bind(&["field"]).unwrap();
        for q in [&p, &p.optimized()] {
            assert_eq!(
                q.eval(std::slice::from_ref(&value)),
                Ok(expected.clone()),
                "{src} {field}"
            );
        }
    }
}

#[path = "../../../helix-expr/tests/fixtures/tva_rows.rs"]
mod row_cases;

#[test]
fn compare_row_expressions() {
    let mut counts = [0; 3];
    row_cases::run(|headers, inputs, cases| {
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
            let legacy = if source.contains("=>") {
                source
                    .replace("@acc", "acc")
                    .replace("@x", "x")
                    .replace("@s", "s")
            } else {
                source.to_owned()
            };
            let result =
                eval_expr(&legacy, &fields, (!names.is_empty()).then_some(&names));
            let actual = helix_expr::parse(source)
                .and_then(|e| {
                    e.bind_row(if names.is_empty() { &blank } else { headers }, &[])
                })
                .and_then(|p| p.eval(inputs))
                .map_err(|e| (e.kind, e.span));
            assert_eq!(&actual, expected, "{source} on {line}");
            let current = actual.map_err(|_| ());
            let different = match (source, line.as_str()) {
                ("2 ** 3 ** 2", "") => Some(Ok(Float(512.0))),
                ("2 ** (3 ** 2)", "") => Some(Ok(Float(512.0))),
                ("2 * 3 ** 2", "") => Some(Ok(Float(18.0))),
                ("@1 ** @2", "10\t5") => Some(Ok(Float(100000.0))),
                ("1 + + 2", "") => Some(Err(())),
                ("0 ** 3", "") => Some(Ok(Float(0.0))),
                ("[1]==[1.0]", "") => Some(Ok(Bool(false))),
                ("sort([[1,3],[1,2]])", "") => Some(Ok(List(vec![
                    List(vec![Int(1), Int(2)]),
                    List(vec![Int(1), Int(3)]),
                ]))),
                ("sort([[],[1]])", "") => {
                    Some(Ok(List(vec![List(vec![Int(1)]), List(vec![])])))
                }
                ("sort([null,1])", "") => Some(Ok(List(vec![Int(1), Null]))),
                ("fmt('%()',[1,2,3])", "") => Some(Ok(Text("[list]".into()))),
                ("'abc' | first([_.upper()])", "") => Some(Err(())),
                ("1 | pow(2,3)", "") => Some(Ok(Float(8.0))),
                ("[1,2] | join(',')", "") => Some(Err(())),
                ("@1 == 1.0", "1") => Some(Ok(Bool(false))),
                ("@1 > 9007199254740992.0", "9007199254740993") => Some(Ok(Bool(false))),
                ("map([1], x => @x+@1)", "10\t3") => Some(Err(())),
                ("@1abc", "10\t3") => Some(Ok(Int(10))),
                ("2 ** 64", "") => Some(Ok(Float(1.8446744073709552e19))),
                ("1+2 | pow(2+1)", "") => Some(Err(())),
                _ => None,
            };
            if different.is_some() {
                check_legacy_cli(&legacy, line, result.as_ref().ok());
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
    assert_eq!(counts, [410, 57, 20]);
}

#[test]
fn tva_host_registry() {
    use helix_expr::{Kind, Value, parse_with_registry};
    use tva::libs::expr::functions::global_registry;
    fn argument(v: &Value) -> Result<T, Kind> {
        Ok(match v {
            Null => T::Null,
            Int(n) => T::Int(*n),
            Float(n) => T::Float(*n),
            Bool(b) => T::Bool(*b),
            Text(s) => T::String(s.clone()),
            DateTime(d) => T::DateTime(*d),
            List(items) => {
                T::List(items.iter().map(argument).collect::<Result<_, _>>()?)
            }
            Record(_) => return Err(Kind::Type),
        })
    }
    let registry = global_registry();
    let lookup = |name: &str| {
        if !matches!(
            name,
            "now" | "cwd" | "env" | "version" | "platform" | "print" | "eprint"
        ) {
            return None;
        }
        registry.get(name).map(|f| f.min_arity..=f.max_arity)
    };
    for source in [
        "print()",
        "eprint()",
        "cwd(1)",
        "version(1,2)",
        "platform(1)",
        "env()",
        "env(1,2)",
        "now(1)",
    ] {
        assert_eq!(
            parse_with_registry(source, lookup).unwrap_err().kind,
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
        let p = parse_with_registry(source, lookup)
            .unwrap()
            .bind(&[])
            .unwrap();
        for q in [&p, &p.optimized()] {
            let actual = q
                .eval_with(&[], &mut |name, args| {
                    let values =
                        args.iter().map(argument).collect::<Result<Vec<_>, _>>()?;
                    registry
                        .call(name, &values)
                        .map(convert)
                        .map_err(|_| Kind::Type)
                })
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
    let p = helix_expr::parse(source)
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
        p.eval(&inputs).unwrap()
    };
    for row in &rows {
        assert_eq!(current(row), legacy(row), "{row:?}");
    }
    if !cfg!(debug_assertions) {
        let measure = |run: &mut dyn FnMut(&[String]) -> helix_expr::Value| {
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
