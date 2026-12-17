//! Static terminal previews. Labels occupy whole cells above the geometry.
use crate::{
    Figure,
    ir::{Anchor, Item},
    png::Layer,
};
use std::fmt::Write;
use tiny_skia::{Pixmap, Transform};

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
            Item::Text { .. } if nested => {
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

type Ink = [u8; 3];
fn symbol(canvas: &Pixmap, x: u32, y: u32, ascii: bool) -> (char, Ink) {
    let mut mask = 0u8;
    let mut peak = 0;
    let mut ink = [0; 3];
    for (dy, bits) in [[1, 8], [2, 16], [4, 32], [64, 128]]
        .into_iter()
        .enumerate()
    {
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
            }) || !a.is_finite()
                || !b.is_finite()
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
    let mut start = 0;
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
        if *rotate != 0.
            || !pos.is_finite()
            || (opt.ascii && !text.is_ascii())
            || text.chars().any(char::is_control)
        {
            return Err(format!(
                "Terminal item {index} requires upright printable text in the selected character set"
            ));
        }
        let x = (pos.x * scale + dx) / 2.;
        let y = (dy - (pos.y + size * 0.3) * scale) / 4.;
        let len = unicode_width::UnicodeWidthStr::width(text.as_str());
        if text.is_empty() {
            continue;
        }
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
        let ink = [color.r, color.g, color.b].map(|c| (c * 255.).round() as u8);
        for i in 0..len {
            let ch = if i == 0 { text.as_str() } else { "" };
            let cell = &mut labels[row * cols + col + i];
            if cell.replace((ch, ink)).is_some() {
                return Err(format!(
                    "Terminal label collision at item {index}, increase grid size"
                ));
            }
        }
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
    let (cols, rows) = dimensions(opt)?;
    for [lo, hi] in [x, y] {
        if hi <= lo || !(hi - lo).is_finite() {
            return Err("Expected finite increasing density limits".into());
        }
    }
    let bin = |v: f64, [lo, hi]: [f64; 2], n: usize| {
        (((v - lo) / (hi - lo) * n as f64) as usize).min(n - 1)
    };
    let mut counts = vec![0u64; rows * cols];
    let mut peak = 1;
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
            let ratio = count as f64 / peak as f64;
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
    Ok(out)
}
