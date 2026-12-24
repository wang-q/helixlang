//! SVG outlines retain the glyph origins used by the PDF writer.
use helixlang::{
    Item, compile, pdf,
    svg::{self, SvgOptions},
};
const OUTLINE: SvgOptions = SvgOptions { outline_text: true };

#[test]
fn default_and_math_output_stay_unchanged() {
    let fig = compile(include_str!("../figures/tree.hxs")).unwrap();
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
fn missing_glyph_in_a_clip_is_an_error() {
    let fig =
        compile(r#"draw rect([0,0],[70,70]) | name('box'); draw group() | clip('box') { draw text([30,30],"树"); }"#)
            .unwrap();
    assert!(svg::to_svg(&fig).contains('树'));
    let err = svg::to_svg_with_options(&fig, OUTLINE).unwrap_err();
    assert!(err.contains("has no glyph for `树` (U+6811)"), "{err}");
    assert!(svg::to_html_with_options(&fig, "test", OUTLINE).is_err());
}

#[test]
fn all_faces_and_cuts_have_distinct_outlines() {
    for face in ["sans", "serif", "mono"] {
        let mut shapes = std::collections::HashSet::new();
        for cut in ["plain", "bold", "italic", "bold-italic"] {
            let fig = compile(&format!(
                "draw text([0,0],\"[H]{{cut={cut}}}\") | face('{face}');"
            ))
            .unwrap();
            let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
            shapes.insert(
                out.split(" d=\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap()
                    .to_owned(),
            );
        }
        assert_eq!(shapes.len(), 4, "{face}");
    }
}

fn origins(svg: &str) -> Vec<f32> {
    svg.lines()
        .filter(|s| s.starts_with("<use "))
        .map(|s| {
            s.split("translate(")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect()
}

#[test]
fn spacing_matches_pdf_and_preserves_spaces() {
    for face in ["sans", "serif", "mono"] {
        let source = format!(
            r#"page options() | bbox([[0,0],[300,200]]); draw text([150,100],"H H") | anchor('base') | size(20) | face('{face}');"#
        );
        let mut fig = compile(&source).unwrap();
        let Item::Text {
            text_length,
            face,
            cut,
            ..
        } = &mut fig.items[0]
        else {
            panic!()
        };
        *text_length = Some(120.);
        let glyph = face.width(&fig.font, *cut, "H", 20.);
        let natural = face.width(&fig.font, *cut, "H H", 20.);
        let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
        let xs = origins(&out);
        assert_eq!(xs.len(), 2);
        assert_eq!(xs[0], 90.);
        assert!((xs[1] - (210. - glyph)).abs() < 0.01);
        let bytes = pdf::to_pdf(&fig).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let matrix = text
            .split(" Tm")
            .next()
            .unwrap()
            .split_whitespace()
            .rev()
            .nth(1)
            .unwrap()
            .parse::<f32>()
            .unwrap();
        let gap = text
            .split(" Tc")
            .next()
            .unwrap()
            .split_whitespace()
            .next_back()
            .unwrap()
            .parse::<f32>()
            .unwrap();
        assert_eq!(xs[0], matrix);
        assert!((gap - (120. - natural) / 2.).abs() < 1e-3);
    }
}

#[test]
fn multi_colour_rotation_and_clip_survive_outlining() {
    let fig = compile(
        r#"draw rect([0,0],[130,100]) | name('box');
           draw group() | clip('box') { draw text([65,50],"[AB]{color=warm}A") | rotate(30) | size(20); }"#,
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
        r#"page options() | bbox([[0,0],[70,40]]); draw text([35,20],"OO") | size(20) | rotate(15) | color('accent');"#,
    )
    .unwrap();
    let out = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
    assert_eq!(out, include_str!("golden/outline/rotated.svg"));
}

#[test]
fn single_glyph_uses_the_supplied_face_and_ignores_spacing() {
    let font = helixlang::Font::from_bytes(include_bytes!(
        "../assets/fonts/NotoSerifSC-ascii-bold.ttf"
    ))
    .unwrap();
    let source = r#"page options() | bbox([[0,0],[100,100]]); draw text([50,50],"W") | anchor('base');"#;
    let mut fig =
        helixlang::compile_with_font(source, &helixlang::Vars::new(), &font).unwrap();
    let custom = svg::to_svg_with_options(&fig, OUTLINE).unwrap();
    let serif = compile(
        &source
            .replace("W", "[W]{cut=bold}")
            .replace("| anchor('base')", "| anchor('base') | face('serif')"),
    )
    .unwrap();
    assert_eq!(custom, svg::to_svg_with_options(&serif, OUTLINE).unwrap());
    let Item::Text { text_length, .. } = &mut fig.items[0] else {
        panic!()
    };
    *text_length = Some(90.);
    assert_eq!(custom, svg::to_svg_with_options(&fig, OUTLINE).unwrap());
}
