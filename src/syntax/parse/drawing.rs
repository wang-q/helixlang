//! Split drawing statements at token boundaries and retain their lexical inputs.
//! No input value is ever inserted into the source of a drawing statement.

use super::{
    diagnostic::{MAX_NESTING_DEPTH, SourceIndex},
    eval::{self, Bindings, Fault},
    tokens::{self, Token},
};
use crate::{
    Diag, Font, STATEMENTS, Vars,
    expr::{
        self, Value,
        ast::{Expr, Pattern},
    },
    vars,
};
use std::{collections::BTreeSet, ops::Range, rc::Rc};

pub(super) struct Fragment {
    pub start: usize,
    pub original: usize,
    pub scope: Rc<Bindings>,
    pub copy: Option<usize>,
}

pub(super) struct Drawing<'s> {
    pub source: &'s str,
    pub font: &'s Font,
    pub tokens: Vec<Token<'s>>,
    pub index: SourceIndex,
    pub text: String,
    pub fragments: Vec<Fragment>,
    pub bindings: Bindings,
    copies: usize,
}

impl<'s> Drawing<'s> {
    fn new(source: &'s str, font: &'s Font) -> Self {
        Self {
            source,
            font,
            tokens: tokens::lex(source),
            index: SourceIndex::new(source),
            text: String::new(),
            fragments: Vec::new(),
            bindings: Bindings::new(),
            copies: 0,
        }
    }

    pub fn plain(source: &'s str) -> Self {
        let mut drawing = Self::new(source, Font::builtin());
        drawing.emit(0..source.len(), &Rc::default(), None);
        drawing
    }

    pub fn prepare(
        source: &'s str,
        vars: &Vars,
        font: &'s Font,
    ) -> Result<Self, Vec<Diag>> {
        let mut drawing = Self::new(source, font);
        let mut scope: Bindings = vars::font_vars_of(font)
            .iter()
            .map(|(name, v)| (name.clone(), v.into()))
            .collect();
        scope.extend(vars.iter().map(|(name, v)| (name.clone(), v.into())));
        drawing
            .block(0..drawing.tokens.len(), Rc::new(scope), None, 0)
            .map_err(|e| vec![drawing.diag(e)])?;
        Ok(drawing)
    }

    pub fn diag(&self, fault: Fault) -> Diag {
        let (line, col) = self.index.position(fault.byte.min(self.source.len()));
        Diag {
            line,
            col,
            msg: fault.msg,
        }
    }

    pub fn fragment(&self, byte: usize) -> Option<&Fragment> {
        let n = self.fragments.partition_point(|f| f.start <= byte);
        n.checked_sub(1).map(|i| &self.fragments[i])
    }

    pub fn original(&self, byte: usize) -> usize {
        self.fragment(byte)
            .map_or(self.source.len(), |f| f.original + (byte - f.start))
    }

    fn emit(&mut self, range: Range<usize>, scope: &Rc<Bindings>, copy: Option<usize>) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.fragments.push(Fragment {
            start: self.text.len(),
            original: range.start,
            scope: scope.clone(),
            copy,
        });
        self.text.push_str(&self.source[range]);
    }

    fn block(
        &mut self,
        range: Range<usize>,
        mut scope: Rc<Bindings>,
        copy: Option<usize>,
        depth: usize,
    ) -> Result<(), Fault> {
        let mut i = range.start;
        while i < range.end {
            let first = self.tokens[i];
            let head = first.word;
            if head == ";" {
                i += 1;
                continue;
            }
            if head == "let" {
                return Err(Fault::new(
                    first.start,
                    "Use `expression as @name;` instead of `let` (for example `10 as @r;`)",
                ));
            }
            if head == "each" {
                i = self.each(i, range.end, &scope, depth)?;
                continue;
            }
            let mut end = i;
            let mut block = false;
            let mut binding = false;
            while end < range.end {
                let t = self.tokens[end];
                if t.word == ";" {
                    break;
                }
                if t.word == "{"
                    && matches!(head, "pic" | "group" | "edges" | "paths" | "row")
                    && self.tokens[end - 1].word != "="
                {
                    block = true;
                    break;
                }
                binding |= t.word == "as";
                end = t.after;
            }
            if block {
                let open = self.tokens[end];
                if open.after <= end + 1 || open.after > range.end {
                    return Err(Fault::new(
                        self.source.len(),
                        "Unexpected end of input; check for an unclosed block.",
                    ));
                }
                let close = self.tokens[open.after - 1];
                if matches!(head, "row" | "edges") {
                    self.emit(first.start..close.end(), &scope, copy);
                } else {
                    check_depth(open.start, depth)?;
                    self.emit(first.start..open.end(), &scope, copy);
                    self.block(end + 1..open.after - 1, scope.clone(), copy, depth + 1)?;
                    self.emit(close.start..close.end(), &scope, copy);
                }
                i = open.after;
                continue;
            }
            let is_expression = tokens::literal(head)
                || matches!(head, "+" | "-" | "[" | "(" | "{" | "not")
                || (!STATEMENTS.contains(&head)
                    && (binding
                        || expr::builtin_arity(head).is_some()
                        || eval::arity(head).is_some()))
                || (head == "trim"
                    && self.tokens.get(i + 1).is_some_and(|t| t.word == "("));
            if let Some(t) = self.tokens[i..end].iter().find(|t| t.word == "$") {
                return Err(Fault::new(
                    t.start,
                    "Use `@name` for a variable and write expressions directly without `$(...)`",
                ));
            }
            if is_expression {
                if end == range.end {
                    return Err(Fault::new(
                        self.tokens[end - 1].end(),
                        "Expected `;` after expression",
                    ));
                }
                let updates = self.statement(i..end, &scope)?;
                if !updates.is_empty() {
                    if depth == 0 {
                        self.bindings.extend(updates.clone());
                    }
                    Rc::make_mut(&mut scope).extend(updates);
                }
            } else {
                let last = if end < range.end {
                    self.tokens[end].end()
                } else {
                    self.tokens[end - 1].end()
                };
                self.emit(first.start..last, &scope, copy);
            }
            i = end + 1;
        }
        Ok(())
    }

    // Ask the public parser which of the written targets are still visible
    // after the semicolon. A probe that resolves as a free input is local to
    // a block, lambda or branch. Only the final program is ever evaluated.
    fn statement(
        &self,
        range: Range<usize>,
        scope: &Bindings,
    ) -> Result<Bindings, Fault> {
        let offset = self.tokens[range.start].start;
        let source = &self.source[offset..self.tokens[range.end].end()];
        let mut targets = BTreeSet::new();
        for i in range.clone().filter(|&i| self.tokens[i].word == "as") {
            let next = self.tokens[i + 1];
            if next.word == "[" {
                for t in &self.tokens[i + 2..next.after.max(i + 2)] {
                    if let Some(s) = t.word.strip_prefix('@') {
                        targets.insert(s);
                    }
                }
            } else if let Some(s) = next.word.strip_prefix('@') {
                targets.insert(s);
            }
        }
        let mut program = source.to_owned();
        loop {
            program.truncate(source.len());
            if !targets.is_empty() {
                program.push('[');
                for (i, name) in targets.iter().enumerate() {
                    if i != 0 {
                        program.push(',');
                    }
                    program.push('@');
                    program.push_str(name);
                }
                program.push(']');
            }
            let tree = expr::parse_with_registry(&program, eval::arity)
                .map_err(|e| Fault::expression(offset, source, e))?;
            if !targets.is_empty() {
                let before = targets.len();
                for r in tree
                    .references()
                    .into_iter()
                    .filter(|r| r.span.start >= source.len())
                {
                    if let expr::ReferenceKind::Name(name) = r.kind {
                        targets.remove(name);
                    }
                }
                if before != targets.len() {
                    continue;
                }
            }
            let values = eval::run(tree, source, offset, scope, self.font)?;
            return match values {
                Some(Value::List(values)) if values.len() == targets.len() => {
                    Ok(targets
                        .into_iter()
                        .map(str::to_owned)
                        .zip(values.iter().cloned())
                        .collect())
                }
                None if targets.is_empty() => Ok(Bindings::new()),
                _ => Err(Fault::new(offset, "Invalid expression binding result")),
            };
        }
    }

    fn each(
        &mut self,
        first: usize,
        end: usize,
        scope: &Rc<Bindings>,
        depth: usize,
    ) -> Result<usize, Fault> {
        let at = self.tokens[first].start;
        check_depth(at, depth)?;
        let invalid = || {
            Fault::new(
                at,
                "Expected `each array as @item { ... }` or a list pattern",
            )
        };
        let mut i = first + 1;
        let mut target = None;
        while i < end {
            let token = self.tokens[i];
            match token.word {
                "as" => target = Some(i),
                "{" if target.is_some() => break,
                ";" => return Err(invalid()),
                _ => {}
            }
            i = token.after;
        }
        let bind = target.ok_or_else(invalid)?;
        if i >= end || bind == first + 1 {
            return Err(invalid());
        }
        let open = self.tokens[i];
        if open.after <= i + 1 || open.after > end {
            return Err(Fault::new(at, "Unclosed `each` body"));
        }
        let origin = self.tokens[first + 1].start;
        let header = &self.source[origin..open.start];
        let Expr::Bind { target, .. } = expr::ast::parse(header)
            .map_err(|e| Fault::expression(origin, header, e))?
        else {
            return Err(invalid());
        };
        let expr = &self.source[origin..self.tokens[bind].start];
        let items = eval::value(expr, origin, scope, self.font)?;
        let Value::List(items) = items else {
            return Err(Fault::new(
                origin,
                format!("`each` requires an array, got {}", items.type_name()),
            ));
        };
        if items.len() > 4096 || self.copies + items.len() > 65_536 {
            return Err(Fault::new(
                at,
                "`each` exceeds 4096 items per loop or 65536 iterations per drawing",
            ));
        }
        self.copies += items.len();
        for (n, value) in items.iter().enumerate() {
            let mut local = (**scope).clone();
            match &target {
                Pattern::Name(name) => {
                    local.insert(name.clone(), value.clone());
                }
                Pattern::List(names) => {
                    let values = match value {
                        Value::List(values) if values.len() == names.len() => values,
                        _ => {
                            return Err(Fault::new(
                                self.tokens[bind + 1].start,
                                format!(
                                    "`each` item {} requires an array of exactly {} elements",
                                    n + 1,
                                    names.len()
                                ),
                            ));
                        }
                    };
                    local.extend(names.iter().cloned().zip(values.iter().cloned()));
                }
            }
            self.block(
                i + 1..open.after - 1,
                Rc::new(local),
                Some(n + 1),
                depth + 1,
            )
            .map_err(|mut e| {
                e.msg.push_str(&format!(" in `each` item {}", n + 1));
                e
            })?;
        }
        Ok(open.after)
    }
}

fn check_depth(at: usize, depth: usize) -> Result<(), Fault> {
    if depth >= MAX_NESTING_DEPTH {
        return Err(Fault::new(
            at,
            format!("Source nesting exceeds the maximum depth of {MAX_NESTING_DEPTH}."),
        ));
    }
    Ok(())
}
