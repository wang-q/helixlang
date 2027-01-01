//! Inputs to mathematical layout. Nodes contain resolved glyphs and geometry,
//! without token locations, macro definitions or parser control nodes.

pub use helixdraw_ir::font::math::FontId;

/// Shape of an extensible relation with labels above and below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Right,
    Left,
    Both,
    DoubleRight,
    DoubleLeft,
    DoubleBoth,
    LeftHarpoonUp,
    LeftHarpoonDown,
    RightHarpoonUp,
    RightHarpoonDown,
    Equal,
    TwoHeadLeft,
    TwoHeadRight,
    RightLeftHarpoons,
    LeftRightHarpoons,
    RightEquilibrium,
    LeftEquilibrium,
    HookLeft,
    HookRight,
    MapsTo,
    ToFrom,
    RightLeft,
}

/// Where a zero-width box draws its contents relative to the current position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlap {
    Left,
    Center,
    Right,
}

/// Math uses italic correction in glyph advances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Math,
    Text,
}

/// Local style override.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleStr {
    Display,
    Text,
    Script,
    Scriptscript,
}

/// Atom family: determines spacing behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomFamily {
    Bin,
    Close,
    Inner,
    Open,
    Punct,
    Rel,
}

/// Absolute lengths use points. Relative lengths depend on the active font.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Measurement {
    Em(f64),
    Ex(f64),
    Mu(f64),
    Pt(f64),
}

/// Column alignment spec for array environments.
#[derive(Debug, Clone)]
pub struct AlignSpec {
    pub align_type: AlignType,
    /// `l`, `c` (default) or `r` for a column, `|` or `:` for a solid or dashed rule.
    pub align: Option<String>,
    pub pregap: Option<f64>,
    pub postgap: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum AlignType {
    Align,
    Separator,
}

/// A resolved character and its glyph treatment.
#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub ch: char,
    pub variant: Variant,
}

impl Glyph {
    pub const fn new(ch: char) -> Self {
        Self {
            ch,
            variant: Variant::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Normal,
    Ams,
    ShortMid,
    WhiteCircle,
}

/// One mathematical layout element. Child lists are in reading order.
#[derive(Debug, Clone)]
pub enum Node {
    Atom {
        mode: Mode,
        family: AtomFamily,
        glyph: Glyph,
    },
    Ord {
        mode: Mode,
        glyph: Glyph,
    },
    OpToken {
        mode: Mode,
        glyph: Glyph,
    },
    /// A word space measured in the regular font.
    Space,
    OrdGroup {
        body: Vec<Node>,
    },
    SupSub {
        base: Option<Box<Node>>,
        sup: Option<Box<Node>>,
        sub: Option<Box<Node>>,
    },
    GenFrac {
        continued: bool,
        numer: Box<Node>,
        denom: Box<Node>,
        has_bar_line: bool,
        left_delim: Option<String>,
        right_delim: Option<String>,
        bar_size: Option<Measurement>,
    },
    Sqrt {
        body: Box<Node>,
        index: Option<Box<Node>>,
    },
    Accent {
        mark: char,
        label: String,
        is_stretchy: Option<bool>,
        is_shifty: Option<bool>,
        base: Box<Node>,
    },
    AccentUnder {
        mark: char,
        label: String,
        is_stretchy: Option<bool>,
        is_shifty: Option<bool>,
        base: Box<Node>,
    },
    Op {
        limits: bool,
        always_handle_sup_sub: Option<bool>,
        suppress_base_shift: Option<bool>,
        symbol: bool,
        name: Option<String>,
        body: Option<Vec<Node>>,
    },
    OperatorName {
        body: Vec<Node>,
        always_handle_sup_sub: bool,
        limits: bool,
    },
    Font {
        /// An explicit face, or None to restore the default mathematical alphabet.
        font: Option<FontId>,
        body: Box<Node>,
    },
    Styling {
        style: StyleStr,
        body: Vec<Node>,
    },
    DelimSizing {
        size: u8,
        mclass: String,
        delim: String,
    },
    LeftRight {
        body: Vec<Node>,
        left: String,
        right: String,
    },
    Middle {
        delim: String,
    },
    Overline {
        body: Box<Node>,
    },
    Underline {
        body: Box<Node>,
    },
    Rule {
        shift: Option<Measurement>,
        width: Measurement,
        height: Measurement,
    },
    Kern {
        dimension: Measurement,
    },
    Phantom {
        body: Vec<Node>,
    },
    VPhantom {
        body: Box<Node>,
    },
    Smash {
        body: Box<Node>,
        smash_height: bool,
        smash_depth: bool,
    },
    MClass {
        mclass: String,
        body: Vec<Node>,
    },
    Array {
        body: Vec<Vec<Node>>,
        row_gaps: Vec<Option<Measurement>>,
        hlines_before_row: Vec<Vec<bool>>,
        cols: Option<Vec<AlignSpec>>,
        col_separation_type: Option<String>,
        hskip_before_and_after: Option<bool>,
        add_jot: Option<bool>,
        arraystretch: f64,
    },
    Cr {
        size: Option<Measurement>,
    },
    Internal {},
    HorizBrace {
        label: String,
        is_over: bool,
        base: Box<Node>,
    },
    Enclose {
        label: String,
        body: Box<Node>,
    },
    Lap {
        alignment: Overlap,
        body: Box<Node>,
    },
    MathChoice {
        display: Vec<Node>,
        text: Vec<Node>,
        script: Vec<Node>,
        scriptscript: Vec<Node>,
    },
    VCenter {
        body: Box<Node>,
    },
    XArrow {
        kind: Arrow,
        body: Box<Node>,
        below: Option<Box<Node>>,
    },
    Pmb {
        mclass: String,
        body: Vec<Node>,
    },
}
