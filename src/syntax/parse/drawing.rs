//! Split drawing statements at token boundaries and retain their lexical inputs.
//! No input value is ever inserted into the source of a drawing statement.

use super::{
    InputRow,
    diagnostic::{MAX_NESTING_DEPTH, SourceIndex, unknown_statement},
    eval::{self, Bindings, Fault},
    tokens::{self, Token},
};
use crate::{
    Diag, Font, STATEMENTS, Vars,
    expr::{self, Value, ast::Pattern},
    vars,
};
use std::{collections::HashMap, ops::Range, rc::Rc};

// Each loop header and statement has a distinct byte offset in the source.
type LoopPlans<'s> = HashMap<usize, eval::Plan<'s>>;

pub(super) enum Root<'s> {
    File(Option<InputRow<'s>>),
    Picture,
}

pub(super) struct Fragment {
    pub start: usize,
    pub original: usize,
    pub scope: Rc<Bindings>,
    pub copy: Option<usize>,
}

pub(super) struct Drawing<'s> {
    pub source: &'s str,
    pub font: &'s Font,
    pub row: Option<InputRow<'s>>,
    pub sources: eval::Sources,
    pub expressions: expr::embed::Source<'s>,
    pub tokens: Vec<Token<'s>>,
    pub index: SourceIndex,
    pub text: String,
    pub fragments: Vec<Fragment>,
    pub inputs: Rc<Bindings>,
    pub bindings: Bindings,
    pub result: Option<Value>,
    pub has_drawing: bool,
    pub pending: Option<Diag>,
    copies: usize,
}

impl<'s> Drawing<'s> {
    pub fn prepare(
        source: &'s str,
        vars: &Vars,
        font: &'s Font,
        root: Root<'s>,
    ) -> Result<Self, Vec<Diag>> {
        // Registered picture bodies omit the surrounding `pic name { ... }`.
        let (row, depth) = match root {
            Root::File(row) => (row, 0),
            Root::Picture => (None, 1),
        };
        let mut inputs: Bindings = vars::font_vars_of(font)
            .iter()
            .map(|(name, v)| (name.clone(), v.into()))
            .collect();
        inputs.extend(vars.iter().map(|(name, v)| (name.clone(), v.into())));
        // Headers have priority over additional host inputs. Any later
        // same-named entry in the lexical scope is a local shadow.
        if let Some(row) = row {
            for &name in row.headers {
                inputs.remove(name);
            }
        }
        let scope = Rc::new(Bindings::new());
        let mut drawing = Self {
            source,
            font,
            row,
            sources: eval::Sources::default(),
            expressions: expr::embed::Source::new(source),
            tokens: Vec::new(),
            index: SourceIndex::new(source),
            text: String::new(),
            fragments: Vec::new(),
            inputs: Rc::new(inputs),
            bindings: Bindings::new(),
            result: None,
            has_drawing: false,
            pending: None,
            copies: 0,
        };
        // A complete expression program is independent of the drawing grammar,
        // including its limit on paired delimiters. Never retry a failed
        // binding or evaluation as a drawing.
        if depth == 0
            && let Ok(tree) = drawing.expressions.program_with_registry(eval::arity)
        {
            let out = drawing
                .bind(tree, source, 0, &scope)
                .and_then(|plan| plan.evaluate(&scope, &drawing))
                .map_err(|fault| vec![drawing.diag(fault)])?;
            drawing.bindings = out.bindings;
            drawing.result = out.result;
            return Ok(drawing);
        }
        drawing.tokens = tokens::lex(source, &drawing.expressions).map_err(|at| {
            let (line, col) = drawing.index.position(at);
            vec![Diag {
                line,
                col,
                msg: format!(
                    "Source nesting exceeds the maximum depth of {} delimiters.",
                    tokens::MAX_DELIMITERS
                ),
            }]
        })?;
        let mut loops = LoopPlans::new();
        // Earlier drawing expressions have yet to be parsed. Retain the
        // prefix even if evaluation of a subsequent binding failed.
        if let Err(fault) = drawing.block(
            0..drawing.tokens.len(),
            Some(scope),
            None,
            depth,
            &mut loops,
        ) {
            drawing.pending = Some(drawing.diag(fault));
        }
        Ok(drawing)
    }

    pub fn diag(&self, fault: Fault) -> Diag {
        let (line, col) = self.index.position(fault.span.start.min(self.source.len()));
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

    /// Skip to a semicolon in the same statement, edge arm or row piece.
    /// A missing delimiter leaves the next semicolon's scope ambiguous.
    pub fn recovery_prefix(&self, byte: usize) -> &str {
        if byte == self.text.len() {
            return "";
        }
        let start = self.original(byte);
        let mut i = self.tokens.partition_point(|t| t.start < start);
        while let Some(t) = self.tokens.get(i) {
            if t.word == ";" {
                return &self.source[start..t.start];
            }
            if t.drawing_body
                || (t.after == i + 1
                    && matches!(t.word, "{" | "(" | "[" | "}" | ")" | "]"))
            {
                break;
            }
            i = t.after;
        }
        ""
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
        mut scope: Option<Rc<Bindings>>,
        copy: Option<usize>,
        depth: usize,
        loops: &mut LoopPlans<'s>,
    ) -> Result<(), Fault> {
        let mut i = range.start;
        while i < range.end {
            let first = self.tokens[i];
            let head = first.word;
            if head == ";" {
                i += 1;
                continue;
            }
            let end = self.expression_run(i, range.end);
            if end > i {
                self.check_tokens(i..end, scope.is_none())?;
                if depth != 0 && self.tokens[end - 1].word != ";" {
                    return Err(Fault::new(
                        self.tokens[end - 1].end(),
                        "Expected `;` after expression",
                    ));
                }
                // Retain the whole source, including outer whitespace, for a
                // standalone program. EOF can be the location of a syntax error.
                let start = if i == 0 { 0 } else { first.start };
                let stop = if end == self.tokens.len() {
                    self.source.len()
                } else {
                    self.tokens[end - 1].end()
                };
                if let Some(scope) = &mut scope {
                    let out = self.evaluate(
                        start..stop,
                        scope,
                        copy.is_some().then_some(&mut *loops),
                    )?;
                    if !out.bindings.is_empty() && end < range.end {
                        Rc::make_mut(scope).extend(out.bindings.clone());
                    }
                    if depth == 0 {
                        self.result = out.result;
                        self.bindings.extend(out.bindings);
                    }
                } else {
                    let source = &self.source[start..stop];
                    expr::parse_with_registry(source, eval::arity)
                        .map_err(|e| Fault::expression(start, source, e))?;
                }
                i = end;
                continue;
            }
            self.has_drawing = true;
            if head == "let" {
                return Err(Fault::new(
                    first.start,
                    "Use `expression as @name;` instead of `let` (for example `10 as @r;`)",
                ));
            }
            if head == "each" {
                i = self.each(i, range.end, scope.as_deref(), depth, loops)?;
                continue;
            }
            let mut end = i;
            let mut block = false;
            while end < range.end {
                let t = self.tokens[end];
                if t.word == ";" {
                    break;
                }
                if t.word == "{"
                    && matches!(head, "pic" | "group" | "edges" | "paths" | "row")
                    && !tokens::expects_operand(
                        &self.expressions,
                        &self.tokens[..range.end],
                        i,
                        end,
                    )
                {
                    self.tokens[end].drawing_body = true;
                    block = true;
                    break;
                }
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
                let limit = if matches!(head, "row" | "edges") {
                    open.after
                } else {
                    end
                };
                self.check_tokens(i..limit, scope.is_none())?;
                if matches!(head, "row" | "edges") {
                    if let Some(scope) = &scope {
                        self.emit(first.start..close.end(), scope, copy);
                    }
                } else {
                    check_depth(open.start, depth)?;
                    if let Some(scope) = &scope {
                        self.emit(first.start..open.end(), scope, copy);
                    }
                    let result = self.block(
                        end + 1..open.after - 1,
                        scope.clone(),
                        copy,
                        depth + 1,
                        loops,
                    );
                    if let Some(scope) = &scope {
                        self.emit(close.start..close.end(), scope, copy);
                    }
                    result?;
                }
                i = open.after;
                continue;
            }
            self.check_tokens(i..end, scope.is_none())?;
            if let Some(scope) = &scope {
                let last = if end < range.end {
                    self.tokens[end].end()
                } else {
                    self.tokens[end - 1].end()
                };
                self.emit(first.start..last, scope, copy);
            } else if let Some(msg) = unknown_statement(&self.source[first.start..]) {
                return Err(Fault::new(first.start, msg));
            } else if !tokens::name(head) {
                return Err(Fault::new(
                    first.start,
                    format!("Unexpected `{head}` at statement start"),
                ));
            } else if end == range.end {
                return Err(Fault::new(
                    self.tokens[end - 1].end(),
                    "Expected `;` after statement",
                ));
            }
            i = end + 1;
        }
        Ok(())
    }

    fn check_tokens(&self, range: Range<usize>, skipped: bool) -> Result<(), Fault> {
        for t in &self.tokens[range] {
            if t.word == "$" {
                return Err(Fault::new(
                    t.start,
                    "Use `@name` for a variable and write expressions directly without `$(...)`",
                ));
            }
            // An empty loop never sends its drawing statements to the grammar.
            // A matched pair has the same successor at both ends.
            if skipped
                && matches!(t.word, ")" | "]" | "}")
                && t.parent
                    .is_none_or(|open| self.tokens[open].after != t.after)
            {
                return Err(Fault::new(
                    t.start,
                    format!("Unmatched closing delimiter `{}`", t.word),
                ));
            }
        }
        Ok(())
    }

    fn starts_expression(&self, i: usize, limit: usize) -> bool {
        let head = self.tokens[i].word;
        let next = self.tokens.get(i + 1);
        // A statement name is legal as a lambda parameter. A public function
        // such as trim keeps its call syntax even beside a drawing.
        if next.is_some_and(|t| t.word == "=>")
            || tokens::literal(head)
            || matches!(head, "+" | "-" | "[" | "(" | "{" | "not")
        {
            return true;
        }
        if !tokens::name(head) {
            return false;
        }
        let call = next.filter(|t| t.word == "(");
        if expr::builtin_arity(head).is_some() {
            return call.is_some() || !STATEMENTS.contains(&head);
        }
        if STATEMENTS.contains(&head) || matches!(head, "each" | "let") {
            return false;
        }
        // Diagnose an unknown standalone call in the expression engine.
        // Two adjacent coordinates can instead indicate a misspelled line.
        eval::arity(head).is_some()
            || call.is_some_and(|t| {
                t.after >= limit || matches!(self.tokens[t.after].word, "as" | ";")
            })
    }

    /// Consecutive expressions share one binder and one evaluation budget.
    /// A drawing statement, block boundary or extra semicolon ends the run.
    fn expression_run(&self, mut i: usize, limit: usize) -> usize {
        while i < limit && self.tokens[i].word != ";" && self.starts_expression(i, limit)
        {
            while i < limit && self.tokens[i].word != ";" {
                i = self.tokens[i].after;
            }
            if i < limit {
                i += 1;
            }
        }
        i
    }

    fn evaluate(
        &self,
        range: Range<usize>,
        scope: &Bindings,
        loops: Option<&mut LoopPlans<'s>>,
    ) -> Result<expr::Evaluation, Fault> {
        let offset = range.start;
        if let Some(plan) = loops.as_ref().and_then(|p| p.get(&offset)) {
            return plan.evaluate(scope, self);
        }
        let plan = self.plan(&self.source[range], offset, scope)?;
        let out = plan.evaluate(scope, self)?;
        if let Some(loops) = loops {
            loops.insert(offset, plan);
        }
        Ok(out)
    }

    fn each(
        &mut self,
        first: usize,
        end: usize,
        scope: Option<&Bindings>,
        depth: usize,
        loops: &mut LoopPlans<'s>,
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
        // The last outer `as` belongs to HXS. The target follows the same
        // grammar and uses the same byte offsets as a public binding.
        let separator = self.tokens[bind].start;
        let (target, end) = self
            .expressions
            .binding_target(self.tokens[bind].end())
            .map_err(|e| Fault::expression(0, self.source, e))?;
        if end != self.tokens[i - 1].end() {
            let extra = self.tokens.partition_point(|t| t.start < end);
            let t = self.tokens[extra];
            return Err(Fault::expression(
                0,
                self.source,
                expr::Error {
                    kind: expr::Kind::Syntax,
                    span: t.start..t.end(),
                },
            ));
        }
        let expr = &self.source[origin..separator];
        let body = i + 1..open.after - 1;
        let Some(scope) = scope else {
            expr::parse_with_registry(expr, eval::arity)
                .map_err(|e| Fault::expression(origin, expr, e))?;
            self.block(body, None, None, depth + 1, loops)?;
            return Ok(open.after);
        };
        let plan = match loops.entry(origin) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(self.plan(expr, origin, scope)?)
            }
        };
        let items = plan.value(scope, self)?;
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
        // An empty loop still has a syntactic body. Walk its statement
        // boundaries without binding the item or evaluating expressions.
        if items.is_empty() {
            self.block(body, None, None, depth + 1, loops)?;
            return Ok(open.after);
        }
        self.copies += items.len();
        for (n, value) in items.iter().enumerate() {
            let mut local = scope.clone();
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
                body.clone(),
                Some(Rc::new(local)),
                Some(n + 1),
                depth + 1,
                loops,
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
