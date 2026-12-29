use std::collections::HashMap;
use std::sync::OnceLock;

use crate::symbols_data;

/// A symbol's mode in TeX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Math,
    Text,
}

/// The font family for a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolFont {
    Main,
    Ams,
}

/// The group/atom type of a symbol, determining spacing behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    Bin,
    Close,
    Inner,
    Open,
    Punct,
    Rel,
    AccentToken,
    MathOrd,
    OpToken,
    Spacing,
    TextOrd,
}

impl Group {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bin" => Some(Self::Bin),
            "close" => Some(Self::Close),
            "inner" => Some(Self::Inner),
            "open" => Some(Self::Open),
            "punct" => Some(Self::Punct),
            "rel" => Some(Self::Rel),
            "accent-token" => Some(Self::AccentToken),
            "mathord" => Some(Self::MathOrd),
            "op-token" => Some(Self::OpToken),
            "spacing" => Some(Self::Spacing),
            "textord" => Some(Self::TextOrd),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bin => "bin",
            Self::Close => "close",
            Self::Inner => "inner",
            Self::Open => "open",
            Self::Punct => "punct",
            Self::Rel => "rel",
            Self::AccentToken => "accent-token",
            Self::MathOrd => "mathord",
            Self::OpToken => "op-token",
            Self::Spacing => "spacing",
            Self::TextOrd => "textord",
        }
    }

    pub fn is_atom(self) -> bool {
        matches!(
            self,
            Self::Bin | Self::Close | Self::Inner | Self::Open | Self::Punct | Self::Rel
        )
    }
}

/// Information about a resolved symbol.
#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub name: &'static str,
    pub mode: Mode,
    pub font: SymbolFont,
    pub group: Group,
    pub codepoint: Option<char>,
}

/// Presentation metadata for a symbol whose bundled replacement glyph must be
/// fitted to another symbol's metric box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SymbolRenderSpec {
    pub target_font: SymbolFont,
    pub target_codepoint: char,
}

/// (mode, name) → index into SYMBOLS array
type SymbolIndex = HashMap<(u8, &'static str), usize>;
/// (mode, codepoint) → index into SYMBOLS array
type CodepointIndex = HashMap<(u8, char), usize>;

struct SymbolMaps {
    by_name: SymbolIndex,
    by_codepoint: CodepointIndex,
}

fn symbol_maps() -> &'static SymbolMaps {
    static MAPS: OnceLock<SymbolMaps> = OnceLock::new();
    MAPS.get_or_init(|| {
        let mut by_name = HashMap::with_capacity(symbols_data::SYMBOLS.len());
        let mut by_codepoint = HashMap::with_capacity(symbols_data::SYMBOLS.len());
        for (i, &(name, mode, _, _, cp)) in symbols_data::SYMBOLS.iter().enumerate() {
            by_name.entry((mode, name)).or_insert(i);
            if let Some(ch) = cp {
                by_codepoint.entry((mode, ch)).or_insert(i);
            }
        }
        SymbolMaps {
            by_name,
            by_codepoint,
        }
    })
}

fn entry_to_info(idx: usize, mode: Mode) -> SymbolInfo {
    let (n, _, f, g, cp) = symbols_data::SYMBOLS[idx];
    SymbolInfo {
        name: n,
        mode,
        font: if f == 0 {
            SymbolFont::Main
        } else {
            SymbolFont::Ams
        },
        group: Group::parse(g).unwrap_or(Group::MathOrd),
        codepoint: cp,
    }
}

/// Look up a symbol by name in a given mode. O(1) via HashMap.
///
/// When `name` is a single Unicode character, this also tries codepoint lookup,
/// matching KaTeX's `acceptUnicodeChar` behavior where both `name` and `replace`
/// are valid keys (e.g. both `\alpha` and `α` resolve to the same symbol).
pub fn get_symbol(name: &str, mode: Mode) -> Option<SymbolInfo> {
    let mode_val: u8 = match mode {
        Mode::Math => 0,
        Mode::Text => 1,
    };
    // Direct name lookup (command name like "\\alpha")
    if let Some(&idx) = symbol_maps().by_name.get(&(mode_val, name)) {
        return Some(entry_to_info(idx, mode));
    }
    // KaTeX acceptUnicodeChar: replace string is also a key. Single-char name → try by codepoint.
    let mut chars = name.chars();
    if let (Some(ch), None) = (chars.next(), chars.next())
        && let Some(info) = get_symbol_by_codepoint(ch, mode)
    {
        return Some(info);
    }
    None
}

/// Look up a math-mode symbol by name (convenience function).
pub fn get_math_symbol(name: &str) -> Option<SymbolInfo> {
    get_symbol(name, Mode::Math)
}

/// Look up a text-mode symbol by name (convenience function).
pub fn get_text_symbol(name: &str) -> Option<SymbolInfo> {
    get_symbol(name, Mode::Text)
}

/// Look up a symbol by its Unicode codepoint in a given mode. O(1) via HashMap.
pub fn get_symbol_by_codepoint(ch: char, mode: Mode) -> Option<SymbolInfo> {
    let mode_val: u8 = match mode {
        Mode::Math => 0,
        Mode::Text => 1,
    };
    symbol_maps()
        .by_codepoint
        .get(&(mode_val, ch))
        .map(|&idx| entry_to_info(idx, mode))
}

/// Look up optional data-driven glyph fitting metadata for a symbol.
pub fn get_symbol_render_spec(name: &str, mode: Mode) -> Option<SymbolRenderSpec> {
    let mode_val: u8 = match mode {
        Mode::Math => 0,
        Mode::Text => 1,
    };
    symbols_data::SYMBOL_RENDER_SPECS
        .iter()
        .find(|&&(entry_name, entry_mode, _, _)| {
            entry_name == name && entry_mode == mode_val
        })
        .map(|&(_, _, target_font, target_codepoint)| SymbolRenderSpec {
            target_font: if target_font == 0 {
                SymbolFont::Main
            } else {
                SymbolFont::Ams
            },
            target_codepoint,
        })
}
