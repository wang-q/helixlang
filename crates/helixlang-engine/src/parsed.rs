use crate::parse::parse_subset;
#[test]
fn compiles_a_figure_with_a_binding_and_nested_groups() {
    let source = "40 as @right; // bound before parsing\ndraw rect([2, 3],[20 + 20, 60], fill='paper', name='frame') | label([60,\"Box\"]);\ndraw group(at=[10, 20], rotate=15) {\n  draw line([0, 0],[@right, 30], stroke='accent', width=2);\n  draw group(scale=0.5) { draw line([0, 0],polar(30,50),xy([100, 100],anchor('frame','west'))); }\n}";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn diagnostics_map_back_through_each_expansion() {
    let source = "each [\"a\", \"longer Unicode 中文\"] as @x {\n  draw text([0,0],@x, size=true);\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(1).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (2, expected_col) && error.msg.contains("number")
    }));

    let source =
        "each [\"a\nb\", \"longer 中文\"] as @x {\n  draw text([0,0],@x, size=true);\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(2).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (3, expected_col) && error.msg.contains("number")
    }));

    let source = "each [\"a\", \"longer 中文\"] as @x {\n  draw text([0,0],@x);\n}\ndraw text([0,0],\"bad\", size=true);";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(3).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!((errors[0].line, errors[0].col), (4, expected_col));
}

#[test]
fn expression_diagnostics_use_the_new_parser() {
    for (source, marker) in [("2 +;", ';'), ("draw point([(2 +), 0],'p');", ')')] {
        let errors = crate::compile(source).unwrap_err();
        let expected_col = source.find(marker).unwrap() as u32 + 1;
        assert_eq!((errors[0].line, errors[0].col), (1, expected_col));
        assert!(errors[0].msg.contains("Syntax"), "{}", errors[0].msg);
    }
}

#[test]
fn a_failed_expression_is_not_an_empty_drawing_block() {
    for stmt in [
        "draw row([0,0],[@missing]);",
        "draw row([0,0],[math(@missing)]);",
        "draw edges([0,0],[[@missing,1]]);",
        "draw edges([0,0],[arm([0,1], width=@missing)]);",
        "draw paths() { draw line([0,0],[@missing,1]); }",
    ] {
        let source = format!("each [1] as @i {{\n  {stmt}\n}}");
        let errors = crate::compile(&source).unwrap_err();
        let col = stmt.find("@missing").unwrap() as u32 + 3;
        assert_eq!(errors.len(), 1, "{stmt}: {errors:?}");
        let error = &errors[0];
        assert_eq!((error.line, error.col), (2, col), "{stmt}: {error}");
        assert!(error.msg.contains("@missing"), "{stmt}: {error}");
        assert!(error.msg.contains("`each` item 1"), "{stmt}: {error}");
    }

    let errors =
        parse_subset("draw row([0,0],[@a,\n @b]);\ndraw point([0,0]);").unwrap_err();
    // The public evaluator reports its first failure per expression.
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].msg.contains("@a"));
    assert_eq!(errors[1].line, 3);
}

#[test]
fn path_steps_render_and_compile() {
    let source = "draw line([16, 20],sine([96, 70]),cosine([176, 20]), stroke='accent', width=2);\ndraw line([0, 0],hv([20, 10]),[40, 20],vh([60, 30]), stroke='text');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_paths_blocks() {
    let source = "draw rect([0, 0],[270, 100], fill='bg');\ndraw paths(fill=alpha('text',0.3)) { draw rect([20, 20],[100, 80]); draw circle([100, 50],30); draw ellipse([180, 50], size=[30, 20]); draw spline([140, 20],[150, 80],[160, 20]); };\ndraw rect([150, 20],[230, 80], fill=alpha('text',0.3));\ndraw circle([230, 50],30, fill=alpha('text',0.3));";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_expanded_edges() {
    let source = "draw rect([0, 0],[20, 20], name='a');\ndraw rect([80, 0],[100, 20], name='b');\ndraw rect([40, 60],[60, 80], name='c');\ndraw edges(anchor('a','east'),[arm(anchor('b','west'), arrow='end'),arm(anchor('c','south'), angle=45, arrow='start')], stroke='accent');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_relative_edges() {
    let source = "draw rect([0, 0],[20, 20], name='a');\ndraw edges(anchor('a','east'),[arm(relative([10, 0]), arrow='end'),arm(advance([0, 20]), angle=45, arrow='start')], stroke='accent');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_rows_with_text_and_math() {
    let source = "draw row([10, 50],[\"半径\",math(\"r\"),\"是 5\"], gap=8);";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_and_compiles_text_and_math_statements() {
    let source = "draw text([10, 20],\"A label\", size=12, color='accent', anchor='center');\ndraw math([30, 40],\"x^2\", size=14, color='warm');\ndraw text([10, 50],0.083333, decimals=2);\ndraw text([10, 30],1, decimals=0, pad=2, prefix=\"L\");\ndraw math([10, 10],3.14159, decimals=2);\ndraw text([0, 0],1267650600228229401496703205376.0, format='tally');\ndraw text([0, 10],{-1267650600228229401496703205376.0}, format='tally');\ndraw text([0, 0],\"WWWWWWWWWW\", size=300);\ndraw math([0, 10],\"z\", color='warm', size=12);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    let large_finite_size = "draw text([0, 0],\"WWWWWWWWWW\", size=3e38);";
    parse_subset(large_finite_size)
        .unwrap_or_else(|errors| panic!("{large_finite_size}: {errors:?}"));
}

#[test]
fn parses_nested_key_groups_and_mark_options() {
    for source in [
        "draw line([0, 0],[30, 20]) | label(text('A', color='warm') | pin(text('B', fill='paper')));",
        "draw line([0, 0],[30, 20]) | label(['north',text('A', color='warm')]);",
        "draw circle([0, 0],20) | label(['east',text('X', color='#ff0000')]) | with(stroke='none');",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    let source =
        "draw rect([0, 0],[80, 40]) | label(['north',text('A', color='warm')]);";
    let _ = crate::compile(source).unwrap();
    let source = "draw line([0, 0],[30, 20]) | label(options()) | with(color='warm') | pin(options(fill='paper'));";
    assert!(crate::compile(source).is_err());
    for source in [
        "draw circle([0,0],20) | label(options(angle=true));",
        "draw circle([0,0],20) | label(options() | equivalent());",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_styles_and_layers() {
    let source = "options(stroke='warm', width=2) as @outline;\ndraw rect([0, 0],[40, 40], style=@outline, fill='paper');\nlayer 1;\ndraw rect([40, 0],[80, 40], style=@outline, fill='paper');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in ["layer -1;", "layer 1.5;"] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_grid_and_point_statements() {
    let source = "draw grid([0, 0],[120, 90],30, stroke='border');\ndraw point([60, 60],'a', dot=true, fill='warm');\ndraw point([90, 30],'b');\ndraw line('a','b', stroke='accent');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw grid([0, 0],[120, 90], stroke='border');",
        "draw grid([0,0],[120,90],[30,30]) | with(step=[10,20,30]);",
        "draw grid([0, 0],[120, 90],'warm');",
        "draw point([10, 10], dot=true);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_cubic_curves() {
    let source = "draw curve([16, 24],[16, 130],[104, 130],[104, 24], stroke='accent', width=2);\ndraw curve([0, 0],[20, 30],[40, 30],[60, 0],[80, -30],[100, -30],[120, 0], stroke='warm');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw curve([0, 0],[10, 0],[10, 10]);",
        "draw curve([0, 0],[10, 0],[10, 10],[20, 0],[20, 10]);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_bends() {
    let source = "draw bend([20, 45],[220, 45], angle=45, stroke='text', width=2);\ndraw bend([20, 45],[220, 45], angle=[45,-135], stroke='accent', width=2);\ndraw bend([16, 32],[90, 32], angle=45, looseness=[2.2,0.2], stroke='accent', width=2);\ndraw bend([130, 32],[224, 32], angle=45, looseness=0.12, mindist=22, stroke='warm', width=2);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw bend([0, 0],[10, 0], angle=[30,45,60]);",
        "draw bend([0, 0],[10, 0], looseness=-1);",
        "draw bend([0, 0], angle=30);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_parabolas_and_braces() {
    let source = "draw parabola([16, 20],[76, 56], stroke='text', width=2);\ndraw parabola([96, 20],[156, 20], height=42, stroke='accent');\ndraw parabola([176, 20],[236, 56], apex=[200, 70], stroke='warm');\ndraw brace([20, 32],[110, 32], amplitude=18, stroke='accent');\ndraw brace([130, 32],[220, 32], amplitude=-18, aspect=0.35, stroke='warm');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw parabola([0, 0],[10, 0], apex=[5, 5], height=2);",
        "draw parabola([0, 0],[10, 0], aspect=1.5);",
        "draw brace([0, 0],[10, 0], amplitude=0);",
        "draw brace([0, 0],[10, 0], aspect=2);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_arcs_and_wedges() {
    let source = "draw arc([72, 45], r=34, angle=[0,90], width=5, stroke='accent');\ndraw arc([176, 45], r=34, angle=[0,-90], width=5, stroke='hot');\ndraw wedge([120, 60], r=[18,30], angle=[200,290], fill='hot', opacity=0.85);\ndraw wedge([120, 60], r=[34,38], angle=[0,270], stroke='text_dim', width=1);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw arc(r=0, angle=[0,90]);",
        "draw arc(r=10, angle=0);",
        "draw wedge([0, 0], r=[-1,3], angle=[0,90]);",
        "draw wedge([0, 0], r=[3,3], angle=[0,90]);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_picture_frame_statements() {
    let source = "page options(bbox=[[0, 0],[80, 60]]);\ndraw rect([0, 0],[80, 60], name='window', fill='paper');\ndraw group([rect([-10, -10],[90, 70], fill='accent')], clip='window');\npage options(left=0, right=80);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "page options(bbox=[0, 0]);",
        "clip [0, 0];",
        "page;",
        "page options() | middle(20);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_intersections_and_trees() {
    let source = "draw circle([0, 0],20, name='a');\ndraw circle([20, 0],20, name='b');\ndraw meet('a','b', take='above', name='c');\ndraw tree([120, 40],\"(A:1,B:1);\", depth=80, color='accent');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    assert_parse_error(
        "draw meet('a','b', take='above');",
        "`meet` requires a name",
    );
    assert_parse_error(
        "draw meet('a','b', take='north', name='c');",
        "`take` requires",
    );
    assert_parse_error(
        "draw meet('a','b', name=true);",
        "`name` requires nonempty text",
    );
}

#[test]
fn aside_coordinates_use_spacing_and_group_scope() {
    let source = "draw circle([100, 100],20, name='a');
        draw group(spacing=[90,30]) {
            draw circle(beside(anchor('a','center'),'below right'),5, name='b');
            draw group(spacing=40) {
                draw circle(beside(anchor('a','center'),'above'),5, name='c');
            }
            draw circle(beside(anchor('a','center'),'below'),5, name='d');
        }";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_shift_turn_interpolation_and_projection_coordinates() {
    let source = "draw point([0, 0],'a');\ndraw point([100, 0],'b');\ndraw point([50, 40],'c');\ndraw line(lerp('a','b',0.5),toward('a','b',60),toward('a','b',60,90), stroke='accent');\ndraw line(foot('c','b','a'),'c', stroke='warm');\ndraw line([0, 0],[20, 0],turn(polar(45,20)),turn([1, 1]), stroke='text');\ndraw point(offset([0, 0],[10, 0]),'s');\ndraw point(offset([0, 0],[10,0]),'x');\ndraw point(offset([0, 0],[0,10]),'y');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    assert_parse_error(
        "draw point(polar(30,-2),'p');",
        "Polar radius cannot be negative",
    );
    assert_parse_error(
        "draw point(offset([0, 0],[1, 0], xshift=2),'p');",
        "at `xshift` (UnknownName)",
    );
    assert_parse_error("draw point([[scale=2] 0, 0],'p');", "at `scale` (Syntax)");
}

fn assert_parse_error(source: &str, expected: &str) {
    let errors = parse_subset(source).expect_err(source);
    assert!(errors[0].msg.contains(expected), "{source}: {errors:?}");
}
