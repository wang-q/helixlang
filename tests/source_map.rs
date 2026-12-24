use helixlang::{Font, Item, SourceOrigin, Vars, compile, compile_with_source_map, svg};

fn leaf(line: u32, each_copy: Option<usize>) -> SourceOrigin {
    SourceOrigin::leaf(line, each_copy)
}

#[test]
fn source_map_tracks_each_copies_and_shadow_items() {
    let source = "2 as @radius;\neach [10, 20] as @x {\n  draw circle([@x, 0],@radius) | shadow();\n}";
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(mapped.figure().items.len(), 4);
    assert_eq!(
        mapped.origins(),
        [
            leaf(3, Some(1)),
            leaf(3, Some(1)),
            leaf(3, Some(2)),
            leaf(3, Some(2)),
        ]
    );
}

#[test]
fn path_origins_keep_every_copy_number_at_the_loop_limit() {
    let source = "each range(4096) as @x {
        draw paths() { draw circle([@x,0],1); }
    }
    draw circle([0,0],1);";
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(mapped.origins().len(), 4097);
    for (i, origin) in mapped.origins()[..4096].iter().enumerate() {
        assert_eq!(*origin, leaf(2, Some(i + 1)));
    }
    assert_eq!(mapped.origins()[4096], leaf(4, None));
}

#[test]
fn source_map_keeps_original_lines_after_consecutive_bindings() {
    let source = concat!(
        "// Controls\n",
        "draw line([0, 0],[4, 0]);\n",
        "draw line([0, 0],[0, 4]);\n",
        "\n",
        "4 as @radius;\n",
        "2 as @offset;\n",
        "\n",
        "draw circle([0, 0],@radius);\n",
        "draw line([0, 0],[@offset, 0]);",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped
            .origins()
            .iter()
            .map(|origin| origin.line)
            .collect::<Vec<_>>(),
        [2, 3, 8, 9]
    );
}

#[test]
fn source_map_tracks_default_playground_lines() {
    let source = concat!(
        "// Controls\n",
        "layer 0;\n",
        "\n",
        "options() | stroke('text_secondary') | width(1) | arrow('end') as @axis;\n",
        "options() | fill(alpha('accent',0.18)) | stroke('accent') | width(1.4) as @slice;\n",
        "\n",
        "draw line([-132, 0],[132, 0]) | style(@axis);\n",
        "draw line([0, -118],[0, 118]) | style(@axis);\n",
        "\n",
        "84 as @r;\n",
        "42 as @deg;\n",
        "\n",
        "draw wedge([0,0]) | inner(0) | outer(@r) | from(0) | to(@deg) | style(@slice);\n",
        "draw circle([0, 0],@r) | stroke('accent') | width(1.6);\n",
        "\n",
        "draw math([-64, 46],\"\\sin\\\\theta\") | size(16) | color('accent');",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped
            .origins()
            .iter()
            .map(|origin| origin.line)
            .collect::<Vec<_>>(),
        [7, 8, 13, 14, 16]
    );
}

#[test]
fn traced_svg_adds_item_origins_without_changing_plain_svg() {
    let source = "draw circle([0, 0],2);\ndraw line([0, 0],[4, 0]);";
    let plain = compile(source).expect("source should compile");
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(svg::to_svg(&plain), svg::to_svg(mapped.figure()));
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=").count(), 2);
    assert!(traced.contains("data-hxs-line=\"1\""));
    assert!(traced.contains("data-hxs-line=\"2\""));
}

#[test]
fn traced_svg_rejects_a_map_with_the_wrong_item_count() {
    let figure = compile("draw circle([0, 0],2);").expect("source should compile");
    assert_eq!(
        svg::to_svg_with_source_map(&figure, &[]),
        Err("source map length must match the figure item count")
    );
}

#[test]
fn a_clip_after_an_unclipped_item_keeps_child_origins() {
    let source = concat!(
        "draw rect([0, 0],[20, 20]) | name('window') | fill('none') | stroke('none');\n",
        "draw circle([5, 5],2);\n",
        "draw group() | clip('window') {\n",
        "draw line([0, 0],[10, 10]);\n",
        "draw circle([10, 10],1); }",
    );
    let plain = compile(source).expect("source should compile");
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(svg::to_svg(&plain), svg::to_svg(mapped.figure()));
    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            leaf(2, None),
            SourceOrigin {
                line: 3,
                each_copy: None,
                usepic: None,
                children: vec![leaf(4, None), leaf(5, None)],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=").count(), 5);
    assert!(traced.contains("data-hxs-line=\"3\""));
    assert!(traced.contains("data-hxs-line=\"4\""));
    assert!(traced.contains("data-hxs-line=\"5\""));
}

#[test]
fn group_clip_keeps_child_origins_and_shadow_copies() {
    let source = concat!(
        "draw rect([0, 0],[20, 20]) | name('window') | fill('none') | stroke('none');\n",
        "draw group() | clip('window') {\n",
        "  draw line([0, 0],[10, 10]);\n",
        "  draw circle([10, 10],1) | shadow();\n",
        "}",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            SourceOrigin {
                line: 2,
                each_copy: None,
                usepic: None,
                children: vec![leaf(3, None), leaf(4, None), leaf(4, None)],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=\"4\"").count(), 2);
}

#[test]
fn nested_clips_keep_each_level_origins() {
    let source = concat!(
        "draw rect([0, 0],[20, 20]) | name('outer') | fill('none') | stroke('none');\n",
        "draw rect([2, 2],[18, 18]) | name('inner') | fill('none') | stroke('none');\n",
        "draw group() | clip('outer') {\n",
        "  draw line([0, 0],[5, 5]);\n",
        "  draw group() | clip('inner') {\n",
        "    draw circle([10, 10],1);\n",
        "  }\n",
        "}",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            leaf(2, None),
            SourceOrigin {
                line: 3,
                each_copy: None,
                usepic: None,
                children: vec![
                    leaf(4, None),
                    SourceOrigin {
                        line: 5,
                        each_copy: None,
                        usepic: None,
                        children: vec![leaf(6, None)],
                    },
                ],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line").count(), 6);
    assert_eq!(traced.matches("<g clip-path=").count(), 2);
}

#[test]
fn clip_children_keep_each_copy_numbers() {
    let source = concat!(
        "draw rect([0, 0],[20, 20]) | name('window') | fill('none') | stroke('none');\n",
        "draw group() | clip('window') {\n",
        "each [2, 8] as @x {\n",
        "  draw circle([@x, 5],1);\n",
        "} }",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            SourceOrigin {
                line: 2,
                each_copy: None,
                usepic: None,
                children: vec![leaf(4, Some(1)), leaf(4, Some(2))],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert!(traced.contains("data-hxs-line=\"4\" data-hxs-each-copy=\"1\""));
    assert!(traced.contains("data-hxs-line=\"4\" data-hxs-each-copy=\"2\""));
}

#[test]
fn traced_svg_rejects_a_map_with_missing_clip_children() {
    let source = concat!(
        "draw rect([0, 0],[20, 20]) | name('window') | fill('none') | stroke('none');\n",
        "draw group() | clip('window') {\n",
        "draw circle([10, 10],1); }",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");
    let mut origins = mapped.origins().to_vec();
    let clip = origins
        .iter_mut()
        .find(|origin| matches!(origin, SourceOrigin { children, .. } if !children.is_empty()))
        .expect("one clip origin");
    clip.children.pop();
    assert!(
        matches!(mapped.figure().items.last(), Some(Item::Clip { .. })),
        "the last item should be the clip"
    );
    assert_eq!(
        svg::to_svg_with_source_map(mapped.figure(), &origins),
        Err("source map must match the items inside each clip")
    );
}

#[test]
fn grouped_copies_keep_their_origins_inside_compound_clips() {
    let source = concat!(
        "draw paths() | name('p') { draw circle([0,0],20); draw circle([0,0],5); };\n",
        "draw group() | clip('p') { each [5,10] as @y {\n",
        "    draw line([0,@y],[20,@y]);\n",
        "} }\n",
        "draw circle([10,20],2);",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(
        mapped.origins()[1].children,
        [leaf(3, Some(1)), leaf(3, Some(2))]
    );
    assert_eq!(mapped.origins()[2], leaf(5, None));
}

#[test]
fn traces_distinguish_registered_pictures_calls_and_both_loops() {
    let mut library = helixlang::Library::default();
    library
        .register_pic(
            "pair",
            concat!(
                "2 as @r;\n",
                "each [0,5] as @offset {\n",
                "  draw circle([@offset,0],@r);\n",
                "}",
            ),
        )
        .unwrap();
    let src = concat!(
        "each [20,40] as @x {\n",
        "  draw usepic('pair') | at([@x,0]);\n",
        "}\n",
        "draw usepic('pair') | at([60,0]);\n",
        "42",
    );
    let mapped = library
        .compile_with_source_map(src, &Vars::new(), Font::builtin())
        .unwrap();
    assert_eq!(
        mapped.execution().result,
        Some(helixlang::expr::Value::Int(42))
    );
    assert_eq!(mapped.origins().len(), 6);
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins()).unwrap();
    for (i, origin) in mapped.origins().iter().enumerate() {
        assert_eq!(origin.line, 3);
        assert_eq!(origin.each_copy, Some(1 + i % 2));
        let call = origin.usepic.unwrap();
        assert_eq!(call.line, if i < 4 { 2 } else { 4 });
        assert_eq!(call.each_copy, (i < 4).then_some(1 + i / 2));
    }
    assert_eq!(traced.matches("data-hxs-usepic-line=\"2\"").count(), 4);
    assert_eq!(traced.matches("data-hxs-usepic-line=\"4\"").count(), 2);
    assert_eq!(traced.matches("data-hxs-usepic-each-copy=\"1\"").count(), 2);
    assert_eq!(traced.matches("data-hxs-usepic-each-copy=\"2\"").count(), 2);
    let plain = svg::to_svg(mapped.figure());
    assert_eq!(
        plain,
        svg::to_svg(&library.compile(src, &Vars::new(), Font::builtin()).unwrap())
    );
    assert!(!plain.contains("data-hxs"));
}

#[test]
fn map_builds_one_group_while_each_records_individual_iterations() {
    let points = "[[12,12],[36,12],[60,12]] as @points;\n";
    let map = "draw @points | map(p => circle(@p,8) | fill('warm')) | group();";
    let each = "each @points as @p {\n    draw circle(@p,8) | fill('warm');\n}";
    let run = |s| {
        compile_with_source_map(&format!("{points}{s}"), &Vars::new(), Font::builtin())
            .unwrap()
    };
    let (grouped, repeated) = (run(map), run(each));
    assert_eq!(
        svg::to_svg(grouped.figure()),
        svg::to_svg(repeated.figure())
    );
    assert_eq!(grouped.origins(), vec![leaf(2, None); 3]);
    assert_eq!(
        repeated.origins(),
        [leaf(3, Some(1)), leaf(3, Some(2)), leaf(3, Some(3))]
    );
}

#[test]
fn duplicate_names_quote_the_original_line_of_the_first_declaration() {
    for statement in [
        "draw point([0,0],'p');",
        "draw line([0,0],[2,0]) | name('p');",
    ] {
        let src = format!("// title\n\n1 as @x;\n{statement}\n{statement}");
        let errors = compile(&src).unwrap_err();
        assert_eq!(errors[0].line, 5);
        assert!(errors[0].msg.contains("on line 4"), "{errors:?}");
    }
}

#[test]
fn picture_diagnostics_relate_body_keys_to_their_instances() {
    let mut library = helixlang::Library::default();
    library
        .register_pic(
            "bad",
            concat!(
                "3 as @w;\n",
                "each [0,8] as @y {\n",
                "  draw group() {\n",
                "    draw circle([0,@y],@w)\n",
                "      | width('wide');\n",
                "  }\n",
                "}",
            ),
        )
        .unwrap();
    let source = "each [1,2] as @x {\n  draw usepic('bad') | at([@x,0]);\n}";
    let errors = library
        .compile(source, &Vars::new(), Font::builtin())
        .unwrap_err();
    assert_eq!(errors.len(), 4);
    for (i, e) in errors.iter().enumerate() {
        assert_eq!((e.line, e.col), (2, 3), "{e}");
        assert!(
            e.msg.contains(&format!(
                "registered pic on line 5 in `each` item {}",
                i % 2 + 1
            )),
            "{e}"
        );
        assert!(
            e.msg
                .contains(&format!("call in `each` item {}", i / 2 + 1)),
            "{e}"
        );
    }
}

#[test]
fn registered_body_lines_never_alias_lines_in_the_calling_file() {
    let mut lib = helixlang::Library::default();
    lib.register_pic("bad", "\n\ndraw circle([0,0],2) | width('wide');")
        .unwrap();
    let src = "1 as @r;\n\n\n   draw usepic('bad');\ndraw line([0,0],[1,1]);\ndraw line([2,2],[3,3]);";
    let errors = lib.compile(src, &Vars::new(), Font::builtin()).unwrap_err();
    assert_eq!((errors[0].line, errors[0].col), (4, 4));
    assert!(
        errors[0].msg.contains("registered pic") && errors[0].msg.contains("line 3"),
        "{errors:?}"
    );
}

#[test]
fn repeated_internal_names_report_both_placement_sites() {
    let source = "group([point([1,2],'same')]) as @mark;\n\
                  draw @mark;\n  draw @mark | at([20,0]);";
    let d = &compile(source).unwrap_err()[0];
    assert_eq!((d.line, d.col), (3, 3));
    assert!(d.msg.contains("on line 2"), "{d}");

    let mut lib = helixlang::Library::default();
    lib.register_pic("mark", "\n\n\ndraw point([1,2],'same');")
        .unwrap();
    let source = "usepic('mark') as @mark;\n\
                  draw @mark;\n  draw @mark | at([20,0]);";
    let d = &lib
        .compile(source, &Vars::new(), Font::builtin())
        .unwrap_err()[0];
    assert_eq!((d.line, d.col), (3, 3));
    assert!(
        d.msg
            .contains("line 4 in registered pic from `usepic` on line 2"),
        "{d}"
    );
    assert!(d.msg.ends_with("in registered pic on line 4"), "{d}");
}

#[test]
fn a_registered_group_in_an_array_keeps_nested_origins_and_coordinates() {
    use helixlang::{Library, PicCall, ast::Coord};
    let mut lib = Library::default();
    lib.register_coordinate("home", Coord::Abs(30., 10.))
        .unwrap();
    lib.register_pic(
        "dots",
        "options() | fill('warm') as @s;\n\
        draw group() | opacity(0.5) {\n\
            each [2,4] as @r {\n\
                draw circle([0,0],@r) | style(@s);\n\
            }\n\
        }",
    )
    .unwrap();
    let src = "group([usepic('dots')]) as @marks;\n\
        draw @marks | at('home');\n\
        draw @marks | at([50,10]);";
    let mapped = lib
        .compile_with_source_map(src, &Vars::new(), Font::builtin())
        .unwrap();
    assert_eq!(mapped.origins().len(), 2);
    for (i, container) in mapped.origins().iter().enumerate() {
        let call = Some(PicCall {
            line: i as u32 + 2,
            each_copy: None,
        });
        assert_eq!((container.line, container.usepic), (2, call));
        assert_eq!(container.children.len(), 2);
        for (j, child) in container.children.iter().enumerate() {
            assert_eq!(
                (child.line, child.each_copy, child.usepic),
                (4, Some(j + 1), call)
            );
        }
    }
    let direct = compile(
        "each [30,50] as @x {
        draw group() | opacity(0.5) {
            each [2,4] as @r { draw circle([@x,10],@r) | fill('warm'); }
        }
    }",
    )
    .unwrap();
    assert_eq!(svg::to_svg(mapped.figure()), svg::to_svg(&direct));
}
