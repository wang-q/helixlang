//! Borrowed macro templates: count copies before creating output tokens.
use crate::ParseResult;
use crate::expansion_budget::{Cost, ExpansionBudget};

use crate::{Lexer, Token};

#[derive(Clone, Copy)]
pub(super) struct Template<'a>(pub &'a str);
struct Iter<'a>(Lexer<'a>);
impl<'a> Iterator for Iter<'a> {
    type Item = crate::lexer::TokenSpan<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let t = self.0.next_span();
        (!t.is_eof).then_some(t)
    }
}
enum Item<'a> {
    Literal(crate::lexer::TokenSpan<'a>),
    Arg(usize),
}
struct Items<'a> {
    iter: std::iter::Peekable<Iter<'a>>,
    num_args: usize,
}
impl<'a> Iterator for Items<'a> {
    type Item = Item<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let t = self.iter.next()?;
        if self.num_args > 0
            && t.text == "#"
            && let Some(next) = self.iter.peek()
        {
            if next.text == "#" {
                return self.iter.next().map(Item::Literal);
            } else if let Ok(n) = next.text.parse::<usize>()
                && n > 0
                && n <= self.num_args
            {
                self.iter.next();
                return Some(Item::Arg(n - 1));
            }
        }
        Some(Item::Literal(t))
    }
}
impl<'a> Template<'a> {
    fn iter(self) -> Iter<'a> {
        Iter(Lexer::new(self.0))
    }
    fn items(self, num_args: usize) -> Items<'a> {
        Items {
            iter: self.iter().peekable(),
            num_args,
        }
    }

    // Fixed templates use only #1 and #2. The nuclide template needs both.
    pub(super) fn num_args(self) -> usize {
        if self.0.contains("#2") {
            2
        } else {
            usize::from(self.0.contains("#1"))
        }
    }

    pub(super) fn expand(
        self,
        mut args: Vec<Vec<Token>>,
        budget: &ExpansionBudget,
    ) -> ParseResult<Vec<Token>> {
        let mut remaining = vec![0usize; args.len()];
        let mut cost = Some(Cost::default());
        for item in self.items(args.len()) {
            match item {
                Item::Literal(t) => {
                    cost = cost.and_then(|c| c.checked_add(Cost::token(t.text)))
                }
                Item::Arg(n) => {
                    remaining[n] = match remaining[n].checked_add(1) {
                        Some(n) => n,
                        None => {
                            budget.charge(None, "parameter references")?;
                            unreachable!()
                        }
                    };
                }
            }
        }
        for (n, arg) in args.iter().enumerate() {
            let copies = remaining[n].saturating_sub(1);
            let arg_cost = token_cost(arg).and_then(|c| c.checked_mul(copies));
            cost = cost.and_then(|c| arg_cost.and_then(|a| c.checked_add(a)));
        }
        budget.charge(cost, "macro replacement")?;
        let mut out = Vec::new();
        for item in self.items(args.len()) {
            match item {
                Item::Literal(t) => {
                    // These multiword tokens cannot be produced by the input lexer.
                    // Only fixed templates (e.g. \notin and \vdots) need these primitives.
                    let mut token = t.into_token();
                    let primitive = match token.text.as_str() {
                        r"\kern" | r"\mkern" | r"\hskip" | r"\mskip" => {
                            Some("fixed gap")
                        }
                        r"\mathllap" => Some("left overlap"),
                        r"\mathrlap" => Some("right overlap"),
                        r"\smash" => Some("suppress dimensions"),
                        r"\rule" => Some("vertical strut"),
                        _ => None,
                    };
                    if let Some(name) = primitive {
                        token.text = name.into()
                    }
                    out.push(token);
                }
                Item::Arg(n) => {
                    remaining[n] -= 1;
                    if remaining[n] == 0 {
                        out.extend(std::mem::take(&mut args[n]).into_iter().rev());
                    } else {
                        out.extend(args[n].iter().rev().cloned());
                    }
                }
            }
        }
        out.reverse();
        Ok(out)
    }
}
pub(super) fn token_cost(tokens: &[Token]) -> Option<Cost> {
    tokens
        .iter()
        .try_fold(Cost::default(), |c, t| c.checked_add(Cost::token(&t.text)))
}
