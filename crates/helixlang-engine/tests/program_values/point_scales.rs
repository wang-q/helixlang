//! A subset must reuse its parent's scales.
use helixlang_engine::{Item, compile, execute};
const LIB: &str = "import('plot.hxs') as @plot;";
#[test]
fn same_radii_and_ink_as_a_mapped_point() {
    let src = format!(
        "{LIB}draw @plot:scale:size_legend([1,4,9],9,12,'accent'); draw @plot:scale:color_bar([0,1],['#000000','#ffffff'],100);"
    );
    let fig = compile(&src).unwrap();
    assert_eq!(
        fig.items
            .iter()
            .filter_map(|i| if let Item::Circle { r, .. } = i {
                Some(*r)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        [4., 8., 12.]
    );
    for s in [
        "@plot:scale:color(0,[-1e308,1e308],['#000000','#ffffff'])=='#808080'",
        "@plot:scale:color(0,[-1,1],['warm','#234567','accent'])=='#234567'",
        "@plot:position:stack_points([1,2,1,3,1],-1)==[-1,-1,-2,-1,-3]",
        "all(range(0,100),i=>abs(@plot:position:jitter(@i,0.3))<=0.3)",
    ] {
        assert_eq!(
            execute(&format!("{LIB}{s}")).unwrap().result,
            execute("true").unwrap().result
        );
    }
    for s in [
        "@plot:scale:radius(-1,4,10)",
        "@plot:scale:color(3,[0,1],['warm','accent'])",
        "@plot:position:jitter(1,-1)",
        "@plot:position:stack_points([1,2],0)",
    ] {
        assert!(execute(&format!("{LIB}{s}")).is_err());
    }
}

#[test]
fn the_same_measured_breaks_color_tiles_disks_and_individual_values() {
    let setup =
        "[-1,0,9] as @d; ['#2166ac','#f7f7f7','#b2182b'] as @c; [-1,0,4,9] as @z;";
    let source = format!(
        "{LIB}{setup}
        draw chart([0,0],[240,100])
        | tile(x=[0,1,2,3],upper=[1,2,3,4],low=[0,0,0,0],high=[1,1,1,1],
            tone=@z,domain=@d,palette=@c)
        | scatter(x=[0.5,1.5,2.5,3.5],y=[1.5,1.5,1.5,1.5],
            tone=@z,domain=@d,palette=@c);"
    );
    let figure = compile(&source).unwrap();
    let colors = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, .. } | Item::Circle { style, .. } => match style.fill {
                Some(helixlang_engine::Paint::Solid(c)) => Some(c.hex()),
                _ => None,
            },
            _ => None,
        })
        .collect::<Vec<_>>();
    let expected = ["#2166ac", "#f7f7f7", "#d8949c", "#b2182b"];
    assert_eq!(&colors[..4], &expected);
    assert_eq!(&colors[4..], &expected);
    let manual =
        format!("{LIB}{setup}map(@z,v=>@plot:scale:color(@v,@d,@c))=={expected:?}");
    assert_eq!(
        execute(&manual).unwrap().result,
        execute("true").unwrap().result
    );
    let bar = compile(&format!(
        "{LIB}{setup}draw @plot:scale:color_bar(@d,@c,200);"
    ))
    .unwrap();
    assert!(
        bar.items.iter().any(
            |item| matches!(item, Item::Text { pos, text, .. } if text == "0" && pos.x == 20.)
        )
    );
    assert!(bar.items.iter().any(|item| {
        let Item::Rect {
            min, max, style, ..
        } = item
        else {
            return false;
        };
        min.x == 0.
            && max.x == 20.
            && matches!(style.fill, Some(helixlang_engine::Paint::Shade { top, bottom, .. })
                if top.hex() == expected[0] && bottom.hex() == expected[1])
    }));
}

#[test]
fn positions_keep_integer_residuals_and_transparency() {
    for (setup, expected) in [
        (
            "[@b,@b+2] as @d; @b+1 as @z; ['#000000','#ffffff'] as @c;",
            "#808080",
        ),
        (
            "[float(@b),@b+1,@b+3] as @d; @b+2 as @z; ['accent','#000000','#ffffff'] as @c;",
            "#808080",
        ),
        (
            "[-1e308,9e307,1e308] as @d; -5e306 as @z; ['#000000','#ffffff','accent'] as @c;",
            "#808080",
        ),
        (
            "[-1,0,4] as @d; 2 as @z; ['accent',alpha('#000000',0.2),alpha('#ffffff',0.8)] as @c;",
            "#80808080",
        ),
    ] {
        let s = format!("{LIB}9007199254740992 as @b;{setup}");
        assert_eq!(
            execute(&format!("{s}@plot:scale:color(@z,@d,@c)=='{expected}'"))
                .unwrap()
                .result,
            execute("true").unwrap().result,
            "{setup}"
        );
        let fig = compile(&format!(
            "{s}draw chart([0,0],[80,80])
                | scatter(x=[1],y=[1],tone=[@z],domain=@d,palette=@c);"
        ))
        .unwrap();
        let has_color = fig.items.iter().any(|it| {
            matches!(it, Item::Circle { style, .. }
                if matches!(style.fill, Some(helixlang_engine::Paint::Solid(c)) if c.hex() == expected))
        });
        assert!(has_color, "{setup}");
    }
}

#[test]
fn a_color_bar_must_have_room_for_every_interval_at_drawing_precision() {
    let colors = "['accent','warm','paper']";
    let bar = format!("{LIB}draw @plot:scale:color_bar([0,1,1+1e-10],{colors},200);");
    let errors = compile(&bar).unwrap_err();
    assert!(errors[0].msg.contains("color bar"), "{errors:?}");
    let source = format!(
        "{LIB}@plot:scale:color(1,[0,1,1+1e-10],{colors})==mix('warm','warm',0)"
    );
    assert_eq!(
        execute(&source).unwrap().result,
        execute("true").unwrap().result
    );
}

#[test]
fn invalid_breaks_are_caught_even_in_an_unused_part_of_the_palette() {
    for (d, c) in [
        ("[0]", "['warm','accent']"),
        ("[0,1,1]", "['warm','paper','accent']"),
        ("[0,1,-1]", "['warm','paper','accent']"),
        ("[0,1,2]", "['warm','accent']"),
        ("[0,1,1/0]", "['warm','paper','accent']"),
        ("[0,1,2]", "['warm','accent','bad color']"),
    ] {
        for call in [
            format!(
                "draw chart([0,0],[80,80]) | scatter(x=[1],y=[1],tone=[0],domain={d},palette={c});"
            ),
            format!("@plot:scale:color(0,{d},{c})"),
            format!("draw @plot:scale:color_bar({d},{c},200);"),
        ] {
            assert!(execute(&format!("{LIB}{call}")).is_err(), "{call}");
        }
    }
}
