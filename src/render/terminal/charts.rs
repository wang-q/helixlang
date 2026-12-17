use super::*;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Counts are row-major, starting at the bottom left. Do not merge bins.
pub fn binned_chart(
    counts: &[u64],
    nx: usize,
    x: [f64; 2],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    if nx == 0 || counts.is_empty() || !counts.len().is_multiple_of(nx) {
        return Err("Expected rectangular bins".into());
    }
    let ny = counts.len() / nx;
    chart(x, y, opt, true, None, |inner| {
        let (w, h) = dimensions(inner)?;
        if nx > w || ny > h {
            return Err("More bins than terminal cells".into());
        }
        let mut cells = Vec::with_capacity(w * h);
        for j in (0..h).rev() {
            for i in 0..w {
                cells.push(counts[j * ny / h * nx + i * nx / w]);
            }
        }
        let peak = *counts.iter().max().unwrap();
        let scale = if opt.ascii { ".:+*#" } else { "·░▒▓█" };
        Ok((
            paint_counts(&cells, w, peak, opt),
            format!("{scale} Max:{peak}"),
        ))
    })
}

/// A named set of observations or samples of a caller-computed fit.
pub struct Series<'a> {
    pub label: &'a str,
    pub points: &'a [(f64, f64)],
    pub marker: char,
    pub connect: bool,
}

/// Render layers in order with a separate legend and horizontal / vertical titles.
pub fn series_chart(
    series: &[Series<'_>],
    x: [f64; 2],
    y: [f64; 2],
    titles: [&str; 2],
    opt: &Options,
) -> Result<String, String> {
    let (cols, _) = dimensions(opt)?;
    if series.is_empty() {
        return Err("Expected at least one series".into());
    }
    let valid =
        |s: &str| !s.chars().any(char::is_control) && (!opt.ascii || s.is_ascii());
    let mut legend = String::new();
    let mut width = 0;
    for (i, s) in series.iter().enumerate() {
        if !valid(s.label)
            || s.label.trim().is_empty()
            || s.marker.width() != Some(1)
            || s.marker.is_whitespace()
            || (opt.ascii && !s.marker.is_ascii())
        {
            return Err("Invalid series marker or label".into());
        }
        if i > 0 {
            legend.push_str("  ");
            width += 2;
        }
        width += 2 + s.label.width();
        if opt.color {
            write!(legend, "\x1b[{}m", 31 + i % 6).unwrap();
        }
        write!(legend, "{} {}", s.marker, s.label).unwrap();
        if opt.color {
            legend.push_str("\x1b[0m");
        }
    }
    if width > cols || titles.iter().any(|t| !valid(t) || t.width() > cols) {
        return Err("Invalid or oversized chart title or legend".into());
    }
    let inner = Options {
        rows: opt.rows.saturating_sub(3),
        ..*opt
    };
    let body = chart(x, y, &inner, false, None, |grid| {
        let (w, h) = dimensions(grid)?;
        let mut cells = vec![(' ', 0); w * h];
        for (i, s) in series.iter().enumerate() {
            let mut g = Grid::new(grid, x, y);
            g.trace(s.points.iter().copied(), s.connect, Some(s.marker))?;
            for (dst, c) in cells.iter_mut().zip(g.cells) {
                if c != ' ' {
                    *dst = (c, 31 + i % 6);
                }
            }
        }
        let mut out = String::new();
        for row in cells.chunks_exact(w) {
            let mut active = 0;
            for &(c, k) in row {
                if opt.color && k != 0 && k != active {
                    write!(out, "\x1b[{k}m").unwrap();
                    active = k;
                }
                out.push(c);
            }
            if active != 0 {
                out.push_str("\x1b[0m");
            }
            out.push('\n');
        }
        Ok((out, String::new()))
    })?;
    let pad = |t: &str| format!("{t}{}", " ".repeat(cols - t.width()));
    Ok(format!(
        "{legend}{}\n{}\n{body}{}\n",
        " ".repeat(cols - width),
        pad(titles[1]),
        pad(titles[0])
    ))
}

/// Five ordered statistics and explicit outlier values.
pub type BoxSample<'a> = ([f64; 5], &'a [f64]);
pub fn grouped_boxes(
    groups: &[(&str, &[BoxSample<'_>])],
    y: [f64; 2],
    opt: &Options,
) -> Result<String, String> {
    let n = groups.len() as f64;
    chart(
        [0., n],
        y,
        opt,
        false,
        Some(groups.iter().map(|g| g.0).collect()),
        |inner| {
            let mut g = Grid::new(inner, [0., n], y);
            for (i, (_, samples)) in groups.iter().enumerate() {
                if samples.is_empty() || samples.len() > g.width / groups.len() / 4 {
                    return Err("Expected four columns per box".into());
                }
                for (j, (stats, outliers)) in samples.iter().enumerate() {
                    let a = i as f64 + (j as f64 + 0.5) / samples.len() as f64;
                    g.draw_box(a, *stats)?;
                    for &v in *outliers {
                        let (col, row) = g.position(a, v)?;
                        let cell = &mut g.cells[row * g.width + col];
                        if *cell == ' ' {
                            *cell = if opt.ascii { 'o' } else { '○' };
                        }
                    }
                }
            }
            Ok(g.finish(opt.color))
        },
    )
}

pub fn grouped_bars(
    groups: &[(&str, &[f64])],
    y: [f64; 2],
    stacked: bool,
    opt: &Options,
) -> Result<String, String> {
    let n = groups.len() as f64;
    chart(
        [0., n],
        y,
        opt,
        false,
        Some(groups.iter().map(|g| g.0).collect()),
        |inner| {
            let mut g = Grid::new(inner, [0., n], y);
            let zero = g.position(0., 0.)?.1;
            g.cells[zero * g.width..(zero + 1) * g.width].fill(if opt.ascii {
                '-'
            } else {
                '─'
            });
            let symbols = if opt.ascii {
                ['#', '*', '+', '.']
            } else {
                ['█', '▓', '▒', '░']
            };
            for (i, (_, values)) in groups.iter().enumerate() {
                let size = g.width / groups.len();
                if values.is_empty()
                    || values.len() > 4
                    || values.len() != groups[0].1.len()
                    || size <= if stacked { 1 } else { values.len() }
                {
                    return Err(
                        "Expected equal groups of 1 to 4 bars with room for a gap"
                            .into(),
                    );
                }
                let mut totals = [0., 0.];
                for (j, &v) in values.iter().enumerate() {
                    let base = &mut totals[usize::from(v < 0.)];
                    let lo = g.position(0., *base)?.1;
                    let hi = g.position(0., *base + v)?.1;
                    if stacked {
                        *base += v;
                    }
                    let start = i * g.width / groups.len();
                    let width = (i + 1) * g.width / groups.len() - start - 1;
                    let range = if stacked {
                        0..width
                    } else {
                        j * width / values.len()..(j + 1) * width / values.len()
                    };
                    for row in lo.min(hi)..=lo.max(hi) {
                        if row != lo {
                            let p = row * g.width + start;
                            g.cells[p + range.start..p + range.end].fill(symbols[j]);
                        }
                    }
                }
            }
            Ok(g.finish(opt.color))
        },
    )
}
