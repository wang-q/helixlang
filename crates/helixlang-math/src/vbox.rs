use crate::layout_box::{BoxContent, LayoutBox, VBoxChild, VBoxChildKind};

/// Lay out boxes vertically: stack top-to-bottom.
///
/// The first child sits at the top. The baseline of the resulting
/// vbox is at `depth` below the top of the first child.
///
/// `baseline_index`: which child's baseline becomes the vbox baseline.
/// If None, the baseline is at the bottom of the last child.
pub fn make_vbox(children: Vec<VBoxChild>) -> LayoutBox {
    if children.is_empty() {
        return LayoutBox::new_empty();
    }

    let mut width = 0.0_f64;
    let mut total_height = 0.0_f64;

    for child in &children {
        match &child.kind {
            VBoxChildKind::Box(b) => {
                width = width.max(b.width);
                total_height += b.height + b.depth;
            }
            VBoxChildKind::Kern(k) => {
                total_height += k;
            }
        }
    }

    // Default: baseline at the bottom of the last element
    let height = total_height;
    let depth = 0.0;

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::VBox(children),
        color: crate::types::Color::rgb(0., 0., 0.),
    }
}
