//! Reading the keys off a statement.
//!
//! `Keys` is a cursor over the key list: `take` removes what it returns, so a
//! repeat of a key is a statement overriding a style rather than an unknown key.
//! The type itself is in `style/mod.rs` with the struct's fields; inherent methods
//! need no import, so this module depends on `style`.

use crate::ast::{Coord, Diag, Key, Value, modifier_name};
use crate::compile::style::{Keys, color_of};
use crate::font::{Cut, Face};
use crate::ir::Rgba;

impl Key {
    // Split only after style precedence has selected the complete call.
    pub(in crate::compile) fn arguments(mut self) -> (Self, Option<Value>) {
        if let Some(Value::Args(first, second)) = self.value {
            self.value = Some(*first);
            (self, Some(*second))
        } else {
            (self, None)
        }
    }

    pub(in crate::compile) fn number(&self, diags: &mut Vec<Diag>) -> Option<f32> {
        let name = modifier_name(&self.name);
        match self.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => {
                diags.push(Diag {
                    line: self.line,
                    col: self.col,
                    msg: format!("Key `{name}` requires a number"),
                });
                None
            }
        }
    }

    pub(in crate::compile) fn nonnegative(&self, diags: &mut Vec<Diag>) -> Option<f32> {
        let name = modifier_name(&self.name);
        match self.value {
            Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
            Some(Value::Num(_)) => {
                diags.push(Diag {
                    line: self.line,
                    col: self.col,
                    msg: format!("`{name}` cannot be negative"),
                });
                None
            }
            _ => {
                diags.push(Diag {
                    line: self.line,
                    col: self.col,
                    msg: format!("Key `{name}` requires a number"),
                });
                None
            }
        }
    }
}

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
    /// Read a flag such as `inline()`. Its only argument is the receiver.
    pub(in crate::compile) fn flag(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> bool {
        let Some(k) = self.take(name) else {
            return false;
        };
        if k.value.is_some() {
            let name = modifier_name(name);
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}` takes no argument after the receiver"),
            });
        }
        true
    }
    /// Local options precede inherited styles. Remove all copies so
    /// an overridden default does not remain as an unrecognized option.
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
    pub(in crate::compile) fn with_number(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<(Key, Option<f32>)> {
        let (key, extra) = self.take(name)?.arguments();
        match extra {
            None => Some((key, None)),
            Some(Value::Num(n)) => Some((key, Some(n as f32))),
            _ => {
                diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: format!(
                        "`{}` requires a numeric second argument",
                        modifier_name(name)
                    ),
                });
                None
            }
        }
    }

    /// Every key with one of these names, in the order they were written.
    ///
    /// TikZ adds labels and pins in the order given (`\node[...]` with three
    /// `pin` options draws three pins in that order), so they cannot be taken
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
                        "`{name}` requires a positive number (the text size); got `{n}`"
                    ),
                });
                None
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}` requires a number"),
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
        self.take(name)?.number(diags)
    }
    pub(in crate::compile) fn nonnegative(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<f32> {
        self.take(name)?.nonnegative(diags)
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
    /// A scalar applies to both components. Shape minima are nonnegative,
    /// while a numeric axis reads its scalar minimum separately.
    pub(in crate::compile) fn pair(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<(f32, f32)> {
        let k = self.take(name)?;
        let name = modifier_name(name);
        let pair = match k.value {
            Some(Value::Num(n)) => (n, n),
            Some(Value::Coord(Coord::Abs(a, b))) => (f64::from(a), f64::from(b)),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Key `{name}` requires a number or a pair `[width,height]`"
                    ),
                });
                return None;
            }
        };
        if name == "minimum" && (pair.0 < 0. || pair.1 < 0.) {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`minimum` cannot be negative".into(),
            });
            return None;
        }
        Some((pair.0 as f32, pair.1 as f32))
    }
    pub(in crate::compile) fn color(
        &mut self,
        name: &str,
        diags: &mut Vec<Diag>,
    ) -> Option<Option<Rgba>> {
        let k = self.take(name)?;
        color_of(&k, diags)
    }
    /// A style value can supply either part of a text or math backdrop.
    pub(in crate::compile) fn backdrop(
        &mut self,
        diags: &mut Vec<Diag>,
    ) -> (Option<Rgba>, f32) {
        let bg = self.color("bg", diags).flatten();
        if bg.is_some() {
            return (bg, self.num("inset", diags).unwrap_or(2.0));
        }
        if let Some(k) = self.take("inset") {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`inset` requires a background. Set one with `bg()` or `bg(color)`."
                        .into(),
            });
        }
        (None, 2.0)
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
                        "`{name}('none')` makes no sense: text always needs a color"
                    ),
                });
                default
            }
            None => default,
        }
    }
    /// `face` on the words inside a shape: which of the three faces sets them.
    ///
    /// TikZ says this in a style — `font=\itshape` for a box that quotes a book,
    /// `font=\ttfamily` for one that quotes a machine. A shape here has no font
    /// of its own, so the face is a key, and the words are the ones
    /// `Face::word` prints.
    pub(in crate::compile) fn face(&mut self, diags: &mut Vec<Diag>) -> Face {
        self.face_named("face", diags).unwrap_or(Face::Ui)
    }

    /// `face` when it is written, `None` when it is not — the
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
                        msg: format!("`{name}` accepts `sans`, `mono`, or `serif`"),
                    });
                    Face::Ui
                }
            }),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{name}` requires one word: `sans`, `mono`, or `serif`"
                    ),
                });
                Some(Face::Ui)
            }
        }
    }
    /// `cut` on a shape's words: which of the four faces of the family sets
    /// them. One reader for the shape's own text and for the labels hung on it,
    /// so `cut("italic")` reaches both or neither.
    pub(in crate::compile) fn cut(&mut self, diags: &mut Vec<Diag>) -> Cut {
        self.cut_named("cut", diags).unwrap_or(Cut::Plain)
    }
    /// `cut` when it is written: the lower half of a split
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
                        "`{name}` accepts `plain`, `bold`, `italic`, or `bold-italic`"
                    ),
                });
                Some(Cut::Plain)
            }
        }
    }
    /// `mode` for `tree`: which axis carries the information.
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
                            "Unknown `mode('{name}')`; only `phylogram`, `chronogram`, `cladogram` and `tidy` are supported"
                        ),
                    });
                    Mode::Phylogram
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`mode` requires `phylogram`, `chronogram`, `cladogram` or `tidy`"
                        .to_string(),
                });
                Mode::Phylogram
            }
        }
    }
}
