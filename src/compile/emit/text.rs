//! Text statements and their node frames.

use crate::ast::{Coord, Diag, Stmt};
use crate::compile::layout::content::{
    MeasuredRun, anchor_span, measure_run, turned_text,
};
use crate::compile::layout::text::Patch;
use crate::compile::resolve::coords::Xf;
use crate::compile::{Compiler, line_gap};
use crate::font::Font;
use crate::ir::{Anchor, Item, P, Rgba};
use crate::{geom, runs};

impl Compiler<'_> {
    pub(super) fn emit_text(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Text { at, text, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let (pos, tangent) = self.place(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`text`");
        self.no_zigzag(&mut keys, "`text`");
        self.no_shadow(&mut keys, "`text`");
        self.no_fading(&mut keys, "`text`");
        let (anchor, mut valign) = keys.anchor(&mut self.diags);
        if let Some(old) = keys.valign(&mut self.diags) {
            valign = old;
        }
        // `size` is a typographic length, not a geometric one: a group's
        // `scale` moves the point the text sits on, never how big it is.
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.text_face(&mut self.diags);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags);
        let along = keys.flag("along", &mut self.diags);
        let sloped = keys.flag("sloped", &mut self.diags);
        let upsidedown = keys.flag("upsidedown", &mut self.diags);
        let above = keys.num("above", &mut self.diags);
        let below = keys.num("below", &mut self.diags);
        // `bg=` is TikZ's `node[fill=white]`: the patch a label wears so
        // that it can cross a grid line instead of the line running
        // through it. `inset=` is the gap between ink and patch edge,
        // TikZ's `inner sep`; it is a length, so `scale` moves it.
        let bg = keys.color("bg", &mut self.diags).flatten();
        let inset = if bg.is_some() {
            keys.num("inset", &mut self.diags).unwrap_or(2.0)
        } else {
            2.0
        };
        // Both of these are the path speaking: an angle and a side only
        // exist on a path, and each has exactly one way to be said.
        if sloped && rotate.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`sloped` and `rotate=` cannot both be written".into(),
            });
        }
        // `upsidedown` says what a run that climbs leftwards should read
        // like; with no `sloped` there is no angle for it to keep.
        if upsidedown && !sloped {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`upsidedown` is only written with `sloped`: it says whether text along a path should be turned upright"
                    .into(),
            });
        }
        if above.is_some() && below.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`above=` and `below=` cannot both be written".into(),
            });
        }
        // An on_path lookup failure already has a diagnostic. The along
        // case checks the coordinate once when it starts laying out glyphs.
        if !along
            && !matches!(at, Coord::OnPath { .. })
            && (sloped || above.is_some() || below.is_some())
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: super::path_requirement(
                    Some(at),
                    "`sloped` / `above=` / `below=` require an `on_path('path', t)` coordinate",
                ),
            });
        }
        let style = self.resolve_words(&mut keys, "`text`");
        self.no_ends(&style, line, "`text`");
        // A string may hold more than one line (`\n`) and more than one
        // ink (`[words]{color=ink}`) — TikZ's `align=center` plus `\\`, and its
        // `\textcolor`. One line of one run is what almost every `text`
        // is, and it keeps the code path (and the bytes) it always had.
        let lines = match runs::parse(text) {
            Ok(lines) => lines,
            Err(bad) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: bad.msg,
                });
                return;
            }
        };
        if along {
            let Coord::OnPath { name, t } = at else {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: super::path_requirement(
                        Some(at),
                        "`along` requires an `on_path('path', t)` coordinate",
                    ),
                });
                return;
            };
            if tangent.is_none() {
                return; // The path lookup already diagnosed the coordinate.
            }
            if lines.len() != 1 || sloped || rotate.is_some() || bg.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg:
                        "`along` requires one line without `sloped`, `rotate=` or `bg=`"
                            .into(),
                });
                return;
            }
            let length = geom::length(&self.paths[name].geometry);
            let width = self.line_widths(&lines, face, size, font)[0];
            let (mut distance, end) = anchor_span(t * length, width, anchor);
            if distance < 0.0 || end > length || !width.is_finite() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("`along` text does not fit on path `{name}` at t={t}"),
                });
                return;
            }
            let half = face.half(font) * size;
            let offset = above.unwrap_or(0.0) - below.unwrap_or(0.0)
                + valign.shift(face, size, font, 1);
            for run in &lines[0] {
                let Some(ink) = self.ink(Some(run), color, line) else {
                    return;
                };
                for ch in run.text.chars() {
                    // PGF decorations.text walks half a box on either side of its centre.
                    let w = face.width(font, run.cut, ch.encode_utf8(&mut [0; 4]), size);
                    let middle = distance + w / 2.0;
                    distance += w;
                    if ch.is_whitespace() || size == 0.0 {
                        continue;
                    }
                    let Some(hit) =
                        geom::at(&self.paths[name].geometry, middle / length)
                    else {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("Cannot place `along` text on path `{name}`"),
                        });
                        return;
                    };
                    let (tx, ty) = hit.tangent;
                    // The writers rotate around the ink box centre, not the baseline.
                    let pos = P::new(
                        hit.p.x - ty * (offset + half),
                        hit.p.y + tx * (offset + half) - half,
                    );
                    self.push(Item::Text {
                        pos,
                        anchor: Anchor::Center,
                        text: ch.to_string(),
                        text_length: Some(w),
                        size,
                        color: ink,
                        face,
                        cut: run.cut,
                        rotate: ty.atan2(tx).to_degrees(),
                    });
                }
            }
            return;
        }
        let simple = lines.len() == 1 && lines[0].len() <= 1;
        // The point a run is placed on is its baseline; a figure that
        // is laid out in rows thinks in the middle of a line, and the
        // distance between the two is the face's own numbers.
        let mut pos = P::new(pos.x, pos.y + valign.shift(face, size, font, lines.len()));
        let mut rotate = rotate.unwrap_or(0.0);
        // A point on a path is already in world space, `group` included,
        // so the group's own turn is not added on top. A run that
        // travels leftwards is turned round first, so that the words
        // read left to right — PGF negates the direction when its `x`
        // is negative (`pgfcoretransformations.code.tex:481-487`), and
        // `upsidedown` is the switch that keeps the path's own way.
        let turn = if let Some((tx, ty)) = tangent {
            let (tx, ty) = if sloped && !upsidedown && tx < 0.0 {
                (-tx, -ty)
            } else {
                (tx, ty)
            };
            if sloped {
                rotate = ty.atan2(tx).to_degrees();
            }
            let d = above.unwrap_or(0.0) - below.unwrap_or(0.0);
            if d != 0.0 {
                pos = P::new(pos.x - ty * d, pos.y + tx * d);
            }
            0.0
        } else {
            xf.degrees()
        };
        if let Some(bg) = bg {
            let patch_turn = rotate + turn;
            if size == 0.0 && patch_turn != 0.0 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`bg=` only works on unturned text: its background box cannot follow `rotate=` / `sloped`".into(),
                });
            } else if size > 0.0 {
                let widths = self.line_widths(&lines, face, size, font);
                self.backdrop(
                    pos,
                    Patch {
                        w: widths.iter().copied().fold(0.0, f32::max),
                        up: face.ascent(font) * size
                            + (lines.len().saturating_sub(1)) as f32 * line_gap(size),
                        down: face.descent(font) * size,
                        anchor,
                        inset,
                        color: bg,
                        turn: patch_turn,
                    },
                    line,
                );
            }
        }
        if simple {
            let ink = match self.ink(lines[0].first(), color, line) {
                Some(ink) => ink,
                None => return,
            };
            if size == 0.0 {
                return;
            }
            self.push(Item::Text {
                pos,
                anchor,
                text: runs::plain(&lines[0]),
                text_length: None,
                size,
                color: ink,
                face,
                cut: lines[0].first().map(|r| r.cut).unwrap_or_default(),
                rotate: rotate + turn,
            });
            return;
        }
        // A block: every line is one row of runs, laid from the line's
        // own left edge — the anchor is the block's, not each run's.
        let widths = self.line_widths(&lines, face, size, font);
        let block_width = widths.iter().copied().fold(0.0, f32::max);
        let center = P::new(
            pos.x
                + match anchor {
                    Anchor::West => block_width / 2.0,
                    Anchor::Center => 0.0,
                    Anchor::East => -block_width / 2.0,
                },
            pos.y + face.half(font) * size
                - lines.len().saturating_sub(1) as f32 * line_gap(size) / 2.0,
        );
        for (k, line_runs) in lines.iter().enumerate() {
            let baseline = P::new(pos.x, pos.y - k as f32 * line_gap(size));
            let mut x = match anchor {
                Anchor::West => pos.x,
                Anchor::Center => pos.x - widths[k] / 2.0,
                Anchor::East => pos.x - widths[k],
            };
            for run in line_runs {
                let ink = match self.ink(Some(run), color, line) {
                    Some(ink) => ink,
                    None => continue,
                };
                // A run often opens or closes with the space that joins
                // it to the word beside it — `an [equilateral]{color=warm} on`
                // is three runs, and the space belongs to neither word.
                // It is spent in the coordinate instead: SVG drops a
                // text node's edge whitespace (whether it does depends
                // on `xml:space`, which a rasteriser may ignore), and a
                // run that *keeps* the space has to stretch its letters
                // over it to stay the measured width, which is what puts
                // the next colour inside the last letter. So the run is
                // its ink, the space is a gap, and the width the layout
                // added up is the one the two of them occupy.
                let MeasuredRun {
                    words,
                    lead,
                    width,
                    advance,
                } = measure_run(run, face, size, font);
                if !words.is_empty() && size > 0.0 {
                    // A run starts on a whole pixel. Glyph origins are
                    // rounded to the pixel grid by whoever draws the
                    // text, and a run that starts at 513.76 rounds every
                    // one of its twenty letters up: it comes out eight
                    // pixels wider than it was measured, and the next
                    // colour starts inside it. On the grid, the error
                    // stays under half a pixel, which is what makes a
                    // run's measured width mean anything.
                    self.push(Item::Text {
                        pos: turned_text(
                            P::new((x + lead).round(), baseline.y),
                            center,
                            Anchor::West,
                            width,
                            face.half(font) * size,
                            rotate + turn,
                        ),
                        anchor: Anchor::West,
                        text: words.to_string(),
                        size,
                        color: ink,
                        face,
                        cut: run.cut,
                        rotate: rotate + turn,
                        text_length: Some(width),
                    });
                }
                x += advance;
            }
        }
    }
}
