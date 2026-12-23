//! Character positions and diagnostic checks surrounding the grammar.
use super::{SourceLine, drawing::Drawing};
use crate::ast::Stmt;

pub(super) const MAX_NESTING_DEPTH: usize = 16;

#[derive(Clone, Debug)]
pub(super) struct SourceIndex {
    pub(super) pics: std::collections::BTreeMap<String, Vec<Stmt>>,
    pub(super) slots: std::collections::HashMap<usize, Option<super::slots::Slot>>,
    pub(super) origins: Vec<SourceLine>,
    lines: Vec<(usize, usize)>,
    wide_chars: Vec<(usize, usize)>,
}

impl SourceIndex {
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
            pics: Default::default(),
            slots: Default::default(),
        }
    }

    pub(super) fn origins_of(&self, drawing: &Drawing) -> Vec<SourceLine> {
        self.lines
            .iter()
            .map(|&(start, _)| {
                let (line, col) = drawing.index.position(drawing.original(start));
                SourceLine {
                    line,
                    col,
                    copy: drawing.fragment(start).and_then(|f| f.copy),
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
            Some(origin) => (origin.line, origin.col + offset),
            None => (line_at as u32 + 1, offset + 1),
        }
    }
}

pub(super) fn nesting_limit_exceeded(source: &str) -> Option<(u32, u32)> {
    let mut open = Vec::new();
    let mut line = 1u32;
    let mut col = 1u32;
    let mut quoted = false;
    let mut comment = false;
    let mut chars = source.chars().peekable();

    while let Some(ch) = chars.next() {
        if comment {
            if ch == '\n' {
                comment = false;
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            continue;
        }
        if quoted {
            if ch == '"' {
                quoted = false;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            col += 2;
            comment = true;
            continue;
        }
        if ch == '"' {
            quoted = true;
            col += 1;
            continue;
        }
        match ch {
            '(' | '[' | '{' => {
                open.push(ch);
                if open.len() > MAX_NESTING_DEPTH {
                    return Some((line, col));
                }
            }
            ')' | ']' | '}' => {
                let expected = match ch {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    _ => unreachable!(),
                };
                if open.last() == Some(&expected) {
                    open.pop();
                }
            }
            '\n' => {
                line += 1;
                col = 0;
            }
            _ => {}
        }
        col += 1;
    }
    None
}

pub(super) fn unknown_statement_at(source: &str, byte: usize) -> Option<String> {
    let before = source.get(..byte)?.trim_end();
    if before
        .chars()
        .next_back()
        .is_some_and(|ch| !matches!(ch, ';' | '{' | '}'))
    {
        return None;
    }
    let word: String = source
        .get(byte..)?
        .chars()
        .take_while(|ch| ch.is_alphanumeric() || *ch == '_' || *ch == '-')
        .collect();
    if word.is_empty() || crate::ast::STATEMENTS.contains(&word.as_str()) {
        return None;
    }
    let hint = crate::ast::nearest(&word, &crate::ast::STATEMENTS)
        .map(|candidate| format!(" Did you mean `{candidate}`?"))
        .unwrap_or_default();
    Some(format!(
        "Unknown statement `{word}`; expected a supported statement name such as `line`, `rect`, `point`, `text`, or `group`.{hint}"
    ))
}
