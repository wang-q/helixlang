//! Standalone HelixExpr reproducer for library initialization work.
use helixexpr::{Kind, LimitReason, Value, parse};

#[test]
fn work_across_programs() {
    let body = r#"str:len(fmt("%(:600000)",0))"#;
    let init = parse(body).unwrap().bind(&[]).unwrap();
    let a = init.eval_detailed(&[]).unwrap().unwrap();
    let source = format!("@a + {body}");
    let main = parse(&source).unwrap().bind(&["a"]).unwrap();
    assert_eq!(main.eval_detailed(&[a]).unwrap(), Some(Value::Int(1200000)));

    // Two independently defined functions share work under one caller.
    let source = format!("x => {body}");
    let make = || {
        parse(&source)
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval_detailed(&[])
            .unwrap()
            .unwrap()
    };
    let driver = parse("@a(0) + @b(0)").unwrap().bind(&["a", "b"]).unwrap();
    let err = driver.eval_detailed(&[make(), make()]).unwrap_err();
    assert_eq!(err.error.kind, Kind::Limit);
    assert_eq!(err.limit_reason, Some(LimitReason::Work));
    assert_eq!(err.frames.last().unwrap().span.start, 8);
}
