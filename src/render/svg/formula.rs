//! SVG paths use unrounded em coordinates until the final conversion to pixels.
use helixlang_figure::{
    ir::{
        MathDraw as DisplayItem, MathLayout as DisplayList, MathPath as PathCommand,
        Rgba as Color,
    },
    math_font::{FontId, katex_ttf_glyph_char},
};
use std::fmt::Write;

/// A typeset formula, ready to be dropped into an SVG document.
pub struct Fragment {
    /// Inner markup: paths, text and rules, in the fragment's own viewport.
    pub body: String,
    /// That viewport, as `left`, `top`, `width`, `height` in logical pixels.
    ///
    /// The units are the figure's own — a formula is laid out at its final size,
    /// never scaled on the way in — so a writer only has to move this corner to
    /// the place the caller asked for. The engine's `width`/`height` attributes
    /// are not used for this: they are the same numbers printed with fewer
    /// decimals, and taking the rounded one would invent a scale of 0.99996.
    pub view_box: [f32; 4],
    /// Distance from the top of the viewport down to the baseline.
    pub ascent: f32,
}

#[derive(Clone, Copy)]
struct Scale {
    em: f64,
    stroke_width: f64,
}

/// Render already laid out formula commands at a given pixel size.
pub fn formula_fragment(list: &DisplayList, size: f32) -> Fragment {
    let (body, view_box) = fragment(list, size);
    Fragment {
        body,
        view_box,
        ascent: list.baseline as f32 * size,
    }
}

fn fragment(list: &DisplayList, size: f32) -> (String, [f32; 4]) {
    let em = f64::from(size);
    let context = Scale {
        em,
        stroke_width: f64::from(size * 0.04),
    };
    let mut body = String::new();
    for item in &list.items {
        match item {
            DisplayItem::Glyph {
                x,
                y,
                scale,
                font,
                char_code,
                color,
            } => {
                if *scale <= 0. {
                    continue;
                }
                let ch = katex_ttf_glyph_char(*font, *char_code);
                let face = font.face();
                let px = (*x * em) as f32;
                let py = (*y * em) as f32;
                let size = (*scale * em) as f32;
                let path = face.and_then(|f| outline(f, ch, px, py, size));
                if let Some(path) = path {
                    emit_path(&mut body, &path, color);
                } else if !system_glyph(
                    &mut body,
                    ch,
                    px,
                    py,
                    size,
                    color,
                    list.axis as f32,
                ) {
                    emit_glyph_text(
                        &mut body,
                        GlyphEmit {
                            x: *x,
                            y: *y,
                            scale: *scale,
                            font: *font,
                            char_code: *char_code,
                            color,
                        },
                        context,
                    );
                }
            }
            DisplayItem::Line {
                x,
                y,
                width,
                thickness,
                color,
                dashed,
            } => emit_line(
                &mut body, *x, *y, *width, *thickness, color, *dashed, context,
            ),
            DisplayItem::Rect {
                x,
                y,
                width,
                height,
                color,
            } => emit_rect(&mut body, *x, *y, *width, *height, color, context),
            DisplayItem::Path {
                x,
                y,
                commands,
                fill,
                color,
            } => emit_path_item(&mut body, *x, *y, commands, *fill, color, context),
        }
    }

    let rounded = |n: f64| format!("{:.6}", n * em).parse::<f32>().unwrap();
    (
        body,
        [
            0.,
            0.,
            rounded(list.width),
            rounded(list.height + list.depth),
        ],
    )
}

struct Outline {
    first: (f32, f32),
    out: String,
    x: f32,
    y: f32,
    scale: f32,
}
impl Outline {
    fn point(&mut self, x: f32, y: f32) {
        fmt_num_to(&mut self.out, (self.x + x * self.scale) as f64);
        self.out.push(' ');
        fmt_num_to(&mut self.out, (self.y - y * self.scale) as f64);
        self.out.push(' ');
    }
}
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        if !self.out.is_empty() {
            self.out.push(' ')
        }
        self.first = (x, y);
        self.out.push('M');
        self.point(x, y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.out.push('L');
        self.point(x, y)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.out.push('Q');
        self.point(a, b);
        self.point(x, y)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.out.push('C');
        self.point(a, b);
        self.point(c, d);
        self.point(x, y)
    }
    fn close(&mut self) {
        self.line_to(self.first.0, self.first.1);
        self.out.push('Z')
    }
}
fn outline(
    face: &ttf_parser::Face,
    ch: char,
    x: f32,
    y: f32,
    em: f32,
) -> Option<String> {
    let mut builder = Outline {
        first: (0., 0.),
        out: String::new(),
        x,
        y,
        scale: em / f32::from(face.units_per_em()),
    };
    face.outline_glyph(face.glyph_index(ch)?, &mut builder)?;
    Some(builder.out)
}

/// Append `n` formatted with the legacy `fmt_num` semantics directly to `out`
/// (6 fractional digits, trailing zeros and dot trimmed; `-0` is preserved),
/// without any intermediate allocation.
fn fmt_num_to(out: &mut String, n: f64) {
    use std::fmt::Write;
    let start = out.len();
    let _ = write!(out, "{n:.6}");
    // Reproduce `s.trim_end_matches('0').trim_end_matches('.')` on the tail.
    let bytes = out.as_bytes();
    let mut end = out.len();
    while end > start + 1 && bytes[end - 1] == b'0' {
        end -= 1;
    }
    if end > start && bytes[end - 1] == b'.' {
        end -= 1;
    }
    out.truncate(end);
    // Legacy safety net: empty or bare `-` becomes `0`.
    if end == start || &out[start..end] == "-" {
        out.truncate(start);
        out.push('0');
    }
}

fn color_to_svg_into(out: &mut String, c: &Color) {
    use std::fmt::Write;
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    let a = normalized_alpha(c.a);
    let _ = write!(out, "rgba({r},{g},{b},{a})");
}
fn normalized_alpha(alpha: f32) -> f32 {
    if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Append `ch` with XML text escaping directly to `out`.
fn push_escaped_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(ch),
    }
}

/// Position and style for a glyph without an available outline.
struct GlyphEmit<'a> {
    x: f64,
    y: f64,
    scale: f64,
    font: FontId,
    char_code: u32,
    color: &'a Color,
}
fn katex_face(font: FontId) -> (&'static str, &'static str, &'static str) {
    match font {
        FontId::MainRegular => ("KaTeX_Main", "normal", "normal"),
        FontId::MainBold => ("KaTeX_Main", "bold", "normal"),
        FontId::MainItalic => ("KaTeX_Main", "normal", "italic"),
        FontId::MainBoldItalic => ("KaTeX_Main", "bold", "italic"),
        FontId::MathItalic => ("KaTeX_Math", "normal", "italic"),
        FontId::MathBoldItalic => ("KaTeX_Math", "bold", "italic"),
        FontId::AmsRegular => ("KaTeX_AMS", "normal", "normal"),
        FontId::CaligraphicRegular => ("KaTeX_Caligraphic", "normal", "normal"),
        FontId::FrakturRegular => ("KaTeX_Fraktur", "normal", "normal"),
        FontId::FrakturBold => ("KaTeX_Fraktur", "bold", "normal"),
        FontId::SansSerifRegular => ("KaTeX_SansSerif", "normal", "normal"),
        FontId::SansSerifBold => ("KaTeX_SansSerif", "bold", "normal"),
        FontId::SansSerifItalic => ("KaTeX_SansSerif", "normal", "italic"),
        FontId::ScriptRegular => ("KaTeX_Script", "normal", "normal"),
        FontId::TypewriterRegular => ("KaTeX_Typewriter", "normal", "normal"),
        FontId::Size1Regular => ("KaTeX_Size1", "normal", "normal"),
        FontId::Size2Regular => ("KaTeX_Size2", "normal", "normal"),
        FontId::Size3Regular => ("KaTeX_Size3", "normal", "normal"),
        FontId::Size4Regular => ("KaTeX_Size4", "normal", "normal"),
        FontId::CjkRegular => ("sans-serif", "normal", "normal"),
    }
}
fn emit_glyph_text(out: &mut String, g: GlyphEmit<'_>, context: Scale) {
    let opts = context;

    let ch = char::from_u32(g.char_code).unwrap_or('\u{fffd}');
    let (family, weight, style) = katex_face(g.font);
    let fs = g.scale * opts.em;
    use std::fmt::Write;
    let _ = write!(out, r#"<text x=""#);
    fmt_num_to(out, (g.x) * opts.em);
    let _ = write!(out, r#"" y=""#);
    fmt_num_to(out, (g.y) * opts.em);
    let _ = write!(out, r#"" font-family="{family}" font-size=""#);
    fmt_num_to(out, fs);
    let _ = write!(
        out,
        r#"" font-weight="{weight}" font-style="{style}" fill=""#
    );
    color_to_svg_into(out, g.color);
    out.push('"');
    let _ = write!(out, r#" dominant-baseline="alphabetic">"#);
    push_escaped_char(out, ch);
    let _ = write!(out, "</text>");
}

#[allow(clippy::too_many_arguments)]
fn emit_line(
    out: &mut String,
    x: f64,
    y: f64,
    width: f64,
    thickness: f64,
    color: &Color,
    dashed: bool,
    context: Scale,
) {
    let opts = context;

    let em = opts.em;
    let x0 = (x) * opts.em;
    let yc = (y) * opts.em;
    let t = (thickness * em).max(1e-6);
    let w = width * em;
    use std::fmt::Write;
    if dashed {
        let _ = write!(out, r#"<line x1=""#);
        fmt_num_to(out, x0);
        let _ = write!(out, r#"" y1=""#);
        fmt_num_to(out, yc);
        let _ = write!(out, r#"" x2=""#);
        fmt_num_to(out, x0 + w);
        let _ = write!(out, r#"" y2=""#);
        fmt_num_to(out, yc);
        let _ = write!(out, r#"" stroke=""#);
        color_to_svg_into(out, color);
        out.push('"');
        let _ = write!(out, r#" stroke-width=""#);
        fmt_num_to(out, t);
        let _ = write!(out, r#"" stroke-dasharray=""#);
        fmt_num_to(out, t * 3.0);
        let _ = write!(out, r#" "#);
        fmt_num_to(out, t * 3.0);
        let _ = write!(out, r#""/>"#);
    } else {
        let y0 = yc - t / 2.0;
        let _ = write!(out, r#"<rect x=""#);
        fmt_num_to(out, x0);
        let _ = write!(out, r#"" y=""#);
        fmt_num_to(out, y0);
        let _ = write!(out, r#"" width=""#);
        fmt_num_to(out, w);
        let _ = write!(out, r#"" height=""#);
        fmt_num_to(out, t);
        let _ = write!(out, r#"" fill=""#);
        color_to_svg_into(out, color);
        out.push('"');
        let _ = write!(out, "/>");
    }
}

fn emit_rect(
    out: &mut String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    color: &Color,
    context: Scale,
) {
    let opts = context;

    let em = opts.em;
    let x0 = (x) * opts.em;
    let y0 = (y) * opts.em;
    let w = width * em;
    let h = height * em;
    use std::fmt::Write;
    let _ = write!(out, r#"<rect x=""#);
    fmt_num_to(out, x0);
    let _ = write!(out, r#"" y=""#);
    fmt_num_to(out, y0);
    let _ = write!(out, r#"" width=""#);
    fmt_num_to(out, w);
    let _ = write!(out, r#"" height=""#);
    fmt_num_to(out, h);
    let _ = write!(out, r#"" fill=""#);
    color_to_svg_into(out, color);
    out.push('"');
    let _ = write!(out, "/>");
}

/// Append the SVG path data for `commands` to `out`, trimming the trailing
/// separator exactly like the legacy `path_commands_to_d` did.
fn path_commands_to_d_into(
    out: &mut String,
    origin_x: f64,
    origin_y: f64,
    em: f64,
    commands: &[PathCommand],
) {
    let start_len = out.len();
    for cmd in commands {
        match cmd {
            PathCommand::MoveTo { x, y } => {
                out.push('M');
                fmt_num_to(out, origin_x + x * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y * em);
            }
            PathCommand::LineTo { x, y } => {
                out.push('L');
                fmt_num_to(out, origin_x + x * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y * em);
            }
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                out.push('C');
                fmt_num_to(out, origin_x + x1 * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y1 * em);
                out.push(' ');
                fmt_num_to(out, origin_x + x2 * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y2 * em);
                out.push(' ');
                fmt_num_to(out, origin_x + x * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y * em);
            }
            PathCommand::QuadTo { x1, y1, x, y } => {
                out.push('Q');
                fmt_num_to(out, origin_x + x1 * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y1 * em);
                out.push(' ');
                fmt_num_to(out, origin_x + x * em);
                out.push(' ');
                fmt_num_to(out, origin_y + y * em);
            }
            PathCommand::Close => out.push('Z'),
        }
        out.push(' ');
    }
    // `d.trim_end()` on the segment just written; never touch content that
    // was already in `out` before this call.
    let bytes = out.as_bytes();
    let mut end = out.len();
    while end > start_len && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    out.truncate(end);
}

fn emit_path_item(
    out: &mut String,
    x: f64,
    y: f64,
    commands: &[PathCommand],
    fill: bool,
    color: &Color,
    context: Scale,
) {
    let opts = context;

    let em = opts.em;
    let ox = (x) * opts.em;
    let oy = (y) * opts.em;

    if fill {
        let mut start = 0usize;
        for i in 1..commands.len() {
            if matches!(commands[i], PathCommand::MoveTo { .. }) {
                let seg = &commands[start..i];
                start = i;
                if seg.is_empty() {
                    continue;
                }
                use std::fmt::Write;
                let _ = write!(out, r#"<path d=""#);
                path_commands_to_d_into(out, ox, oy, em, seg);
                let _ = write!(out, r#"" fill=""#);
                color_to_svg_into(out, color);
                out.push('"');
                let _ = write!(out, r#" fill-rule="nonzero" stroke="none"/>"#);
            }
        }
        let seg = &commands[start..];
        if !seg.is_empty() {
            use std::fmt::Write;
            let _ = write!(out, r#"<path d=""#);
            path_commands_to_d_into(out, ox, oy, em, seg);
            let _ = write!(out, r#"" fill=""#);
            color_to_svg_into(out, color);
            out.push('"');
            let _ = write!(out, r#" fill-rule="nonzero" stroke="none"/>"#);
        }
    } else {
        if commands.is_empty() {
            return;
        }
        use std::fmt::Write;
        let _ = write!(out, r#"<path d=""#);
        path_commands_to_d_into(out, ox, oy, em, commands);
        let _ = write!(out, r#"" fill="none" stroke=""#);
        color_to_svg_into(out, color);
        out.push('"');
        let _ = write!(out, r#" stroke-width=""#);
        fmt_num_to(out, opts.stroke_width);
        let _ = write!(out, r#"" stroke-linecap="round" stroke-linejoin="round"/>"#);
    }
}

fn emit_path(out: &mut String, path: &str, color: &Color) {
    write!(out, r#"<path d="{path}" fill=""#).unwrap();
    color_to_svg_into(out, color);
    out.push_str(r#"" fill-rule="nonzero" stroke="none"/>"#);
}

#[cfg(target_family = "wasm")]
fn system_glyph(
    _: &mut String,
    _: char,
    _: f32,
    _: f32,
    _: f32,
    _: &Color,
    _: f32,
) -> bool {
    false
}

// Only inspect installed fonts when a formula uses a missing character.
// Keep their bytes for the lifetime of the process and keep them out of the IR.
#[cfg(not(target_family = "wasm"))]
fn system_glyph(
    out: &mut String,
    ch: char,
    x: f32,
    y: f32,
    em: f32,
    color: &Color,
    axis: f32,
) -> bool {
    use std::sync::LazyLock;
    type SystemFace = Option<(Vec<u8>, u32)>;
    fn load(candidates: &[(&str, u32)]) -> SystemFace {
        candidates.iter().find_map(|&(path, index)| {
            let data = std::fs::read(path).ok()?;
            ttf_parser::Face::parse(&data, index).ok()?;
            Some((data, index))
        })
    }
    static CJK: LazyLock<SystemFace> = LazyLock::new(|| {
        load(&[
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
            ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
            ("/System/Library/Fonts/PingFang.ttc", 0),
            (r"C:\Windows\Fonts\msyh.ttc", 0),
        ])
    });
    static EMOJI: LazyLock<SystemFace> = LazyLock::new(|| {
        load(&[
            ("/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf", 0),
            ("/usr/share/fonts/opentype/noto/NotoColorEmoji.ttf", 0),
            ("/usr/share/fonts/noto/NotoColorEmoji.ttf", 0),
            ("/System/Library/Fonts/Apple Color Emoji.ttc", 0),
            (r"C:\Windows\Fonts\seguiemj.ttf", 0),
        ])
    });
    let emoji = matches!(ch as u32,0x1f000..=0x1faff|0x2600..=0x27bf);
    let order = if emoji {
        [&EMOJI, &CJK]
    } else {
        [&CJK, &EMOJI]
    };
    for candidate in order {
        let Some((bytes, index)) = candidate.as_ref() else {
            continue;
        };
        let Ok(face) = ttf_parser::Face::parse(bytes, *index) else {
            continue;
        };
        let Some(id) = face.glyph_index(ch) else {
            continue;
        };
        let request = if cfg!(target_os = "macos") {
            2. * em
        } else {
            em
        };
        if let Some(bitmap) = face.glyph_raster_image(id, request.round() as u16)
            && bitmap.format == ttf_parser::RasterImageFormat::PNG
        {
            let ppm = f32::from(bitmap.pixels_per_em.max(1));
            let width = f32::from(bitmap.width);
            let height = f32::from(bitmap.height);
            let mut scale = em / ppm;
            if width / ppm > 1.01 {
                scale *= ppm / width
            }
            let left = x + f32::from(bitmap.x) * scale;
            let mut top = y - (f32::from(bitmap.y) + height) * scale;
            let center = (f32::from(bitmap.y) + height / 2.) / ppm;
            top += (center - axis) * em;
            out.push_str(r#"<image href="data:image/png;base64,"#);
            helixlang_figure::base64(bitmap.data, out);
            for (name, value) in [
                ("x", left),
                ("y", top),
                ("width", width * scale),
                ("height", height * scale),
            ] {
                write!(out, r#"" {name}=""#).unwrap();
                fmt_num_to(out, f64::from(value));
            }
            let alpha = normalized_alpha(color.a);
            if alpha < 1. {
                out.push_str(r#"" opacity=""#);
                fmt_num_to(out, f64::from(alpha));
            }
            out.push_str(r#"" preserveAspectRatio="none"/>"#);
            return true;
        }
        let advance = f32::from(face.glyph_hor_advance(id).unwrap_or_default())
            / f32::from(face.units_per_em());
        let size = if emoji && advance > 1.01 {
            em / advance
        } else {
            em
        };
        if let Some(path) = outline(&face, ch, x, y, size) {
            emit_path(out, &path, color);
            return true;
        }
    }
    false
}
