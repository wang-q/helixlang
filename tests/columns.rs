use helixlang::{Var, Vars, compile_with, svg, table};

const DATA: &str = "x\ty\td\n1\t10\t1\n2\t20\t2\n2\t20\t2";
const PLOT: &str =
    "draw chart([0,0],[240,120]) | scatter(data=@t,x='x',y='y',error='d');";

fn columns(data: &str) -> Vars {
    Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(data).unwrap()),
    )])
}

#[test]
fn scatter_matches_records() {
    let rows = Vars::from([("t".into(), table::read(DATA).unwrap().rows)]);
    for axis in [
        "",
        ",x_axis=options(logarithmic=true)",
        ",x_axis=options(min=0,max=3)",
    ] {
        let src = PLOT.replace("120])", &format!("120]{axis})"));
        let render = |vars| svg::to_svg(&compile_with(&src, vars).unwrap());
        assert_eq!(render(&columns(DATA)), render(&rows));
    }
}

#[test]
fn validates_columns_and_limits_lookup_to_this_call() {
    assert!(table::read_columns("a\tb\n1\tx").is_err());
    for (src, data, msg) in [
        (PLOT.to_string(), "x\ty\td\n1\t10\t-1", "nonnegative"),
        (PLOT.replace("'x'", "'z'"), DATA, "z"),
        (PLOT.replace("@t", "'../t.tsv'"), DATA, "../t.tsv"),
        (
            PLOT.replace("120])", "120],x_axis=options(logarithmic=true))"),
            "x\ty\td\n0\t10\t1",
            "positive",
        ),
    ] {
        let errors = compile_with(&src, &columns(data)).unwrap_err();
        assert!(errors.iter().any(|e| e.msg.contains(msg)), "{errors:?}");
    }
    assert!(compile_with(&PLOT.replace("@t", "'t'"), &Vars::new()).is_err());
}

#[test]
fn library_returns_chart_and_parameters_shadow_inputs() {
    let render = |arg: &str| {
        let main = format!("import('lib.hxs') as @plot; draw @plot({arg});");
        let lib = format!(
            "t => {}",
            PLOT.trim_start_matches("draw ").trim_end_matches(';')
        );
        let mut vars = columns(DATA);
        vars.insert("rows".into(), table::read(DATA).unwrap().rows);
        let result = helixlang::compile_files(
            "main.hxs",
            &[("main.hxs".into(), main), ("lib.hxs".into(), lib)].into(),
            &vars,
            helixlang::Font::builtin(),
        )
        .unwrap();
        svg::to_svg(&result.execution().figure)
    };
    assert_eq!(render("@t"), render("@rows"));
    assert_ne!(render("@t"), render("filter(@rows,r => @r:x > 1)"));
}

#[test]
fn repeated_series_are_charged_before_emission() {
    let vars = columns(&format!("x\ty\td\n{}", "1\t2\t0\n".repeat(100_001)));
    let series = PLOT.split_once('|').unwrap().1.trim_end_matches(';');
    let src = format!(
        "draw chart([0,0],[240,120]){};",
        format!("|{series}").repeat(10)
    );
    let errors = compile_with(&src, &vars).unwrap_err();
    assert!(
        errors.iter().any(|e| e.msg.contains("1000000")),
        "{errors:?}"
    );
}
