//! Reusable group values and registered picture bodies.

use helixlang::{
    Font, Item, Library, Var, Vars, ast::Coord, compile, execute, parse::parse_subset,
    svg::to_svg,
};

#[test]
fn instances_are_groups() {
    let f = compile(
        "
        group([circle([0,0],3) | fill('warm')]) as @dot;
        draw @dot | at([10,0]) | name('a');
        draw group() { draw @dot | at([30,0]) | name('b'); }
        draw line('a','b');",
    )
    .unwrap();
    assert_eq!(f.items.len(), 3);
    assert!(matches!(f.items[1],Item::Circle{center,..} if center.x==30.));
}

#[test]
fn declarations_give_a_binding_hint_even_in_skipped_bodies() {
    assert!(!helixlang::STATEMENTS.contains(&"pic"));
    for src in [
        "pic dot { draw circle([0,0],1); }",
        "pic dot {} draw usepic('dot');",
        "draw group() { pic dot {} }",
        "each [] as @x {\n  pic left-node { draw circle([0,0],1); }\n}",
    ] {
        let d = &parse_subset(src).expect_err(src)[0];
        assert!(
            d.msg.contains("group([")
                && d.msg.contains("as @")
                && d.msg.contains("draw @"),
            "{src}: {d}"
        );
        assert_eq!(d.line, if src.starts_with("each") { 2 } else { 1 });
    }
    assert_eq!(
        execute("draw circle([0,0],1); (pic => @pic + 1)(2)")
            .unwrap()
            .result,
        execute("3").unwrap().result
    );
}

#[test]
fn a_picture_function_can_return_a_group_to_another_host() {
    let build = execute(
        "
        options() | fill('warm') as @paint;
        (r => group([circle([0,0],@r) | style(@paint), line([-2,0],[2,0])])) as @mark;
        @mark(4)",
    )
    .unwrap();
    assert!(!build.has_drawing());
    let vars = Vars::from([("dot".into(), Var::from(build.result.unwrap()))]);
    let f =
        helixlang::compile_with("draw @dot | at([12,8]); draw @dot | scale(2);", &vars)
            .unwrap();
    let direct = compile(
        "draw circle([12,8],4) | fill('warm');
        draw line([10,8],[14,8]); draw circle([0,0],8) | fill('warm');
        draw line([-4,0],[4,0]);",
    )
    .unwrap();
    assert_eq!(to_svg(&f), to_svg(&direct));
}

#[test]
fn a_picture_name_in_the_library_is_independent_of_the_binding() {
    let mut library = Library::default();
    library
        .register_pic("dot", "draw circle([0,0],4);")
        .unwrap();
    let source = "group([circle([0,0],2)]) as @dot;
        draw @dot; draw usepic('dot') | at([10,0]);";
    let registered = library
        .compile(source, &Vars::new(), Font::builtin())
        .unwrap();
    assert_eq!(
        to_svg(&registered),
        to_svg(&compile("draw circle([0,0],2); draw circle([10,0],4);").unwrap())
    );
    let d = &compile(source).unwrap_err()[0];
    assert!(d.msg.contains("registered") && d.msg.contains("dot"), "{d}");
    assert!(library.register_pic("bad", "draw usepic('dot');").is_err());
}

#[test]
fn registered_picture_names_can_have_hyphenated_segments() {
    let mut library = Library::default();
    let body = "draw circle([0,0],3) | fill('warm');";
    let bound = compile(
        "group([circle([0,0],3) | fill('warm')]) as @dot; draw @dot | at([4,8]);",
    )
    .unwrap();
    for name in ["左侧-node", "p2-_a", "_标记", "null"] {
        let use_pic = format!("draw usepic('{name}') | at([4,8]);");
        library.register_pic(name, body).unwrap();
        let registered = library
            .compile(&use_pic, &Vars::new(), Font::builtin())
            .unwrap();
        assert_eq!(to_svg(&registered), to_svg(&bound), "{name}");
        assert!(library.register_pic(name, body).is_err(), "{name}");
    }
    for name in ["", "left-", "-node", "a--b", "a-2", "a.b", "a b"] {
        assert!(library.register_pic(name, body).is_err(), "{name}");
    }
}

#[test]
fn library_marks_resolve_coordinates_without_global_state() {
    let mut lib = Library::default();
    lib.register_pic("dot", "draw circle([0,0],4) | fill('accent');")
        .unwrap();
    lib.register_coordinate(
        "middle",
        Coord::OnPath {
            name: "track".into(),
            t: 0.5,
        },
    )
    .unwrap();
    let src = "draw line([0,0],[80,0]) | name('track'); draw usepic('dot') | at('middle') | name('m');";
    let f = lib.compile(src, &Vars::new(), Font::builtin()).unwrap();
    assert!(matches!(f.items[1],Item::Circle{center,..} if center.x==40.));
    assert!(compile(src).is_err());
    assert!(lib.register_pic("dot", "").is_err());
    assert!(lib.register_pic("a;", "").is_err());
    assert!(
        lib.register_coordinate("middle", Coord::Abs(0., 0.))
            .is_err()
    );
    assert!(
        lib.compile(
            "pic dot {} draw usepic('dot');",
            &Vars::new(),
            Font::builtin()
        )
        .is_err()
    );
}

#[test]
fn sloped_marks_follow_the_world_tangent_once() {
    let f = compile(
        "group([circle([4,0],1)]) as @tip;
draw line([80,0],[0,0]) | name('track');
draw @tip | at(on_path('track',0.5)) | sloped();
draw group() | rotate(90) | scale(-2) {
  draw @tip | at(on_path('track',0.5)) | sloped() | upsidedown();
}
draw group() | at(on_path('track',0.5)) | sloped() | upsidedown() { draw circle([4,0],1); }",
    )
    .unwrap();
    assert_eq!(f.items.len(), 4);
    for (item, x) in f.items[1..].iter().zip([44., 32., 36.]) {
        assert!(matches!(item,Item::Circle{center,..} if center.x==x && center.y==0.));
    }
}

#[test]
fn repeated_marks_turn_on_a_curve() {
    let f = compile(
        "group([circle([4,0],1)]) as @tip;
draw curve([0,0],[0,80],[80,80],[80,0]) | name('track');
each [0,0.5,1] as @t {
  draw @tip | at(on_path('track',@t)) | sloped() | upsidedown();
}",
    )
    .unwrap();
    assert_eq!(f.items.len(), 4);
    let mapped = compile(
        "
        group([circle([4,0],1)]) as @tip;
        draw curve([0,0],[0,80],[80,80],[80,0]) | name('track');
        draw [0,0.5,1]
            | map(t => @tip | at(on_path('track',@t)) | sloped() | upsidedown())
            | group();",
    )
    .unwrap();
    assert_eq!(to_svg(&mapped), to_svg(&f));
    for (item, (x, y)) in f.items[1..].iter().zip([(0., 4.), (44., 60.), (80., -4.)]) {
        assert!(
            matches!(item,Item::Circle{center,..} if (center.x-x).abs()<0.01 && (center.y-y).abs()<0.01),
            "{item:?}"
        );
    }
}

#[test]
fn sloped_marks_require_a_path_and_one_rotation() {
    for (keys, expected) in [
        ("| sloped()", "`sloped` requires `at(on_path"),
        ("| at([1,2]) | sloped()", "`sloped` requires `at(on_path"),
        ("| upsidedown()", "`upsidedown` requires `sloped`"),
        (
            "| at(on_path('track',0.5)) | sloped() | rotate(20)",
            "`sloped` and `rotate`",
        ),
    ] {
        let src = format!(
            "group([circle([4,0],1)]) as @tip; draw line([0,0],[10,0]) | name('track'); draw @tip {keys};"
        );
        let ds = compile(&src).expect_err(&src);
        assert!(ds[0].msg.contains(expected), "{src}: {ds:?}");
    }
}

#[test]
fn forward_reference_uses_the_styled_tangent() {
    let f = compile(
        "options() | at(on_path('track',0.5)) | sloped() | upsidedown() as @follow;
draw circle('tip',1);
draw group() | style(@follow) { draw point([4,0],'tip'); }
draw line([0,0],[0,80]) | name('track');",
    )
    .unwrap();
    assert!(
        matches!(f.items[0],Item::Circle{center,..} if center.x==0. && center.y==44.)
    );
}

#[test]
fn picture_bindings_capture_the_definition_and_do_not_leak_between_calls() {
    let definitions = "
        2 as @x;
        { @x+1 as @radius; @radius+1 as @x; group([circle([@x,0],@radius)]) } as @dot;
        9 as @radius;
        20 as @x;
    ";
    for (a, b) in [(10, 30), (30, 10)] {
        let source = format!(
            "{definitions}
             draw @dot | at([{a},0]) | name('a');
             draw @dot | at([{b},0]) | name('b');
             draw circle([@x,0],@radius);"
        );
        for _ in 0..2 {
            let figure = compile(&source).unwrap();
            assert_eq!(figure.bindings.len(), 3);
            assert_eq!(figure.number("x"), Some(20.));
            assert_eq!(figure.number("radius"), Some(9.));
            assert_eq!(figure.items.len(), 3);
            for (item, (x, radius)) in figure.items.iter().zip([
                ((a + 4) as f32, 3.),
                ((b + 4) as f32, 3.),
                (20., 9.),
            ]) {
                assert!(
                    matches!(item, Item::Circle {center, r, .. } if center.x == x && *r == radius)
                );
            }
        }
    }
    assert!(
        compile(
            "{ 3 as @local; group([circle([0,0],@local)]) } as @dot; draw @dot; draw circle([0,0],@local);"
        )
        .is_err()
    );
}

#[test]
fn a_registered_picture_owns_its_inputs() {
    let mut lib = Library::default();
    let mut vars = Vars::from([("size".into(), Var::Num(3.))]);
    let font = Font::builtin();
    lib.register_pic_with("dot", "@size+1 as @r; draw circle([0,0],@r);", &vars, font)
        .unwrap();
    for x in [10., 22.] {
        vars.insert("size".into(), Var::Num(x));
        let fig = lib
            .compile("draw usepic('dot') | at([@size,0]);", &vars, font)
            .unwrap();
        assert!(fig.bindings.is_empty());
        assert!(
            matches!(fig.items.as_slice(), [Item::Circle { center, r: 4., .. }] if center.x == x as f32)
        );
    }
}

#[test]
fn registered_pictures_inherit_spacing_at_each_call_site() {
    let mut lib = Library::default();
    lib.register_pic("mark", "draw circle(beside('p','above'),1);")
        .unwrap();
    let fig = lib
        .compile(
            "draw point([0,0],'p');
         draw group() | spacing(12) {
             draw usepic('mark');
             draw usepic('mark') | spacing([5,8]);
         }
         draw usepic('mark');",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    let expected =
        compile("draw circle([0,12],1); draw circle([0,8],1); draw circle([0,60],1);")
            .unwrap();
    assert_eq!(to_svg(&fig), to_svg(&expected));
}

#[test]
fn expanded_pictures_share_the_group_nesting_limit() {
    let body = "draw group([circle([0,0],2)]);";
    let mut lib = Library::default();
    lib.register_pic("dot", body).unwrap();
    let compile_registered = |s: &str| lib.compile(s, &Vars::new(), Font::builtin());
    for blocks in [0, 6, 14] {
        let nested = |layers: usize, mark: &str| {
            let n = layers - blocks;
            format!(
                "{}draw {}{mark}{};{}",
                "draw group() {".repeat(blocks),
                "group([".repeat(n),
                "])".repeat(n),
                "}".repeat(blocks)
            )
        };
        let inline = |n| {
            format!(
                "group([group([circle([0,0],2)])]) as @dot;\n{}",
                nested(n, "@dot")
            )
        };
        assert_eq!(compile(&inline(14)).unwrap().items.len(), 1);
        assert_eq!(
            compile_registered(&nested(14, "usepic('dot')"))
                .unwrap()
                .items
                .len(),
            1
        );
        for ds in [
            parse_subset(&inline(15)).unwrap_err(),
            compile(&inline(15)).unwrap_err(),
            compile_registered(&nested(15, "usepic('dot')")).unwrap_err(),
        ] {
            assert!(ds[0].msg.contains("depth of 16"), "{ds:?}");
        }
    }
}
