//! Embedded SVG fonts keep text selectable.
use helixlang::{compile, svg};

#[test]
fn embeds_only_used_files_once_across_clips() {
    let fig = compile(
        r#"draw rect([0,0],[80,80]) | name('box');
 draw text([0,0],"A & B");
 draw group() | clip('box') { draw text([20,20],"[A]{cut=bold}B") | rotate(20); }"#,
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
fn every_cut_has_a_matching_family() {
    for face in ["sans", "serif", "mono"] {
        let run = "A[B]{cut=bold}[C]{cut=italic}[D]{cut=bold-italic}";
        let fig =
            compile(&format!(r#"draw text([0,0],"{run}") | face('{face}');"#)).unwrap();
        let out = svg::to_svg_with_fonts(&fig).unwrap();
        assert_eq!(out.matches("@font-face").count(), 4);
        assert_eq!(out.matches("font-style:italic").count(), 2);
        for attr in out.split("font-family=\"").skip(1) {
            let family = attr.split('"').next().unwrap();
            assert!(out.contains(&format!("font-family:{family};")));
        }
    }
}

#[test]
fn missing_glyph_in_later_run_is_an_error() {
    let fig = compile(r#"draw text([0,0],"ASCII"); draw text([1,1],"树");"#).unwrap();
    assert!(svg::to_svg_with_fonts(&fig).unwrap_err().contains("U+6811"));
}

#[test]
fn no_text_needs_no_fonts() {
    let fig = compile(r#"draw math([0,0],"a+b");"#).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg_with_fonts(&fig).unwrap());
}

#[test]
fn identical_custom_font_files_share_a_rule() {
    use helixlang::{Font, Vars, compile_with_font};
    let load = || {
        Font::from_bytes(include_bytes!("../assets/fonts/NotoSansSC-ascii.ttf")).unwrap()
    };
    let font = load().with_bold(load());
    let fig =
        compile_with_font(r#"draw text([0,0],"A[B]{cut=bold}");"#, &Vars::new(), &font)
            .unwrap();
    let out = svg::to_svg_with_fonts(&fig).unwrap();
    assert_eq!(out.matches("@font-face").count(), 1);
    assert_eq!(out.matches("font-family=\"HxsFont0\"").count(), 2);
}

#[test]
fn selectable_subset_is_smaller_and_deterministic() {
    let f = compile(include_str!("../figures/tree.hxs")).unwrap();
    let s = svg::to_svg_with_subsets(&f).unwrap();
    assert!(s.len() < svg::to_svg_with_fonts(&f).unwrap().len());
    assert!(s.contains("Homo sapiens") && s.contains("data:font/ttf;base64,"));
    assert_eq!(svg::to_svg_with_subsets(&f).unwrap(), s);
    assert!(svg::to_html_with_subsets(&f, "Tree").unwrap().contains(&s));
    let f = compile("draw text([0,0],\"🫠\");").unwrap();
    assert!(svg::to_svg_with_subsets(&f).is_err());
}
