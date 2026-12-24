//! Character positions and diagnostic checks surrounding the grammar.
use super::{Pictures, SourceLine, drawing::Drawing};

pub(super) const MAX_NESTING_DEPTH: usize = 16;
pub(super) const MAX_ITEMS: usize = 4096;
pub(super) const MAX_COPIES: usize = 65_536;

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
    use crate::ast::{CONSTRUCTORS, STATEMENTS, nearest};
    if word == "bbox" {
        return "Set the frame with `page options() | bbox([[0,0],[120,80]]);`.".into();
    }
    if word == "trim" {
        return "Set page limits with `page options() | left(0) | right(120);`. Use `trim(text)` for strings.".into();
    }
    if word == "spacing" {
        return "Set the default distance with `draw group() | spacing([90,30]) { … }` or pass a distance to `beside`.".into();
    }
    if word == "clip" {
        return "Clip a group with `draw group() | clip('window') { … }`.".into();
    }
    if word == "pic" {
        return "Bind a group with `group([circle([0,0],3)]) as @dot;` and place it with `draw @dot;`.".into();
    }
    if word == "style" {
        return r#"Bind options with `options() | stroke("accent") as @edge;` and apply them with `style(@edge)`."#.into();
    }
    if CONSTRUCTORS.contains(&word) {
        return format!(
            "`{word}` is a drawing constructor. Use `draw {word}(...);` with function calls for options."
        );
    }
    let hint = if let Some(name) = nearest(word, &CONSTRUCTORS) {
        format!(" Did you mean `draw {name}(...);`?")
    } else if let Some(name) = nearest(word, &STATEMENTS) {
        format!(" Did you mean `{name}`?")
    } else {
        String::new()
    };
    format!(
        "Unknown statement `{word}`. Expected a drawing directive or expression.{hint}"
    )
}
