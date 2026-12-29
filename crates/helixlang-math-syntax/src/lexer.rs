use crate::token::{SourceLocation, Token};

/// A token scanned without allocating its text. Normalized whitespace borrows
/// static text; other non-EOF spans borrow the lexer's original input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenSpan<'a> {
    pub text: &'a str,
    pub loc: SourceLocation,
    pub is_eof: bool,
}
impl<'a> TokenSpan<'a> {
    fn new(text: &'a str, start: usize, end: usize) -> Self {
        Self {
            text,
            loc: SourceLocation { start, end },
            is_eof: false,
        }
    }
    fn eof(pos: usize) -> Self {
        Self {
            text: "EOF",
            loc: SourceLocation {
                start: pos,
                end: pos,
            },
            is_eof: true,
        }
    }
    /// Allocate an owned token after the caller has checked its resource limits.
    pub fn into_token(self) -> Token {
        Token::new(self.text, self.loc.start, self.loc.end)
    }
}

/// Lexer for LaTeX math input.
///
/// Follows KaTeX's lexing strategy:
/// - Control words: `\` followed by one or more ASCII letters or `@`
/// - Control symbols: `\` followed by a single non-letter character
/// - Control space: `\` followed by whitespace
/// - Verb: `\verb*<delim>...<delim>` or `\verb<delim>...<delim>`
/// - Comments: `%` through end of line (skipped)
/// - Whitespace: collapsed to a single space token
/// - Regular characters: character + any trailing combining diacritical marks
pub struct Lexer<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn current_char(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    fn advance_char(&mut self) -> Option<char> {
        let ch = self.input[self.pos..].chars().next()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn catcode(&self, ch: char) -> u8 {
        self.get_catcode(ch)
    }

    /// Get the catcode for a character (public for MacroExpander).
    pub fn get_catcode(&self, ch: char) -> u8 {
        match ch {
            '%' => 14,
            '~' => 13,
            _ => 0,
        }
    }

    fn is_whitespace(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\r' | b'\n')
    }

    /// KaTeX includes `@` in control word characters (`\\[a-zA-Z@]+`).
    fn is_control_word_char(b: u8) -> bool {
        b.is_ascii_alphabetic() || b == b'@'
    }

    fn is_combining_diacritical(ch: char) -> bool {
        ('\u{0300}'..='\u{036F}').contains(&ch)
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.bytes.len() && Self::is_whitespace(self.bytes[self.pos]) {
            self.pos += 1;
        }
    }

    /// Lex `\verb*<d>...<d>` or `\verb<d>...<d>` after `\verb` has been consumed.
    fn lex_verb(&mut self, start: usize, _: bool) -> TokenSpan<'a> {
        if self.at_end() {
            return TokenSpan::new("\\verb", start, self.pos);
        }
        // Check for \verb* variant
        let starred = self.peek_byte() == Some(b'*');
        if starred {
            self.pos += 1;
        }
        if self.at_end() {
            let text = &self.input[start..self.pos];
            return TokenSpan::new(text, start, self.pos);
        }
        // The next character is the delimiter
        let delim = self.advance_char().unwrap();
        // Scan until matching delimiter or end of input
        while let Some(ch) = self.advance_char() {
            if ch == delim {
                let text = &self.input[start..self.pos];
                return TokenSpan::new(text, start, self.pos);
            }
        }
        // Unterminated \verb — return what we have
        let text = &self.input[start..self.pos];
        TokenSpan::new(text, start, self.pos)
    }

    /// Lex a single token from the current position.
    pub fn next_span(&mut self) -> TokenSpan<'a> {
        loop {
            // Skip whitespace, returning a space token if any was found
            if self.at_end() {
                return TokenSpan::eof(self.pos);
            }

            let start = self.pos;
            let ch = match self.current_char() {
                Some(c) => c,
                None => return TokenSpan::eof(self.pos),
            };

            // Whitespace → single space token
            if let Some(b) = self.peek_byte()
                && Self::is_whitespace(b)
            {
                self.skip_whitespace();
                return TokenSpan::new(" ", start, self.pos);
            }

            // Comment character (catcode 14, default `%`)
            if self.catcode(ch) == 14 {
                self.advance_char();
                // Skip to end of line
                while !self.at_end() {
                    if self.peek_byte() == Some(b'\n') {
                        self.pos += 1;
                        break;
                    }
                    self.pos += 1;
                }
                continue;
            }

            // Backslash → control sequence
            if ch == '\\' {
                self.pos += 1; // consume the backslash
                if self.at_end() {
                    return TokenSpan::new("\\", start, self.pos);
                }

                let next_byte = self.bytes[self.pos];

                if Self::is_whitespace(next_byte) {
                    // Control space: \<whitespace> → "\\ " token, then skip trailing whitespace
                    self.pos += 1;
                    self.skip_whitespace();
                    return TokenSpan::new("\\ ", start, self.pos);
                }

                if Self::is_control_word_char(next_byte) {
                    // Control word: \<letters or @>
                    while self.pos < self.bytes.len()
                        && Self::is_control_word_char(self.bytes[self.pos])
                    {
                        self.pos += 1;
                    }
                    let text = &self.input[start..self.pos];

                    // Handle \verb and \verb* — verbatim content delimited by next char
                    if text == "\\verb" {
                        return self.lex_verb(start, false);
                    }

                    let end = self.pos;
                    // Skip trailing whitespace after control word (KaTeX behavior)
                    self.skip_whitespace();
                    return TokenSpan::new(text, start, end);
                }

                // Control symbol: \<single non-letter char>
                let sym_char = self.current_char().unwrap();
                self.pos += sym_char.len_utf8();
                let text = &self.input[start..self.pos];
                return TokenSpan::new(text, start, self.pos);
            }

            // Active character (catcode 13, default `~`) → rendered as a space
            if self.catcode(ch) == 13 {
                self.advance_char();
                return TokenSpan::new(&self.input[start..self.pos], start, self.pos);
            }

            // Regular character (including {, }, ^, _, &, etc.)
            // Consume trailing combining diacritical marks (U+0300–U+036F) to form
            // a single token, matching KaTeX's regex behavior.
            self.advance_char();
            while let Some(next) = self.current_char() {
                if Self::is_combining_diacritical(next) {
                    self.advance_char();
                } else {
                    break;
                }
            }
            return TokenSpan::new(&self.input[start..self.pos], start, self.pos);
        }
    }

    /// Lex a single owned token, preserving the original lexer API.
    pub fn lex(&mut self) -> Token {
        self.next_span().into_token()
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let tok = self.lex();
        if tok.is_eof() { None } else { Some(tok) }
    }
}
