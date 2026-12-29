use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn adjacent_cells_and_repeats() {
    for case in [
        r#"@plot:stat:hexbin([[0,0],[0.2,0],[1.7,0],[-1.7,0],[0.87,1.5]],1) as @b;
        map(@b,row=>last(@row))==[2,1,1,1] and abs(first(last(@b))-sqrt(3)/2)<1e-10
        and first(item(@b,2))<0"#,
        r#"count(@plot:geom:hexagon([1,3],2))==6 and @plot:stat:hexbin([],1)==[]"#,
        r#"@plot:stat:hexbin([[0,0],[sqrt(3)/2,0],[sqrt(3)/2,0]],1) as @b;
        sum(map(@b,p=>last(@p)))==3"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:hexbin([[1,2]],0)",
        "@plot:stat:hexbin([[1,null]],1)",
        "@plot:geom:hexagon([2,3],-1)",
        "@plot:stat:hexbin([[1,2,3]],1)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"each @plot:stat:hexbin([[0,0],[9,1]],4) as [@x,@y,@n] {
        draw line(@plot:geom:hexagon([@x,@y],4),close=true,fill="warm");
    }"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn irregular_points_match_nearest_center_search() {
    // Enumerate physical centers independently of the library's cube rounding.
    let mut points = Vec::new();
    let mut cells: Vec<(f64, f64, usize)> = Vec::new();
    for i in 0..211 {
        let x = ((i * 43) % 211) as f64 / 15. - 7.07;
        let y = ((i * 71) % 211) as f64 / 17. - 6.03;
        points.push([x, y]);
        let mut nearest = (f64::INFINITY, 0., 0.);
        for row in -6_i32..=6 {
            for col in -6..=6 {
                let u = (col as f64 + (row.abs() % 2) as f64 / 2.) * 3f64.sqrt();
                let v = 1.5 * row as f64;
                let d = (x - u).hypot(y - v);
                if d < nearest.0 {
                    nearest = (d, u, v);
                }
            }
        }
        let (_, u, v) = nearest;
        if let Some(cell) = cells.iter_mut().find(|c| c.0 == u && c.1 == v) {
            cell.2 += 1;
        } else {
            cells.push((u, v, 1));
        }
    }
    let expected = cells
        .into_iter()
        .map(|(x, y, n)| [x, y, n as f64])
        .collect::<Vec<_>>();
    let source = format!(
        "{LIB}all(zip_strict(@plot:stat:hexbin({points:?},1),{expected:?}),([a,b])=>all(zip_strict(@a,@b),([x,y])=>abs(@x-@y)<1e-10))"
    );
    assert_eq!(execute(&source).unwrap().result, Some(Value::Bool(true)));
}
