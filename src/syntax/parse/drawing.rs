//! Split drawing statements at token boundaries and retain their lexical inputs.
//! No input value is ever inserted into the source of a drawing statement.

use super::{
    diagnostic::{MAX_NESTING_DEPTH, SourceIndex, unknown_statement_at},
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
use std::{
    cell::OnceCell,
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
};

/// Plans borrow the source strings retained until block expansion is finished.
/// A repeated statement can include a list of probes for its exported names.
struct Loops<'s, 'temp> {
    sources: &'temp HashMap<usize, OnceCell<String>>,
    statements: HashMap<usize, (Vec<String>, eval::Plan<'temp>)>,
    headers: HashMap<usize, eval::Plan<'s>>,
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
    pub sources: eval::Sources,
    pub tokens: Vec<Token<'s>>,
    pub index: SourceIndex,
    pub text: String,
    pub fragments: Vec<Fragment>,
    pub inputs: Rc<Bindings>,
    pub bindings: Bindings,
    pub pending: Option<Diag>,
    copies: usize,
}

impl<'s> Drawing<'s> {
    pub fn prepare(
        source: &'s str,
        vars: &Vars,
        font: &'s Font,
    ) -> Result<Self, Vec<Diag>> {
        let index = SourceIndex::new(source);
        let tokens = tokens::lex(source).map_err(|at| {
            let (line, col) = index.position(at);
            vec![Diag {
                line,
                col,
                msg: format!(
                    "Source nesting exceeds the maximum depth of {} delimiters.",
                    tokens::MAX_DELIMITERS
                ),
            }]
        })?;
        let mut scope: Bindings = vars::font_vars_of(font)
            .iter()
            .map(|(name, v)| (name.clone(), v.into()))
            .collect();
        scope.extend(vars.iter().map(|(name, v)| (name.clone(), v.into())));
        let inputs = Rc::new(scope);
        let mut drawing = Self {
            source,
            font,
            sources: eval::Sources::default(),
            tokens,
            index,
            text: String::new(),
            fragments: Vec::new(),
            inputs: inputs.clone(),
            bindings: Bindings::new(),
            pending: None,
            copies: 0,
        };
        let sources = drawing
            .tokens
            .iter()
            .enumerate()
            .skip_while(|(_, t)| t.word != "each")
            .filter(|(_, t)| t.word == ";" && t.parent.is_some())
            .map(|(i, _)| (i, OnceCell::new()))
            .collect();
        let mut loops = Loops {
            sources: &sources,
            statements: HashMap::new(),
            headers: HashMap::new(),
        };
        // Earlier drawing expressions have yet to be parsed. Retain the
        // prefix even if evaluation of a subsequent binding failed.
        if let Err(fault) =
            drawing.block(0..drawing.tokens.len(), Some(inputs), None, 0, &mut loops)
        {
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
        loops: &mut Loops<'s, '_>,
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
                i = self.each(i, range.end, scope.as_deref(), depth, loops)?;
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
                    && !tokens::expects_operand(&self.tokens[i..end])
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
                let limit = if matches!(head, "row" | "edges") {
                    open.after
                } else {
                    end
                };
                self.check_dollars(i..limit)?;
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
            let is_expression = tokens::literal(head)
                || matches!(head, "+" | "-" | "[" | "(" | "{" | "not")
                || (!STATEMENTS.contains(&head)
                    && (binding
                        || expr::builtin_arity(head).is_some()
                        || eval::arity(head).is_some()))
                || (head == "trim"
                    && self.tokens.get(i + 1).is_some_and(|t| t.word == "("));
            self.check_dollars(i..end)?;
            if is_expression {
                if end == range.end {
                    return Err(Fault::new(
                        self.tokens[end - 1].end(),
                        "Expected `;` after expression",
                    ));
                }
                if let Some(scope) = &mut scope {
                    let updates = self.statement(
                        i..end,
                        scope,
                        copy.is_some().then_some(&mut *loops),
                    )?;
                    if !updates.is_empty() {
                        if depth == 0 {
                            self.bindings.extend(updates.clone());
                        }
                        Rc::make_mut(scope).extend(updates);
                    }
                } else {
                    let source = &self.source[first.start..self.tokens[end].end()];
                    expr::parse_with_registry(source, eval::arity)
                        .map_err(|e| Fault::expression(first.start, source, e))?;
                }
            } else if let Some(scope) = &scope {
                let last = if end < range.end {
                    self.tokens[end].end()
                } else {
                    self.tokens[end - 1].end()
                };
                self.emit(first.start..last, scope, copy);
            } else if let Some(msg) =
                unknown_statement_at(&self.source[first.start..], 0)
            {
                return Err(Fault::new(first.start, msg));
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

    fn check_dollars(&self, range: Range<usize>) -> Result<(), Fault> {
        if let Some(t) = self.tokens[range].iter().find(|t| t.word == "$") {
            return Err(Fault::new(
                t.start,
                "Use `@name` for a variable and write expressions directly without `$(...)`",
            ));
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
        loops: Option<&mut Loops<'s, '_>>,
    ) -> Result<Bindings, Fault> {
        let offset = self.tokens[range.start].start;
        if let Some((targets, plan)) =
            loops.as_ref().and_then(|p| p.statements.get(&offset))
        {
            return exports(targets, plan.run(scope, self)?, offset);
        }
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
            let names = targets.into_iter().map(str::to_owned).collect::<Vec<_>>();
            if let Some(loops) = loops {
                // Borrow the final program from storage outside the loop. Its
                // frame is rebuilt per item, never cached with the code.
                let text = loops.sources[&range.end].get_or_init(|| program);
                let tree = expr::parse_with_registry(text, eval::arity)
                    .map_err(|e| Fault::expression(offset, source, e))?;
                let plan = self.bind(tree, source, offset, scope)?;
                let updates = exports(&names, plan.run(scope, self)?, offset)?;
                loops.statements.insert(offset, (names, plan));
                return Ok(updates);
            }
            let plan = self.bind(tree, source, offset, scope)?;
            return exports(&names, plan.run(scope, self)?, offset);
        }
    }

    fn each(
        &mut self,
        first: usize,
        end: usize,
        scope: Option<&Bindings>,
        depth: usize,
        loops: &mut Loops<'s, '_>,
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
        // The last outer `as` belongs to HXS. Validate its target with the
        // public grammar without joining it to a second `as` in the input.
        let separator = self.tokens[bind].start;
        let header = format!("0 {}", &self.source[separator..open.start]);
        let Expr::Bind { target, .. } = expr::ast::parse(&header)
            .map_err(|e| Fault::expression(separator - 2, &header, e))?
        else {
            return Err(invalid());
        };
        let expr = &self.source[origin..separator];
        let body = i + 1..open.after - 1;
        let Some(scope) = scope else {
            expr::parse_with_registry(expr, eval::arity)
                .map_err(|e| Fault::expression(origin, expr, e))?;
            self.block(body, None, None, depth + 1, loops)?;
            return Ok(open.after);
        };
        let plan = match loops.headers.entry(origin) {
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

fn exports(
    targets: &[String],
    result: Option<Value>,
    offset: usize,
) -> Result<Bindings, Fault> {
    match result {
        Some(Value::List(values)) if values.len() == targets.len() => Ok(targets
            .iter()
            .cloned()
            .zip(values.iter().cloned())
            .collect()),
        None if targets.is_empty() => Ok(Bindings::new()),
        _ => Err(Fault::new(offset, "Invalid expression binding result")),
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
