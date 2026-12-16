//! Marks placed along a path: a small shape anchored at a point of the path.
//!
//! A mark is read from a quoted `mark=` spec, placed on the path's arc length
//! and emitted as ordinary IR items, so neither SVG nor PDF needs a new branch.

use crate::geom::{self, Path};
use crate::ir::{Item, P, Paint, Rgba, Seg, Style, Subpath};
use crate::palette;
use crate::tips::Cmd;

/// Which point of the mark sits on the path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The point in the direction of travel.
    Tip,
    /// The back of the shape.
    Base,
    /// The middle of the shape.
    Center,
}

/// How a mark shortens the path it sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shorten {
    /// Cut the path back from its start.
    Start,
    /// Cut the path back from its end.
    End,
}

/// Where along the path a mark sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Position {
    /// A fraction of the path's length, in `0..=1`.
    Fraction(f32),
    /// An absolute distance from the start, in logical pixels.
    Length(f32),
}

/// The outline a mark name selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Circle,
    Square,
    Diamond,
    Bar,
    Triangle,
    Stealth,
    Kite,
    Latex,
    To,
}

/// One parsed `mark=` value.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub position: Position,
    pub kind: ShapeKind,
    pub anchor: Anchor,
    pub reversed: bool,
    pub flip: bool,
    pub slant: f32,
    pub length: Option<f32>,
    pub width: Option<f32>,
    pub scale: f32,
    pub inset: Option<f32>,
    pub line: Option<f32>,
    pub fill: Option<Option<Rgba>>,
    pub stroke: Option<Option<Rgba>>,
    pub shorten: Option<Shorten>,
}

/// The marks placed on one path and how much of the path they cut away.
#[derive(Clone, Debug)]
pub struct Placed {
    /// Items drawn on top of the path, in written order.
    pub items: Vec<Item>,
    /// Distance to remove from the path's start.
    pub trim_start: f32,
    /// Distance to remove from the path's end.
    pub trim_end: f32,
}

/// Reads one quoted `mark=` value.
pub fn parse(spec: &str) -> Result<Spec, String> {
    let text = spec.trim();
    if text.is_empty() {
        return Err(
            "`mark=` needs a position and a shape, like `\"0.5:Circle\"`".into(),
        );
    }
    let Some((position, rest)) = text.split_once(':') else {
        return Err(format!(
            "`{spec}` is not a mark: write `<position>:<shape>`, like `\"0.5:Circle\"`"
        ));
    };
    let position = parse_position(position.trim())?;
    let (name, options) = split_options(rest.trim())?;
    let kind = parse_kind(name.trim())?;
    let mut mark = Spec {
        position,
        kind,
        anchor: Anchor::Center,
        reversed: false,
        flip: false,
        slant: 0.0,
        length: None,
        width: None,
        scale: 1.0,
        inset: None,
        line: None,
        fill: None,
        stroke: None,
        shorten: None,
    };
    for token in options {
        parse_option(&mut mark, &token)?;
    }
    if !mark.scale.is_finite() || mark.scale <= 0.0 {
        return Err(format!(
            "`scale=` in a mark must be a positive number, got `{}`",
            mark.scale
        ));
    }
    Ok(mark)
}

fn parse_position(text: &str) -> Result<Position, String> {
    let (body, position) = if let Some(body) = text.strip_suffix('%') {
        let f = number(body.trim(), "position")?;
        if !(0.0..=100.0).contains(&f) {
            return Err(format!(
                "A mark position in percent must be between 0% and 100%, got `{text}`"
            ));
        }
        return Ok(Position::Fraction(f / 100.0));
    } else if let Some(body) = text.strip_suffix("px") {
        (body.trim(), true)
    } else {
        (text, false)
    };
    let f = number(body, "position")?;
    if position {
        if f < 0.0 {
            return Err(format!(
                "A mark position in pixels cannot be negative, got `{text}`"
            ));
        }
        Ok(Position::Length(f))
    } else {
        if !(0.0..=1.0).contains(&f) {
            return Err(format!(
                "A mark fraction must be between 0 and 1, got `{text}`; write `{}px` for a distance",
                f * 100.0
            ));
        }
        Ok(Position::Fraction(f))
    }
}

fn split_options(text: &str) -> Result<(&str, Vec<String>), String> {
    let Some(open) = text.find('[') else {
        if text.trim().is_empty() {
            return Err("A mark needs a shape name, like `\"0.5:Circle\"`".into());
        }
        return Ok((text, Vec::new()));
    };
    if !text.trim_end().ends_with(']') {
        return Err("A mark option list opens with `[` and must end with `]`".into());
    }
    let close = text.rfind(']').unwrap();
    let name = &text[..open];
    if name.trim().is_empty() {
        return Err("A mark needs a shape name before `[`".into());
    }
    let inner = &text[open + 1..close];
    let mut options = Vec::new();
    for token in inner.split(|c: char| c == ',' || c.is_whitespace()) {
        let token = token.trim();
        if !token.is_empty() {
            options.push(token.to_string());
        }
    }
    Ok((name, options))
}

fn parse_kind(name: &str) -> Result<ShapeKind, String> {
    let lower = name.to_ascii_lowercase();
    Ok(match lower.as_str() {
        "circle" => ShapeKind::Circle,
        "square" | "box" => ShapeKind::Square,
        "diamond" => ShapeKind::Diamond,
        "bar" | "|" => ShapeKind::Bar,
        "triangle" => ShapeKind::Triangle,
        "stealth" => ShapeKind::Stealth,
        "kite" => ShapeKind::Kite,
        "latex" => ShapeKind::Latex,
        "to" | ">" => ShapeKind::To,
        _ => {
            return Err(format!(
                "Unknown mark shape `{name}`: expected circle, square, diamond, bar, triangle, stealth, kite, latex, or to"
            ));
        }
    })
}

fn parse_option(mark: &mut Spec, token: &str) -> Result<(), String> {
    let Some((key, value)) = token.split_once('=') else {
        match token.to_ascii_lowercase().as_str() {
            "reversed" => {
                mark.reversed = !mark.reversed;
                return Ok(());
            }
            "flip" => {
                mark.flip = !mark.flip;
                return Ok(());
            }
            "shorten" => {
                set_shorten(mark, Shorten::End)?;
                return Ok(());
            }
            _ => {
                return Err(format!(
                    "Unknown mark option `{token}`: expected anchor, reversed, flip, slant, length, width, scale, inset, line, fill, stroke, or shorten"
                ));
            }
        }
    };
    let key_lower = key.to_ascii_lowercase();
    let value = value.trim();
    match key_lower.as_str() {
        "anchor" => {
            mark.anchor = match value.to_ascii_lowercase().as_str() {
                "tip" => Anchor::Tip,
                "base" => Anchor::Base,
                "center" => Anchor::Center,
                _ => {
                    return Err(format!(
                        "`anchor=` in a mark must be `tip`, `base`, or `center`, got `{value}`"
                    ));
                }
            };
        }
        "slant" => mark.slant = number(value, "slant")?,
        "length" => mark.length = Some(nonnegative(value, "length")?),
        "width" => mark.width = Some(nonnegative(value, "width")?),
        "scale" => {
            let s = number(value, "scale")?;
            if s <= 0.0 {
                return Err(format!(
                    "`scale=` in a mark must be positive, got `{value}`"
                ));
            }
            mark.scale = s;
        }
        "inset" => mark.inset = Some(nonnegative(value, "inset")?),
        "line" => mark.line = Some(nonnegative(value, "line")?),
        "fill" => mark.fill = Some(mark_color(key, value)?),
        "stroke" => mark.stroke = Some(mark_color(key, value)?),
        "shorten" => {
            let which = match value.to_ascii_lowercase().as_str() {
                "start" => Shorten::Start,
                "end" => Shorten::End,
                "none" => {
                    mark.shorten = None;
                    return Ok(());
                }
                _ => {
                    return Err(format!(
                        "`shorten=` in a mark must be `start`, `end`, or `none`, got `{value}`"
                    ));
                }
            };
            set_shorten(mark, which)?;
        }
        _ => {
            return Err(format!(
                "Unknown mark option `{key}`: expected anchor, reversed, flip, slant, length, width, scale, inset, line, fill, stroke, or shorten"
            ));
        }
    }
    Ok(())
}

fn set_shorten(mark: &mut Spec, which: Shorten) -> Result<(), String> {
    if mark.shorten.is_some() {
        return Err("A mark can shorten only one end of its path".into());
    }
    mark.shorten = Some(which);
    Ok(())
}

fn number(text: &str, key: &str) -> Result<f32, String> {
    text.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("`{key}=` in a mark needs a number, got `{text}`"))
}

fn nonnegative(text: &str, key: &str) -> Result<f32, String> {
    let v = number(text, key)?;
    if v < 0.0 {
        return Err(format!(
            "`{key}=` in a mark cannot be negative, got `{text}`"
        ));
    }
    Ok(v)
}

fn mark_color(key: &str, text: &str) -> Result<Option<Rgba>, String> {
    if text.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let (base, alpha) = match text.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (text, None),
    };
    let Some(mut color) = palette::get(base) else {
        return Err(format!("No color named `{base}` in mark option `{key}=`"));
    };
    if let Some(spec) = alpha {
        let a: f32 = spec
            .parse()
            .ok()
            .filter(|a| (0.0..=1.0).contains(a))
            .ok_or_else(|| {
                format!("`@{spec}` in a mark must be an opacity between 0 and 1")
            })?;
        color.a = a;
    }
    Ok(Some(color))
}

/// A fresh mark style with the host path's ink as its default paint.
fn shape_size(spec: &Spec) -> (f32, f32, f32) {
    let (base_len, base_wid, ratio, base_inset) = match spec.kind {
        ShapeKind::Circle => (8.0, 8.0, 1.0, 0.0),
        ShapeKind::Square => (8.0, 8.0, 1.0, 0.0),
        ShapeKind::Diamond => (10.0, 8.0, 0.8, 0.0),
        ShapeKind::Bar => (0.0, 10.0, 0.0, 0.0),
        ShapeKind::Triangle => (10.0, 7.5, 0.75, 0.0),
        ShapeKind::Stealth => (10.0, 7.5, 0.75, 3.25),
        ShapeKind::Kite => (10.0, 5.0, 0.5, 2.5),
        ShapeKind::Latex => (10.0, 7.5, 0.75, 0.0),
        ShapeKind::To => (10.0, 8.0, 0.8, 0.0),
    };
    let length = spec.length.unwrap_or(base_len);
    let width = spec.width.unwrap_or(match spec.kind {
        ShapeKind::Bar => base_wid,
        _ => {
            if spec.length.is_some() {
                length * ratio
            } else {
                base_wid
            }
        }
    });
    let inset = spec.inset.unwrap_or(match spec.kind {
        ShapeKind::Stealth => 0.325 * length,
        ShapeKind::Kite => 0.25 * length,
        _ => base_inset,
    });
    (
        length * spec.scale,
        width * spec.scale,
        inset.clamp(0.0, length).max(0.0) * spec.scale,
    )
}

fn outline(kind: ShapeKind, length: f32, width: f32, inset: f32) -> Vec<Cmd> {
    let lx = length * 0.5;
    let ly = width * 0.5;
    let mut cmds = Vec::new();
    match kind {
        ShapeKind::Circle => {
            let k = geom::KAPPA;
            cmds.push(Cmd::Move(P::new(lx, 0.0)));
            cmds.push(Cmd::Curve(
                P::new(lx, k * ly),
                P::new(k * lx, ly),
                P::new(0.0, ly),
            ));
            cmds.push(Cmd::Curve(
                P::new(-k * lx, ly),
                P::new(-lx, k * ly),
                P::new(-lx, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(-lx, -k * ly),
                P::new(-k * lx, -ly),
                P::new(0.0, -ly),
            ));
            cmds.push(Cmd::Curve(
                P::new(k * lx, -ly),
                P::new(lx, -k * ly),
                P::new(lx, 0.0),
            ));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Square => {
            cmds.push(Cmd::Move(P::new(-lx, -ly)));
            cmds.push(Cmd::Line(P::new(lx, -ly)));
            cmds.push(Cmd::Line(P::new(lx, ly)));
            cmds.push(Cmd::Line(P::new(-lx, ly)));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Diamond => {
            cmds.push(Cmd::Move(P::new(lx, 0.0)));
            cmds.push(Cmd::Line(P::new(0.0, ly)));
            cmds.push(Cmd::Line(P::new(-lx, 0.0)));
            cmds.push(Cmd::Line(P::new(0.0, -ly)));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Bar => {
            if ly > 0.0 {
                cmds.push(Cmd::Move(P::new(0.0, -ly)));
                cmds.push(Cmd::Line(P::new(0.0, ly)));
            }
        }
        ShapeKind::Triangle => {
            cmds.push(Cmd::Move(P::new(lx, 0.0)));
            cmds.push(Cmd::Line(P::new(-lx, ly)));
            cmds.push(Cmd::Line(P::new(-lx, -ly)));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Stealth => {
            cmds.push(Cmd::Move(P::new(lx, 0.0)));
            cmds.push(Cmd::Line(P::new(-lx, ly)));
            cmds.push(Cmd::Line(P::new(-lx + inset, 0.0)));
            cmds.push(Cmd::Line(P::new(-lx, -ly)));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Kite => {
            cmds.push(Cmd::Move(P::new(lx, 0.0)));
            cmds.push(Cmd::Line(P::new(-lx + inset, ly)));
            cmds.push(Cmd::Line(P::new(-lx, 0.0)));
            cmds.push(Cmd::Line(P::new(-lx + inset, -ly)));
            cmds.push(Cmd::Close);
        }
        ShapeKind::Latex => {
            // The flanks of the `Latex` tip, shifted so the silhouette centres
            // on zero: the tip is `+lx`, the back `-lx`.
            let ox = lx;
            cmds.push(Cmd::Move(P::new(-lx, ly)));
            cmds.push(Cmd::Curve(
                P::new(-0.55 * length + ox, 0.62 * ly),
                P::new(-0.3 * length + ox, 0.2 * ly),
                P::new(ox, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(-0.3 * length + ox, -0.2 * ly),
                P::new(-0.55 * length + ox, -0.62 * ly),
                P::new(-lx, -ly),
            ));
            cmds.push(Cmd::Close);
        }
        ShapeKind::To => {
            const BACK: f32 = 0.933_333_3;
            const KNEE: f32 = 0.2;
            let ox = lx;
            cmds.push(Cmd::Move(P::new(-lx, ly)));
            cmds.push(Cmd::Curve(
                P::new(-BACK * length + ox, 0.625 * ly),
                P::new(-KNEE * length + ox, 0.0625 * ly),
                P::new(ox, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(-KNEE * length + ox, -0.0625 * ly),
                P::new(-BACK * length + ox, -0.625 * ly),
                P::new(-lx, -ly),
            ));
        }
    }
    cmds
}

fn is_solid(kind: ShapeKind) -> bool {
    !matches!(kind, ShapeKind::Bar | ShapeKind::To)
}

/// Places `specs` on `path`, returning the drawn items and any path trim.
///
/// Positions are measured on the path as written, before any trim this call
/// reports; the caller applies the trim to the host item.
pub fn place(path: &Path, style: &Style, specs: &[Spec]) -> Result<Placed, String> {
    let total = geom::length(path);
    if !total.is_finite() || total <= 0.0 {
        return Err("`mark=` requires a path with positive length".into());
    }
    if path.closed && specs.iter().any(|s| s.shorten.is_some()) {
        return Err(
            "`shorten=` in a mark cannot shorten a closed path: it has no ends".into(),
        );
    }
    let ink = style.stroke.unwrap_or_else(palette::text);
    let mut items = Vec::new();
    let mut trim_start: Option<f32> = None;
    let mut trim_end: Option<f32> = None;
    for spec in specs {
        let distance = match spec.position {
            Position::Fraction(f) => f * total,
            Position::Length(d) => {
                if d > total + 1e-4 {
                    return Err(format!(
                        "A mark at {d}px is past the path's end ({total:.3}px)"
                    ));
                }
                d
            }
        };
        let hit = geom::at(path, distance / total).ok_or_else(|| {
            "A mark cannot be placed on a path with no direction".to_string()
        })?;
        let (length, width, inset) = shape_size(spec);
        let lx = length * 0.5;
        let ax = match spec.anchor {
            Anchor::Center => 0.0,
            Anchor::Tip => lx,
            Anchor::Base => -lx,
        };
        let ex = if spec.reversed {
            (-hit.tangent.0, -hit.tangent.1)
        } else {
            hit.tangent
        };
        let left = (-ex.1, ex.0);
        let ey = if spec.flip { (-left.0, -left.1) } else { left };
        let map = |p: P| {
            let (mut x, y) = (p.x, p.y);
            x += spec.slant * y;
            P::new(
                hit.p.x + (x - ax) * ex.0 + y * ey.0,
                hit.p.y + (x - ax) * ex.1 + y * ey.1,
            )
        };
        let cmds = outline(spec.kind, length, width, inset);
        let mut subpaths: Vec<Subpath> = Vec::new();
        let mut cur: Option<Subpath> = None;
        for cmd in cmds {
            match cmd {
                Cmd::Move(p) => {
                    if let Some(done) = cur.take() {
                        subpaths.push(done);
                    }
                    cur = Some(Subpath::new(map(p), Vec::new(), false));
                }
                Cmd::Line(p) => {
                    if let Some(path) = cur.as_mut() {
                        path.segs.push(Seg::Line(map(p)));
                    }
                }
                Cmd::Curve(a, b, p) => {
                    if let Some(path) = cur.as_mut() {
                        path.segs.push(Seg::Curve {
                            c1: map(a),
                            c2: map(b),
                            to: map(p),
                        });
                    }
                }
                Cmd::Close => {
                    if let Some(path) = cur.as_mut() {
                        path.closed = true;
                    }
                }
            }
        }
        if let Some(done) = cur {
            subpaths.push(done);
        }
        if subpaths.is_empty() {
            continue;
        }
        let solid = is_solid(spec.kind);
        let fill = match spec.fill {
            Some(None) => None,
            Some(Some(c)) => Some(Paint::Solid(c)),
            None if solid => Some(Paint::Solid(ink)),
            None => None,
        };
        let stroke = match spec.stroke {
            Some(None) => None,
            Some(Some(c)) => Some(c),
            None if solid => {
                if spec.line.is_some() {
                    Some(ink)
                } else {
                    None
                }
            }
            None => Some(ink),
        };
        let width = spec.line.unwrap_or(style.width);
        let mark_style = Style {
            stroke,
            fill,
            width,
            ..Style::default()
        };
        items.push(Item::Path {
            subpaths,
            style: mark_style,
        });
        if let Some(which) = spec.shorten {
            let direction = if spec.reversed { -1.0 } else { 1.0 };
            let base_shift = (-lx - ax) * direction;
            let base_distance = distance + base_shift;
            match which {
                Shorten::Start => {
                    if trim_start.is_some() {
                        return Err(
                            "Only one mark may shorten the start of a path".into()
                        );
                    }
                    if base_distance < -1e-4 {
                        return Err(format!(
                            "A mark at {distance:.3}px cannot shorten the path's start by {:.3}px",
                            -base_distance
                        ));
                    }
                    trim_start = Some(base_distance.max(0.0));
                }
                Shorten::End => {
                    if trim_end.is_some() {
                        return Err("Only one mark may shorten the end of a path".into());
                    }
                    let cut = total - base_distance;
                    if cut < -1e-4 {
                        return Err(format!(
                            "A mark at {distance:.3}px cannot shorten the path's end by {:.3}px",
                            -cut
                        ));
                    }
                    trim_end = Some(cut.max(0.0));
                }
            }
        }
    }
    let trim_start = trim_start.unwrap_or(0.0);
    let trim_end = trim_end.unwrap_or(0.0);
    if trim_start + trim_end >= total - 1e-4 {
        return Err(format!(
            "Mark shortening removes {:.3}px from a {:.3}px path, leaving no path to draw",
            trim_start + trim_end,
            total
        ));
    }
    Ok(Placed {
        items,
        trim_start,
        trim_end,
    })
}
