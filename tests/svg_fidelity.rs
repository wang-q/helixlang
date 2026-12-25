//! Keep valid text and distinct drawing coordinates through SVG serialization.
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
fn checked_writers_reject_invalid_host_text_and_titles() {
    let mut fig = compile("draw text([0,0],'example');").unwrap();
    assert!(svg::to_html_with_options(&fig, "bad\u{ffff}", Default::default()).is_err());
    let Item::Text { text, .. } = &mut fig.items[0] else {
        panic!()
    };
    text.push('\r');
    assert!(svg::to_svg(&fig).contains("example&#13;"));
    let Item::Text { text, .. } = &mut fig.items[0] else {
        unreachable!()
    };
    text.push('\u{1}');
    assert!(
        svg::to_svg_with_options(&fig, Default::default())
            .unwrap_err()
            .contains("U+0001")
    );
}

#[test]
fn small_dimensions_and_nearby_points_survive() {
    let fig = compile(
        "draw circle([0,0],0.001,width=0.001);
        draw circle([2,2],0.005);
        draw line([10,1],[10.001,1]);
        draw text([0,1],'A',size=0.001);",
    )
    .unwrap();
    let s = svg::to_svg(&fig);
    for part in [
        "r=\"0.001\"",
        "r=\"0.005\"",
        "stroke-width=\"0.001\"",
        "M 10 -1 L 10.001 -1",
        "font-size=\"0.001\"",
    ] {
        assert!(s.contains(part), "{s}");
    }
}
