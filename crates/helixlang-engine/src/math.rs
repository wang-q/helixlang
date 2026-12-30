//! Connect TeX parsing to layout while preserving the string-based drawing API.
use helixlang_figure::ir::{MathStyle, Rgba};
use helixlang_math::node::{self, Glyph, Mode, Node, Variant};
pub use helixlang_math::{
    Fragment, Prepared, Typeset, font_bytes, font_data, font_face, ttf_file, vertical,
};
use helixtex::{ParseNode as Tex, parse_node as ast, symbols};

/// Parse and lay out one formula for reuse across output formats and sizes.
///
/// The ink and style belong to the layout. Choose a size in logical pixels
/// when requesting parts or an SVG fragment.
///
/// ```
/// use helixlang_engine::{math, MathStyle, ir::Rgba};
/// let formula = math::prepare(r"\frac{1}{2}", Rgba::rgb(0., 0., 0.), MathStyle::Display)?;
/// let parts = formula.typeset(18.);
/// let svg = formula.fragment(18.);
/// assert_eq!(parts.metrics.ascent, svg.ascent);
/// # Ok::<(), String>(())
/// ```
pub fn prepare(latex: &str, ink: Rgba, style: MathStyle) -> Result<Prepared, String> {
    helixlang_math::prepare(&formula(latex)?, ink, style)
}

/// Parse and measure a formula, returning its drawable parts.
pub fn typeset(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    Ok(prepare(latex, ink, style)?.typeset(size))
}

/// Parse a formula and render it into an SVG fragment.
pub fn fragment(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    Ok(prepare(latex, ink, style)?.fragment(size))
}

fn formula(input: &str) -> Result<Vec<Node>, String> {
    lower_list(helixtex::parse(input)?)
}

fn lower_list(nodes: Vec<Tex>) -> Result<Vec<Node>, String> {
    nodes.into_iter().map(lower).collect()
}

fn glyph(text: &str, mode: ast::Mode) -> Glyph {
    let table = match mode {
        ast::Mode::Math => symbols::Mode::Math,
        ast::Mode::Text => symbols::Mode::Text,
    };
    let raw = text.chars().next().unwrap_or('?');
    let symbol = symbols::get_symbol(text, table);
    let ch = if ('\u{1D400}'..='\u{1D7FF}').contains(&raw) {
        raw
    } else {
        symbol.as_ref().and_then(|s| s.codepoint).unwrap_or(raw)
    };
    let variant = match text {
        "\\shortmid" => Variant::ShortMid,
        "○" if mode == ast::Mode::Math => Variant::WhiteCircle,
        _ if symbol.is_some_and(|s| s.font == symbols::SymbolFont::Ams) => Variant::Ams,
        _ => Variant::Normal,
    };
    Glyph { ch, variant }
}

fn delimiter(name: String) -> String {
    match name.as_str() {
        "" | "." => name,
        "<" | "\\lt" => "⟨".into(),
        ">" | "\\gt" => "⟩".into(),
        "|" | "\\vert" | "\\lvert" | "\\rvert" => "|".into(),
        "\\|" | "\\Vert" | "\\lVert" | "\\rVert" => "‖".into(),
        _ => glyph(&name, ast::Mode::Math).ch.to_string(),
    }
}

fn accent(label: &str) -> char {
    let ch = glyph(label, ast::Mode::Text).ch;
    if label.starts_with(ch) {
        glyph(label, ast::Mode::Math).ch
    } else {
        ch
    }
}

fn measurement(m: ast::Measurement) -> node::Measurement {
    node::Measurement {
        number: m.number,
        unit: m.unit,
    }
}

fn column(c: ast::AlignSpec) -> node::AlignSpec {
    node::AlignSpec {
        align_type: match c.align_type {
            ast::AlignType::Align => node::AlignType::Align,
            ast::AlignType::Separator => node::AlignType::Separator,
        },
        align: c.align,
        pregap: c.pregap,
        postgap: c.postgap,
    }
}

fn mode_of(mode: ast::Mode) -> Mode {
    match mode {
        ast::Mode::Text => Mode::Text,
        ast::Mode::Math => Mode::Math,
    }
}

fn lower(input: Tex) -> Result<Node, String> {
    let boxed = |node: Box<Tex>| lower(*node).map(Box::new);
    Ok(match input {
        Tex::Atom {
            mode, family, text, ..
        } => Node::Atom {
            mode: mode_of(mode),
            family: match family {
                ast::AtomFamily::Bin => node::AtomFamily::Bin,
                ast::AtomFamily::Close => node::AtomFamily::Close,
                ast::AtomFamily::Inner => node::AtomFamily::Inner,
                ast::AtomFamily::Open => node::AtomFamily::Open,
                ast::AtomFamily::Punct => node::AtomFamily::Punct,
                ast::AtomFamily::Rel => node::AtomFamily::Rel,
            },
            glyph: glyph(&text, mode),
        },
        Tex::MathOrd { mode, text, .. } | Tex::TextOrd { mode, text, .. } => Node::Ord {
            mode: mode_of(mode),
            glyph: glyph(&text, mode),
        },
        Tex::OpToken { mode, text, .. } => Node::OpToken {
            mode: mode_of(mode),
            glyph: glyph(&text, mode),
        },
        Tex::SpacingNode { text, .. } => Node::SpacingNode { text },
        Tex::OrdGroup { body, .. } => Node::OrdGroup {
            body: lower_list(body)?,
        },
        Tex::SupSub { base, sup, sub, .. } => Node::SupSub {
            base: base.map(boxed).transpose()?,
            sup: sup.map(boxed).transpose()?,
            sub: sub.map(boxed).transpose()?,
        },
        Tex::GenFrac {
            continued,
            numer,
            denom,
            has_bar_line,
            left_delim,
            right_delim,
            bar_size,
            ..
        } => Node::GenFrac {
            continued,
            numer: boxed(numer)?,
            denom: boxed(denom)?,
            has_bar_line,
            left_delim: left_delim.map(delimiter),
            right_delim: right_delim.map(delimiter),
            bar_size: bar_size.map(measurement),
        },
        Tex::Sqrt { body, index, .. } => Node::Sqrt {
            body: boxed(body)?,
            index: index.map(boxed).transpose()?,
        },
        Tex::Accent {
            label,
            is_stretchy,
            is_shifty,
            base,
            ..
        } => Node::Accent {
            mark: accent(&label),
            label,
            is_stretchy,
            is_shifty,
            base: boxed(base)?,
        },
        Tex::AccentUnder {
            label,
            is_stretchy,
            is_shifty,
            base,
            ..
        } => Node::AccentUnder {
            mark: accent(&label),
            label,
            is_stretchy,
            is_shifty,
            base: boxed(base)?,
        },
        Tex::Op {
            limits,
            always_handle_sup_sub,
            suppress_base_shift,
            symbol,
            name,
            body,
            ..
        } => Node::Op {
            limits,
            always_handle_sup_sub,
            suppress_base_shift,
            symbol,
            name: name.map(|n| match n.as_str() {
                "\\oiint" | "\\oiiint" | "\\smallint" => n,
                _ if symbol => glyph(&n, ast::Mode::Math).ch.to_string(),
                _ => n.trim_start_matches('\\').to_owned(),
            }),
            body: body.map(lower_list).transpose()?,
        },
        Tex::OperatorName {
            body,
            always_handle_sup_sub,
            limits,
            ..
        } => Node::OperatorName {
            body: lower_list(body)?,
            always_handle_sup_sub,
            limits,
        },
        Tex::Font { font, body, .. } => Node::Font {
            font,
            body: boxed(body)?,
        },
        Tex::Styling { style, body, .. } => Node::Styling {
            style: match style {
                ast::StyleStr::Display => node::StyleStr::Display,
                ast::StyleStr::Text => node::StyleStr::Text,
                ast::StyleStr::Script => node::StyleStr::Script,
                ast::StyleStr::Scriptscript => node::StyleStr::Scriptscript,
            },
            body: lower_list(body)?,
        },
        Tex::DelimSizing {
            size,
            mclass,
            delim,
            ..
        } => Node::DelimSizing {
            size,
            mclass,
            delim: delimiter(delim),
        },
        Tex::LeftRight {
            body, left, right, ..
        } => Node::LeftRight {
            body: lower_list(body)?,
            left: delimiter(left),
            right: delimiter(right),
        },
        Tex::Middle { delim, .. } => Node::Middle {
            delim: delimiter(delim),
        },
        Tex::Overline { body, .. } => Node::Overline { body: boxed(body)? },
        Tex::Underline { body, .. } => Node::Underline { body: boxed(body)? },
        Tex::Rule {
            shift,
            width,
            height,
            ..
        } => Node::Rule {
            shift: shift.map(measurement),
            width: measurement(width),
            height: measurement(height),
        },
        Tex::Kern { dimension, .. } => Node::Kern {
            dimension: measurement(dimension),
        },
        Tex::Phantom { body, .. } => Node::Phantom {
            body: lower_list(body)?,
        },
        Tex::VPhantom { body, .. } => Node::VPhantom { body: boxed(body)? },
        Tex::Smash {
            body,
            smash_height,
            smash_depth,
            ..
        } => Node::Smash {
            body: boxed(body)?,
            smash_height,
            smash_depth,
        },
        Tex::MClass { mclass, body, .. } => Node::MClass {
            mclass,
            body: lower_list(body)?,
        },
        Tex::Array {
            body,
            row_gaps,
            hlines_before_row,
            cols,
            col_separation_type,
            hskip_before_and_after,
            add_jot,
            arraystretch,
            ..
        } => Node::Array {
            body: body.into_iter().map(lower_list).collect::<Result<_, _>>()?,
            row_gaps: row_gaps.into_iter().map(|m| m.map(measurement)).collect(),
            hlines_before_row,
            cols: cols.map(|cs| cs.into_iter().map(column).collect()),
            col_separation_type,
            hskip_before_and_after,
            add_jot,
            arraystretch,
        },
        Tex::Cr { size, .. } => Node::Cr {
            size: size.map(measurement),
        },
        Tex::Internal { .. } => Node::Internal {},
        Tex::HorizBrace {
            label,
            is_over,
            base,
            ..
        } => Node::HorizBrace {
            label,
            is_over,
            base: boxed(base)?,
        },
        Tex::Enclose { label, body, .. } => Node::Enclose {
            label,
            body: boxed(body)?,
        },
        Tex::Lap {
            alignment, body, ..
        } => Node::Lap {
            alignment,
            body: boxed(body)?,
        },
        Tex::MathChoice {
            display,
            text,
            script,
            scriptscript,
            ..
        } => Node::MathChoice {
            display: lower_list(display)?,
            text: lower_list(text)?,
            script: lower_list(script)?,
            scriptscript: lower_list(scriptscript)?,
        },
        Tex::VCenter { body, .. } => Node::VCenter { body: boxed(body)? },
        Tex::XArrow {
            label, body, below, ..
        } => Node::XArrow {
            label,
            body: boxed(body)?,
            below: below.map(boxed).transpose()?,
        },
        Tex::Pmb { mclass, body, .. } => Node::Pmb {
            mclass,
            body: lower_list(body)?,
        },
        Tex::Size { .. }
        | Tex::Infix { .. }
        | Tex::AccentToken { .. }
        | Tex::Environment { .. }
        | Tex::LeftRightRight { .. } => {
            return Err("Cannot typeset this formula: unresolved parser node".into());
        }
    })
}

#[cfg(test)]
mod tests;
