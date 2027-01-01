//! Assemble text runs and atomic boxes into paragraphs at the measured width.
use super::{Align, Block, Part, Typeface, Typesetter};
use helixdraw_ir::{
    P,
    layout::{COLUMN_EPSILON, LineWidth, MeasuredRun, break_at},
};

/// A break between two characters need not contain a stretchable space.
struct Piece {
    break_before: bool,
    space: Option<Typeface>,
    x: f32,
    body: Body,
}

impl Piece {
    /// Record natural origins before distributing any extra space.
    fn measure(pieces: &mut [Self], measured: &mut LineWidth<'_>) -> usize {
        let mut spaces = 0;
        for piece in pieces {
            if let Some(style) = piece.space {
                measured.text(style.face, style.cut, " ");
                spaces += 1;
            }
            piece.x = measured.width();
            match &piece.body {
                Body::Text(style, text) => measured.text(style.face, style.cut, text),
                Body::Box(block) => measured.advance(block.width),
            }
        }
        spaces
    }
}

enum Body {
    Text(Typeface, String),
    Box(Block),
}

impl Body {
    fn text(&self) -> &str {
        match self {
            Self::Text(_, text) => text,
            Self::Box(_) => "",
        }
    }
}

#[derive(Default)]
struct Flow {
    single_line: bool,
    lines: Vec<(Vec<Piece>, f32)>,
    width: Option<f32>,
    line: Vec<Piece>,
    space: Option<Typeface>,
}

impl Flow {
    fn push(&mut self, body: Body) {
        let break_before = self.width.is_some()
            && self.line.last().is_some_and(|last| {
                let left = last.body.text().chars().next_back();
                let right = body.text().chars().next();
                // Nonbreaking spaces inside a piece are stored as ordinary spaces.
                left != Some(' ')
                    && right != Some(' ')
                    && break_at(left, right, self.space.is_some())
            });
        self.line.push(Piece {
            break_before,
            space: self.space.take(),
            x: 0.,
            body,
        });
    }

    fn end_line(&mut self, gap: f32) {
        self.space = None;
        if !self.line.is_empty() {
            self.lines.push((std::mem::take(&mut self.line), gap));
        }
    }
}

impl Typesetter<'_> {
    fn word(
        &mut self,
        word: &str,
        face: Typeface,
        flow: &mut Flow,
    ) -> Result<(), String> {
        if flow.width.is_none() {
            self.charge(1)?;
            flow.push(Body::Text(face, word.replace('\u{a0}', " ")));
            return Ok(());
        }
        let mut start = 0;
        for end in word
            .char_indices()
            .skip(1)
            .map(|(i, _)| i)
            .chain([word.len()])
        {
            if end < word.len() {
                let left = word[..end].chars().next_back();
                let right = word[end..].chars().next();
                if left == Some('\u{a0}')
                    || right == Some('\u{a0}')
                    || !break_at(left, right, false)
                {
                    continue;
                }
            }
            self.charge(1)?;
            let text = word[start..end].replace('\u{a0}', " ");
            flow.push(Body::Text(face, text));
            start = end;
        }
        Ok(())
    }

    fn inline(
        &mut self,
        parts: &[Part<'_>],
        face: Typeface,
        flow: &mut Flow,
    ) -> Result<(), String> {
        if self.depth > 32 {
            return Err("LaTeX fragment nesting limit exceeded".into());
        }
        self.visit(parts.len())?;
        self.depth += 1;
        for part in parts {
            match part {
                Part::Break(_) | Part::Paragraph | Part::List { .. }
                    if flow.single_line =>
                {
                    return Err(
                        "LaTeX: line breaks are not allowed in a text box".into()
                    );
                }
                Part::Text(s) => {
                    for (i, word) in s.split(' ').enumerate() {
                        if i > 0 {
                            flow.space = Some(face);
                        }
                        if !word.is_empty() {
                            self.word(word, face, flow)?;
                        }
                    }
                }
                Part::Styled(change, body) => {
                    self.inline(body, face.changed(*change, self.face), flow)?
                }
                Part::Math {
                    source,
                    style,
                    body,
                } => {
                    flow.push(Body::Box(self.formula(source, body, *style)?));
                }
                Part::Mbox(body) => {
                    let mut inner = Flow {
                        single_line: true,
                        ..Flow::default()
                    };
                    self.inline(body, face, &mut inner)?;
                    let block = self.unwrapped(inner.line, inner.space);
                    flow.push(Body::Box(block));
                }
                Part::List { numbered, items } => {
                    flow.end_line(0.);
                    let list = self.list(items, *numbered, face, flow.width)?;
                    flow.push(Body::Box(list));
                    flow.end_line(0.);
                }
                Part::Tabular {
                    columns,
                    rows,
                    rules,
                    baseline,
                } => {
                    let table = self.table(columns, rows, rules, *baseline, face)?;
                    flow.push(Body::Box(table));
                }
                Part::Parbox {
                    width,
                    baseline,
                    body,
                } => {
                    if *width <= 0. || !(*width * self.size).is_finite() {
                        return Err(
                            "LaTeX paragraph width must be positive and finite".into()
                        );
                    }
                    let width = *width * self.size;
                    let mut block = self.block(body, face, Some(width), Align::Left)?;
                    block.rebase(*baseline, self.size);
                    flow.push(Body::Box(block));
                }
                Part::Break(_) if flow.line.is_empty() => {
                    return Err("LaTeX: no line to end".into());
                }
                Part::Break(gap) => {
                    let extra = gap * self.size;
                    if !extra.is_finite() {
                        return Err("LaTeX line gap must be finite".into());
                    }
                    flow.end_line(extra);
                }
                Part::Paragraph => flow.end_line(0.),
            }
        }
        self.depth -= 1;
        Ok(())
    }

    fn unwrapped(&self, mut pieces: Vec<Piece>, tail: Option<Typeface>) -> Block {
        let mut measured = LineWidth::new(self.font, self.size);
        Piece::measure(&mut pieces, &mut measured);
        if let Some(style) = tail {
            measured.text(style.face, style.cut, " ");
        }
        self.line(pieces, measured.width(), 0.)
    }

    fn line(&self, pieces: Vec<Piece>, natural: f32, stretch: f32) -> Block {
        let mut line = Block::default();
        let alone = pieces.len() == 1;
        let mut input = pieces.into_iter().peekable();
        let mut gaps = 0;
        while let Some(piece) = input.next() {
            gaps += usize::from(piece.space.is_some());
            let x = piece.x + gaps as f32 * stretch;
            match piece.body {
                Body::Box(mut block) => {
                    if alone {
                        line.last_base = block.last_base;
                    }
                    if input.peek().is_some() {
                        block.keep_last_width();
                    }
                    line.add(block, x, 0.);
                }
                Body::Text(style, mut text) => {
                    // One text item per continuous run, except across a
                    // stretched space. Its edge spaces are already in x.
                    while let Some(next) = input.peek() {
                        let Body::Text(face, word) = &next.body else {
                            break;
                        };
                        if *face != style
                            || next.space.is_some_and(|s| s != style || stretch > 0.)
                        {
                            break;
                        }
                        if next.space.is_some() {
                            text.push(' ');
                        }
                        text.push_str(word);
                        input.next();
                    }
                    let run = MeasuredRun::new(
                        &text, style.face, style.cut, self.size, self.font,
                    );
                    line.row.push_run(
                        &run,
                        P::new(x, 0.),
                        self.color,
                        self.font,
                        input.peek().is_some(),
                    );
                }
            }
        }
        line.width = natural + gaps as f32 * stretch;
        line
    }

    // Try an entire word, including adjacent changes of style and formulas.
    // At a break only the word that overflowed needs to be measured again.
    fn wrap(
        &self,
        mut pieces: Vec<Piece>,
        limit: Option<f32>,
        align: Align,
        gap: f32,
        lines: &mut Vec<(Block, f32)>,
    ) -> Result<(), String> {
        let Some(limit) = limit else {
            pieces[0].space = None;
            lines.push((self.unwrapped(pieces, None), gap));
            return Ok(());
        };
        let mut input = pieces.into_iter();
        let mut current = Vec::new();
        let mut measured = LineWidth::new(self.font, self.size);
        let mut gaps = 0;
        while let Some(word) = input
            .as_mut_slice()
            .chunk_by_mut(|_, p| !p.break_before)
            .next()
        {
            if current.is_empty() {
                word[0].space = None;
            }
            let before = measured.width();
            let spaces = Piece::measure(word, &mut measured);
            if measured.width() > limit + COLUMN_EPSILON {
                if current.is_empty() {
                    let needed = measured.width();
                    return Err(format!(
                        "LaTeX fragment needs {needed:.2} for one word or box, but the column is only {limit:.2} wide"
                    ));
                }
                let stretch = if align == Align::Justify && gaps > 0 {
                    ((limit - before) / gaps as f32).max(0.)
                } else {
                    0.
                };
                lines.push((
                    self.line(std::mem::take(&mut current), before, stretch),
                    0.,
                ));
                gaps = 0;
                measured = LineWidth::new(self.font, self.size);
                continue;
            }
            let count = word.len();
            current.extend(input.by_ref().take(count));
            gaps += spaces;
        }
        lines.push((self.line(current, measured.width(), 0.), gap));
        Ok(())
    }

    pub(super) fn block(
        &mut self,
        parts: &[Part<'_>],
        face: Typeface,
        width: Option<f32>,
        align: Align,
    ) -> Result<Block, String> {
        let mut flow = Flow {
            width,
            ..Flow::default()
        };
        self.inline(parts, face, &mut flow)?;
        flow.end_line(0.);
        let mut lines = Vec::new();
        for (pieces, gap) in flow.lines {
            self.wrap(pieces, width, align, gap, &mut lines)?;
        }
        let mut block = Block {
            width: width.unwrap_or_else(|| {
                lines.iter().map(|(line, _)| line.width).fold(0., f32::max)
            }),
            ..Block::default()
        };
        let mut gap = 0.;
        for (i, (line, after)) in lines.into_iter().enumerate() {
            let slack = block.width - line.width;
            let x = match align {
                Align::Left | Align::Justify => 0.,
                Align::Center => slack / 2.,
                Align::Right => slack,
            };
            block.stack(line, x, i == 0, self.size, gap);
            gap = after;
        }
        Ok(block)
    }
}
