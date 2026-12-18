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
fn sequence_functions_match_tva_on_shared_inputs() {
    fn convert(value: T) -> helix_expr::Value {
        match value {
            T::Int(i) => Int(i),
            T::Bool(b) => Bool(b),
            T::Null => Null,
            T::List(items) => List(items.into_iter().map(convert).collect()),
            other => panic!("unexpected sequence value {other:?}"),
        }
    }

    for source in [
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
        let expected = convert(eval_expr(source.replace("@x", "x"), &[], None).unwrap());
        let p = helix_expr::parse(source).unwrap().bind(&[]).unwrap();
        for program in [&p, &p.optimized()] {
            assert_eq!(program.eval(&[]).unwrap(), expected, "{source}");
        }
    }
}
