use crate::layout_box::{BoxContent, LayoutBox};

/// Lay out boxes horizontally: x accumulates, take max height/depth.
///
/// This corresponds to TeX's \hbox operation: children are placed
/// side by side from left to right. The resulting box's height is
/// the maximum child height, and its depth is the maximum child depth.
pub fn make_hbox(children: Vec<LayoutBox>) -> LayoutBox {
    let mut width = 0.0_f64;
    let mut height = 0.0_f64;
    let mut depth = 0.0_f64;

    for child in &children {
        width += child.width;
        height = height.max(child.height);
        depth = depth.max(child.depth);
    }

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::HBox(children),
        color: crate::types::Color::rgb(0., 0., 0.),
    }
}
