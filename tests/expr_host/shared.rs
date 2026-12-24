use helixexpr::{
    Kind,
    Value::{self, *},
    parse,
};

pub fn check(rows: Value, first: [Value; 3], second_id: Value) {
    let [id, label, n] = first;
    let args = [rows];
    let src = "first(@rows) as @r; [map(@rows,r=>[@r:id,@r:label,@r:n]),@r:id]";
    let p = parse(src).unwrap().bind(&["rows"]).unwrap();
    let expected = List(
        [
            List(
                [
                    List([id.clone(), label.clone(), n.clone()].into()),
                    List([second_id, Text("xy".into()), Float(2.5)].into()),
                ]
                .into(),
            ),
            id,
        ]
        .into(),
    );
    for q in [&p, &p.optimized()] {
        assert_eq!(q.eval(&args), Ok(Some(expected.clone())));
    }
    let src = "first(@rows) as @r; 'label' as @key;
               [type(@r),lookup(@r,@key),assoc(@r,@key),
                @r:missing,lookup(@r,'missing'),assoc(@r,'missing')]";
    let p = parse(src).unwrap().bind(&["rows"]).unwrap();
    let expected = List(
        [
            Text("list".into()),
            label.clone(),
            List([Text("label".into()), label].into()),
            Null,
            Null,
            Null,
        ]
        .into(),
    );
    for q in [&p, &p.optimized()] {
        assert_eq!(q.eval(&args), Ok(Some(expected.clone())));
    }
    let List(records) = &args[0] else {
        panic!("expected rows")
    };
    let p = parse("@row:n as @n; row=>[@n,@row]")
        .unwrap()
        .bind(&["row"])
        .unwrap();
    for q in [&p, &p.optimized()] {
        let a = q.capture(&records[..1]).unwrap();
        let b = q.capture(&records[1..]).unwrap();
        assert_eq!(b.call(Null), Ok(List([Float(2.5), Null].into())));
        assert_eq!(a.call(Int(7)), Ok(List([n.clone(), Int(7)].into())));
    }
    for (src, token, kind) in [
        ("map(@rows,r=>@missing)", "@missing", Kind::UnknownName),
        ("map(@rows,r=>@r:missing:值)", "值", Kind::Type),
        ("[map(@rows,r=>@r:id),@r]", "@r", Kind::UnknownName),
        ("x=>@absent", "@absent", Kind::UnknownName),
        ("map(@rows,r=>@r:id:bad)", "bad", Kind::Type),
    ] {
        let tree = parse(src).unwrap();
        let e = tree
            .bind(&["rows"])
            .and_then(|p| {
                let result = p.eval(&args);
                assert_eq!(result, p.optimized().eval(&args));
                result
            })
            .unwrap_err();
        assert_eq!(e.kind, kind, "{src}");
        let start = src.rfind(token).unwrap();
        assert_eq!(e.span, start..start + token.len(), "{src}");
    }
    assert_eq!(parse("map(@rows,r=>r)").err().unwrap().kind, Kind::Syntax);
}
