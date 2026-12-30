//! Render a hand-built page with no figure or compiler dependency.
use helixlang_render::{
    ir::{
        Anchor, Bounds, Drawing, Item, MathDraw, MathLayout, MathStyle, P, Rgba,
        font::Font, math_font::FontId,
    },
    pdf, svg,
};

#[test]
fn resolved_math_needs_no_tex_source() {
    let color = Rgba::rgb(0., 0., 0.);
    let parts = MathLayout {
        width: 1.,
        height: 0.8,
        depth: 0.2,
        baseline: 0.8,
        axis: 0.25,
        items: vec![
            MathDraw::Glyph {
                x: 0.,
                y: 0.8,
                scale: 1.,
                font: FontId::MathItalic,
                char_code: 'x' as u32,
                color,
            },
            MathDraw::Line {
                x: 0.,
                y: 0.9,
                width: 1.,
                thickness: 0.05,
                color,
                dashed: false,
            },
        ],
    };
    let size = 18.;
    let items = [Item::Math {
        pos: P::new(0., 0.),
        anchor: Anchor::West,
        rotate: 12.,
        latex: String::new(),
        size,
        color,
        style: MathStyle::Inline,
        metrics: parts.metrics(size),
        parts,
    }];
    let page = Drawing {
        items: &items,
        bounds: Bounds {
            min: P::new(-8., -8.),
            max: P::new(30., 25.),
        },
        font: Font::builtin(),
    };
    let xml = svg::to_svg(page);
    assert!(xml.contains("<path") && xml.contains("<rect"));
    assert!(pdf::to_pdf(page).unwrap().starts_with(b"%PDF"));
    #[cfg(feature = "png")]
    assert!(
        helixlang_render::png::to_png(page, 2)
            .unwrap()
            .starts_with(b"\x89PNG")
    );
}
