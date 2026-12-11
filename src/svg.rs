//! SVG writer. One consumer of the IR; a renderer is another.
//!
//! This is a *preview* channel: a figure written here is meant to be opened in a
//! browser or diffed in a test, not read back. Text goes out as `<text>` with a
//! system font stack, which the future SVG reader will not accept — that reader
//! only needs the path geometry of things we generate.

use crate::font::{Face, Font};
use crate::geom;
use crate::ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, FillRule, Item, Join, P, Paint, Rgba,
    Seg, Style, Tile, Tip, TipFill, TipKind, TipMode,
};
use crate::math;
use crate::tips;

const FONT_STACK: &str =
    "Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif";
/// The stack a leaning run is drawn with: a face that has an italic cut, first.
///
/// Noto Sans SC has none, and a browser asked to lean it invents an oblique
/// while resvg sets the run upright. Arial does have one, and Arimo — the face
/// the run was measured in — has the same advances, so naming Arial first puts
/// the letters where they were measured. Chinese characters have no glyph in
/// Arial, fall through to the CJK families, and stay upright, which is what a
/// Chinese text does with a leaning phrase.
const FONT_STACK_ITALIC: &str = "Arial, Arimo, Liberation Sans, Helvetica, \
                                 Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, \
                                 sans-serif";
/// The monospaced stack: the first face with a glyph wins.
const MONO_STACK: &str = "Fira Mono, DejaVu Sans Mono, ui-monospace, monospace";
/// The serif stack: the faces a box that quotes a book would be set in.
const SERIF_STACK: &str =
    "Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif";
/// That stack with a face that has an italic cut in front, on the same argument
/// as [`FONT_STACK_ITALIC`]: Tinos Italic is Times New Roman Italic's advances.
const SERIF_STACK_ITALIC: &str = "Times New Roman, Tinos, Liberation Serif, \
                                  Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, \
                                  serif";

/// Writes a figure as an SVG document.
pub fn to_svg(fig: &Figure) -> String {
    let b = fig.bounds;
    let (w, h) = ((b.max.x - b.min.x).max(1.0), (b.max.y - b.min.y).max(1.0));
    let mut out = String::new();
    let mut defs = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{w}\" height=\"{h}\">\n",
        fmt(b.min.x),
        fmt(-b.max.y),
        fmt(w),
        fmt(h)
    ));
    for item in &fig.items {
        write_item(&mut out, item, &fig.font, &mut defs);
    }
    // Shadings are named where they are used and defined once, above the
    // drawing: a `<linearGradient>` is written as it is met, and a document
    // that defined none gets no `<defs>` at all, so every figure drawn before
    // shades existed keeps its bytes.
    if !defs.is_empty() {
        let at = out.find(">\n").map(|i| i + 2).unwrap_or(0);
        out.insert_str(at, &format!("<defs>\n{defs}</defs>\n"));
    }
    out.push_str("</svg>\n");
    out
}

/// Writes a figure into a page whose background is the palette's `bg`, so the
/// preview shows the same light-on-dark contrast the renderer will.
pub fn to_html(fig: &Figure, title: &str) -> String {
    let svg = to_svg(fig);
    let bg = crate::palette::get("bg")
        .unwrap_or(Rgba::rgb(0.0, 0.0, 0.0))
        .hex();
    format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<title>{}</title>\n\
         <style>\n  body {{ margin: 0; background: {bg}; display: grid; place-items: center; min-height: 100vh; }}\n  \
         svg {{ max-width: 96vw; max-height: 96vh; }}\n</style>\n{svg}",
        escape(title)
    )
}

/// Writes one item, behind a mask when its style asked for a fading.
///
/// A fading is a ramp over the *whole* item, stroke and tips included, so the
/// item is written into a holding string first and wrapped once. The ramp is
/// fitted to the item's own box — the ink box, which is the path's box grown by
/// half a line width when something is stroked, exactly the box PGF fits a
/// fading over (`pgfcoretransparency.code.tex:176-206`).
fn write_item(out: &mut String, item: &Item, font: &Font, defs: &mut String) {
    let Some(fade) = item.style().and_then(|style| style.fading) else {
        return write_ink(out, item, font, defs);
    };
    // A shot at the truth: an item with no ink of its own has no box to fit a
    // ramp over, and a mask over nothing is nothing.
    let Some(b) = crate::compile::item_bounds(item, font) else {
        return write_ink(out, item, font, defs);
    };
    let mut body = String::new();
    write_ink(&mut body, item, font, defs);
    let n = defs.matches("<mask ").count();
    let (mask, gradient) = masked(fade, b, &format!("mask{n}"), &format!("mask{n}g"));
    defs.push_str(&gradient);
    defs.push_str(&mask);
    out.push_str(&format!("<g mask=\"url(#mask{n})\">\n{body}</g>\n"));
}

fn write_ink(out: &mut String, item: &Item, font: &Font, defs: &mut String) {
    match item {
        // A clip is a region and what shows through it. The region is written
        // into `<clipPath>` as the ordinary element it is: SVG reads the raw
        // geometry of a clip's children and ignores their ink, so the same
        // writer serves both and a region cannot drift from the shape it names.
        Item::Clip { region, items } => {
            let n = defs.matches("<clipPath").count() + 1;
            let mut held = String::new();
            // A clip reads its child's geometry and ignores its ink, so the
            // region goes out unadorned: a mask has no place inside a
            // `<clipPath>`.
            write_ink(&mut held, region, font, &mut String::new());
            defs.push_str(&format!("<clipPath id=\"clip{n}\">\n{held}</clipPath>\n"));
            out.push_str(&format!("<g clip-path=\"url(#clip{n})\">\n"));
            for inner in items {
                write_item(out, inner, font, defs);
            }
            out.push_str("</g>\n");
        }
        Item::Line { pts, closed, style } => {
            if pts.len() < 2 {
                return;
            }
            let mut d = format!("M {} {}", fmt(pts[0].x), fmt(-pts[0].y));
            for p in &pts[1..] {
                d.push_str(&format!(" L {} {}", fmt(p.x), fmt(-p.y)));
            }
            if *closed {
                d.push_str(" Z");
            }
            put(out, "path", &format!("d=\"{d}\""), style, defs);
            arrows(out, item, style);
        }
        Item::Path { subpaths, style } => {
            if subpaths.iter().all(|sub| sub.segs.is_empty()) {
                return;
            }
            // One `M` per subpath: the pen lifts between them, and a `Z` closes
            // the subpath it ends rather than the whole `d`.
            let mut d = String::new();
            for sub in subpaths {
                if sub.segs.is_empty() {
                    continue;
                }
                d.push_str(&format!("M {} {}", fmt(sub.start.x), fmt(-sub.start.y)));
                for seg in &sub.segs {
                    match seg {
                        Seg::Line(to) => {
                            d.push_str(&format!(" L {} {}", fmt(to.x), fmt(-to.y)));
                        }
                        Seg::Curve { c1, c2, to } => {
                            d.push_str(&format!(
                                " C {} {}, {} {}, {} {}",
                                fmt(c1.x),
                                fmt(-c1.y),
                                fmt(c2.x),
                                fmt(-c2.y),
                                fmt(to.x),
                                fmt(-to.y)
                            ));
                        }
                    }
                }
                if sub.closed {
                    d.push_str(" Z");
                }
            }
            put(out, "path", &format!("d=\"{d}\""), style, defs);
            arrows(out, item, style);
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let d = format!(
                "M {} {} C {} {}, {} {}, {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                fmt(c1.x),
                fmt(-c1.y),
                fmt(c2.x),
                fmt(-c2.y),
                fmt(p3.x),
                fmt(-p3.y)
            );
            put(out, "path", &format!("d=\"{d}\""), style, defs);
            arrows(out, item, style);
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            style,
        } => {
            // Signed: a negative turn runs the other way, which is sweep-flag 1
            // in a frame whose y is flipped (see `fmt(-y)` below).
            let delta = to - from;
            let large = usize::from(delta.abs() > 180.0);
            let sweep = usize::from(delta < 0.0);
            let a0 = from.to_radians();
            let a1 = to.to_radians();
            let p0 = P::new(center.x + r * a0.cos(), center.y + r * a0.sin());
            let p1 = P::new(center.x + r * a1.cos(), center.y + r * a1.sin());
            let d = format!(
                "M {} {} A {} {} 0 {large} {sweep} {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                fmt(*r),
                fmt(*r),
                fmt(p1.x),
                fmt(-p1.y)
            );
            put(out, "path", &format!("d=\"{d}\""), style, defs);
            // An arc used to get no head at all, while the screen drew one.
            arrows(out, item, style);
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            let delta = to - from;
            let large = usize::from(delta.abs() > 180.0);
            let sweep = usize::from(delta < 0.0);
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                (center.x + r * a.cos(), -(center.y + r * a.sin()))
            };
            let (ox0, oy0) = at(*from, *outer);
            let (ox1, oy1) = at(*to, *outer);
            let (ix0, iy0) = at(*from, *inner);
            let (ix1, iy1) = at(*to, *inner);
            // Two arcs of different radii, joined by the two radial edges. The
            // outer one runs with the angle (same sweep flag as `Arc`); the
            // inner one runs back, so its flag flips.
            let d = format!(
                "M {} {} A {r} {r} 0 {large} {sweep} {} {} L {} {} A {ri} {ri} 0 {large} {back} {} {} Z",
                fmt(ox0),
                fmt(oy0),
                fmt(ox1),
                fmt(oy1),
                fmt(ix1),
                fmt(iy1),
                fmt(ix0),
                fmt(iy0),
                r = fmt(*outer),
                ri = fmt(*inner),
                back = 1 - sweep
            );
            put(out, "path", &format!("d=\"{d}\""), style, defs);
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => {
            put(
                out,
                "rect",
                &format!(
                    "x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"",
                    fmt(min.x),
                    fmt(-max.y),
                    fmt(max.x - min.x),
                    fmt(max.y - min.y),
                    fmt(*radius)
                ),
                style,
                defs,
            );
        }
        Item::Circle { center, r, style } => {
            put(
                out,
                "circle",
                &format!(
                    "cx=\"{}\" cy=\"{}\" r=\"{}\"",
                    fmt(center.x),
                    fmt(-center.y),
                    fmt(*r)
                ),
                style,
                defs,
            );
        }
        Item::Ellipse {
            center,
            rx,
            ry,
            style,
        } => {
            put(
                out,
                "ellipse",
                &format!(
                    "cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
                    fmt(center.x),
                    fmt(-center.y),
                    fmt(*rx),
                    fmt(*ry)
                ),
                style,
                defs,
            );
        }
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate,
            text_length,
        } => {
            // 零号字就是不画：一句放不下的名字，图里把字号乘成 0（`net` 的条标签，
            // 宽要问字体才量得出来）。写一条看不见的元素没有意义——`size=0`
            // 因此是"这一句没有"，不是"这一句零号"。
            if *size <= 0.0 {
                return;
            }
            let stack = match (face, cut.italic()) {
                (Face::Ui, false) => FONT_STACK,
                (Face::Ui, true) => FONT_STACK_ITALIC,
                (Face::Mono, _) => MONO_STACK,
                (Face::Serif, false) => SERIF_STACK,
                (Face::Serif, true) => SERIF_STACK_ITALIC,
            };
            // A turned run is turned here, where the y axis flips: a
            // counter-clockwise angle in the figure is a clockwise one in SVG,
            // and the pivot is the middle of the run's own box — the same pivot
            // the renderer uses, so a preview and the screen agree.
            let turn = if *rotate == 0.0 {
                String::new()
            } else {
                let w = face.width(font, *cut, text, *size);
                let (x0, x1) = span(pos.x, w, *anchor);
                format!(
                    " transform=\"rotate({} {} {})\"",
                    fmt(-*rotate),
                    fmt((x0 + x1) * 0.5),
                    fmt(-(pos.y + face.half(font) * size))
                )
            };
            // A run that another colour follows carries the width it was laid
            // out at. The layout added up advances from a font the viewer may
            // not have, and a viewer without it draws the next colour inside
            // this word; `textLength` says how wide this one is meant to be.
            // `spacing` rather than `spacingAndGlyphs`: the letters keep their
            // shapes, and only the gaps between them take up the difference.
            let fit = match text_length {
                Some(w) => {
                    format!(" textLength=\"{}\" lengthAdjust=\"spacing\"", fmt(*w))
                }
                None => String::new(),
            };
            // A run set heavier or leaning says so, and only the runs that are:
            // a plain one writes neither attribute, so the bytes of every figure
            // that was already here stay as they were. `700` is the weight the
            // bold cut was taken at; a leaning run names a family that has an
            // italic face and says which cut of it it wants, since a lean this
            // file did not choose is a lean on a face nobody measured.
            let heaviness = match (cut.bold(), cut.italic()) {
                (false, false) => String::new(),
                (bold, italic) => {
                    let mut out = String::new();
                    if bold {
                        out.push_str(" font-weight=\"700\"");
                    }
                    if italic {
                        out.push_str(" font-style=\"italic\"");
                    }
                    out
                }
            };
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\"{turn}{fit} font-family=\"{stack}\" font-size=\"{}\"{heaviness} fill=\"{}\" text-anchor=\"{}\">{}</text>\n",
                fmt(pos.x),
                fmt(-pos.y),
                fmt(*size),
                color.hex(),
                anchor_name(*anchor),
                escape(text)
            ));
        }
        Item::Math {
            pos,
            anchor,
            latex,
            size,
            color,
            style,
            metrics,
            ..
        } => {
            let Ok(frag) = math::fragment(latex, *size, *color, *style) else {
                return;
            };
            let x = match anchor {
                Anchor::West => pos.x,
                Anchor::Center => pos.x - metrics.width * 0.5,
                Anchor::East => pos.x - metrics.width,
            };
            // Flattened, not nested: a formula used to go out as an `<svg>`
            // inside the `<svg>` — a document a browser knows how to enter and
            // a rasteriser or Illustrator may not. The fragment's units are
            // already pixels, so a group at the right corner draws the same
            // thing, and nothing that reads the file needs a second document.
            let [left, top, ..] = frag.view_box;
            out.push_str(&format!(
                "<g transform=\"translate({} {})\">{}</g>\n",
                fmt(x - left),
                fmt(-pos.y - frag.ascent - top),
                frag.body
            ));
        }
        Item::Point {
            pos,
            dot: true,
            style,
            ..
        } => {
            // `dot` without ink is rejected at compile time, so there is always
            // a colour here; a figure built by hand still may not have one, and
            // then the dot is not drawn rather than drawn in a colour nobody
            // asked for.
            let Some(ink) = style.fill.map(|p| p.at(1.0)).or(style.stroke) else {
                return;
            };
            out.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"2\" fill=\"{}\"/>\n",
                fmt(pos.x),
                fmt(-pos.y),
                ink.hex()
            ));
        }
        Item::Point { .. } => {}
    }
}

/// Arrow heads.
///
/// Directions come from [`geom`], so a curve's head follows the end tangent
/// instead of the chord, and the curvature there is what a tip asking for
/// `flex` or `bend` turns or bends by.
///
/// A head is a stack: `>>` is two barbs, the second one behind the first, and
/// `sep` is the room between them. Each tip is placed behind the end's own
/// point, so the start and the end need no special case — the direction
/// already points out of the path at both.
fn arrows(out: &mut String, item: &Item, style: &Style) {
    if matches!(style.arrow, Arrow::No) {
        return;
    }
    let Some(path) = geom::resolve(item) else {
        return;
    };
    let total = geom::length(&path);
    if !style.heads_drawn(total) {
        return;
    }
    let Some(ends) = geom::arrow_ends(&path) else {
        return;
    };
    // The path handed in has already given up its ends to the tips (see the
    // compiler's `shortened`), so the tips themselves have to be put back where
    // the path *used to* end: an open tip's point belongs at the tip end, and
    // the line stops at its back. A path with no length gave up nothing, so its
    // tips sit on the spot itself.
    let (start, end) = if total > 0.0 {
        tips::shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        stack(out, &path, ends.end, Arrow::End, end, style);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        stack(out, &path, ends.start, Arrow::Start, start, style);
    }
}

/// Where one tip of a stack sits.
///
/// `at` is the tip's own origin — the point its outline has its front on —
/// `dir` points out of the path, and `bend` is the curvature of the path taken
/// *inwards* from there, positive where it turns towards the tip's own left.
#[derive(Clone, Copy)]
struct Seat {
    at: P,
    dir: (f32, f32),
    bend: f32,
}

/// One end's tips, from the outermost inwards.
///
/// `cut` is how much of the drawn path the tips took: the tip end is that far
/// beyond the path's own end. A tip that asked to be on the curve is put back
/// on the drawn path once the stack reaches past the cut; closer in than that
/// there is no curve left to put it on, and the end's own tangent stands in.
fn stack(
    out: &mut String,
    path: &geom::Path,
    end: geom::End,
    which: Arrow,
    cut: f32,
    style: &Style,
) {
    let (tips, n) = style.heads.list(which, style.width);
    // Travel runs out of the path at the end of it and into the path at the
    // start, so the curvature read along the travel has to be turned round at
    // one of the two. The sign of `bend` is then the one the tip frame wants:
    // positive where the path turns towards the tip's own left.
    //
    // An end cut along its tangent (`quick`) gave its length up in a straight
    // line, so the tips go back out the same way: with no curvature the point
    // below is the plain shift along the tangent, and nothing is turned.
    let bend = if style.heads.cuts_quickly(which) {
        0.0
    } else {
        let k = geom::curvature(path, which == Arrow::End);
        if which == Arrow::End { -k } else { k }
    };
    // The path gave up its end to the tips; the tip end is that far back out
    // along the circle the path was following, not along its tangent.
    let tip_end = arc_point(end.tip, end.dir, -bend, cut);
    let tip_dir = turned(end.dir, -bend * cut);
    let total = geom::length(path);
    let mut back = 0.0;
    for tip in &tips[..n] {
        // `back` counts from the end of the path to this tip's own ink front;
        // its point sits that far back plus the ink it reaches forward. That
        // is where TikZ puts it too, so a barb's miter lands on the path's end
        // instead of running past it.
        let lead = tip.lead(style.width);
        let mut seat = Seat {
            at: arc_point(tip_end, (-tip_dir.0, -tip_dir.1), bend, back + lead),
            dir: tip_dir,
            bend,
        };
        if tip.mode.on_the_curve() && back + lead > cut && total > 0.0 {
            let left = back + lead - cut;
            let t = if which == Arrow::End {
                1.0 - left / total
            } else {
                left / total
            };
            if let Some(hit) = geom::at(path, t) {
                let sign = if which == Arrow::End { 1.0 } else { -1.0 };
                seat.at = hit.p;
                seat.dir = (sign * hit.tangent.0, sign * hit.tangent.1);
            }
        }
        tip_at(out, tip, seat, style);
        back += tips::footprint(tip, style.width) + tip.sep;
    }
}

/// The point `d` along a circle of curvature `k` leaving `at` in direction
/// `dir`, and where the tangent is there is what [`arc_point`] answers.
///
/// A curvature of zero is the straight line, and the expression is written so
/// that it comes out exactly as the shift along the tangent it was before
/// there were curves here: every figure that has no curvature keeps its bytes.
fn arc_point(at: P, dir: (f32, f32), k: f32, d: f32) -> P {
    if k.abs() < 1e-9 {
        return P::new(at.x + dir.0 * d, at.y + dir.1 * d);
    }
    let left = (-dir.1, dir.0);
    let turn = k * d;
    let along = turn.sin() / k;
    let across = (1.0 - turn.cos()) / k;
    P::new(
        at.x + dir.0 * along + left.0 * across,
        at.y + dir.1 * along + left.1 * across,
    )
}

/// Steps a bent outline takes over one cubic. A tip is a few pixels long and
/// its curves are shallow; this many segments a curve are already smoother than
/// the stroke that draws them.
const BEND_STEPS: usize = 8;

/// Draws one tip at its seat.
///
/// The shape is built in the tip's frame — tip at the origin, line running back
/// along `−x` — and placed here. `dir` points out of the path, so a tip that
/// was not reversed points away from the path at both of its ends, which is
/// what makes a start specification need no mirroring.
///
/// A `flex` tip turns its axis off the tangent by the angle the path turns
/// through over the tip's own length, halved — the chord from its own back to
/// its tip, which is the line TikZ puts on the curve
/// (`pgfmanual-en-tikz-arrows.tex:1155-1200`). A `bend` tip keeps its axis and
/// bends the drawing itself, along the circle that matches the end's curvature.
fn tip_at(out: &mut String, tip: &Tip, seat: Seat, style: &Style) {
    if tip.kind == TipKind::Space {
        return;
    }
    let cmds = tips::outline(tip);
    if cmds.is_empty() {
        return;
    }
    let (dir, bend) = match tip.mode {
        TipMode::Flex(f) => (turned(seat.dir, f * seat.bend * tip.visual() * 0.5), 0.0),
        TipMode::FlexPrime(f) => (
            turned(
                seat.dir,
                f * seat.bend * tips::footprint(tip, style.width) * 0.5,
            ),
            0.0,
        ),
        TipMode::Bend => (seat.dir, seat.bend),
        TipMode::Quick => (seat.dir, 0.0),
    };
    let left = (-dir.1, dir.0);
    let at = |p: P| -> (f32, f32) {
        if bend == 0.0 {
            (
                seat.at.x + p.x * dir.0 + p.y * left.0,
                seat.at.y + p.x * dir.1 + p.y * left.1,
            )
        } else {
            bent(p, bend, dir, left, seat.at)
        }
    };
    let put = |d: &mut String, tag: &str, p: P| {
        let (x, y) = at(p);
        d.push_str(&format!(" {tag} {} {}", fmt(x), fmt(-y)));
    };
    let mut d = String::new();
    let mut cur = P::new(0.0, 0.0);
    let mut begin = P::new(0.0, 0.0);
    for cmd in &cmds {
        match cmd {
            tips::Cmd::Move(p) => {
                cur = *p;
                begin = *p;
                put(&mut d, "M", *p);
            }
            tips::Cmd::Line(p) => {
                if bend == 0.0 {
                    put(&mut d, "L", *p);
                } else {
                    // A straight edge is bent too: on a curved tip it follows
                    // the curve like every other line of the drawing.
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        put(&mut d, "L", along(cur, *p, u));
                    }
                }
                cur = *p;
            }
            tips::Cmd::Curve(a, b, p) => {
                if bend == 0.0 {
                    put(&mut d, "C", *a);
                    put(&mut d, "", *b);
                    put(&mut d, "", *p);
                } else {
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        put(&mut d, "L", bend_cubic(cur, *a, *b, *p, u));
                    }
                }
                cur = *p;
            }
            tips::Cmd::Close => {
                if bend == 0.0 {
                    d.push_str(" Z");
                } else {
                    // A closing edge is a line of the drawing like any other.
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        put(&mut d, "L", along(cur, begin, u));
                    }
                }
            }
        }
    }
    let d = d.trim_start();
    let ink = tip.ink.or(style.stroke);
    let solid = !matches!(
        tip.kind,
        TipKind::To | TipKind::Bar | TipKind::Bracket | TipKind::Hook | TipKind::Implies
    ) && tip.fill != TipFill::Open;
    let mut attrs = String::new();
    // What the outline is filled with. Three of the four answers come from the
    // tip; the fourth looks at the shape the tip sits on.
    let coat = if solid {
        match tip.fill {
            TipFill::Colour(c) => Some(c),
            TipFill::Path => match style.fill {
                Some(Paint::Solid(c)) => Some(c),
                // A fade is one colour thinning out, so its colour is the
                // whole answer — the same one `Paint::at` gives.
                Some(Paint::Fade(c)) => Some(c),
                // A pattern has no one colour either; the ink its lines are
                // drawn in is what `Paint::at` answers, and what a tip taking
                // the path's fill gets.
                Some(Paint::Pattern { color, .. }) => Some(color),
                // A gradient is not one colour, so the compiler refuses this
                // pairing before the writer is handed the figure.
                Some(Paint::Shade { .. }) | None => ink,
            },
            TipFill::Ink | TipFill::Open => ink,
        }
    } else {
        None
    };
    match coat {
        Some(c) => attrs.push_str(&format!(" fill=\"{}\"", c.hex())),
        None => attrs.push_str(" fill=\"none\""),
    }
    // A stroke-only shape is drawn by its outline; a filled one is filled, and
    // stroked as well only when `line width=` asked for a pen. An *open* filled
    // tip is the outline and nothing else, so it needs a pen either way — TikZ
    // gives it the path's own width.
    let pen = if tip.line > 0.0 {
        Some(tip.line)
    } else if solid {
        None
    } else {
        Some(style.width)
    };
    if let Some(line) = pen
        && let Some(c) = ink
    {
        attrs.push_str(&format!(
            " stroke=\"{}\" stroke-width=\"{}\"",
            c.hex(),
            fmt(line)
        ));
        if tip.cap_round {
            attrs.push_str(" stroke-linecap=\"round\"");
        }
        if tip.join_round {
            attrs.push_str(" stroke-linejoin=\"round\"");
        } else {
            // SVG bevels a miter longer than four widths; TikZ keeps it up to
            // ten, and a barb's own point is such a spike. Without this the ink
            // the writer leaves room for at the end of the path would not be
            // the ink drawn there.
            attrs.push_str(&format!(" stroke-miterlimit=\"{}\"", fmt(style.miterlimit)));
        }
    }
    out.push_str(&format!("<path d=\"{d}\"{attrs}/>\n"));
}

/// A direction turned by an angle in radians, counter-clockwise in the
/// figure's own frame.
fn turned(dir: (f32, f32), angle: f32) -> (f32, f32) {
    let (s, c) = angle.sin_cos();
    (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c)
}

/// The point `u` of the way from `a` to `b`, for a bent edge walked in steps.
fn along(a: P, b: P, u: f32) -> P {
    P::new(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u)
}

/// One point of a cubic from `p0` through `c1`, `c2` to `p3`, at `u`.
fn bend_cubic(p0: P, c1: P, c2: P, p3: P, u: f32) -> P {
    let v = 1.0 - u;
    let (w0, w1, w2, w3) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    P::new(
        w0 * p0.x + w1 * c1.x + w2 * c2.x + w3 * p3.x,
        w0 * p0.y + w1 * c1.y + w2 * c2.y + w3 * p3.y,
    )
}

/// A point of the tip's frame laid on the curve under the tip.
///
/// The tip's frame has its origin at the tip end, `+x` out of the path and `+y`
/// to its own left; `bend` is the curvature of the path going *into* the path
/// from there. A point at `−x` therefore belongs `x` along that path, and its
/// `y` rides on the normal there: the frame rolls with the curve, which is what
/// TikZ's nonlinear transform does with the real path
/// (`pgfmanual-en-tikz-arrows.tex:1303-1312`). The circle through the end is
/// the curve here — it agrees to second order, and a tip is short.
fn bent(p: P, bend: f32, dir: (f32, f32), left: (f32, f32), at: P) -> (f32, f32) {
    let phi = -bend * p.x;
    let (s, c) = phi.sin_cos();
    let along = -s / bend - p.y * s;
    let across = -(1.0 - c) / bend + p.y * c;
    (
        at.x + along * dir.0 + across * left.0,
        at.y + along * dir.1 + across * left.1,
    )
}

/// Writes one element, or two when the stroke is doubled.
///
/// TikZ's `double` is not a second path: the same path is drawn twice, first at
/// full width in the line's own colour, then at the core width in the second
/// colour. The fill goes with the first pass; the second is a stroke and
/// nothing more. The first pass is `2 * width + core` across, which leaves one
/// line width of border on each side of a core of any width — TikZ writes the
/// same sum (`pgfmanual-en-tikz-actions.tex:552`). A core as wide as the line
/// (the default) makes the pile three widths across.
fn put(out: &mut String, tag: &str, geom: &str, style: &Style, defs: &mut String) {
    let Some(core) = style.double else {
        out.push_str(&format!("<{tag} {geom} {}/>\n", paint(style, defs)));
        return;
    };
    let core_w = style.core.unwrap_or(style.width);
    let border = Style {
        width: style.width * 2.0 + core_w,
        ..*style
    };
    out.push_str(&format!("<{tag} {geom} {}/>\n", paint(&border, defs)));
    let hollow = Style {
        width: core_w,
        stroke: Some(core),
        fill: None,
        ..*style
    };
    out.push_str(&format!("<{tag} {geom} {}/>\n", paint(&hollow, defs)));
}

/// The `<mask>` and the gradient that fills it, for a fading fitted over the box
/// `b`.
///
/// A mask is the only syntax that reaches a stroke as well as a fill, which is
/// what `path fading` does in TikZ (`tikz.code.tex:2247-2261`): the item is
/// drawn as usual and the mask decides how much of it survives. White keeps
/// ink, black drops it — SVG reads the mask's luminance unless told otherwise.
///
/// A straight ramp is opaque at the far side, gone at the near one, and half
/// faded across the middle of the box. That is what the library's stops come to
/// once PGF has fitted them: the 0bp..100bp fading picture is stretched so that
/// the box lands on 25bp..75bp, its flat quarters fall outside the box, and what
/// is left over the box is a straight line from nothing to everything
/// (`pgfcoretransparency.code.tex:176-206`). `angle` turns the whole ramp about
/// the middle of the box, in the box's own frame rather than in a circle, which
/// is what makes a turned fading run diagonally across a wide box. The circular
/// ones are fitted the same way, which is what puts their 25bp circle on the
/// box's edge.
fn masked(fade: Fading, b: Bounds, id: &str, gid: &str) -> (String, String) {
    // PGF's own floor on a box with no extent, so that a fading over a straight
    // line has a direction to run in (`pgfcoretransparency.code.tex:186-192`).
    let w = (b.max.x - b.min.x).max(0.2);
    let h = (b.max.y - b.min.y).max(0.2);
    let (cx, cy) = ((b.min.x + b.max.x) * 0.5, -(b.min.y + b.max.y) * 0.5);
    let gradient = match fade {
        Fading::Side { side, angle } => {
            // Which way the ink thins out, first in the figure's frame (where
            // the angle is counter-clockwise), then in the writer's, where y
            // points down.
            let (dx, dy) = side.toward();
            let (sin, cos) = angle.to_radians().sin_cos();
            let (ux, uy) = (dx * cos - dy * sin, -(dx * sin + dy * cos));
            // The far end of the ramp and the near one. The gradient is measured
            // in the box's own axes, so a step `u` across the box is
            // `(w·ux, h·uy)` on paper.
            let (hx, hy) = (0.5 * w * ux, 0.5 * h * uy);
            let (x0, y0) = (fmt(cx - hx), fmt(cy - hy));
            let (x1, y1) = (fmt(cx + hx), fmt(cy + hy));
            format!(
                "<linearGradient id=\"{gid}\" gradientUnits=\"userSpaceOnUse\" \
                 x1=\"{x0}\" y1=\"{y0}\" x2=\"{x1}\" y2=\"{y1}\">\
                 <stop offset=\"0\" stop-color=\"#ffffff\"/>\
                 <stop offset=\"1\" stop-color=\"#000000\"/></linearGradient>\n"
            )
        }
        // The circular ones: the fading picture's disc is the box's inscribed
        // ellipse, so the ramp runs out from the middle along both half-axes at
        // once. SVG has no ellipse for a radial gradient, but it has the
        // transform that turns a circle into one.
        Fading::Circle { solid } => {
            radial_ramp(gid, cx, cy, w, h, &[(0.0, true), (solid, true)])
        }
        // The ring: opaque at `solid`, gone at the edge, and gone again on the
        // way in — the library's three inner stops (21.25bp, 23.125bp, 25bp)
        // over its 25bp radius.
        Fading::Ring { solid } => {
            let mid = 0.5 * (solid + 1.0);
            radial_ramp(
                gid,
                cx,
                cy,
                w,
                h,
                &[(0.0, false), (solid, false), (mid, true)],
            )
        }
    };
    // The region is the box with half its larger side added all round, and the
    // rect in it is the same: the ramp is pinned to the box by the gradient's
    // own two ends, so a rect larger than the box paints nothing new — but a
    // stroke's half-width and a tip's barbs reach past the ink box, and the
    // region is what drops everything outside it. The two-pixel floor keeps a
    // flat box (a straight line's) from clipping its own stroke.
    let m = (0.5 * w.max(h)).max(2.0);
    let (rx, ry) = (b.min.x - m, -b.max.y - m);
    let (rw, rh) = (w + 2.0 * m, h + 2.0 * m);
    let mask = format!(
        "<mask id=\"{id}\" maskUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" \
         width=\"{}\" height=\"{}\">\
         <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#{gid})\"/>\
         </mask>\n",
        fmt(rx),
        fmt(ry),
        fmt(rw),
        fmt(rh),
        fmt(rx),
        fmt(ry),
        fmt(rw),
        fmt(rh)
    );
    (mask, gradient)
}

/// A radial ramp inside a mask: white where the ink stays, black where it goes.
///
/// The stops are fractions of the box's half-width, so the gradient is written
/// in its own unit circle (`r="1"`) and the `gradientTransform` hands that
/// circle the box's two half-axes. A circular fading is therefore an ellipse on
/// a box that is not square, which is what PGF's fit does to it.
fn radial_ramp(
    gid: &str,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    stops: &[(f32, bool)],
) -> String {
    let mut out = format!(
        "<radialGradient id=\"{gid}\" gradientUnits=\"userSpaceOnUse\" \
         cx=\"0\" cy=\"0\" r=\"1\" gradientTransform=\"translate({} {}) scale({} {})\">",
        fmt(cx),
        fmt(cy),
        fmt(0.5 * w),
        fmt(0.5 * h)
    );
    for (at, kept) in stops {
        out.push_str(&format!(
            "<stop offset=\"{}\" stop-color=\"{}\"/>",
            fmt(*at),
            if *kept { "#ffffff" } else { "#000000" }
        ));
    }
    out.push_str("<stop offset=\"1\" stop-color=\"#000000\"/></radialGradient>\n");
    out
}

fn paint(style: &Style, defs: &mut String) -> String {
    let mut attrs = String::new();
    match style.fill {
        Some(Paint::Solid(c)) => attrs.push_str(&format!("fill=\"{}\"", c.hex())),
        Some(Paint::Shade { top, bottom, angle }) => {
            // The gradient's axis inside the shape's own box: SVG's y grows
            // downwards, so zero degrees runs from the upper edge, where `top`
            // goes, to the lower one. The ends reach far enough out to cover the
            // box along that direction, which is why they are not always on its
            // edges: 45 degrees puts them on two opposite corners.
            let (x1, y1, x2, y2) = shade_line(angle);
            let id = format!("shade{}", defs.matches("<linearGradient").count());
            defs.push_str(&format!(
                "<linearGradient id=\"{id}\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">\
                 <stop offset=\"0\" stop-color=\"{}\"/>\
                 <stop offset=\"1\" stop-color=\"{}\"/></linearGradient>\n",
                top.hex(),
                bottom.hex()
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // A pattern is a paint server too: one `<pattern>` per use, named as it
        // is written, the way the gradients above are.
        Some(Paint::Pattern { tile, color }) => {
            let id = format!("pat{}", defs.matches("<pattern ").count());
            defs.push_str(&pattern_def(&id, tile, color));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // A fade is the one radial paint here: solid over the middle of the
        // shape's box, thinned to nothing at its edge. No `gradientUnits`, so
        // the box it is measured in is the element's own, which is what PGF's
        // fading is stretched over as well.
        Some(Paint::Fade(c)) => {
            let id = format!("fade{}", defs.matches("<radialGradient").count());
            let hex = c.hex();
            defs.push_str(&format!(
                "<radialGradient id=\"{id}\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\">\
                 <stop offset=\"0\" stop-color=\"{hex}\"/>\
                 <stop offset=\"{}\" stop-color=\"{hex}\"/>\
                 <stop offset=\"1\" stop-color=\"{hex}\" stop-opacity=\"0\"/>\
                 </radialGradient>\n",
                fmt(FADE_SOLID)
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        None => attrs.push_str("fill=\"none\""),
    }
    // Only a fill counts boundaries, so only a fill carries the rule. `nonzero`
    // is SVG's default and TikZ's; `evenodd` is TikZ's `even odd rule`.
    if style.fill.is_some() && style.fillrule == FillRule::EvenOdd {
        attrs.push_str(" fill-rule=\"evenodd\"");
    }
    if let Some(c) = style.stroke {
        attrs.push_str(&format!(
            " stroke=\"{}\" stroke-width=\"{}\"",
            c.hex(),
            fmt(style.width)
        ));
        if let Some(dash) = style.dash {
            // `stroke-dasharray` takes the same alternating list, in the same
            // units, so the numbers go across as they are. An odd count means
            // something different to SVG — it repeats the list twice to make it
            // even — which is why `Dash` refuses one.
            let parts: Vec<String> = dash.parts().iter().map(|p| fmt(*p)).collect();
            attrs.push_str(&format!(" stroke-dasharray=\"{}\"", parts.join(" ")));
            // `dash phase` says how far into the pattern the path starts, which
            // is what SVG's offset counts from too, so the number is not
            // negated: TikZ's 10pt and SVG's 10 put the same 10-length first
            // dash on the path.
            if style.dashphase != 0.0 {
                attrs.push_str(&format!(
                    " stroke-dashoffset=\"{}\"",
                    fmt(style.dashphase)
                ));
            }
        }
        match style.cap {
            // The cap only closes the two ends. A corner is a join, which is a
            // different question (`line join` in TikZ) and has its own answer
            // below. `butt` is SVG's default, written nowhere for the same
            // reason as the join type; TikZ calls the third one `rect`, SVG
            // `square`, and both mean half a width past the point.
            Cap::Butt => {}
            Cap::Round => attrs.push_str(" stroke-linecap=\"round\""),
            Cap::Rect => attrs.push_str(" stroke-linecap=\"square\""),
        }
        match style.join {
            // The join is SVG's default `miter` too, so the type is written
            // nowhere; the ceiling on the spike is not the same one. SVG stops
            // at four times the width, TikZ at ten (`miter limit`, initially
            // 10), and PGF's own SVG backend writes the ten out for exactly
            // this reason. Without it a five-point stroke on a sharp angle
            // would cut its tip off here and keep it there.
            Join::Miter => {
                attrs.push_str(&format!(
                    " stroke-miterlimit=\"{}\"",
                    fmt(style.miterlimit)
                ));
            }
            Join::Round => attrs.push_str(" stroke-linejoin=\"round\""),
            Join::Bevel => attrs.push_str(" stroke-linejoin=\"bevel\""),
        }
    }
    attrs
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::West => "start",
        Anchor::Center => "middle",
        Anchor::East => "end",
    }
}

/// The run's left and right edge, given the point `x` its anchor edge sits on.
fn span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

fn fmt(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The two ends of a linear gradient inside the shape's unit box, for a sweep
/// `angle` degrees clockwise from straight down.
///
/// A gradient at an angle has to reach across the whole box along that
/// direction or the first and last colours would stop short of two corners.
/// How far the unit square reaches in a direction is `|sin| + |cos|` of it: one
/// edge width for a sweep along an edge, `√2` corner to corner, and the axis
/// runs through the box's middle so both ends are the same distance out.
fn shade_line(angle: f32) -> (String, String, String, String) {
    let (sin, cos) = angle.to_radians().sin_cos();
    let reach = 0.5 * (sin.abs() + cos.abs());
    let at = |d: f32| fmt(0.5 + d);
    (
        at(-reach * sin),
        at(-reach * cos),
        at(reach * sin),
        at(reach * cos),
    )
}

/// One `<pattern>`: a tile the size PGF gives it, drawn in the pattern's colour.
///
/// The tile is PGF's own — a step, a little picture, its lower left corner on
/// the origin — and a millimetre is six logical pixels here (the figure's sixty
/// to the centimetre), a TeX point the same `60 × 2.54 ÷ 72.27` a line width
/// uses. The numbers below are the ones in `pgflibrarypatterns.code.tex`, with
/// `y` turned over by `down`: SVG's y grows downwards, and the flip is done in
/// the numbers rather than with a `scale(1 -1)` group because a `<pattern>`
/// whose tile starts at a negative `y` comes out empty in the browser this
/// project renders with. Starting the tile at `0` instead moves it a whole tile,
/// and a pavement cannot tell one tile from the next.
///
/// PGF declares each tile with a bounding box larger than its step, which is
/// how a dot on the tile's corner and a stroke on its edge come out whole: the
/// tile that owns them lets its ink spill into the neighbours. SVG clips a
/// pattern's content to the tile instead, so the picture is written at the four
/// corners of the tile — one copy per corner, the union over the lattice being
/// the picture PGF draws. A tile whose ink sits clear of its edges needs one
/// copy, and gets one.
fn pattern_def(id: &str, tile: Tile, color: Rgba) -> String {
    let (w, h, body) = match tile {
        // `dots`: a filled circle of half a point on a three-point lattice.
        Tile::Dots => {
            let step = 3.0 * PT;
            let down = |y: f32| step - y;
            let r = 0.5 * PT;
            let mut body = String::new();
            for (x, y) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                body.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
                    fmt(x),
                    fmt(down(y)),
                    fmt(r),
                    color.hex()
                ));
            }
            (step, step, body)
        }
        // `fivepointed stars`: a star of one millimetre's radius on a three
        // millimetre square, its five points at 18°, 162°, 306°, 90° and 234°
        // from the point one millimetre in from the tile's corner.
        Tile::Stars => {
            let step = 3.0 * MM;
            let down = |y: f32| step - y;
            let (c, r) = (MM, MM);
            let mut d = String::new();
            for (i, deg) in [18.0f32, 162.0, 306.0, 90.0, 234.0].into_iter().enumerate()
            {
                let (sin, cos) = deg.to_radians().sin_cos();
                d.push_str(&format!(
                    "{} {} {}",
                    if i == 0 { "M" } else { "L" },
                    fmt(c + r * cos),
                    fmt(down(c + r * sin))
                ));
            }
            d.push_str(" Z");
            (
                step,
                step,
                format!("<path d=\"{d}\" fill=\"{}\"/>", color.hex()),
            )
        }
        // `bricks`: two courses on a four-millimetre square, the joints of the
        // upper one over the middles of the lower one.
        Tile::Bricks => {
            let step = 4.0 * MM;
            let down = |y: f32| step - y;
            let pen = 0.8 * PT;
            let mut d = String::new();
            for (a, b) in [
                ((0.0, MM), (4.0 * MM, MM)),
                ((0.0, 3.0 * MM), (4.0 * MM, 3.0 * MM)),
                ((MM, 0.0), (MM, MM)),
                ((3.0 * MM, MM), (3.0 * MM, 3.0 * MM)),
                ((MM, 3.0 * MM), (MM, 4.0 * MM)),
            ] {
                d.push_str(&format!(
                    "M {} {} L {} {}",
                    fmt(a.0),
                    fmt(down(a.1)),
                    fmt(b.0),
                    fmt(down(b.1))
                ));
            }
            let mut body = String::new();
            for (dx, dy) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                body.push_str(&format!(
                    "<path transform=\"translate({} {})\" d=\"{d}\" fill=\"none\" \
                     stroke=\"{}\" stroke-width=\"{}\"/>",
                    fmt(dx),
                    fmt(dy),
                    color.hex(),
                    fmt(pen)
                ));
            }
            (step, step, body)
        }
        // `horizontal lines light blue`: the first of the two tiles that bring
        // their own colours — a hundred points wide and four high, filled with
        // two pale blue bands, the lower from 0 to 2.5pt and the upper from 2pt
        // to 4.5pt (`:201-217`). The upper band reaches half a point past the
        // tile, so the copy one tile down is what fills that half point here;
        // both bands span the full width, so no copy is needed sideways.
        Tile::LinesLightBlue => {
            let step = 4.0 * PT;
            let wide = 100.0 * PT;
            let down = |y: f32| step - y;
            // `blue!10` is the tone the tile calls its own (`Tile::backdrop`);
            // the upper band is `blue!15`, one notch deeper, which nothing else
            // needs to know. `color` is the pattern's alpha and nothing more —
            // a tile with its own colours has none to be given.
            let tint = |c: Rgba| Rgba::with_alpha(c.r, c.g, c.b, color.a);
            let lower = tint(tile.backdrop().expect("一块自带颜色的瓦片"));
            let upper = tint(Rgba::rgb(0.85, 0.85, 1.0));
            let band = |from: f32, to: f32, c: Rgba| {
                format!(
                    "<rect x=\"0\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                    fmt(down(to)),
                    fmt(wide),
                    fmt(to - from),
                    c.hex()
                )
            };
            let mut body = String::new();
            for dy in [0.0, step] {
                body.push_str(&format!("<g transform=\"translate(0 {})\">", fmt(dy)));
                body.push_str(&band(0.0, 2.5 * PT, lower));
                body.push_str(&band(2.0 * PT, 4.5 * PT, upper));
                body.push_str("</g>");
            }
            (wide, step, body)
        }
        // `crosshatch dots light steel blue`: light steel blue over the whole
        // eight-point square, then two pairs of dots — a pale one and, half a
        // point lower, a dark one, which is what makes them look pressed in
        // (`:246-262`). The dark tone is the library's `black!50!lightsteelblue`,
        // half of the backdrop. Everything sits inside the tile, so one copy
        // does.
        Tile::DotsLightSteelBlue => {
            let step = 8.0 * PT;
            let down = |y: f32| step - y;
            let steel = Rgba::with_alpha(0.6875, 0.765625, 0.8671875, color.a);
            let dark =
                Rgba::with_alpha(steel.r * 0.5, steel.g * 0.5, steel.b * 0.5, color.a);
            // `dark!10` and `dark!70`: that colour mixed with white.
            let mix = |c: Rgba, k: f32| {
                Rgba::with_alpha(
                    c.r * k + 1.0 - k,
                    c.g * k + 1.0 - k,
                    c.b * k + 1.0 - k,
                    color.a,
                )
            };
            let mut body = format!(
                "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                fmt(step),
                fmt(step),
                steel.hex()
            );
            // Two pairs of dots: the pale one first, the dark one half a point
            // above it.
            for (x, y) in [(2.0, 1.75), (6.0, 5.75)] {
                for (lift, c) in [(0.0, mix(dark, 0.10)), (0.5, mix(dark, 0.70))] {
                    body.push_str(&format!(
                        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
                        fmt(x * PT),
                        fmt(down((y + lift) * PT)),
                        fmt(PT),
                        c.hex()
                    ));
                }
            }
            (step, step, body)
        }
    };
    format!(
        "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" \
         width=\"{}\" height=\"{}\">{body}</pattern>\n",
        fmt(w),
        fmt(h)
    )
}

/// A TeX point and a millimetre in logical pixels: sixty to the centimetre,
/// the same scale a line width is written in.
const PT: f32 = 60.0 * 2.54 / 72.27;
/// A millimetre in logical pixels.
const MM: f32 = 6.0;

/// How much of a [`Paint::Fade`]'s box is solid before it starts to thin out.
///
/// `circle with fuzzy edge 15 percent` puts its two stops at 21.25bp and 25bp of
/// a 25bp radius, so the ramp is the last 15% of the way to the edge
/// (`libraries/pgflibraryfadings.code.tex:44-47`). The printed page agrees to
/// within a point: the manual's one shadow, on page 189, is solid to about
/// 0.86 of the box's half-width and gone by 0.96 (`DESIGN.md`, 「影子」).
const FADE_SOLID: f32 = 0.85;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
