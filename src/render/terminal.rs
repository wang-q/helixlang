//! Terminal previews and streaming charts.
pub use helixdraw_render::terminal::Options;
use helixdraw_render::terminal::{DOTS, dimensions};
use std::fmt::Write;
mod charts;
pub use charts::*;

/// Fit the figure into a fixed grid of 2 by 4 dot cells.
pub fn render(fig: &crate::Figure, opt: &Options) -> Result<String, String> {
    helixdraw_render::terminal::render(fig.drawing(), opt)
}

impl crate::chart::Chart<'_> {
    /// Render directly into character cells without allocating figure items.
    pub fn terminal(&self, opt: &Options) -> Result<String, String> {
        series_chart(self.series, self.x, self.y, self.titles, opt)
    }
}

/// Bin a stream of points directly into terminal cells, with y increasing
/// upwards. Both limits are inclusive. Ignore points outside the viewport.
pub fn density(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    Ok(density_grid(points, x, y, opt)?.0)
}

fn bin(v: f64, limits: [f64; 2], n: usize) -> usize {
    ((crate::chart::fraction(v, limits) * n as f64) as usize).min(n - 1)
}

fn density_grid(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<(String, u64), String> {
    let (cols, rows) = dimensions(opt)?;
    for [lo, hi] in [x, y] {
        if hi <= lo || !(hi - lo).is_finite() {
            return Err("Expected finite increasing density limits".into());
        }
    }
    let mut counts = vec![0u64; rows * cols];
    let mut peak = 0;
    for (a, b) in points {
        if !a.is_finite() || !b.is_finite() {
            return Err("Non-finite density point".into());
        }
        if a < x[0] || a > x[1] || b < y[0] || b > y[1] {
            continue;
        }
        let idx = (rows - 1 - bin(b, y, rows)) * cols + bin(a, x, cols);
        counts[idx] += 1;
        peak = peak.max(counts[idx]);
    }
    Ok((paint_counts(&counts, cols, peak, opt), peak))
}

fn paint_counts(counts: &[u64], cols: usize, peak: u64, opt: &Options) -> String {
    // Match tva's bin2d thresholds relative to the most populated cell.
    let chars = if opt.ascii {
        [' ', '.', ':', '+', '*', '#']
    } else {
        [' ', '·', '░', '▒', '▓', '█']
    };
    let mut out = String::new();
    for row in counts.chunks_exact(cols) {
        let mut active = 0;
        for &count in row {
            let ratio = count as f64 / peak.max(1) as f64;
            let level =
                [0.05, 0.2, 0.4, 0.6, 0.8].partition_point(|&limit| ratio >= limit);
            if opt.color && level > 0 && active != level {
                write!(out, "\x1b[{}m", [0, 90, 37, 97, 33, 31][level]).unwrap();
                active = level;
            }
            out.push(chars[level]);
        }
        if active > 0 {
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}

fn ticks(range: [f64; 2], n: usize) -> Vec<(usize, String)> {
    let mut result = Vec::new();
    for (v, label) in crate::chart::ticks(range) {
        let pos = bin(v, range, n);
        if v == range[0]
            || v == range[1]
            || (pos < n - 1
                && label.len() <= 10
                && result.last().is_some_and(|(last, _)| pos > *last))
        {
            result.push((pos, label));
        }
    }
    result
}

/// Draw a streaming density plot with numeric axes and a peak-count legend.
/// Dimensions include the legend and axes. The viewport is never expanded.
pub fn density_chart(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    chart(x, y, opt, true, None, |grid| {
        let (body, peak) = density_grid(points, x, y, grid)?;
        let scale = if opt.ascii { ".:+*#" } else { "·░▒▓█" };
        Ok((body, format!("{scale} Max:{peak}")))
    })
}

fn chart(
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
    legend: bool,
    categories: Option<Vec<&str>>,
    draw: impl FnOnce(&Options) -> Result<(String, String), String>,
) -> Result<String, String> {
    for [lo, hi] in [x, y] {
        if hi <= lo || !(hi - lo).is_finite() {
            return Err("Expected finite increasing axis limits".into());
        }
    }
    let (cols, rows) = dimensions(opt)?;
    let small = "Terminal too small for chart axes or legend";
    if rows < 5 || cols < 11 {
        return Err(small.into());
    }
    let height = rows - 2 - usize::from(legend);
    let yt = ticks(y, height);
    let margin = yt.iter().map(|(_, s)| s.len()).max().unwrap() + 1;
    if cols < margin + 3 {
        return Err(small.into());
    }
    let width = cols - margin;
    let (rule, labels) = match categories {
        Some(names) => category_labels(&names, opt, width)?,
        None => numeric_labels(x, opt, width)?,
    };
    let grid = Options {
        cols: width as u16,
        rows: height as u16,
        ..*opt
    };
    let (body, title) = draw(&grid)?;
    let mut out = String::new();
    if legend {
        if title.chars().count() > cols {
            return Err(small.into());
        }
        writeln!(out, "{title:>cols$}").unwrap();
    }
    let left = margin - 1;
    for (i, line) in body.lines().enumerate() {
        let label = yt
            .iter()
            .find(|(pos, _)| *pos == height - 1 - i)
            .map_or("", |(_, s)| s.as_str());
        let mark = match (opt.ascii, label.is_empty()) {
            (true, true) => '|',
            (true, false) => '+',
            (false, true) => '│',
            (false, false) => '┤',
        };
        writeln!(out, "{label:>left$}{mark}{line}").unwrap();
    }
    let corner = if opt.ascii { '+' } else { '└' };
    writeln!(
        out,
        "{:left$}{corner}{}",
        "",
        rule.iter().collect::<String>()
    )
    .unwrap();
    writeln!(out, "{:margin$}{}", "", labels).unwrap();
    Ok(out)
}

struct Grid {
    cells: Vec<char>,
    width: usize,
    height: usize,
    x: [f64; 2],
    y: [f64; 2],
    ascii: bool,
}
impl Grid {
    fn draw_box(&mut self, a: f64, values: [f64; 5]) -> Result<(), String> {
        if !values.is_sorted() {
            return Err("Expected ordered box statistics".into());
        }
        let (col, bottom) = self.position(a, values[0])?;
        let row = |i: usize| self.position(a, values[i]).map(|p| p.1);
        let (lower, mid, upper, top) = (row(1)?, row(2)?, row(3)?, row(4)?);
        if col == 0 || col + 1 == self.width {
            return Err("Leave one column on each side of a box".into());
        }
        for r in top..=bottom {
            let glyph = if r == mid {
                ("├─┤", "+-+")
            } else if r == upper {
                ("┌┴┐", "+-+")
            } else if r == lower {
                ("└┬┘", "+-+")
            } else if r == top {
                ("─┬─", "-+-")
            } else if r == bottom {
                ("─┴─", "-+-")
            } else if (upper..lower).contains(&r) {
                ("│ │", "| |")
            } else {
                (" │ ", " | ")
            };
            let start = r * self.width + col - 1;
            let cells = &mut self.cells[start..start + 3];
            if cells.iter().any(|c| *c != ' ') {
                return Err("Overlapping terminal boxes".into());
            }
            for (cell, c) in cells
                .iter_mut()
                .zip(if self.ascii { glyph.1 } else { glyph.0 }.chars())
            {
                *cell = c;
            }
        }
        Ok(())
    }
    fn new(opt: &Options, x: [f64; 2], y: [f64; 2]) -> Self {
        let width = usize::from(opt.cols);
        let height = usize::from(opt.rows);
        Self {
            cells: vec![' '; width * height],
            width,
            height,
            x,
            y,
            ascii: opt.ascii,
        }
    }
    fn position(&self, x: f64, y: f64) -> Result<(usize, usize), String> {
        self.scaled_position(x, y, 1, 1)
    }
    fn scaled_position(
        &self,
        x: f64,
        y: f64,
        sx: usize,
        sy: usize,
    ) -> Result<(usize, usize), String> {
        let index = |v: f64, [lo, hi]: [f64; 2], n: usize| {
            if !(lo..=hi).contains(&v) {
                return Err("Chart value outside axis limits".to_string());
            }
            Ok(bin(v, [lo, hi], n))
        };
        Ok((
            index(x, self.x, self.width * sx)?,
            self.height * sy - 1 - index(y, self.y, self.height * sy)?,
        ))
    }
    fn finish(&self, color: bool) -> (String, String) {
        let mut out = String::new();
        for row in self.cells.chunks_exact(self.width) {
            if color {
                out.push_str("\x1b[36m");
            }
            out.extend(row);
            if color {
                out.push_str("\x1b[0m");
            }
            out.push('\n');
        }
        (out, String::new())
    }
    fn dot(&mut self, x: usize, y: usize) {
        let c = &mut self.cells[y / 4 * self.width + x / 2];
        if *c == ' ' || ('⠁'..='⣿').contains(c) {
            let prev = if *c == ' ' { 0 } else { *c as u32 };
            *c = char::from_u32(0x2800 | prev | u32::from(DOTS[y % 4][x % 2])).unwrap();
        }
    }

    fn trace(
        &mut self,
        points: impl IntoIterator<Item = (f64, f64)>,
        connect: bool,
        marker: Option<char>,
    ) -> Result<(), String> {
        let (sx, sy) = if self.ascii { (1, 1) } else { (2, 4) };
        let mut prev = None;
        for (a, b) in points {
            let p = self.scaled_position(a, b, sx, sy)?;
            if connect && let Some(last) = prev {
                self.connect(last, p);
            }
            if let Some(c) = marker {
                self.cells[p.1 / sy * self.width + p.0 / sx] = c;
            } else {
                self.dot(p.0, p.1);
            }
            prev = Some(p);
        }
        Ok(())
    }

    fn connect(&mut self, (x, y): (usize, usize), (u, v): (usize, usize)) {
        let steps = x.abs_diff(u).max(y.abs_diff(v));
        for i in 1..steps {
            let at = |a: usize, b: usize| {
                ((a as u64 * (steps - i) as u64
                    + b as u64 * i as u64
                    + steps as u64 / 2)
                    / steps as u64) as usize
            };
            let (col, row) = (at(x, u), at(y, v));
            if !self.ascii {
                self.dot(col, row);
                continue;
            }
            let cell = &mut self.cells[row * self.width + col];
            if *cell == ' ' {
                *cell = if x == u {
                    '|'
                } else if y == v {
                    '-'
                } else if (x < u) == (y < v) {
                    '\\'
                } else {
                    '/'
                };
            }
        }
    }
}

fn series(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
    connect: bool,
) -> Result<String, String> {
    chart(x, y, opt, false, None, |inner| {
        let mut g = Grid::new(inner, x, y);
        g.trace(points, connect, opt.ascii.then_some('*'))?;
        Ok(g.finish(opt.color))
    })
}

/// Draw a 2 by 4 dot pattern per cell or a single ASCII star.
pub fn scatter_chart(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    series(points, x, y, opt, false)
}

/// Join successive points in input order without sorting.
pub fn line_chart(
    points: impl IntoIterator<Item = (f64, f64)>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    series(points, x, y, opt, true)
}

/// Supply the x coordinate and ordered lower whisker, Q1, median, Q3, upper whisker.
pub fn box_chart(
    boxes: impl IntoIterator<Item = (f64, [f64; 5])>,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    chart(x, y, opt, false, None, |inner| {
        let mut g = Grid::new(inner, x, y);
        for (a, values) in boxes {
            g.draw_box(a, values)?;
        }
        Ok(g.finish(opt.color))
    })
}

/// Place named boxes in equal bands, preserving the caller's order.
pub fn category_boxes(
    boxes: &[(&str, [f64; 5])],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    let (cols, _) = dimensions(opt)?;
    if boxes.is_empty() || boxes.len() > cols / 3 {
        return Err("Expected at least three columns per category".into());
    }
    let n = boxes.len() as f64;
    chart(
        [0., n],
        y,
        opt,
        false,
        Some(boxes.iter().map(|b| b.0).collect()),
        |inner| {
            let mut g = Grid::new(inner, [0., n], y);
            if g.width / boxes.len() < 3 {
                return Err("Expected at least three columns per category".into());
            }
            for (i, (_, stats)) in boxes.iter().enumerate() {
                g.draw_box(i as f64 + 0.5, *stats)?;
            }
            Ok(g.finish(opt.color))
        },
    )
}

/// Draw one bar per named category with an explicit zero baseline.
pub fn category_bars(
    bars: &[(&str, f64)],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    let (cols, _) = dimensions(opt)?;
    if bars.is_empty() || bars.len() > cols / 3 || y[0] > 0. || y[1] < 0. {
        return Err("Expected categories and a range including zero".into());
    }
    let x = [0., bars.len() as f64];
    chart(
        x,
        y,
        opt,
        false,
        Some(bars.iter().map(|b| b.0).collect()),
        |inner| {
            let mut g = Grid::new(inner, x, y);
            let step = g.width / bars.len();
            if step < 3 {
                return Err("Too many categories".into());
            }
            let half = (step - 1) / 3;
            let zero = g.position(0., 0.)?.1;
            g.cells[zero * g.width..(zero + 1) * g.width].fill(if opt.ascii {
                '-'
            } else {
                '─'
            });
            for (i, (_, v)) in bars.iter().enumerate() {
                let (col, row) = g.position(i as f64 + 0.5, *v)?;
                if *v == 0. {
                    continue;
                }
                for r in zero.min(row)..=zero.max(row) {
                    if r != zero || row == zero {
                        g.cells[r * g.width + col - half..=r * g.width + col + half]
                            .fill(if opt.ascii { '#' } else { '█' });
                    }
                }
            }
            Ok(g.finish(opt.color))
        },
    )
}

fn numeric_labels(
    x: [f64; 2],
    opt: &Options,
    width: usize,
) -> Result<(Vec<char>, String), String> {
    let small = "Terminal too small for chart axes or legend";
    let xt = ticks(x, width);
    let mut labels = vec![' '; width];
    let mut rule = vec![if opt.ascii { '-' } else { '─' }; width];
    let right = xt.last().unwrap().1.len();
    if xt[0].1.len() + right + 1 > width {
        return Err(small.into());
    }
    let mut free = 0;
    for (pos, s) in xt {
        let last = pos == width - 1;
        let start = if last {
            width - right
        } else {
            pos.saturating_sub(s.len() / 2)
        };
        if !last && (start < free || start + s.len() >= width - right) {
            continue;
        }
        for (i, c) in s.chars().enumerate() {
            labels[start + i] = c;
        }
        rule[pos] = if opt.ascii { '+' } else { '┬' };
        free = start + s.len() + 1;
    }
    Ok((rule, labels.into_iter().collect()))
}

fn category_labels(
    names: &[&str],
    opt: &Options,
    width: usize,
) -> Result<(Vec<char>, String), String> {
    use unicode_width::UnicodeWidthStr;
    let n = names.len() as f64;
    let mut axis = vec![if opt.ascii { '-' } else { '─' }; width];
    let mut labels = String::new();
    let mut used = 0;
    let mut seen = std::collections::HashSet::new();
    for (i, name) in names.iter().enumerate() {
        let len = name.width();
        let col = bin(i as f64 + 0.5, [0., n], width);
        let start = col.saturating_sub(len / 2);
        if name.trim().is_empty()
            || len == 0
            || name.chars().any(char::is_control)
            || (opt.ascii && !name.is_ascii())
            || !seen.insert(name)
            || start < used
            || start + len > width
            || len / 2 > col
        {
            return Err(format!(
                "Invalid or overlapping category label at index {i}"
            ));
        }
        axis[col] = if opt.ascii { '+' } else { '┬' };
        labels.push_str(&" ".repeat(start - labels.width()));
        labels.push_str(name);
        used = start + len + 1;
    }
    labels.push_str(&" ".repeat(width - labels.width()));
    Ok((axis, labels))
}
