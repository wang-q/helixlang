use crate::layout_box::{BoxContent, LayoutBox};
use helixdraw_ir::layout::LineExtents;

/// Lay out boxes horizontally: x accumulates, take max height/depth.
///
/// This corresponds to TeX's \hbox operation: children are placed
/// side by side from left to right. The resulting box's height is
/// the maximum child height, and its depth is the maximum child depth.
pub fn make_hbox(children: Vec<LayoutBox>) -> LayoutBox {
    let mut width = 0.0_f64;
    let mut line = LineExtents::default();

    for child in &children {
        width += child.width;
        line.include(child.height, child.depth);
    }

    LayoutBox {
        width,
        height: line.up,
        depth: line.down,
        content: BoxContent::HBox(children),
        color: crate::types::Color::rgb(0., 0., 0.),
    }
}
