//! Character positions and diagnostic checks surrounding the grammar.
use super::{Pictures, SourceLine, drawing::Drawing};

pub(super) const MAX_NESTING_DEPTH: usize = 16;
pub(super) const MAX_ITEMS: usize = 4096;
pub(crate) const MAX_COPIES: usize = 65_536;

pub(super) fn check_drawing_depth(depth: usize) -> Result<(), String> {
    if depth >= MAX_NESTING_DEPTH {
        return Err(format!(
            "Drawing nesting exceeds the maximum depth of {MAX_NESTING_DEPTH}."
        ));
    }
    Ok(())
}

pub(super) struct SourceIndex<'p> {
    pub(super) registered: Option<&'p Pictures>,
    pub(super) virtual_lines: bool,
    pub(super) origins: Vec<SourceLine>,
    children: usize,
    lines: Vec<(usize, usize)>,
    wide_chars: Vec<(usize, usize)>,
}

impl SourceIndex<'_> {
    pub(super) fn new(source: &str) -> Self {
        let mut lines = vec![(0, 0)];
        let mut wide_chars = Vec::new();
        let mut byte_correction = 0usize;
        for (char_count, (byte, ch)) in source.char_indices().enumerate() {
            if ch == '\n' {
                lines.push((byte + 1, char_count + 1));
            }
            if ch.len_utf8() > 1 {
                byte_correction += ch.len_utf8() - 1;
                wide_chars.push((byte + ch.len_utf8(), byte_correction));
            }
        }
        Self {
            lines,
            wide_chars,
            origins: Vec::new(),
            children: 0,
            registered: None,
            virtual_lines: false,
        }
    }

    pub(super) fn count_children(&mut self, n: usize) -> Result<(), String> {
        if n > MAX_ITEMS || n > MAX_COPIES - self.children {
            return Err(format!(
                "Drawing arrays exceed {MAX_ITEMS} items per array or {MAX_COPIES} items per drawing."
            ));
        }
        self.children += n;
        Ok(())
    }

    pub(super) fn origins_of(&self, drawing: &Drawing) -> Vec<SourceLine> {
        self.lines
            .iter()
            .map(|&(start, _)| {
                let (line, col) = drawing.index.position(drawing.original(start));
                SourceLine {
                    line,
                    col,
                    copy: drawing
                        .fragment(start)
                        .and_then(|f| f.copy)
                        .map(usize::from),
                    call: None,
                }
            })
            .collect()
    }

    pub(super) fn position(&self, byte: usize) -> (u32, u32) {
        let line_at = self.lines.partition_point(|(start, _)| *start <= byte) - 1;
        let correction_at = self.wide_chars.partition_point(|(end, _)| *end <= byte);
        let corrected_bytes = correction_at
            .checked_sub(1)
            .and_then(|index| self.wide_chars.get(index))
            .map_or(0, |entry| entry.1);
        let chars = byte.saturating_sub(corrected_bytes);
        let line_chars = self.lines[line_at].1;
        let offset = chars.saturating_sub(line_chars) as u32;
        match self.origins.get(line_at) {
            Some(origin) if !self.virtual_lines => (origin.line, origin.col + offset),
            _ => (line_at as u32 + 1, offset + 1),
        }
    }
}

pub(super) fn unknown_statement(word: &str) -> String {
    use crate::ast::{CONSTRUCTORS, STATEMENTS, nearest_within};
    if CONSTRUCTORS.contains(&word) {
        return format!(
            "`{word}` is a drawing constructor. Use `draw {word}(...);` with named options inside the call."
        );
    }
    if crate::expr::builtin_arity(word).is_some() || super::eval::arity(word).is_some() {
        return format!(
            "Unknown statement `{word}`. Call the function as `{word}(...)`."
        );
    }
    if crate::expr::builtin_arity(&format!("str:{word}")).is_some() {
        return format!(
            "Unknown statement `{word}`. Call the function as `str:{word}(...)`."
        );
    }
    // Prefer a directive on a tie. Two edits can replace most of a short word.
    let limit = if word.chars().count() < 4 { 1 } else { 2 };
    let names = STATEMENTS.into_iter().chain(CONSTRUCTORS);
    let hint = match nearest_within(word, names, limit) {
        Some(name) if STATEMENTS.contains(&name) => format!(" Did you mean `{name}`?"),
        Some(name) => format!(" Did you mean `draw {name}(...);`?"),
        None => String::new(),
    };
    format!(
        "Unknown statement `{word}`. Expected a drawing directive or expression.{hint}"
    )
}
