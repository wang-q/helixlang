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
