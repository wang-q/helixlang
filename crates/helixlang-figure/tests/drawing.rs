//! Moving an instruction into a figure preserves its type and owned geometry.
use helixlang_figure::{Figure, ir};
use helixlang_ir::{Item, P, Style};

#[test]
fn figure_accepts_the_original_instruction_buffer() {
    let instructions = vec![Item::Line {
        pts: vec![P::new(0., 0.), P::new(12., 8.)],
        closed: false,
        style: Style::default(),
    }];
    let original = instructions.as_ptr();
    let figure = Figure {
        items: instructions,
        ..Default::default()
    };
    let layer: &[ir::Item] = figure.layers()[0];
    assert_eq!(layer.as_ptr(), original);
    assert!(matches!(layer,[ir::Item::Line{pts,..}] if pts[1]==P::new(12.,8.)));
}

#[test]
fn drawing_borrows_the_items_and_font_and_keeps_the_explicit_frame() {
    let figure = Figure {
        bounds: ir::Bounds {
            min: P::new(-8., -3.),
            max: P::new(52., 22.),
        },
        items: vec![Item::Line {
            pts: vec![P::new(0., 0.), P::new(1., 1.)],
            closed: false,
            style: Style::default(),
        }],
        ..Default::default()
    };
    let drawing: helixlang_ir::Drawing<'_> = figure.drawing();
    assert!(std::ptr::eq(drawing.items, figure.items.as_slice()));
    assert!(std::ptr::eq(drawing.font, figure.font.as_ref()));
    assert_eq!(drawing.bounds, figure.bounds);
    assert_eq!(drawing.size(), (60., 25.));
}
