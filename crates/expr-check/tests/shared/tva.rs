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
        r"regex_extract('hello 123 world','(\d+)',1.0)" => Ok(Text("123".into())),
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
        let old = eval_expr(legacy, &[], None).map(convert).map_err(|_| ());
        if current.is_err() && old.is_err() {
            rejected += 1;
        }
        let current = current.map_err(|_| ());
        if let Some(legacy) = legacy_result(source) {
            assert_eq!(old, legacy, "{source}");
            assert_ne!(current, old, "{source}");
            differences += 1;
        } else if let (Ok(Float(a)), Ok(Float(b))) = (&current, &old) {
            assert!((a - b).abs() < 1e-10, "{source}");
        } else {
            assert_eq!(current, old, "{source}");
        }
    });
    assert_eq!((differences, rejected), (27, 198));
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
