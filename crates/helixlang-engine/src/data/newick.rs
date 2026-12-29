//! Newick, and nothing else.
//!
//! The format every tree tool writes and reads: `((A:0.1,B:0.2)90:0.3,C);`.
//! This module only turns that string into a tree. It has no opinion about
//! where the branches go — [`crate::tree`] does the layout.
//!
//! Grammar, in full:
//!
//! ```text
//! tree    := subtree ';'?
//! subtree := '(' subtree (',' subtree)* ')' label? (':' length)?
//!          | label (':' length)?
//! label   := bare | '\'' (any except '\'' | '\'\'')* '\''
//! bare    := any run of characters outside `(),:;[]` and whitespace
//! ```
//!
//! Square-bracket comments may appear between tokens: `[&R]` at the front,
//! `[&support=98]` after a node. They may nest and are skipped, not recorded.
//! Brackets inside quoted labels are literal characters.

/// One node: a leaf when `children` is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Taxon name, or an internal label (usually a support value).
    pub name: String,
    /// Branch length below this node. [`DEFAULT_LENGTH`] when the source gives
    /// none, so a tree written without lengths still has somewhere to go.
    pub length: f32,
    /// Children, in the order written.
    pub children: Vec<Node>,
}

/// Length assumed for a branch the source does not give one for.
///
/// A tree without lengths is a cladogram; giving every branch 1 makes a
/// phylogram of it draw as a cladogram, which is what the author meant.
pub const DEFAULT_LENGTH: f32 = 1.0;

impl Node {
    /// A leaf with no length.
    pub fn leaf(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            length: DEFAULT_LENGTH,
            children: Vec::new(),
        }
    }

    /// True when this node has no children.
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    /// How many leaves hang off this node.
    pub fn leaf_count(&self) -> usize {
        let mut count = 0;
        self.walk(&mut |n| count += usize::from(n.is_leaf()));
        count
    }

    /// Visits every node, parents before children.
    pub fn walk(&self, f: &mut impl FnMut(&Node)) {
        let mut stack = vec![self];
        while let Some(node) = stack.pop() {
            f(node);
            stack.extend(node.children.iter().rev());
        }
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        // Detach descendants before their parents are dropped.
        let mut stack = std::mem::take(&mut self.children);
        while let Some(mut node) = stack.pop() {
            stack.append(&mut node.children);
        }
    }
}

/// Parses a Newick string.
///
/// The error names the character offset it gave up at, because a tree on one
/// line has no useful line number: `(` at column 47 is what a reader needs.
pub fn parse(src: &str) -> Result<Node, String> {
    parse_lengths(src, false)
}

pub(crate) fn parse_lengths(src: &str, timed: bool) -> Result<Node, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut p = Parser {
        chars: &chars,
        at: 0,
    };
    p.skip_noise()?;
    if p.peek().is_none() {
        return Err("This is an empty tree".to_string());
    }
    let root = p.subtree(timed)?;
    p.skip_noise()?;
    if p.peek() == Some(';') {
        p.at += 1;
        p.skip_noise()?;
    }
    if let Some(c) = p.peek() {
        return Err(p.here(format!("Unexpected `{c}` after the closing `;`")));
    }
    Ok(root)
}

struct Parser<'a> {
    chars: &'a [char],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn here(&self, msg: impl Into<String>) -> String {
        format!("Character {}: {}", self.at + 1, msg.into())
    }

    /// Skips whitespace and `[…]` comments, which may nest.
    fn skip_noise(&mut self) -> Result<(), String> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => self.at += 1,
                Some('[') => {
                    let open = self.at;
                    let mut depth = 0usize;
                    while let Some(c) = self.peek() {
                        self.at += 1;
                        match c {
                            '[' => depth += 1,
                            ']' => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    if depth != 0 {
                        self.at = open;
                        return Err(self.here("`[` has no closing `]`"));
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn subtree(&mut self, timed: bool) -> Result<Node, String> {
        let mut parents: Vec<Vec<Node>> = Vec::new();
        let mut children = Vec::new();
        loop {
            self.skip_noise()?;
            if children.is_empty() {
                match self.peek() {
                    Some('(') => {
                        self.at += 1;
                        parents.push(Vec::new());
                        continue;
                    }
                    Some(')') if !parents.is_empty() => {
                        return Err(self.here("`()` contains no subtrees"));
                    }
                    _ => {}
                }
            }
            let node = self.finish_node(children, timed && !parents.is_empty())?;
            let Some(parent) = parents.last_mut() else {
                return Ok(node);
            };
            parent.push(node);
            self.skip_noise()?;
            children = match self.peek() {
                Some(',') => Vec::new(),
                Some(')') => parents.pop().unwrap(),
                Some(c) => {
                    return Err(self.here(format!(
                        "Subtrees must be separated by `,`; found `{c}`"
                    )));
                }
                None => return Err(self.here("`(` has no closing `)`")),
            };
            self.at += 1;
        }
    }

    fn finish_node(
        &mut self,
        children: Vec<Node>,
        require_length: bool,
    ) -> Result<Node, String> {
        let name = self.label()?;
        if children.is_empty() && name.is_empty() {
            return Err(self.here("Expected a leaf name or `(`"));
        }
        self.skip_noise()?;
        let mut length = DEFAULT_LENGTH;
        if self.peek() == Some(':') {
            self.at += 1;
            length = self.number()?;
        } else if require_length {
            return Err(
                self.here("Every non-root branch in a chronogram needs a duration")
            );
        }
        Ok(Node {
            name,
            length,
            children,
        })
    }

    /// A name: quoted, or a bare run up to the next delimiter.
    fn label(&mut self) -> Result<String, String> {
        self.skip_noise()?;
        let mut out = String::new();
        if self.peek() == Some('\'') {
            let open = self.at;
            self.at += 1;
            loop {
                match self.peek() {
                    // A doubled quote is one literal quote, per the format.
                    Some('\'') => {
                        self.at += 1;
                        if self.peek() == Some('\'') {
                            out.push('\'');
                            self.at += 1;
                        } else {
                            return Ok(out);
                        }
                    }
                    Some(c) => {
                        out.push(c);
                        self.at += 1;
                    }
                    None => {
                        self.at = open;
                        return Err(self.here("`'` has no closing `'`"));
                    }
                }
            }
        }
        while let Some(c) = self.peek() {
            if matches!(c, '(' | ')' | ',' | ':' | ';' | '[' | ']') || c.is_whitespace()
            {
                break;
            }
            out.push(c);
            self.at += 1;
        }
        Ok(out)
    }

    fn number(&mut self) -> Result<f32, String> {
        self.skip_noise()?;
        let start = self.at;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
                self.at += 1;
            } else {
                break;
            }
        }
        if start == self.at {
            return Err(self.here("Expected a branch length after `:`"));
        }
        let text: String = self.chars[start..self.at].iter().collect();
        let n: f32 = text
            .parse()
            .map_err(|_| self.here(format!("`{text}` is not a number")))?;
        if !n.is_finite() {
            return Err(self.here(format!("`{text}` is too large")));
        }
        // Inspect the mantissa so underflow cannot disguise a nonzero length
        // as zero, including when the exponent is too small even for f64.
        let nonzero = text
            .split(['e', 'E'])
            .next()
            .is_some_and(|mantissa| mantissa.bytes().any(|b| matches!(b, b'1'..=b'9')));
        if n < 0.0 || (text.starts_with('-') && nonzero) {
            return Err(self.here("Branch length cannot be negative"));
        }
        if n == 0.0 && nonzero {
            return Err(self.here(format!(
                "Branch length `{text}` is too small to represent as a nonzero number"
            )));
        }
        Ok(n)
    }
}
