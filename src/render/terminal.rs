//! Static terminal previews. Labels occupy whole cells above the geometry.
use crate::{
    Figure,
    ir::{Anchor, Item, Paint, Rgba},
    palette,
    render::raster::Layer,
};
use std::fmt::Write;
use tiny_skia::{Pixmap, Transform};

impl crate::chart::Chart<'_> {
    /// Render directly into character cells without allocating figure items.
    pub fn terminal(&self, opt: &Options) -> Result<String, String> {
        series_chart(self.series, self.x, self.y, self.titles, opt)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub cols: u16,
    pub rows: u16,
    pub ascii: bool,
    pub color: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            ascii: false,
            color: false,
        }
    }
}

fn check(items: &[Item], nested: bool) -> Result<(), String> {
    for item in items {
        match item {
            Item::Text { color, .. } if nested && color.a != 0. => {
                return Err("Terminal cannot place grouped or clipped labels".into());
            }
            Item::Math { .. } => return Err("Terminal cannot typeset formulas".into()),
            Item::Clip { items, .. } | Item::Opacity { items, .. } => {
                check(items, true)?
            }
            _ => {}
        }
    }
    Ok(())
}

mod charts;
pub use charts::*;

type Ink = [u8; 3];
const DOTS: [[u8; 2]; 4] = [[1, 8], [2, 16], [4, 32], [64, 128]];

fn symbol(canvas: &Pixmap, x: u32, y: u32, ascii: bool) -> (char, Ink) {
    let mut mask = 0u8;
    let mut peak = 0;
    let mut ink = [0; 3];
    for (dy, bits) in DOTS.into_iter().enumerate() {
        for (dx, bit) in bits.into_iter().enumerate() {
            let pixel = canvas.pixel(x * 2 + dx as u32, y * 4 + dy as u32).unwrap();
            if pixel.alpha() > 0 {
                mask |= bit;
                if pixel.alpha() > peak {
                    peak = pixel.alpha();
                    let p = pixel.demultiply();
                    ink = [p.red(), p.green(), p.blue()];
                }
            }
        }
    }
    let ch = if mask == 0 {
        ' '
    } else if ascii {
        match mask {
            255 => '#',
            71 | 184 => '|',
            9 | 18 | 36 | 192 => '-',
            _ => '*',
        }
    } else {
        char::from_u32(0x2800 + u32::from(mask)).unwrap()
    };
    (ch, ink)
}

// Direction bits: left, right, up, down. Keep mixed figures on the
// raster path so decoration and paint order are preserved.
fn wires(fig: &Figure, opt: &Options, t: Transform) -> Option<Vec<(u8, Ink)>> {
    let cols = usize::from(opt.cols);
    let rows = usize::from(opt.rows);
    let mut grid = None;
    for item in &fig.items {
        if matches!(item, Item::Text { .. }) {
            continue;
        }
        let Item::Line {
            pts,
            closed: false,
            style,
        } = item
        else {
            return None;
        };
        let color = style.stroke?;
        if color.a != 1.
            || style.fill.is_some()
            || style.dash.is_some()
            || style.fading.is_some()
            || style.double.is_some()
            || !matches!(style.arrow, crate::ir::Arrow::No)
            || style.width <= 0.
            || pts.len() < 2
        {
            return None;
        }
        let ink = [color.r, color.g, color.b].map(|v| (v * 255.).round() as u8);
        let cell = |p: crate::ir::P| {
            let x = (p.x * t.sx + t.tx) / 2.;
            let y = (p.y * t.sy + t.ty) / 4.;
            ((x as usize).min(cols - 1), (y as usize).min(rows - 1))
        };
        let cells = grid.get_or_insert_with(|| vec![(0u8, [0u8; 3]); cols * rows]);
        for pair in pts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if [a, b].iter().any(|p| {
                p.x < fig.bounds.min.x
                    || p.x > fig.bounds.max.x
                    || p.y < fig.bounds.min.y
                    || p.y > fig.bounds.max.y
            }) || !crate::ir::point_is_finite(a)
                || !crate::ir::point_is_finite(b)
                || (a.x != b.x && a.y != b.y)
            {
                return None;
            }
            let (x, y) = cell(a);
            let (u, v) = cell(b);
            let (lo, hi, step, back, next) = if a.y == b.y {
                (y * cols + x.min(u), y * cols + x.max(u), 1, 1, 2)
            } else {
                (y.min(v) * cols + x, y.max(v) * cols + x, cols, 4, 8)
            };
            for i in (lo..=hi).step_by(step) {
                let (bits, rgb) = &mut cells[i];
                if i > lo || lo == hi {
                    *bits |= back;
                }
                if i < hi || lo == hi {
                    *bits |= next;
                }
                *rgb = ink;
            }
        }
    }
    grid
}

fn junction(bits: u8, ascii: bool) -> char {
    if ascii {
        return match bits {
            0 => ' ',
            1..=3 => '-',
            4 | 8 | 12 => '|',
            _ => '+',
        };
    }
    [
        ' ', '─', '─', '─', '│', '┘', '└', '┴', '│', '┐', '┌', '┬', '│', '┤', '├', '┼',
    ][bits as usize]
}

fn dimensions(opt: &Options) -> Result<(usize, usize), String> {
    let (cols, rows) = (usize::from(opt.cols), usize::from(opt.rows));
    if cols == 0 || rows == 0 || cols * rows > 1024 * 1024 {
        return Err("Expected 1 to 1048576 terminal cells".into());
    }
    Ok((cols, rows))
}

// A wide glyph occupies several cells, but only the first emits text.
fn write_label<'a>(
    cells: &mut [Option<(&'a str, Ink)>],
    text: &'a str,
    ink: Ink,
    index: usize,
) -> Result<(), String> {
    for (i, cell) in cells.iter_mut().enumerate() {
        if cell
            .replace((if i == 0 { text } else { "" }, ink))
            .is_some()
        {
            return Err(format!(
                "Terminal label collision at item {index}, increase grid size"
            ));
        }
    }
    Ok(())
}

/// Fit the figure into a fixed grid of 2 by 4 dot cells.
pub fn render(fig: &Figure, opt: &Options) -> Result<String, String> {
    let (cols, rows) = dimensions(opt)?;
    let (w, h) = fig.size();
    if !fig.bounds.is_finite() || w <= 0. || h <= 0. {
        return Err("Invalid terminal bounds".into());
    }
    let (width, height) = (cols as u32 * 2, rows as u32 * 4);
    let scale = (width as f32 / w).min(height as f32 / h);
    let dx = (width as f32 - w * scale) * 0.5 - fig.bounds.min.x * scale;
    let dy = (height as f32 - h * scale) * 0.5 + fig.bounds.max.y * scale;
    let t = Transform::from_row(scale, 0., 0., -scale, dx, dy);
    let mut canvas = Pixmap::new(width, height).ok_or("Invalid terminal canvas")?;
    let mut labels = vec![None; cols * rows];
    check(&fig.items, false)?;
    let wires = wires(fig, opt, t);
    // An opaque screen or paper background would set every terminal dot.
    let mut start = usize::from(matches!(
        fig.items.first(),
        Some(Item::Rect { min, max, radius: 0., style })
            if fig.items.len() > 1 && *min == fig.bounds.min && *max == fig.bounds.max
                && style.stroke.is_none() && style.fading.is_none()
                && (style.fill == palette::get("bg").map(Paint::Solid)
                    || style.fill == Some(Paint::Solid(Rgba::rgb(1.,1.,1.))))
    ));
    for (index, item) in fig.items.iter().enumerate() {
        let Item::Text {
            pos,
            anchor,
            text,
            rotate,
            color,
            size,
            ..
        } = item
        else {
            continue;
        };
        if wires.is_none() {
            Layer::Items(&fig.items[start..index]).draw(&mut canvas, t, fig)?;
        }
        start = index + 1;
        if color.a == 0. {
            continue;
        }
        let turn = rotate.rem_euclid(360.);
        if !matches!(turn, 0. | 90. | 270.)
            || !crate::ir::point_is_finite(*pos)
            || (opt.ascii && !text.is_ascii())
            || text.chars().any(char::is_control)
        {
            return Err(format!(
                "Terminal item {index} requires horizontal or vertical printable text in the selected character set"
            ));
        }
        if text.is_empty() {
            continue;
        }
        let ink = [color.r, color.g, color.b].map(|c| (c * 255.).round() as u8);
        let len = unicode_width::UnicodeWidthStr::width(text.as_str());
        if turn != 0. {
            // The IR has already applied the anchor. Center a column of
            // upright characters on the rotated box in reading order.
            let invalid = || format!("Invalid vertical terminal label at item {index}");
            let b = crate::bounds_of(std::slice::from_ref(item), &fig.font)
                .ok_or_else(invalid)?;
            let x = ((b.min.x * 0.5 + b.max.x * 0.5) * scale + dx) / 2.;
            let y = (dy - (b.min.y * 0.5 + b.max.y * 0.5) * scale) / 4.;
            let height = text.chars().count();
            if height > rows || !x.is_finite() || !y.is_finite() {
                return Err(invalid());
            }
            let top = ((y - height as f32 * 0.5).round() as usize).min(rows - height);
            let mut total = 0;
            for (i, (at, ch)) in text.char_indices().enumerate() {
                let width =
                    unicode_width::UnicodeWidthChar::width(ch).ok_or_else(invalid)?;
                if width == 0 || width > cols {
                    return Err(invalid());
                }
                total += width;
                let col = ((x - width as f32 * 0.5).round() as usize).min(cols - width);
                let row = top + if turn == 90. { height - 1 - i } else { i };
                let start = row * cols + col;
                write_label(
                    &mut labels[start..start + width],
                    &text[at..at + ch.len_utf8()],
                    ink,
                    index,
                )?;
            }
            if total != len {
                return Err(invalid());
            }
            continue;
        }
        let x = (pos.x * scale + dx) / 2.;
        let y = (dy - (pos.y + size * 0.3) * scale) / 4.;
        if len == 0 || len > cols || !x.is_finite() || !y.is_finite() {
            return Err(format!("Invalid terminal label at item {index}"));
        }
        let offset = match anchor {
            Anchor::West => 0.,
            Anchor::Center => 0.5,
            Anchor::East => 1.,
        };
        let col = ((x - len as f32 * offset).round() as usize).min(cols - len);
        let row = (y as usize).min(rows - 1);
        let start = row * cols + col;
        write_label(&mut labels[start..start + len], text, ink, index)?;
    }
    if wires.is_none() {
        Layer::Items(&fig.items[start..]).draw(&mut canvas, t, fig)?;
    }
    let mut out = String::new();
    for row in 0..rows {
        let mut active = None;
        for col in 0..cols {
            let mut buf = [0; 4];
            let (ch, ink) = if let Some(label) = labels[row * cols + col] {
                label
            } else {
                let (c, ink) = if let Some(grid) = &wires {
                    let (bits, ink) = grid[row * cols + col];
                    (junction(bits, opt.ascii), ink)
                } else {
                    symbol(&canvas, col as u32, row as u32, opt.ascii)
                };
                (&*c.encode_utf8(&mut buf), ink)
            };
            if opt.color && !ch.is_empty() && ch != " " && active != Some(ink) {
                let [r, g, b] = ink;
                write!(out, "\x1b[38;2;{r};{g};{b}m").unwrap();
                active = Some(ink);
            }
            out.push_str(ch);
        }
        if active.is_some() {
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    Ok(out)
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
