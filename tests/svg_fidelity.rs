//! Check HXS string diagnostics, numeric precision and chart tick placement.
use helixlang::{Item, Var, Vars, compile, compile_with, svg};

#[test]
fn xml_text_is_checked_at_the_drawing_site() {
    for ch in ['\u{1}', '\u{fffe}', '\u{ffff}'] {
        let vars = Vars::from([("label".into(), Var::Text(format!("A{ch}B")))]);
        let errors = compile_with(
            "draw group(opacity=0.5) {\n draw text([0,0],@label);\n}",
            &vars,
        )
        .unwrap_err();
        assert_eq!(errors[0].line, 2);
        assert!(errors[0].msg.contains(&format!("U+{:04X}", ch as u32)));
    }
    let fig = compile("draw text([0,0],'A\u{85}&<B');").unwrap();
    assert!(svg::to_svg(&fig).contains("A\u{85}&amp;&lt;B"));
}

#[test]
fn hxs_lowering_keeps_small_dimensions_and_nearby_points() {
    let fig = compile(
        "draw circle([0,0],0.001,width=0.001);
        draw circle([2,2],0.005);
        draw line([10,1],[10.001,1]);
        draw text([0,1],'A',size=0.001);",
    )
    .unwrap();
    let [
        Item::Circle {
            r: small, style, ..
        },
        Item::Circle { r, .. },
        Item::Line { pts, .. },
        Item::Text { size, .. },
    ] = fig.items.as_slice()
    else {
        panic!("Unexpected HXS primitives: {:?}", fig.items);
    };
    assert_eq!(
        (*small, style.width, *r, *size),
        (0.001, 0.001, 0.005, 0.001)
    );
    assert_eq!((pts[0].x, pts[1].x), (10., 10.001));
}

#[test]
fn right_aligned_ticks_keep_the_measured_width_in_all_text_modes() {
    let f = compile(
        r##"draw chart([0,0],[180,92],x_axis=options(min=0,max=2,ticks=[0,1,2]),
        y_axis=options(min=-1000000000,max=0,ticks=[-1000000000,-500000000,0]))
        | scatter(x=[0,1,2],y=[-1000000000,-500000000,0],r=3,fill="#168b80");"##,
    )
    .unwrap();
    let tick = "-1000000000";
    let width = f.font.width(tick, 11.);
    for s in [
        svg::to_svg(&f),
        svg::to_svg_with_fonts(&f).unwrap(),
        svg::to_svg_with_subsets(&f).unwrap(),
        svg::to_html(&f, "signed ticks"),
    ] {
        let line = s
            .lines()
            .find(|line| line.contains(&format!(">{tick}</text>")))
            .unwrap();
        assert!(line.contains("lengthAdjust=\"spacing\""), "{line}");
        let w: f32 = line
            .split("textLength=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!((w - width).abs() < 0.006, "{line}");
    }
}
