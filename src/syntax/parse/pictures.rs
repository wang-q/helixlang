//! Preserve the definition and call site of each copy of a picture.

use super::{SourceIndex, SourceLine, diagnostic::check_drawing_depth};
use crate::ast::{Key, RowPiece, Stmt, Value};

// An instance adds a group around an already lowered body. Count its
// nested scopes at the call site, including any previously expanded pictures.
fn check_instance(body: &[Stmt], depth: usize) -> Result<(), String> {
    check_drawing_depth(depth)?;
    for stmt in body {
        if let Stmt::Group { body, .. } | Stmt::Paths { body, .. } = stmt {
            check_instance(body, depth + 1)?;
        }
    }
    Ok(())
}

impl SourceIndex {
    pub(super) fn instance(
        &mut self,
        name: &str,
        call: u32,
        depth: usize,
    ) -> Result<Vec<Stmt>, String> {
        let (body, registered) = match self.pics.get(name) {
            Some(body) => (body, false),
            None => (
                self.registered
                    .get(name)
                    .ok_or_else(|| format!("Unknown pic `{name}`"))?,
                true,
            ),
        };
        check_instance(body, depth)?;
        let mut body = body.clone();
        // The public AST always reports the original definition lines. The
        // compiler needs a separate line per instance even during name lookup,
        // which runs before entering the group that represents the call.
        if self.virtual_lines {
            statements(&mut body, &mut |line| {
                let mut source = if registered {
                    // Registered bodies already use lines local to the library.
                    SourceLine {
                        line: *line,
                        col: 1,
                        copy: None,
                        call: None,
                        registered: true,
                    }
                } else {
                    self.origins[*line as usize - 1]
                };
                source.call = Some(call);
                self.origins.push(source);
                *line = self.origins.len() as u32;
            });
        }
        Ok(body)
    }
}

fn statements(body: &mut [Stmt], visit: &mut impl FnMut(&mut u32)) {
    use Stmt::*;
    for stmt in body {
        match stmt {
            Group { body, .. } | Paths { body, .. } => statements(body, visit),
            Row { pieces, .. } => {
                for piece in pieces {
                    if let RowPiece::Text(_, options) | RowPiece::Math(_, options) =
                        piece
                    {
                        visit_keys(options, visit);
                    }
                }
            }
            _ => {}
        }
        match stmt {
            Line { line, keys, .. }
            | Curve { line, keys, .. }
            | Spline { line, keys, .. }
            | Bend { line, keys, .. }
            | Parabola { line, keys, .. }
            | Row { line, keys, .. }
            | Brace { line, keys, .. }
            | Arc { line, keys, .. }
            | Wedge { line, keys, .. }
            | Rect { line, keys, .. }
            | Ellipse { line, keys, .. }
            | Chart { line, keys, .. }
            | Grid { line, keys, .. }
            | Circle { line, keys, .. }
            | Text { line, keys, .. }
            | Math { line, keys, .. }
            | Point { line, keys, .. }
            | Tree { line, keys, .. }
            | Group { line, keys, .. }
            | Style { line, keys, .. }
            | SvgPath { line, keys, .. }
            | Boolean { line, keys, .. }
            | Paths { line, keys, .. } => {
                visit(line);
                visit_keys(keys, visit);
            }
            Meet { line, .. }
            | Layer { line, .. }
            | Spacing { line, .. }
            | Bbox { line, .. }
            | Trim { line, .. }
            | Clip { line, .. } => visit(line),
        }
    }
}

fn visit_keys(options: &mut [Key], visit: &mut impl FnMut(&mut u32)) {
    for key in options {
        visit(&mut key.line);
        if let Some(v) = &mut key.value {
            value(v, visit);
        }
    }
}

fn value(v: &mut Value, visit: &mut impl FnMut(&mut u32)) {
    match v {
        Value::Range(a, b) | Value::Beside(a, b) => {
            value(a, visit);
            value(b, visit);
        }
        Value::Keys(options) => visit_keys(options, visit),
        _ => {}
    }
}
