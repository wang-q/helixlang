//! Reading the keys off a statement.
//!
//! `Keys` is a cursor over the key list: `take` removes what it returns, so a
//! repeat of a key is a statement overriding a style rather than an unknown key.
//! The type itself is in `style/mod.rs` with the struct's fields; inherent methods
//! need no import, so this module depends on `style`.

use crate::ast::{Coord, Diag, Key, Value};
use crate::compile::style::{Keys, color_of};
use crate::font::{Cut, Face};
use crate::ir::Rgba;

impl Keys {
    pub(in crate::compile) fn new(items: Vec<Key>) -> Self {
        let wrote_ink = items.iter().any(|k| {
            matches!(
                k.name.as_str(),
                "stroke" | "fill" | "pattern" | "style" | "text" | "math"
            )
        });
        Self { items, wrote_ink }
    }
    /// Removes every entry with this name and returns the first, so a key can be
    /// repeated by a style without the copy showing up as "unknown key". First
    /// wins, which is what makes statement keys override a referenced style.
    /// A bare flag, e.g. `inline` in `math … inline;`.
    ///
    /// A flag written with a value (`inline=true`) is worth naming: every other
    /// key here takes `name=value`, so the habit is easy to fall into.
    pub(in crate::compile) fn flag(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> bool {
        let Some(k) = self.take(name) else {
            return false;
        };
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}` is a bare flag and takes no value"),
            });
        }
        true
    }
    pub(in crate::compile) fn take(&mut self, name: &str) -> Option<Key> {
        let mut found = None;
        self.items.retain(|k| {
            if k.name != name {
                return true;
            }
            if found.is_none() {
                found = Some(k.clone());
            }
            false
        });
        found
    }
    /// Every key with one of these names, in the order they were written.
    ///
    /// `label`, `labelmath`, `pin` and `pinmath` say four things about one
    /// statement and TikZ adds them in the order given (`\node[...]` with three
    /// `pin=` options draws three pins in that order), so they cannot be taken
    /// one name at a time: taking all `label`s first and all `pin`s after would
    /// reorder the picture.
    pub(in crate::compile) fn marks(&mut self, names: &[&str]) -> Vec<Key> {
        let mut found = Vec::new();
        self.items.retain(|k| {
            if names.contains(&k.name.as_str()) {
                found.push(k.clone());
                false
            } else {
                true
            }
        });
        found
    }
    /// A font size. Zero or less is not a smaller face: the line's width is a
    /// multiple of it, so there is nothing to measure.
    pub(in crate::compile) fn size(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) if n.is_finite() && (n as f32) > 0.0 => Some(n as f32),
            Some(Value::Num(n)) => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{name}=` requires a positive number (the text size); got `{n}`"
                    ),
                });
                None
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}=` requires a number"),
                });
                None
            }
        }
    }
    pub(in crate::compile) fn num(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("Key `{name}` requires a number"),
                });
                None
            }
        }
    }
    pub(in crate::compile) fn nonnegative(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
            Some(Value::Num(_)) => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}=` cannot be negative"),
                });
                None
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("Key `{name}` requires a number"),
                });
                None
            }
        }
    }
    pub(in crate::compile) fn coord(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<Coord> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Coord(c)) => Some(c),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("Key `{name}` requires a coordinate"),
                });
                None
            }
        }
    }
    /// `size=`: a width and a height, or one number for both.
    pub(in crate::compile) fn pair(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<(f32, f32)> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some((n as f32, n as f32)),
            Some(Value::Pair(a, b)) => Some((a, b)),
            Some(Value::Coord(Coord::Abs(a, b))) => Some((a, b)),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Key `{name}` requires a number or a pair `(width, height)`"
                    ),
                });
                None
            }
        }
    }
    pub(in crate::compile) fn color(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<Option<Rgba>> {
        let k = self.take(name)?;
        color_of(&k, diags)
    }
    pub(in crate::compile) fn ink_color(
        &mut self,
        name: &str,
        default: Rgba,
        diags: &mut Vec<Diag>,
    ) -> Rgba {
        let Some(k) = self.take(name) else {
            return default;
        };
        match color_of(&k, diags) {
            Some(Some(color)) => color,
            Some(None) => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{name}=none` makes no sense: text always needs a color"
                    ),
                });
                default
            }
            None => default,
        }
    }
    /// `face=` on the words inside a shape: which of the three faces sets them.
    ///
    /// TikZ says this in a style — `font=\itshape` for a box that quotes a book,
    /// `font=\ttfamily` for one that quotes a machine. A shape here has no font
    /// of its own, so the face is a key, and the words are the ones
    /// `Face::word` prints.
    pub(in crate::compile) fn face(&mut self, diags: &mut Vec<Diag>) -> Face {
        self.face_named("face", diags).unwrap_or(Face::Ui)
    }

    /// The old bare `mono` flag belongs to `text`; other readers accept only
    /// the explicit `face=` key.
    pub(in crate::compile) fn text_face(&mut self, diags: &mut Vec<Diag>) -> Face {
        match self.face_named("face", diags) {
            Some(face) => face,
            // `mono` remains the older spelling on a standalone text line.
            None if self.flag("mono", diags) => Face::Mono,
            None => Face::Ui,
        }
    }
    /// `face=` (or `lowerface=`) when it is written, `None` when it is not — the
    /// lower half of a split node keeps the upper half's face unless it says.
    pub(in crate::compile) fn face_named(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<Face> {
        let k = self.take(name)?;
        match &k.value {
            Some(Value::Ident(word)) => Some(match Face::from_word(word) {
                Some(face) => face,
                None => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`{name}=` accepts `sans`, `mono`, or `serif`"),
                    });
                    Face::Ui
                }
            }),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{name}=` requires one word: `sans`, `mono`, or `serif`"
                    ),
                });
                Some(Face::Ui)
            }
        }
    }
    /// `cut=` on a shape's words: which of the four faces of the family sets
    /// them. One reader for the shape's own text and for the labels hung on it,
    /// so `cut=italic` reaches both or neither.
    pub(in crate::compile) fn cut(&mut self, diags: &mut Vec<Diag>) -> Cut {
        self.cut_named("cut", diags).unwrap_or(Cut::Plain)
    }
    /// `cut=` (or `lowercut=`) when it is written: the lower half of a split
    /// node keeps the upper half's cut unless it says otherwise.
    pub(in crate::compile) fn cut_named(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<Cut> {
        let k = self.take(name)?;
        let word = match &k.value {
            Some(Value::Ident(word)) => Cut::from_word(word),
            _ => None,
        };
        match word {
            Some(cut) => Some(cut),
            None => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{name}=` accepts `plain`, `bold`, `italic`, or `bold-italic`"
                    ),
                });
                Some(Cut::Plain)
            }
        }
    }
    /// `mode=` for `tree`: which axis carries the information.
    pub(in crate::compile) fn mode(
        &mut self,
        diags: &mut Vec<Diag>,
    ) -> crate::tree::Mode {
        use crate::tree::Mode;
        let Some(k) = self.take("mode") else {
            return Mode::Phylogram;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "phylogram" => Mode::Phylogram,
                "cladogram" => Mode::Cladogram,
                "tidy" => Mode::Tidy,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Unknown `mode={name}`; only `phylogram`, `chronogram`, `cladogram` and `tidy` are supported"
                        ),
                    });
                    Mode::Phylogram
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`mode=` requires `phylogram`, `chronogram`, `cladogram` or `tidy`"
                        .to_string(),
                });
                Mode::Phylogram
            }
        }
    }
}
