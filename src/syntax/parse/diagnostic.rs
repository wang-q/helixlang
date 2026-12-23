//! Character positions and diagnostic checks surrounding the grammar.
use super::{SourceLine, drawing::Drawing};
use crate::ast::{Diag, Stmt};
use chumsky::error::{Rich, RichPattern, RichReason};

pub(super) const MAX_NESTING_DEPTH: usize = 16;

#[derive(Clone, Debug)]
pub(super) struct SourceIndex {
    pub(super) pics: std::collections::BTreeMap<String, Vec<Stmt>>,
    pub(super) registered: std::collections::BTreeMap<String, Vec<Stmt>>,
    pub(super) virtual_lines: bool,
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
            registered: Default::default(),
            virtual_lines: false,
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
                    call: None,
                    registered: false,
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

/// Map the inner expression failure when it produced the reported error.
/// Speculative alternatives can have inspected other slots at the same byte.
pub(super) fn render(
    error: &Rich<'_, char>,
    drawing: &Drawing,
    index: &SourceIndex,
) -> Diag {
    let byte = error.span().start;
    let mut diag = if let Some(Some((_, Err(fault)))) = index.slots.get(&byte)
        && let RichReason::Custom(msg) = error.reason()
        && msg == &fault.msg
    {
        drawing.diag(fault.clone())
    } else {
        let (line, col) = drawing.index.position(drawing.original(byte));
        let msg = match error.reason() {
            RichReason::Custom(msg) => msg.clone(),
            _ if error.found().is_none() => {
                "Unexpected end of input; check for an incomplete statement or an unclosed block.".to_owned()
            }
            _ => unknown_statement_at(&drawing.text, byte)
                .unwrap_or_else(|| expected(error)),
        };
        Diag { line, col, msg }
    };
    if let Some(n) = drawing.fragment(byte).and_then(|f| f.copy) {
        diag.msg.push_str(&format!(" in `each` item {n}"));
    }
    diag
}

fn expected(error: &Rich<'_, char>) -> String {
    let found = error.found().map_or_else(
        || "end of input".to_owned(),
        |ch| format!("`{}`", ch.escape_debug()),
    );
    let mut choices = Vec::new();
    for pattern in error.expected().take(5) {
        let item = match pattern {
            RichPattern::Token(token) => format!("`{}`", token.escape_debug()),
            RichPattern::Label(label) => label.to_string(),
            RichPattern::Identifier(name) => format!("`{name}`"),
            RichPattern::Any => "any character".to_owned(),
            RichPattern::SomethingElse => "something else".to_owned(),
            RichPattern::EndOfInput => "end of input".to_owned(),
            _ => "valid syntax".to_owned(),
        };
        if !choices.contains(&item) {
            choices.push(item);
        }
    }
    if choices.is_empty() {
        choices.push("valid syntax".to_owned());
    }
    if error.expected().len() > 5 {
        choices.push("or another valid token".to_owned());
    }
    format!(
        "Invalid syntax here: expected {}, but found {found}.",
        choices.join(", ")
    )
}
