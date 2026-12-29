/// Source location of a token in the original LaTeX string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    pub start: usize,
    pub end: usize,
}

impl SourceLocation {
    /// Compute a location spanning from `start_loc` to `end_loc`.
    pub fn range(start_loc: &SourceLocation, end_loc: &SourceLocation) -> Self {
        Self {
            start: start_loc.start,
            end: end_loc.end,
        }
    }
}

/// A lexed token from a LaTeX input string.
///
/// Mirrors KaTeX's Token class: the token's identity is determined by its
/// `text` field. The parser and macro expander interpret meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The text content of the token.
    /// - For control sequences: `"\\frac"`, `"\\alpha"`, `"\\ "` (control space)
    /// - For single chars: `"a"`, `"+"`, `"{"`, `"}"`, `"^"`, `"_"`
    /// - For whitespace: `" "`
    /// - For EOF: `"EOF"`
    pub text: String,
    pub loc: SourceLocation,
    /// When true, the macro expander should not expand this token.
    /// Set by `\noexpand`.
    pub noexpand: bool,
    /// When true, the token should be treated as `\relax` by the parser.
    /// Used in conjunction with `noexpand` for `\noexpand` semantics.
    pub treat_as_relax: bool,
}

impl Token {
    pub fn new(text: impl Into<String>, start: usize, end: usize) -> Self {
        Self {
            text: text.into(),
            loc: SourceLocation { start, end },
            noexpand: false,
            treat_as_relax: false,
        }
    }

    pub fn eof(pos: usize) -> Self {
        Self::new("EOF", pos, pos)
    }

    pub fn is_eof(&self) -> bool {
        self.text == "EOF"
    }

    /// Check if this token is a control sequence (starts with `\`).
    pub fn is_command(&self) -> bool {
        self.text.starts_with('\\')
    }

    /// Check if this is a whitespace token.
    pub fn is_space(&self) -> bool {
        self.text == " "
    }

    /// For a control sequence, return the name without the leading `\`.
    pub fn command_name(&self) -> Option<&str> {
        if self.is_command() {
            Some(&self.text[1..])
        } else {
            None
        }
    }

    /// Create a new token spanning from `self` to `end_token` with the given text.
    pub fn range(&self, end_token: &Token, text: impl Into<String>) -> Token {
        Token {
            text: text.into(),
            loc: SourceLocation::range(&self.loc, &end_token.loc),
            noexpand: false,
            treat_as_relax: false,
        }
    }
}
