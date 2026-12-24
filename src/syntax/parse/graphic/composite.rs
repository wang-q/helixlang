//! Lower drawing arrays in order. Each array element inherits the draw
//! site. Statements in a braced body retain their individual source lines.

use super::{
    Graphic, Key, SourceIndex, Stmt, Text, Value, coordinates, draw, kind, paths, string,
};
use crate::{
    ast::{Leg, RowPiece},
    parse::diagnostic::MAX_NESTING_DEPTH,
};

impl Graphic<'_> {
    fn children(&self, name: &str, index: &mut SourceIndex) -> Result<&[Value], String> {
        let Value::List(items) = &self.fields[name] else {
            return Err(format!("`{}` requires an array of {name}.", self.kind));
        };
        index.count_children(items.len())?;
        Ok(items.as_slice())
    }

    pub(super) fn group(
        &self,
        keys: Vec<Key>,
        block: Option<Vec<Stmt>>,
        index: &mut SourceIndex,
        at: (u32, u32),
        depth: usize,
    ) -> Result<Stmt, String> {
        if depth >= MAX_NESTING_DEPTH {
            return Err(format!(
                "Drawing nesting exceeds the maximum depth of {MAX_NESTING_DEPTH}."
            ));
        }
        let line = at.0;
        let polygon = self.kind == "paths" && self.fields.contains_key("sides");
        let body = match (&self.fields["children"], block) {
            (Value::Null, Some(body)) => body,
            (Value::Null, None) if polygon => vec![],
            (Value::Null, None) => {
                return Err(format!(
                    "`{}` requires an array or a drawing block.",
                    self.kind
                ));
            }
            (_, Some(_)) => {
                return Err("Cannot provide both an array and a drawing block.".into());
            }
            (_, None) => {
                let mut body = vec![];
                for (i, item) in self.children("children", index)?.iter().enumerate() {
                    let nested =
                        draw(item, None, index, at, depth + 1, None).map_err(|e| {
                            let (super::DrawError::Invalid(msg)
                            | super::DrawError::Svg(_, msg)) = e;
                            format!("{msg} in `{}` item {}", self.kind, i + 1)
                        })?;
                    body.extend(nested);
                }
                body
            }
        };
        if self.kind == "group" {
            Ok(Stmt::Group { body, keys, line })
        } else if !body.is_empty() || polygon {
            Ok(Stmt::Paths { body, keys, line })
        } else {
            Err("`paths` requires at least one path.".into())
        }
    }

    pub(super) fn row(
        &self,
        keys: Vec<Key>,
        index: &mut SourceIndex,
        (line, col): (u32, u32),
    ) -> Result<Stmt, String> {
        let at = coordinates::position(&self.fields["at"])?;
        let mut pieces = vec![];
        for (i, part) in self.children("pieces", index)?.iter().enumerate() {
            if let Text(s) = part {
                pieces.push(RowPiece::Text(s.to_string(), vec![]));
                continue;
            }
            if !matches!(kind(part), Some("span" | "formula" | "newline")) {
                return Err(format!(
                    "Row piece {} requires text, `span`, `formula` or `newline`.",
                    i + 1
                ));
            }
            let piece = Graphic::read(part)?;
            let opts = piece.keys(line, col)?;
            if piece.kind == "newline" {
                if !opts.is_empty() {
                    return Err("`newline` takes no options.".into());
                }
                pieces.push(RowPiece::Break);
                continue;
            }
            let body = string(&piece.fields["text"])?.to_owned();
            pieces.push(if piece.kind == "span" {
                RowPiece::Text(body, opts)
            } else {
                RowPiece::Math(body, opts)
            });
        }
        if pieces.is_empty() {
            return Err("`row` requires at least one text or math piece.".into());
        }
        Ok(Stmt::Row {
            at,
            pieces,
            keys,
            line,
        })
    }

    pub(super) fn edges(
        &self,
        shared: Vec<Key>,
        index: &mut SourceIndex,
        (line, col): (u32, u32),
    ) -> Result<Vec<Stmt>, String> {
        if self.fields.contains_key("name") {
            return Err(
                "`edges` cannot share a name. Give each arm its own name.".into()
            );
        }
        let from = coordinates::position(&self.fields["at"])?;
        let mut expanded = vec![];
        for item in self.children("arms", index)? {
            let (to, mut keys) = if kind(item) == Some("arm") {
                let arm = Graphic::read(item)?;
                (coordinates::point(&arm.fields["at"])?, arm.keys(line, col)?)
            } else {
                (coordinates::point(item)?, vec![])
            };
            let angle = paths::number(&mut keys, "angle")?;
            keys.extend(shared.iter().cloned());
            expanded.push(match angle {
                Some(angle) => Stmt::Bend {
                    from: from.clone(),
                    to,
                    out_deg: angle,
                    in_deg: 180. - angle,
                    loose_out: 1.,
                    loose_in: 1.,
                    min_dist: 0.,
                    keys,
                    line,
                },
                None => Stmt::Line {
                    pts: vec![from.clone(), to],
                    steps: vec![Leg::Line],
                    closed: false,
                    keys,
                    line,
                },
            });
        }
        if expanded.is_empty() {
            return Err("`edges` requires at least one valid arm.".into());
        }
        Ok(expanded)
    }
}
