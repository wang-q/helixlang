/// An invocation of a picture, possibly inside a drawing loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PicCall {
    /// One-based source line of the `draw` that placed the registered picture.
    pub line: u32,
    /// One-based copy of the loop containing the call.
    pub each_copy: Option<usize>,
}

/// The source statement and optional `each` copy that produced an IR item.
///
/// Clips and opacity groups also have one child origin per enclosed item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOrigin {
    /// One-based line number in the original source.
    pub line: u32,
    /// One-based `each` body copy, if the item came from an `each` statement.
    pub each_copy: Option<usize>,
    /// For a picture body, `line` and `each_copy` describe its definition.
    /// This field identifies the corresponding call in the drawing.
    pub usepic: Option<PicCall>,
    /// Origins of items inside a clip or opacity group, in item order.
    pub children: Vec<SourceOrigin>,
}

impl SourceOrigin {
    /// Builds a leaf origin for an item that contains no other items.
    pub fn leaf(line: u32, each_copy: Option<usize>) -> Self {
        SourceOrigin {
            line,
            each_copy,
            usepic: None,
            children: Vec::new(),
        }
    }
}
