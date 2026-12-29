use crate::expansion_budget::{Cost, ExpansionBudget};

mod template;
use template::{Template, token_cost};

use crate::Lexer;
use crate::token::{SourceLocation, Token};

use crate::error::{ParseError, ParseResult};
use crate::functions::FUNCTIONS;
use crate::parse_node::Mode;
use crate::stack_safety::DepthBudget;

/// Commands that act like macros but aren't defined as a macro, function, or symbol.
/// Used in `is_defined`.
pub static IMPLICIT_COMMANDS: &[&str] = &["^", "_", "\\limits", "\\nolimits"];

/// Handler type for function-based macros (e.g. \TextOrMath, \@ifstar).
/// Takes the MacroExpander mutably and returns tokens to push onto the stack.
pub type FnMacroHandler = fn(&mut MacroExpander) -> ParseResult<Vec<Token>>;

/// A macro definition: string template or function.
#[derive(Clone)]
pub enum MacroDefinition {
    /// An immutable built-in expansion.
    Text(&'static str),
    /// Function-based macro (consumes tokens directly, returns expansion)
    Function(FnMacroHandler),
}

impl std::fmt::Debug for MacroDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(s) => write!(f, "Text({:?})", s),
            Self::Function(_) => write!(f, "Function(...)"),
        }
    }
}

/// The MacroExpander (or "gullet") manages macro expansion.
///
/// It sits between the Lexer (mouth) and the Parser (stomach).
/// Tokens are read from the lexer, pushed onto an internal stack,
/// and macros are expanded until only non-expandable tokens remain.
///
/// Modeled after KaTeX's MacroExpander.ts.
pub struct MacroExpander<'a> {
    pub lexer: Lexer<'a>,
    pub mode: Mode,
    stack: Vec<Token>,

    expansion_count: usize,
    allocation_budget: ExpansionBudget,
    max_expand: usize,
    depth_budget: DepthBudget,
    expand_tokens_depth: usize,
}

mod builtins;
pub(crate) use builtins::BUILTINS;

/// Tokenize a macro expansion string into stack order (same as [`MacroDefinition::Text`] bodies).
fn lex_string_to_stack_tokens(
    text: &str,
    budget: &ExpansionBudget,
) -> ParseResult<Vec<Token>> {
    let mut lexer = Lexer::new(text);
    let mut tokens = Vec::new();
    loop {
        let span = lexer.next_span();
        if span.is_eof {
            break;
        }
        budget.charge(Some(Cost::token(span.text)), "generated text lexer")?;
        tokens.push(span.into_token());
    }
    tokens.reverse();
    Ok(tokens)
}

fn dotsc_space_after(next: &str) -> bool {
    matches!(
        next,
        ")" | "]"
            | "\\rbrack"
            | "\\}"
            | "\\rbrace"
            | "\\rangle"
            | "\\rceil"
            | "\\rfloor"
            | "\\rgroup"
            | "\\rmoustache"
            | "\\right"
            | "\\bigr"
            | "\\biggr"
            | "\\Bigr"
            | "\\Biggr"
            | "$"
            | ";"
            | "."
    )
}

fn dotso_space_after(next: &str) -> bool {
    next == "," || dotsc_space_after(next)
}

fn contextual_dots_for(next: &str) -> &'static str {
    if next == "," {
        "\\dotsc"
    } else if matches!(
        next,
        "\\not"
            | "+"
            | "="
            | "<"
            | ">"
            | "-"
            | "*"
            | ":"
            | "\\DOTSB"
            | "\\coprod"
            | "\\bigvee"
            | "\\bigwedge"
            | "\\biguplus"
            | "\\bigcap"
            | "\\bigcup"
            | "\\prod"
            | "\\sum"
            | "\\bigotimes"
            | "\\bigoplus"
            | "\\bigodot"
            | "\\bigsqcup"
            | "\\And"
            | "\\longrightarrow"
            | "\\Longrightarrow"
            | "\\longleftarrow"
            | "\\Longleftarrow"
            | "\\longleftrightarrow"
            | "\\Longleftrightarrow"
            | "\\mapsto"
            | "\\longmapsto"
            | "\\hookrightarrow"
            | "\\doteq"
            | "\\mathbin"
            | "\\mathrel"
            | "\\relbar"
            | "\\Relbar"
            | "\\xrightarrow"
            | "\\xleftarrow"
    ) || next.starts_with("\\not")
        || crate::symbols::get_symbol(next, crate::symbols::Mode::Math).is_some_and(
            |symbol| {
                matches!(
                    symbol.group,
                    crate::symbols::Group::Bin | crate::symbols::Group::Rel
                )
            },
        )
    {
        "\\dotsb"
    } else if matches!(
        next,
        "\\DOTSI"
            | "\\int"
            | "\\oint"
            | "\\iint"
            | "\\iiint"
            | "\\iiiint"
            | "\\idotsint"
    ) {
        "\\dotsi"
    } else if next == "\\DOTSX" {
        "\\dotsx"
    } else {
        "\\dotso"
    }
}

impl<'a> MacroExpander<'a> {
    pub(crate) fn new_with_budget(
        input: &'a str,
        mode: Mode,
        depth_budget: DepthBudget,
    ) -> Self {
        Self {
            lexer: Lexer::new(input),
            mode,
            stack: Vec::new(),

            expansion_count: 0,
            allocation_budget: ExpansionBudget::default(),
            max_expand: 1000,
            depth_budget,
            expand_tokens_depth: 0,
        }
    }

    /// Expand delimiters and labels in bra-ket notation.
    pub fn expand_tokens(&mut self, tokens: Vec<Token>) -> ParseResult<Vec<Token>> {
        let nested = self.expand_tokens_depth > 0;
        let _guard = if nested {
            Some(
                self.depth_budget
                    .enter()
                    .map_err(|_| ParseError::recursion_limit_exceeded())?,
            )
        } else {
            None
        };

        self.expand_tokens_depth += 1;
        let saved_stack = std::mem::take(&mut self.stack);
        self.stack = tokens;

        let result: ParseResult<Vec<Token>> = (|| {
            let mut result = Vec::new();
            loop {
                if self.stack.is_empty() {
                    break;
                }
                let expanded = self.expand_once(false)?;
                if !expanded && let Some(tok) = self.stack.pop() {
                    if tok.is_eof() {
                        break;
                    }
                    result.push(tok);
                }
            }
            result.reverse();
            Ok(result)
        })();

        self.stack = saved_stack;
        self.expand_tokens_depth -= 1;
        result
    }

    pub fn switch_mode(&mut self, new_mode: Mode) {
        self.mode = new_mode;
    }

    /// Returns the topmost token on the stack, without expanding it.
    pub fn future(&mut self) -> &Token {
        if self.stack.is_empty() {
            let tok = self.lexer.lex();
            self.stack.push(tok);
        }
        self.stack.last().unwrap()
    }

    /// Remove and return the next unexpanded token.
    pub fn pop_token(&mut self) -> Token {
        self.future();
        self.stack.pop().unwrap()
    }

    pub fn push_token(&mut self, token: Token) {
        self.stack.push(token);
    }

    /// Push multiple tokens onto the stack.
    pub fn push_tokens(&mut self, tokens: Vec<Token>) {
        self.stack.extend(tokens);
    }

    /// Consume all following space tokens, without expansion.
    pub fn consume_spaces(&mut self) {
        loop {
            let is_space = self.future().text == " ";
            if is_space {
                self.stack.pop();
            } else {
                break;
            }
        }
    }

    /// Expand the next token once, charging only newly constructed output.
    fn expand_once(&mut self, expandable_only: bool) -> ParseResult<bool> {
        let top_token = self.pop_token();
        let name = &top_token.text;
        if top_token.noexpand {
            self.push_token(top_token);
            return Ok(false);
        }
        let def = BUILTINS.get(name.as_str());
        let Some(def) = def else {
            if expandable_only && name.starts_with('\\') && !self.is_defined(name) {
                return Err(ParseError::new(
                    format!("Undefined control sequence: {}", name),
                    Some(&top_token),
                ));
            }
            self.push_token(top_token);
            return Ok(false);
        };
        // Function macros have historically bypassed active-character checks.
        if !matches!(def, MacroDefinition::Function(_)) && name.len() == 1 {
            let code = self.lexer_catcode(name.chars().next().unwrap());
            if code != 0 && code != 13 {
                self.push_token(top_token);
                return Ok(false);
            }
        }
        self.count_expansion(1)?;
        let tokens = match def {
            MacroDefinition::Function(handler) => handler(self)?,
            MacroDefinition::Text(text) => {
                let template = Template(text);
                let args = self.consume_args(template.num_args())?;
                template.expand(args, &self.allocation_budget)?
            }
        };
        self.stack.extend(tokens);
        Ok(true)
    }

    fn expand_braket(&mut self, first_only: bool) -> ParseResult<Vec<Token>> {
        let mut args = self.consume_args(4)?.into_iter();
        let left = args.next().unwrap();
        let middle = args.next().unwrap();
        let double = args.next().unwrap();
        let right = args.next().unwrap();
        let content = self.consume_arg(None)?.tokens;
        let mut iter = content.into_iter().rev().peekable();
        let mut out = Vec::new();
        let mut depth = 0i32;
        let mut replaced = false;
        while let Some(t) = iter.next() {
            if t.text == "{" {
                depth += 1;
            } else if t.text == "}" {
                depth -= 1;
            } else if depth == 0 && t.text == "|" && !(first_only && replaced) {
                let replacement = if !double.is_empty()
                    && iter.peek().is_some_and(|t| t.text == "|")
                {
                    iter.next();
                    &double
                } else {
                    &middle
                };
                self.allocation_budget
                    .charge(token_cost(replacement), "braket replacement")?;
                out.extend(replacement.iter().rev().cloned());
                replaced = true;
                continue;
            }
            out.push(t);
        }
        let mut to_expand = right;
        to_expand.extend(out.into_iter().rev());
        to_expand.extend(left);
        self.expand_tokens(to_expand)
    }

    fn lexer_catcode(&self, ch: char) -> u8 {
        self.lexer.get_catcode(ch)
    }

    fn count_expansion(&mut self, amount: usize) -> ParseResult<()> {
        self.expansion_count = self
            .expansion_count
            .checked_add(amount)
            .ok_or_else(|| ParseError::msg("Too many expansions"))?;
        self.allocation_budget.calls(self.expansion_count);
        if self.expansion_count > self.max_expand {
            Err(ParseError::msg(
                "Too many expansions: infinite loop or need to increase maxExpand setting",
            ))
        } else {
            Ok(())
        }
    }

    /// Recursively expand the next token until a non-expandable token is found.
    pub fn expand_next_token(&mut self) -> ParseResult<Token> {
        loop {
            let expanded = self.expand_once(false)?;
            if !expanded {
                let mut token = self.stack.pop().unwrap();
                if token.treat_as_relax {
                    token.text = self.allocation_budget.text("\\relax")?;
                }
                return Ok(token);
            }
        }
    }

    /// Consume a single argument from the token stream.
    pub fn consume_arg(&mut self, delims: Option<&[&str]>) -> ParseResult<ConsumedArg> {
        let is_delimited = delims.is_some_and(|d| !d.is_empty());
        if !is_delimited {
            self.consume_spaces();
        }

        let start = self.future().clone();
        let mut tokens = Vec::new();
        let mut depth: i32 = 0;
        let end_tok;

        loop {
            let tok = self.pop_token();

            if tok.text == "{" {
                depth += 1;
            } else if tok.text == "}" {
                depth -= 1;
                if depth == -1 {
                    return Err(ParseError::new("Extra }", Some(&tok)));
                }
            } else if tok.is_eof() {
                return Err(ParseError::new(
                    "Unexpected end of input in a macro argument",
                    Some(&tok),
                ));
            }

            if depth == 0 && !is_delimited {
                end_tok = tok.clone();
                tokens.push(tok);
                break;
            }

            if let Some(delims) = delims
                && is_delimited
                && depth == 0
                && let Some(last) = delims.last()
                && tok.text == *last
            {
                end_tok = tok;
                break;
            }
            tokens.push(tok);
        }

        if start.text == "{" && tokens.last().is_some_and(|t| t.text == "}") {
            tokens.pop();
            tokens.remove(0);
        }

        tokens.reverse();

        Ok(ConsumedArg {
            tokens,
            start,
            end: end_tok,
        })
    }

    /// Consume N arguments.
    fn consume_args(&mut self, num_args: usize) -> ParseResult<Vec<Vec<Token>>> {
        let mut args = Vec::new();
        for _ in 0..num_args {
            let arg = self.consume_arg(None)?;
            args.push(arg.tokens);
        }
        Ok(args)
    }

    /// Scan a function argument (optional or mandatory).
    /// Pushes an EOF token to mark the end, then pushes the argument tokens.
    pub fn scan_argument(&mut self, is_optional: bool) -> ParseResult<Option<Token>> {
        if is_optional {
            self.consume_spaces();
            if self.future().text != "[" {
                return Ok(None);
            }
            let start = self.pop_token();
            let arg = self.consume_arg(Some(&["]"]))?;
            let end = &arg.end;
            let end_loc = end.loc.clone();

            self.push_token(Token::new("EOF", end_loc.start, end_loc.end));
            self.push_tokens(arg.tokens);

            let result = Token {
                text: String::new(),
                loc: SourceLocation::range(&start.loc, &end_loc),
                noexpand: false,
                treat_as_relax: false,
            };
            Ok(Some(result))
        } else {
            let arg = self.consume_arg(None)?;
            let end_loc = arg.end.loc.clone();

            self.push_token(Token::new("EOF", end_loc.start, end_loc.end));
            self.push_tokens(arg.tokens);

            let result = Token {
                text: String::new(),
                loc: SourceLocation::range(&arg.start.loc, &end_loc),
                noexpand: false,
                treat_as_relax: false,
            };
            Ok(Some(result))
        }
    }

    /// Check if a command name is currently defined.
    pub fn is_defined(&self, name: &str) -> bool {
        BUILTINS.contains_key(name)
            || FUNCTIONS.contains_key(name)
            || is_known_symbol(name)
            || IMPLICIT_COMMANDS.contains(&name)
    }

    /// Check if a command is expandable.
    pub fn is_expandable(&self, name: &str) -> bool {
        if BUILTINS.contains_key(name) {
            return true;
        }
        if let Some(func) = FUNCTIONS.get(name) {
            return !func.primitive;
        }
        false
    }
}

pub struct ConsumedArg {
    pub tokens: Vec<Token>,
    pub start: Token,
    pub end: Token,
}

fn is_known_symbol(name: &str) -> bool {
    use crate::symbols;
    symbols::get_symbol(name, symbols::Mode::Math).is_some()
        || symbols::get_symbol(name, symbols::Mode::Text).is_some()
}
