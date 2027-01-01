//! Embedded SVG fonts keep text selectable.
use helixlang::{compile, svg};

#[test]
fn embeds_only_used_files_once_across_clips() {
    let fig = compile(
        r#"draw rect([0,0],[80,80], name='box');
 draw text([0,0],"A & B");
 draw group(clip='box') { draw text([20,20],"[A]{cut=bold}B", rotate=20); }"#,
    )
    .unwrap();
    let out = svg::to_svg_with_fonts(&fig).unwrap();
    assert_eq!(out.matches("@font-face").count(), 2);
    assert_eq!(out.matches("data:font/ttf;base64,AAEA").count(), 2);
    assert!(out.contains("A &amp; B") && out.contains("rotate("));
    assert!(out.contains("font-weight:700") && out.contains("font-weight=\"700\""));
    assert_eq!(out, svg::to_svg_with_fonts(&fig).unwrap());
    assert!(svg::to_html_with_fonts(&fig, "a&b").unwrap().contains(&out));
    assert!(!svg::to_svg(&fig).contains("@font-face"));
}

#[test]
fn no_text_needs_no_fonts() {
    let fig = compile(r#"draw math([0,0],"a+b");"#).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg_with_fonts(&fig).unwrap());
}

#[test]
fn selectable_subset_is_smaller_and_deterministic() {
    let f = compile(include_str!("../../figures/tree.hxs")).unwrap();
    let s = svg::to_svg_with_subsets(&f).unwrap();
    assert!(s.len() < svg::to_svg_with_fonts(&f).unwrap().len());
    assert!(s.contains("Homo sapiens") && s.contains("data:font/ttf;base64,"));
    assert_eq!(svg::to_svg_with_subsets(&f).unwrap(), s);
    assert!(svg::to_html_with_subsets(&f, "Tree").unwrap().contains(&s));
    let f = compile("draw text([0,0],\"🫠\");").unwrap();
    assert!(svg::to_svg_with_subsets(&f).is_err());
}
