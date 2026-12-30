//! A tip is an immutable expression value. The receiving path supplies its widths.

use helixlang::{Arrow, Item, Style, TipFill, TipKind, TipMode, compile, execute, svg};

fn styles(source: &str) -> Vec<Style> {
    compile(source)
        .unwrap_or_else(|d| panic!("{source}: {d:?}"))
        .items
        .into_iter()
        .map(|item| match item {
            Item::Line { style, .. } => style,
            _ => panic!("expected a line"),
        })
        .collect()
}

#[test]
fn tip_arguments_are_expressions_and_with_returns_a_copy() {
    let program = r#"
        5 as @n;
        "Stealth" | tip(angle=30*2, side=@n*2) as @head;
        @head | with(at="both", fill="none", side=20) as @pair;
        draw line([0,24],[80,24], arrow=@head);
        draw line([0,0],[80,0]) | with(arrow=@pair);
        [@head:kind, @head:shape, @head:side, @pair:side]
    "#;
    let run = execute(program).unwrap();
    assert_eq!(
        run.result,
        execute("['tip','Stealth',10,20]").unwrap().result
    );
    let [Item::Line { style: a, .. }, Item::Line { style: b, .. }] =
        run.figure.items.as_slice()
    else {
        panic!("expected two lines")
    };
    assert_eq!(a.arrow, Arrow::End);
    let t = a.heads.end[0];
    assert_eq!(t.kind, TipKind::Stealth);
    assert_eq!(t.fill, TipFill::Ink);
    assert!((t.length - 8.660254).abs() < 0.001);
    assert!((t.width - 10.).abs() < 0.001);
    assert_eq!(b.arrow, Arrow::Both);
    assert_eq!(b.heads.start[0], b.heads.end[0]);
    assert_eq!(b.heads.end[0].fill, TipFill::Open);
    assert!((b.heads.end[0].width - 20.).abs() < 0.001);
}

#[test]
fn one_bound_style_resolves_against_each_paths_final_widths() {
    let lines = styles(
        r#"
        tip("Stealth", length=[0,3,0.5], width_ratio=0.5, line_ratio=0.1) as @head;
        options(arrow=@head, width=2) as @pen;
        draw line([0,0],[100,0], style=@pen);
        draw line([0,30],[100,30], style=@pen, double=["bg",4]);
        draw line([0,60],[100,60], style=@pen, double="bg") | with(width=3);
        draw line([0,90],[100,90], style=@pen, arrow="none");
        draw line([0,120],[100,120], style=@pen, stroke="none");
    "#,
    );
    for (line, length) in lines.iter().zip([6., 15., 18.]) {
        let t = line.heads.end[0];
        assert_eq!(t.length, length);
        assert_eq!(t.width, length / 2.);
        assert_eq!(t.line, length * 0.1);
    }
    assert_eq!(lines[3].arrow, Arrow::No);
    assert!(lines[3].heads.is_none());
    assert_eq!(lines[4].heads.end[0].length, 6.);
}

#[test]
fn arrays_are_outermost_first_at_each_end() {
    let lines = styles(
        r#"
        tip("Circle", at="both", mode="quick") as @outer;
        tip("Bar", at="start", stop="tip") as @left;
        tip("Stealth", mode="flex", factor=0.25, stop="base") as @right;
        draw line([0,0],[100,0], arrow=[@outer,@left,@right]);
        draw line([0,24],[100,24], arrow=map(["Latex","Bar"], s => tip(@s)));
    "#,
    );
    let h = &lines[0].heads;
    assert_eq!(h.nstart, 2);
    assert_eq!(h.nend, 2);
    assert_eq!(h.start[0].kind, TipKind::Circle);
    assert_eq!(h.end[0].kind, TipKind::Circle);
    assert_eq!(h.start[1].kind, TipKind::Bar);
    assert_eq!(h.end[1].kind, TipKind::Stealth);
    assert_eq!((h.stop_start, h.stop_end), (1, 2));
    assert!(h.cuts_quickly(Arrow::Start));
    assert!(!h.cuts_quickly(Arrow::End));
    assert_eq!(h.end[0].mode, TipMode::Flex(1.));
    assert_eq!(h.end[1].mode, TipMode::Flex(0.25));
    assert_eq!(lines[1].heads.end[0].kind, TipKind::Latex);
    assert_eq!(lines[1].heads.end[1].kind, TipKind::Bar);
}

#[test]
fn host_records_and_computed_colors_use_the_same_contract() {
    let render = |arrow: &str| {
        let src = format!("draw line([0,0],[100,0], arrow={arrow});");
        svg::to_svg(&compile(&src).expect(&src))
    };
    assert_eq!(
        render(
            "[['kind','tip'],['shape','Stealth'],['stroke','warm'],['fill',alpha('accent',0.3)]]"
        ),
        render("tip('Stealth', fill=alpha('accent',0.3), stroke='warm')")
    );
    assert_eq!(
        render("tip('Stealth', angle=60, side=10)"),
        render("tip('Stealth', side=10, angle=60)")
    );
    assert_eq!(
        render("tip('Latex') | with(shape='Circle')"),
        render("tip('Circle')")
    );
}

#[test]
fn opacity_is_applied_once_to_each_source_of_tip_color() {
    let lines = styles(
        r#"
        tip("Stealth", at="both", stroke=alpha("warm",0.4), fill=alpha("accent",0.6)) as @head;
        draw line([0,0],[80,0], arrow=@head, opacity=0.5);
        draw line([0,24],[80,24], arrow=@head);
        draw line([0,48],[80,48], stroke="none", arrow=tip("Latex"), opacity=0.5);
        draw line([0,72],[80,72], stroke="none", arrow="both", opacity=0.5);
        draw line([0,96],[80,96], stroke=alpha("warm",0.4), arrow=tip("Bar"), opacity=0.5);
    "#,
    );
    for end in [Arrow::Start, Arrow::End] {
        for (style, a) in [(&lines[0], 0.5), (&lines[1], 1.)] {
            let head = style.heads.at(end)[0];
            assert_eq!(head.ink.unwrap().a, 0.4 * a);
            let TipFill::Colour(fill) = head.fill else {
                panic!("expected an explicit fill")
            };
            assert_eq!(fill.a, 0.6 * a);
        }
        assert_eq!(lines[3].heads.list(end, 1.).0[0].ink.unwrap().a, 0.5);
    }
    assert_eq!(lines[2].heads.end[0].ink.unwrap().a, 0.5);
    assert_eq!(lines[4].stroke.unwrap().a, 0.2);
    assert_eq!(lines[4].heads.end[0].ink, None);
}

#[test]
fn dimensions_are_checked_after_evaluating_the_width_and_before_shortening() {
    let lines = styles(
        r#"
        tip("Stealth", angle=60, side=[2,4], line_ratio=[1,0,0.5],
            inset_ratio=[0,0.2,1], scale=[2,3]) as @head;
        draw line([0,0],[80,0], arrow=@head, width=2);
    "#,
    );
    let head = lines[0].heads.end[0];
    assert!((head.length - 17.320508).abs() < 0.001);
    assert!((head.width - 30.).abs() < 0.001);
    assert!((head.inset - (head.length * 0.2 + 4.)).abs() < 0.001);
    assert_eq!(head.line, 2.);
    for (args, why) in [
        ("'To', length=[-3,1], width=10", "negative"),
        ("'Stealth', line_ratio=[-10,0,2]", "negative"),
        ("'Stealth', length=[0,3e38]", "finite"),
    ] {
        let src = format!("draw line([0,0],[80,0], width=2, arrow=tip({args}));");
        let d = &compile(&src).expect_err(&src)[0];
        assert!(d.msg.contains(why), "{src}: {d}");
        assert_eq!(d.col as usize, src.find("arrow").unwrap() + 1, "{d}");
    }
}

#[test]
fn invalid_tip_arguments_are_diagnosed_at_the_call() {
    for (source, key, message) in [
        ("tip('Stealth', side=10)", "side", "angle"),
        ("tip('Stealth', angle=180)", "angle", "180"),
        (
            "tip('Stealth', angle=60, side=10, length=12)",
            "side",
            "length",
        ),
        ("tip('Stealth', width=-3)", "width", "negative"),
        (
            "tip('Stealth', lenght=2)",
            "lenght",
            "did you mean `length`",
        ),
        ("tip('Stealth', length=[1,2,3,4])", "length", "array"),
        ("tip('Stealth', length=Inf)", "length", "finite"),
        ("tip('Stealth', factor=1)", "factor", "mode"),
        ("tip('Stealth', at='nowhere')", "at", "start"),
        ("tip('Stealth', reversed=1)", "reversed", "boolean"),
        ("tip('Hooks', arc=1e28)", "arc", "360"),
        ("tip('Stealth', mode='bend', factor=0.5)", "factor", "mode"),
        ("tip('Stealth') | with(side=12)", "side", "angle"),
        ("tip('Stealth') | with(dash=[3,1])", "dash", "tip"),
        ("tip('Stealth', fill='#中文')", "fill", "Invalid color"),
        ("tip('Stealth', width=1, width=2)", "width", "Duplicate"),
        (
            "each [] as @v { draw line([0,0],[1,1], arrow=tip('Stealth', widht=8)); }",
            "widht",
            "Unknown",
        ),
        ("draw line([0,0],[20,0], side=4);", "side", "Unknown"),
        (
            "draw line([0,0],[20,0], arrow=tip('Stealth', side='x', angle=60));",
            "side",
            "number",
        ),
    ] {
        let source = format!("'中'; {source}");
        let d = &execute(&source).expect_err(&source)[0];
        assert!(d.msg.contains(message), "{source}: {d}");
        assert_eq!(
            d.col as usize,
            source[..source.rfind(key).unwrap()].chars().count() + 1,
            "{source}: {d}"
        );
    }
}

#[test]
fn invalid_stacks_and_untyped_records_are_rejected() {
    for (arrow, reason) in [
        ("'-{Stealth[angle=60:10]}'", "tip("),
        ("'->'", "tip("),
        ("[]", "arrow"),
        ("[tip('Bar'), 'end']", "tip"),
        ("[['kind','tip']]", "shape"),
        (
            "[['kind','tip'],['shape','Bar'],['shape','Circle']]",
            "Duplicate",
        ),
        ("[['kind','tip'],['shape','Bar'],['items',[]]]", "items"),
        ("[['kind','tip'],['shape','Bar'],['at','bad']]", "at"),
        ("options(width=1)", "tip"),
        (
            "[tip('to'),tip('to'),tip('to'),tip('to'),tip('to',at='both')]",
            "at most",
        ),
        (
            "[tip('to', stop='tip'),tip('to', stop='base',at='both')]",
            "stop",
        ),
        ("[tip('to', stop='base'),tip('to')]", "innermost"),
    ] {
        let src = format!("draw line([0,0],[100,0], arrow={arrow});");
        let d = &compile(&src).expect_err(&src)[0];
        assert!(d.msg.contains(reason), "{src}: {d}");
        assert_eq!(d.col as usize, src.find("arrow").unwrap() + 1, "{d}");
    }
    for src in [
        "draw tip('Stealth');",
        "tip('to') | offset([1,2])",
        "tip('to') | with(mark=mark('circle', at=0.5))",
        "[['kind','tip'],['shape','Stealth'],['width',-1]] | with(width=10)",
    ] {
        execute(src).expect_err(src);
    }
}
