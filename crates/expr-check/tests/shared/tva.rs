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

#[test]
fn shared_functions_match_tva_on_common_inputs() {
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
