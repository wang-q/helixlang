//! Character positions and diagnostic checks surrounding the grammar.
use super::{SourceLine, drawing::Drawing, eval::Fault, slots::Slot};
use crate::ast::Stmt;
use chumsky::error::{Rich, RichPattern, RichReason};

pub(super) const MAX_NESTING_DEPTH: usize = 16;
pub(super) const MAX_ITEMS: usize = 4096;
pub(super) const MAX_COPIES: usize = 65_536;

#[derive(Clone, Debug)]
pub(super) struct SourceIndex {
    pub(super) pics: std::collections::BTreeMap<String, Vec<Stmt>>,
    pub(super) registered: std::collections::BTreeMap<String, Vec<Stmt>>,
    pub(super) virtual_lines: bool,
    pub(super) slots: std::collections::HashMap<usize, Option<Slot>>,
    pub(super) origins: Vec<SourceLine>,
    children: usize,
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
            children: 0,
            pics: Default::default(),
            registered: Default::default(),
            virtual_lines: false,
            slots: Default::default(),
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

    pub(super) fn slot_at(&self, byte: usize) -> Option<&Slot> {
        self.slots.get(&byte)?.as_ref()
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

pub(super) fn unknown_statement(source: &str) -> Option<String> {
    let word: String = source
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
pub(super) fn fault(
    error: &Rich<'_, char>,
    drawing: &Drawing,
    index: &SourceIndex,
) -> Fault {
    let byte = error.span().start;
    let fragment = drawing.fragment(byte);
    let mut fault = if let RichReason::Custom(msg) = error.reason()
        && let Some((_, Err(fault))) = index.slot_at(byte)
        && &fault.msg == msg
    {
        fault.clone()
    } else {
        let msg = match error.reason() {
            RichReason::Custom(msg) => msg.clone(),
            _ if error.found().is_none() => {
                "Unexpected end of input; check for an incomplete statement or an unclosed block.".to_owned()
            }
            // Row pieces and edge arms can follow `{` or `;` within one statement.
            _ => fragment
                .filter(|f| f.start == byte)
                .and_then(|_| unknown_statement(&drawing.text[byte..]))
                .unwrap_or_else(|| expected(error)),
        };
        Fault::new(drawing.original(byte), msg)
    };
    if let Some(n) = fragment.and_then(|f| f.copy) {
        fault.msg.push_str(&format!(" in `each` item {n}"));
    }
    fault
}

fn expected(error: &Rich<'_, char>) -> String {
    let found = error.found().map_or_else(
        || "end of input".to_owned(),
        |ch| format!("`{}`", ch.escape_debug()),
    );
    let mut choices = Vec::new();
    for pattern in error.expected() {
        let item = match pattern {
            RichPattern::Token(token) => format!("`{}`", token.escape_debug()),
            RichPattern::Label(label) => label.to_string(),
            RichPattern::Identifier(name) => format!("`{name}`"),
            RichPattern::Any => "any character".to_owned(),
            RichPattern::SomethingElse => continue,
            RichPattern::EndOfInput => "end of input".to_owned(),
            _ => "valid syntax".to_owned(),
        };
        if !choices.contains(&item) {
            if choices.len() == 5 {
                choices.push("or another valid token".to_owned());
                break;
            }
            choices.push(item);
        }
    }
    if choices.is_empty() {
        choices.push("valid syntax".to_owned());
    }
    format!(
        "Invalid syntax here: expected {}, but found {found}.",
        choices.join(", ")
    )
}
