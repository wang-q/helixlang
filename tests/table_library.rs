//! Inline row literals become ordinary ordered HXS records.
use helixlang::{
    Font, Vars, WorkProfile, compile, compile_files, execute, execute_with_profile,
    expr::Value, svg,
};

fn program(body: &str) -> String {
    format!("import('plot.hxs') as @plot;\n{body}")
}

#[test]
fn rows_keep_column_order_cell_types_and_repeated_values() {
    for (body, expected) in [
        ("is_null(@plot:data:header)", "true"),
        ("@plot:data:rows(['id'],[])", "[]"),
        ("@plot:data:rows(null,[])", "null"),
        ("@plot:data:rows(['id'],null)", "null"),
        (
            "first(@plot:data:rows(['sample id'],[['001']])) | lookup('sample id')",
            "'001'",
        ),
        (
            "@plot:data:rows(['z','a','A','tag name'],[['001',9007199254740993,1.5,true],['001',null,0,[1,2]]])",
            "[[['z','001'],['a',9007199254740993],['A',1.5],['tag name',true]],[['z','001'],['a',null],['A',0],['tag name',[1,2]]]]",
        ),
        (
            "@plot:data:rows(['id','n'],[['003',2],['002',1],['004',0],['001',1]]) \
             | filter(r=>@r:n>0) | sort_by(r=>@r:n) | map(r=>@r:id)",
            "['002','001','003']",
        ),
    ] {
        let out = execute(&program(body)).unwrap();
        assert_eq!(out.result, execute(expected).unwrap().result, "{body}");
    }
}

#[test]
fn malformed_columns_and_rows_fail_at_the_library_and_call_site() {
    for (args, reason) in [
        ("['x',1],[]", "group_by"),
        ("['x',null],[]", "group_by"),
        ("['x','y','x'],[]", "[@unique_column]"),
        ("'x',[[1]]", "group_by"),
        ("['x'],1", "map"),
        ("['x'],[1]", "requires arrays"),
        ("['x'],[null]", "requires arrays"),
        ("['x','y'],[[1,2],[3]]", "equal lengths, got 2, 1"),
        ("['x','y'],[[1,2],[3,4,5]]", "equal lengths, got 2, 3"),
    ] {
        let source = program(&format!("@plot:data:rows({args})"));
        let files = [("main.hxs".into(), source)].into();
        let errors = compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
            .unwrap_err();
        let error = &errors[0];
        assert_eq!(error.file, "std:data/rows.hxs", "{args}");
        assert!(
            error.diag.msg.contains(reason) && error.diag.msg.contains("main.hxs:2:"),
            "{args}: {error}"
        );
        if reason.contains("lengths") {
            assert!(error.diag.msg.contains("`map` item 2"), "{error}");
        }
    }
}

#[test]
fn a_null_cell_is_rejected_only_when_a_numeric_column_reads_it() {
    let source = program(
        r#"@plot:data:rows(["id","n"],[["A",1],["B",null]]) as @rows;
draw chart([0,0],[200,100],x_axis=options(categorical=true))
    | bar(data=@rows,x="id",y="n");"#,
    );
    let error = &compile(&source).unwrap_err()[0];
    assert_eq!(error.line, 4);
    assert!(error.msg.contains("column `n` at data row 2"), "{error}");
}

#[test]
fn inline_data_and_styles_feed_the_grouping_library() {
    let source = program(
        r#"@plot:data:rows(["city","day","rain"],[["B","Mon",2],["A","Mon",5],["B","Tue",3],["A","Tue",4]]) as @data;
@plot:data:rows(["key","ink"],[["A","accent"],["B","warm"]]) as @styles;
@plot:data:split(@data,@styles,"city") as [@a,@b];
draw chart([0,0],[200,100],x_axis=options(categorical=true))
    | bar(data=@a:rows,x="day",y="rain",fill=@a:style:ink)
    | bar(data=@b:rows,x="day",y="rain",fill=@b:style:ink);"#,
    );
    let expected = compile(
        r#"draw chart([0,0],[200,100],x_axis=options(categorical=true))
    | bar(x=["Mon","Tue"],y=[5,4],fill="accent")
    | bar(x=["Mon","Tue"],y=[2,3],fill="warm");"#,
    )
    .unwrap();
    assert_eq!(
        svg::to_svg(&compile(&source).unwrap()),
        svg::to_svg(&expected)
    );
}

#[test]
fn fixed_width_work_grows_linearly_with_the_number_of_rows() {
    let mut previous = None;
    for n in [64, 512, 4096] {
        let src = program(&format!(
            "count(@plot:data:rows(['i','v'],map(range(0,{n}),i=>[@i,@i*2])))"
        ));
        let mut profile = WorkProfile::default();
        let out =
            execute_with_profile(&src, &Vars::new(), Font::builtin(), &mut profile)
                .unwrap();
        assert_eq!(out.result, Some(Value::Int(n)));
        assert_eq!(profile.budgets, 1);
        if let Some(cost) = previous {
            assert!(profile.charged <= cost * 8);
        }
        previous = Some(profile.charged);
    }
}
