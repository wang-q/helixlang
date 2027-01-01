//! Outline export of compiled text, including rich runs and a tree.
use helixlang::{
    compile,
    svg::{self, SvgOptions},
};
const OUTLINE: SvgOptions = SvgOptions { outline_text: true };

#[test]
fn a_tree_can_be_outlined_without_changing_its_default_export() {
    let fig = compile(include_str!("../../figures/tree.hxs")).unwrap();
    assert_eq!(
        svg::to_svg(&fig),
        svg::to_svg_with_options(&fig, SvgOptions::default()).unwrap()
    );
    let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
    assert!(!out.contains("<text") && !out.contains("font-family"));
    assert!(out.contains("<use "));
    assert_eq!(out, svg::to_svg_with_options(&fig, OUTLINE).unwrap());
    let html = svg::to_html_with_options(&fig, "A & B", OUTLINE).unwrap();
    assert!(html.contains(&out) && html.contains("<title>A &amp; B</title>"));
}

#[test]
fn multi_colour_rotation_and_clip_survive_outlining() {
    let fig = compile(
        r#"draw rect([0,0],[130,100], name='box');
           draw group(clip='box') { draw text([65,50],"[AB]{color=warm}A", rotate=30, size=20); }"#,
    )
    .unwrap();
    let plain = svg::to_svg(&fig);
    let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
    for turn in plain.split("rotate(").skip(1) {
        assert!(out.contains(turn.split(')').next().unwrap()));
    }
    assert!(out.contains("clip-path=") && out.contains("#ffb861"));
    assert_eq!(out.matches("<use ").count(), 3);
    assert_eq!(out.matches("<path id=\"glyph").count(), 2);
}

#[test]
fn outline_golden() {
    let fig = compile(
        r#"page options(bbox=[[0,0],[70,40]]); draw text([35,20],"OO", size=20, rotate=15, color='accent');"#,
    )
    .unwrap();
    let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
    assert_eq!(out, include_str!("../golden/outline/rotated.svg"));
}
