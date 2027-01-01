//! Convert the HelixTeX parse tree to resolved layout nodes.
use helixdraw_typeset::node::{self, Glyph, Measurement, Mode, Node, Variant};
use helixlang_figure::ir::font::math::font_and_metric_for_mathematical_alphanumeric;
use helixlang_syntax::tex::{ParseNode as Tex, parse_node as ast, symbols};

pub(super) fn nodes(input: &[Tex]) -> Result<Vec<Node>, String> {
    input.iter().map(lower).collect()
}

fn glyph(text: &str, mode: ast::Mode) -> Glyph {
    let table = match mode {
        ast::Mode::Math => symbols::Mode::Math,
        ast::Mode::Text => symbols::Mode::Text,
    };
    let raw = text.chars().next().unwrap_or('?');
    let symbol = symbols::get_symbol(text, table);
    let ch = if font_and_metric_for_mathematical_alphanumeric(raw as u32).is_some() {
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

fn delimiter(name: &str) -> String {
    match name {
        "" | "." => name.into(),
        "<" | "\\lt" => "⟨".into(),
        ">" | "\\gt" => "⟩".into(),
        "|" | "\\vert" | "\\lvert" | "\\rvert" => "|".into(),
        "\\|" | "\\Vert" | "\\lVert" | "\\rVert" => "‖".into(),
        _ => glyph(name, ast::Mode::Math).ch.to_string(),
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

pub(super) fn measurement(m: &ast::Measurement) -> Result<Measurement, String> {
    let n = m.number;
    Ok(match m.unit.as_str() {
        "em" => Measurement::Em(n),
        "ex" => Measurement::Ex(n),
        "mu" => Measurement::Mu(n),
        "pt" => Measurement::Pt(n),
        "mm" => Measurement::Pt(n * 7227.0 / 2540.0),
        "cm" => Measurement::Pt(n * 7227.0 / 254.0),
        "in" => Measurement::Pt(n * 72.27),
        // In TeX formulas a pixel defaults to one big point.
        "bp" | "px" => Measurement::Pt(n * 803.0 / 800.0),
        "pc" => Measurement::Pt(n * 12.0),
        "dd" => Measurement::Pt(n * 1238.0 / 1157.0),
        "cc" => Measurement::Pt(n * 14856.0 / 1157.0),
        "nd" => Measurement::Pt(n * 685.0 / 642.0),
        "nc" => Measurement::Pt(n * 1370.0 / 107.0),
        "sp" => Measurement::Pt(n / 65536.0),
        unit => return Err(format!("Unknown formula length unit `{unit}`")),
    })
}

fn column(c: &ast::AlignSpec) -> node::AlignSpec {
    node::AlignSpec {
        align_type: match c.align_type {
            ast::AlignType::Align => node::AlignType::Align,
            ast::AlignType::Separator => node::AlignType::Separator,
        },
        align: c.align.clone(),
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

fn arrow(label: &str) -> Result<node::Arrow, String> {
    use node::Arrow;
    Ok(match label {
        r"\xrightarrow" => Arrow::Right,
        r"\xleftarrow" => Arrow::Left,
        r"\xleftrightarrow" => Arrow::Both,
        r"\xRightarrow" => Arrow::DoubleRight,
        r"\xLeftarrow" => Arrow::DoubleLeft,
        r"\xLeftrightarrow" => Arrow::DoubleBoth,
        r"\xleftharpoonup" => Arrow::LeftHarpoonUp,
        r"\xleftharpoondown" => Arrow::LeftHarpoonDown,
        r"\xrightharpoonup" => Arrow::RightHarpoonUp,
        r"\xrightharpoondown" => Arrow::RightHarpoonDown,
        r"\xlongequal" => Arrow::Equal,
        r"\xtwoheadleftarrow" => Arrow::TwoHeadLeft,
        r"\xtwoheadrightarrow" => Arrow::TwoHeadRight,
        r"\xrightleftharpoons" => Arrow::RightLeftHarpoons,
        r"\xleftrightharpoons" => Arrow::LeftRightHarpoons,
        r"\xrightequilibrium" => Arrow::RightEquilibrium,
        r"\xleftequilibrium" => Arrow::LeftEquilibrium,
        r"\xhookleftarrow" => Arrow::HookLeft,
        r"\xhookrightarrow" => Arrow::HookRight,
        r"\xmapsto" => Arrow::MapsTo,
        r"\xtofrom" => Arrow::ToFrom,
        r"\xrightleftarrows" => Arrow::RightLeft,
        _ => return Err(format!("Unknown formula arrow `{label}`")),
    })
}

fn font_id(font: &str) -> Result<Option<node::FontId>, String> {
    use node::FontId;
    Ok(Some(match font {
        "mathnormal" => return Ok(None),
        "mathrm" => FontId::MainRegular,
        "mathbf" => FontId::MainBold,
        "mathit" => FontId::MathItalic,
        "mathsf" => FontId::SansSerifRegular,
        "mathsfit" => FontId::SansSerifItalic,
        "mathtt" => FontId::TypewriterRegular,
        "mathcal" => FontId::CaligraphicRegular,
        "mathfrak" => FontId::FrakturRegular,
        "mathscr" => FontId::ScriptRegular,
        "mathbb" => FontId::AmsRegular,
        "boldsymbol" => FontId::MathBoldItalic,
        _ => return Err(format!("Unknown formula font `{font}`")),
    }))
}

fn lower(input: &Tex) -> Result<Node, String> {
    let boxed = |node: &Tex| lower(node).map(Box::new);
    Ok(match input {
        Tex::Atom {
            mode, family, text, ..
        } => Node::Atom {
            mode: mode_of(*mode),
            family: match family {
                ast::AtomFamily::Bin => node::AtomFamily::Bin,
                ast::AtomFamily::Close => node::AtomFamily::Close,
                ast::AtomFamily::Inner => node::AtomFamily::Inner,
                ast::AtomFamily::Open => node::AtomFamily::Open,
                ast::AtomFamily::Punct => node::AtomFamily::Punct,
                ast::AtomFamily::Rel => node::AtomFamily::Rel,
            },
            glyph: glyph(text, *mode),
        },
        Tex::MathOrd { mode, text, .. } | Tex::TextOrd { mode, text, .. } => Node::Ord {
            mode: mode_of(*mode),
            glyph: glyph(text, *mode),
        },
        Tex::OpToken { mode, text, .. } => Node::OpToken {
            mode: mode_of(*mode),
            glyph: glyph(text, *mode),
        },
        // Built-ins such as \not and \pmod insert break hints. Formulas are
        // atomic during paragraph breaking, so neither hint adds any advance.
        Tex::SpacingNode {
            mode: ast::Mode::Math,
            text,
            ..
        } if matches!(text.as_str(), r"\nobreak" | r"\allowbreak") => Node::Kern {
            dimension: Measurement::Em(0.),
        },
        Tex::SpacingNode { text, mode, .. } => {
            if glyph(text, *mode).ch != '\u{a0}' {
                return Err(format!("Unknown formula space `{text}`"));
            }
            match mode {
                // A text box uses the natural word space of the TeX roman face.
                ast::Mode::Text => Node::Kern {
                    dimension: Measurement::Em(1. / 3.),
                },
                ast::Mode::Math => Node::Space,
            }
        }
        Tex::OrdGroup { body, .. } => Node::OrdGroup { body: nodes(body)? },
        Tex::SupSub { base, sup, sub, .. } => Node::SupSub {
            base: base.as_deref().map(boxed).transpose()?,
            sup: sup.as_deref().map(boxed).transpose()?,
            sub: sub.as_deref().map(boxed).transpose()?,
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
            continued: *continued,
            numer: boxed(numer)?,
            denom: boxed(denom)?,
            has_bar_line: *has_bar_line,
            left_delim: left_delim.as_deref().map(delimiter),
            right_delim: right_delim.as_deref().map(delimiter),
            bar_size: bar_size.as_ref().map(measurement).transpose()?,
        },
        Tex::Sqrt { body, index, .. } => Node::Sqrt {
            body: boxed(body)?,
            index: index.as_deref().map(boxed).transpose()?,
        },
        Tex::Accent {
            label,
            is_stretchy,
            is_shifty,
            base,
            ..
        } => Node::Accent {
            mark: accent(label),
            label: label.clone(),
            is_stretchy: *is_stretchy,
            is_shifty: *is_shifty,
            base: boxed(base)?,
        },
        Tex::AccentUnder {
            label,
            is_stretchy,
            is_shifty,
            base,
            ..
        } => Node::AccentUnder {
            mark: accent(label),
            label: label.clone(),
            is_stretchy: *is_stretchy,
            is_shifty: *is_shifty,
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
            limits: *limits,
            always_handle_sup_sub: *always_handle_sup_sub,
            suppress_base_shift: *suppress_base_shift,
            symbol: *symbol,
            name: name.as_deref().map(|n| match n {
                "\\oiint" | "\\oiiint" | "\\smallint" => n.to_owned(),
                _ if *symbol => glyph(n, ast::Mode::Math).ch.to_string(),
                _ => n.trim_start_matches('\\').to_owned(),
            }),
            body: body.as_deref().map(nodes).transpose()?,
        },
        Tex::OperatorName {
            body,
            always_handle_sup_sub,
            limits,
            ..
        } => Node::OperatorName {
            body: nodes(body)?,
            always_handle_sup_sub: *always_handle_sup_sub,
            limits: *limits,
        },
        Tex::Font { font, body, .. } => Node::Font {
            font: font_id(font)?,
            body: boxed(body)?,
        },
        Tex::Styling { style, body, .. } => Node::Styling {
            style: match style {
                ast::StyleStr::Display => node::StyleStr::Display,
                ast::StyleStr::Text => node::StyleStr::Text,
                ast::StyleStr::Script => node::StyleStr::Script,
                ast::StyleStr::Scriptscript => node::StyleStr::Scriptscript,
            },
            body: nodes(body)?,
        },
        Tex::DelimSizing {
            size,
            mclass,
            delim,
            ..
        } => Node::DelimSizing {
            size: *size,
            mclass: mclass.clone(),
            delim: delimiter(delim),
        },
        Tex::LeftRight {
            body, left, right, ..
        } => Node::LeftRight {
            body: nodes(body)?,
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
            shift: shift.as_ref().map(measurement).transpose()?,
            width: measurement(width)?,
            height: measurement(height)?,
        },
        Tex::Kern { dimension, .. } => Node::Kern {
            dimension: measurement(dimension)?,
        },
        Tex::Phantom { body, .. } => Node::Phantom { body: nodes(body)? },
        Tex::VPhantom { body, .. } => Node::VPhantom { body: boxed(body)? },
        Tex::Smash {
            body,
            smash_height,
            smash_depth,
            ..
        } => Node::Smash {
            body: boxed(body)?,
            smash_height: *smash_height,
            smash_depth: *smash_depth,
        },
        Tex::MClass { mclass, body, .. } => Node::MClass {
            mclass: mclass.clone(),
            body: nodes(body)?,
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
            body: body
                .iter()
                .map(|row| nodes(row))
                .collect::<Result<_, _>>()?,
            row_gaps: row_gaps
                .iter()
                .map(|m| m.as_ref().map(measurement).transpose())
                .collect::<Result<_, _>>()?,
            hlines_before_row: hlines_before_row.clone(),
            cols: cols.as_ref().map(|cs| cs.iter().map(column).collect()),
            col_separation_type: col_separation_type.clone(),
            hskip_before_and_after: *hskip_before_and_after,
            add_jot: *add_jot,
            arraystretch: *arraystretch,
        },
        Tex::Cr { size, .. } => Node::Cr {
            size: size.as_ref().map(measurement).transpose()?,
        },
        Tex::Internal { .. } => Node::Internal {},
        Tex::HorizBrace {
            label,
            is_over,
            base,
            ..
        } => Node::HorizBrace {
            label: label.clone(),
            is_over: *is_over,
            base: boxed(base)?,
        },
        Tex::Enclose { label, body, .. } => Node::Enclose {
            label: label.clone(),
            body: boxed(body)?,
        },
        Tex::Lap {
            alignment, body, ..
        } => Node::Lap {
            alignment: match alignment.as_str() {
                "llap" => node::Overlap::Left,
                "clap" => node::Overlap::Center,
                "rlap" => node::Overlap::Right,
                _ => return Err(format!("Unknown formula overlap `{alignment}`")),
            },
            body: boxed(body)?,
        },
        Tex::MathChoice {
            display,
            text,
            script,
            scriptscript,
            ..
        } => Node::MathChoice {
            display: nodes(display)?,
            text: nodes(text)?,
            script: nodes(script)?,
            scriptscript: nodes(scriptscript)?,
        },
        Tex::VCenter { body, .. } => Node::VCenter { body: boxed(body)? },
        Tex::XArrow {
            label, body, below, ..
        } => Node::XArrow {
            kind: arrow(label)?,
            body: boxed(body)?,
            below: below.as_deref().map(boxed).transpose()?,
        },
        Tex::Pmb { mclass, body, .. } => Node::Pmb {
            mclass: mclass.clone(),
            body: nodes(body)?,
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

#[test]
fn an_unknown_stretchy_arrow_is_not_drawn_as_a_right_arrow() {
    let error = arrow(r"\xunknowndirection").unwrap_err();
    assert!(error.contains(r"\xunknowndirection"), "{error}");
}

#[test]
fn text_box_words_and_explicit_math_spaces_have_distinct_advances() {
    let space = |mode, text: &str| {
        lower(&Tex::SpacingNode {
            mode,
            text: text.into(),
            loc: None,
        })
        .unwrap()
    };
    assert!(matches!(space(ast::Mode::Math, r"\ "), Node::Space));
    let Node::Kern { dimension } = space(ast::Mode::Text, " ") else {
        panic!()
    };
    assert_eq!(dimension, Measurement::Em(1. / 3.));
}

#[test]
fn tex_units_are_resolved_before_layout() {
    let length = |number, unit: &str| {
        measurement(&ast::Measurement {
            number,
            unit: unit.into(),
        })
    };
    assert_eq!(length(1., "em").unwrap(), Measurement::Em(1.));
    assert_eq!(length(2., "ex").unwrap(), Measurement::Ex(2.));
    assert_eq!(length(-3., "mu").unwrap(), Measurement::Mu(-3.));
    for (n, unit, pt) in [
        (1., "pt", 1.),
        (25.4, "mm", 72.27),
        (2.54, "cm", 72.27),
        (1., "in", 72.27),
        (72., "bp", 72.27),
        (72., "px", 72.27),
        (1., "pc", 12.),
        (1157., "dd", 1238.),
        (1157., "cc", 14856.),
        (642., "nd", 685.),
        (107., "nc", 1370.),
        (65536., "sp", 1.),
    ] {
        let Measurement::Pt(value) = length(n, unit).unwrap() else {
            panic!("{unit}")
        };
        assert!((value - pt).abs() < 1e-10, "{unit}");
    }
    assert!(
        length(3., "unsupported")
            .unwrap_err()
            .contains("unsupported")
    );
}
