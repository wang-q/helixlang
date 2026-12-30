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
