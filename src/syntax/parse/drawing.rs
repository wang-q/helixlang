//! Split drawing statements at token boundaries and retain their lexical inputs.
//! No input value is ever inserted into the source of a drawing statement.

use super::{
    InputRow,
    diagnostic::{
        MAX_COPIES, MAX_ITEMS, MAX_NESTING_DEPTH, SourceIndex, unknown_statement,
    },
    eval::{self, Bindings, Fault},
    tokens::{self, Token},
};
use crate::{
    Diag, Font, STATEMENTS, Vars,
    expr::{self, Value, ast::Pattern},
    vars,
};
use std::{collections::BTreeMap, num::NonZeroUsize, ops::Range, rc::Rc, sync::Arc};

#[derive(Clone, Default)]
pub(super) struct Scope {
    pub names: BTreeMap<String, Option<usize>>,
    pub values: Bindings,
}

impl Scope {
    pub fn arity(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied().flatten()
    }
}

// Keep lexical boundaries independent of the number of loop iterations.
struct Block<'s> {
    parts: Vec<Part<'s>>,
    ranges: Vec<Range<usize>>,
    code: Option<Box<Calculation<'s>>>,
    depth: usize,
}

impl Block<'_> {
    fn contains_drawing(&self) -> bool {
        self.parts.iter().any(|part| match part {
            Part::Expressions(_) => false,
            Part::Each { body, .. } => body.contains_drawing(),
            Part::Drawing(_) | Part::Group { .. } => true,
        })
    }
}

struct Calculation<'s> {
    tree: expr::Expression<'s>,
    plan: Option<eval::Plan<'s>>,
}

enum Part<'s> {
    Expressions(usize),
    Drawing(Range<usize>),
    Group {
        header: Range<usize>,
        body: Block<'s>,
    },
    Each {
        first: usize,
        bind: usize,
        target: Pattern,
        code: Option<Box<Calculation<'s>>>,
        checked_empty: bool,
        body: Block<'s>,
    },
}

pub(super) enum Root<'s> {
    File(Option<InputRow<'s>>),
    Picture,
}

pub(super) struct Fragment {
    pub start: usize,
    pub original: usize,
    pub scope: Rc<Scope>,
    pub copy: Option<NonZeroUsize>,
    pub empty_body: bool,
    pub depth: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    Run,
    Syntax,
    Bind,
}

pub(super) struct Drawing<'s> {
    pub stage: Stage,
    pub source: &'s str,
    pub font: &'s Font,
    pub row: Option<InputRow<'s>>,
    pub source_id: Arc<str>,
    pub expressions: expr::embed::Source<'s>,
    pub tokens: Vec<Token<'s>>,
    pub index: SourceIndex,
    pub text: String,
    pub fragments: Vec<Fragment>,
    pub inputs: Bindings,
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
        let scope = Rc::new(Scope::default());
        let mut drawing = Self {
            stage: Stage::Run,
            source,
            font,
            row,
            source_id: Arc::from("hxs"),
            expressions: expr::embed::Source::new(source),
            tokens: Vec::new(),
            index: SourceIndex::new(source),
            text: String::new(),
            fragments: Vec::new(),
            inputs,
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
                .bind(tree, 0, &scope)
                .and_then(|plan| plan.evaluate(&scope.values, &drawing))
                .map_err(|fault| vec![drawing.diag(fault)])?;
            drawing.bindings = out.bindings;
            drawing.result = out.result;
            return Ok(drawing);
        }
        drawing.tokens = tokens::lex(&drawing.expressions).map_err(|at| {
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
        let mut block = drawing
            .split(0..drawing.tokens.len(), depth)
            .map_err(|fault| vec![drawing.diag(fault)])?;
        if let Err(fault) = drawing.block(&mut block, scope, None) {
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

    fn emit(
        &mut self,
        range: Range<usize>,
        scope: &Rc<Scope>,
        copy: Option<NonZeroUsize>,
        depth: usize,
    ) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.fragments.push(Fragment {
            start: self.text.len(),
            original: range.start,
            scope: scope.clone(),
            copy,
            empty_body: false,
            depth,
        });
        self.text.push_str(&self.source[range]);
    }

    fn split(&mut self, range: Range<usize>, depth: usize) -> Result<Block<'s>, Fault> {
        let mut parts = Vec::new();
        let mut ranges = Vec::new();
        let mut i = range.start;
        while i < range.end {
            let first = self.tokens[i];
            let head = first.word;
            if head == ";" {
                // Ordinary statements consume their own terminator. Only a
                // drawing block can leave one optional semicolon to the splitter.
                if i == range.start || self.tokens[i - 1].word != "}" {
                    return Err(Fault::new(
                        first.start,
                        "Unexpected empty statement at `;` (Syntax)",
                    ));
                }
                i += 1;
                continue;
            }
            let end = self.expression_run(i, range.end);
            if end > i {
                self.check_tokens(i..end, false)?;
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
                parts.push(Part::Expressions(ranges.len()));
                ranges.push(start..stop);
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
                let (bind, open, target) = self.each_header(i, range.end, depth)?;
                let after = self.tokens[open].after;
                let body = self.split(open + 1..after - 1, depth + 1)?;
                parts.push(Part::Each {
                    first: i,
                    bind,
                    target,
                    code: None,
                    checked_empty: false,
                    body,
                });
                i = after;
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
                    && matches!(
                        head,
                        "pic" | "group" | "edges" | "paths" | "row" | "draw"
                    )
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
                if matches!(head, "row" | "edges") {
                    self.check_tokens(i..open.after, false)?;
                    parts.push(Part::Drawing(i..open.after));
                } else {
                    check_depth(open.start, depth)?;
                    self.check_tokens(i..end, false)?;
                    let body = self.split(end + 1..open.after - 1, depth + 1)?;
                    parts.push(Part::Group {
                        header: i..end + 1,
                        body,
                    });
                }
                i = open.after;
                continue;
            }
            self.check_tokens(i..end, false)?;
            let after = (end + 1).min(range.end);
            parts.push(Part::Drawing(i..after));
            i = after;
        }
        Ok(Block {
            parts,
            ranges,
            code: None,
            depth,
        })
    }

    fn check_tokens(&self, range: Range<usize>, skipped: bool) -> Result<(), Fault> {
        for t in &self.tokens[range] {
            if t.word == "$" {
                return Err(Fault::new(
                    t.start,
                    "Use `@name` for a variable and write expressions directly without `$(...)`",
                ));
            }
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

    fn starts_expression(&self, i: usize) -> bool {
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
        if STATEMENTS.contains(&head)
            && eval::arity(head).is_some()
            && let Some(open) = call
        {
            // Only a constructor has a comma outside the position. Leave
            // empty calls to HelixExpr for the arity diagnostic.
            if open.after == i + 3
                || self.tokens[i + 2..open.after]
                    .iter()
                    .any(|t| t.parent == Some(i + 1) && t.word == ",")
            {
                return true;
            }
            // A grouped position may continue into a pipeline. If it is
            // broken, let the position parser report the offending step.
            let Ok((_, end)) =
                self.expressions
                    .prefix_with(open.start, eval::arity, |_| false)
            else {
                return false;
            };
            let after = self.tokens.partition_point(|t| t.start < end);
            return self
                .tokens
                .get(after)
                .is_none_or(|t| matches!(t.word, ";" | "}" | "as"));
        }
        if expr::builtin_arity(head).is_some() {
            return call.is_some() || !STATEMENTS.contains(&head);
        }
        if STATEMENTS.contains(&head) || matches!(head, "each" | "let") {
            return false;
        }
        // An unknown call belongs to HelixExpr even if an operator follows it.
        eval::arity(head).is_some() || call.is_some()
    }

    /// Stop before a drawing statement or the end of the enclosing block.
    /// A stray semicolon goes back to the splitter for a syntax diagnostic.
    fn expression_run(&self, mut i: usize, limit: usize) -> usize {
        while i < limit && self.tokens[i].word != ";" && self.starts_expression(i) {
            while i < limit && self.tokens[i].word != ";" {
                i = self.tokens[i].after;
            }
            if i < limit {
                i += 1;
            }
        }
        i
    }

    fn each_header(
        &self,
        first: usize,
        end: usize,
        depth: usize,
    ) -> Result<(usize, usize, Pattern), Fault> {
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
        // The last outer `as` belongs to HXS. The target follows the same
        // grammar and uses the same byte offsets as a public binding.
        let (target, end) = self
            .expressions
            .binding_target(self.tokens[bind].end())
            .map_err(|e| Fault::expression(self.source, e))?;
        if end != self.tokens[i - 1].end() {
            let extra = self.tokens.partition_point(|t| t.start < end);
            let t = self.tokens[extra];
            return Err(Fault::expression(
                self.source,
                expr::Error {
                    kind: expr::Kind::Syntax,
                    span: t.start..t.end(),
                },
            ));
        }
        Ok((bind, i, target))
    }

    fn calculation<'a>(
        &self,
        cached: &'a mut Option<Box<Calculation<'s>>>,
        ranges: &[Range<usize>],
        scope: &Scope,
    ) -> Result<&'a Calculation<'s>, Fault> {
        let code = match cached {
            Some(code) => code,
            None => {
                let tree = self
                    .expressions
                    .sequence_in(ranges, |n| scope.arity(n), eval::arity)
                    .map_err(|e| Fault::expression(self.source, e))?;
                cached.insert(Box::new(Calculation { tree, plan: None }))
            }
        };
        if self.stage != Stage::Syntax && code.plan.is_none() {
            code.plan = Some(self.bind(code.tree.clone(), ranges[0].start, scope)?);
        }
        Ok(code)
    }

    fn check(
        &mut self,
        stage: Stage,
        prepare: impl FnOnce(&mut Self) -> Result<(), Fault>,
    ) -> Result<(), Fault> {
        let text = std::mem::take(&mut self.text);
        let fragments = std::mem::take(&mut self.fragments);
        let previous = std::mem::replace(&mut self.stage, stage);
        let result = prepare(self).and_then(|()| self.check_syntax());
        self.stage = previous;
        self.text = text;
        self.fragments = fragments;
        result
    }

    fn check_syntax(&self) -> Result<(), Fault> {
        if self.text.is_empty() {
            return Ok(());
        }
        let mut state = chumsky::extra::SimpleState(SourceIndex::new(&self.text));
        let (_, faults) = super::grammar::parse(self, &mut state);
        faults.into_iter().next().map_or(Ok(()), Err)
    }

    fn block(
        &mut self,
        block: &mut Block<'s>,
        scope: Rc<Scope>,
        copy: Option<NonZeroUsize>,
    ) -> Result<(), Fault> {
        let mut outputs = Vec::new();
        let mut pending = Ok(());
        if !block.ranges.is_empty() {
            let code = match self.calculation(&mut block.code, &block.ranges, &scope) {
                Ok(code) => code,
                Err(fault) => {
                    // An unbound program still has declarations. Check drawings
                    // before its first missing input without running any code.
                    if self.stage == Stage::Run && block.code.is_some() {
                        self.check(Stage::Bind, |this| {
                            this.expand(block, scope, None, outputs, fault.span.start)
                        })?;
                    }
                    return Err(fault);
                }
            };
            if self.stage == Stage::Run {
                let plan = code.plan.as_ref().expect("bound block");
                pending = plan.segments(&scope.values, self, &mut outputs);
            }
        }
        self.expand(block, scope, copy, outputs, self.source.len())?;
        pending
    }

    fn expand(
        &mut self,
        block: &mut Block<'s>,
        mut scope: Rc<Scope>,
        copy: Option<NonZeroUsize>,
        outputs: Vec<expr::Evaluation>,
        until: usize,
    ) -> Result<(), Fault> {
        let run = self.stage == Stage::Run;
        let mut outputs = outputs.into_iter();
        for part in &mut block.parts {
            match part {
                Part::Expressions(i) => {
                    if block.ranges[*i].end > until {
                        break;
                    }
                    let tree = &block.code.as_ref().expect("parsed segment").tree;
                    let scope = Rc::make_mut(&mut scope);
                    scope.names.extend(
                        tree.declarations(*i)
                            .map(|(name, arity)| (name.to_owned(), arity)),
                    );
                    if run {
                        let Some(out) = outputs.next() else {
                            break;
                        };
                        if block.depth == 0 {
                            self.result = out.result;
                            self.bindings.extend(out.bindings.clone());
                        }
                        scope.values.extend(out.bindings);
                    }
                }
                Part::Drawing(range) => {
                    if !run {
                        self.skipped(range.clone())?;
                    }
                    let start = self.tokens[range.start].start;
                    let end = self.tokens[range.end - 1].end();
                    self.emit(start..end, &scope, copy, block.depth);
                }
                Part::Group { header, body } => {
                    let open = self.tokens[header.end - 1];
                    if !run {
                        self.check_tokens(header.clone(), true)?;
                    }
                    let start = self.fragments.len();
                    self.emit(
                        self.tokens[header.start].start..open.end(),
                        &scope,
                        copy,
                        block.depth,
                    );
                    let result = self.block(body, scope.clone(), copy);
                    // A failed expansion leaves a partial body. Binding also
                    // checks loops separately, without emitting their drawings.
                    self.fragments[start].empty_body = result.is_ok()
                        && self.fragments.len() == start + 1
                        && (self.stage != Stage::Bind || !body.contains_drawing());
                    let close = self.tokens[open.after - 1];
                    self.emit(close.start..close.end(), &scope, copy, block.depth);
                    result?;
                }
                Part::Each {
                    first,
                    bind,
                    target,
                    code,
                    checked_empty,
                    body,
                } => {
                    let input = self.tokens[*first + 1].start..self.tokens[*bind].start;
                    let calc =
                        self.calculation(code, std::slice::from_ref(&input), &scope)?;
                    if run {
                        let plan = calc.plan.as_ref().expect("bound loop");
                        let value = plan.value(&scope.values, self)?;
                        let Value::List(items) = value else {
                            return Err(Fault::new(
                                input.start,
                                format!(
                                    "`each` requires an array, got {}",
                                    value.type_name()
                                ),
                            ));
                        };
                        if !items.is_empty() {
                            self.each(*first, *bind, target, body, &scope, &items)?;
                            continue;
                        }
                        // Outer iterations change values, never declarations.
                        if *checked_empty {
                            continue;
                        }
                    }
                    let mut local = (*scope).clone();
                    local
                        .names
                        .extend(target.names().iter().cloned().map(|n| (n, None)));
                    if self.stage == Stage::Syntax {
                        self.block(body, Rc::new(local), None)?;
                    } else {
                        self.check(Stage::Syntax, |this| {
                            this.block(body, Rc::new(local), None)
                        })?;
                        *checked_empty = true;
                    }
                }
            }
        }
        Ok(())
    }

    fn skipped(&self, range: Range<usize>) -> Result<(), Fault> {
        self.check_tokens(range.clone(), true)?;
        let first = self.tokens[range.start];
        let last = self.tokens[range.end - 1];
        if let Some(msg) = unknown_statement(&self.source[first.start..]) {
            return Err(Fault::new(first.start, msg));
        }
        if !tokens::name(first.word) {
            return Err(Fault::new(
                first.start,
                format!("Unexpected `{}` at statement start", first.word),
            ));
        }
        if last.word != ";"
            && !(last.word == "}" && matches!(first.word, "row" | "edges"))
        {
            return Err(Fault::new(last.end(), "Expected `;` after statement"));
        }
        Ok(())
    }

    fn each(
        &mut self,
        first: usize,
        bind: usize,
        target: &Pattern,
        body: &mut Block<'s>,
        scope: &Scope,
        items: &[Value],
    ) -> Result<(), Fault> {
        let at = self.tokens[first].start;
        if items.len() > MAX_ITEMS || self.copies + items.len() > MAX_COPIES {
            return Err(Fault::new(
                at,
                "`each` exceeds 4096 items per loop or 65536 iterations per drawing",
            ));
        }
        self.copies += items.len();
        for (n, value) in items.iter().enumerate() {
            let mut local = scope.clone();
            local
                .names
                .extend(target.names().iter().cloned().map(|n| (n, None)));
            match target {
                Pattern::Name(name) => {
                    local.values.insert(name.clone(), value.clone());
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
                    local
                        .values
                        .extend(names.iter().cloned().zip(values.iter().cloned()));
                }
            }
            self.block(body, Rc::new(local), NonZeroUsize::new(n + 1))
                .map_err(|mut e| {
                    e.msg.push_str(&format!(" in `each` item {}", n + 1));
                    e
                })?;
        }
        Ok(())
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
