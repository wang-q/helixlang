//! Marks placed along a path: a small shape anchored at a point of the path.
//!
//! Each evaluated `mark` is placed along the path by arc length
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

/// A validated `mark` value, before the receiving path supplies its geometry and ink.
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
    /// Stroke width in logical pixels. Inherits the path's width when omitted.
    pub line_width: Option<f32>,
    /// Omitted for the shape default, `Some(None)` to disable filling.
    pub fill: Option<Option<Rgba>>,
    /// Omitted for the shape default, `Some(None)` to disable stroking.
    pub stroke: Option<Option<Rgba>>,
    pub shorten: Option<Shorten>,
}

/// The marks placed on one path and how much of the path they cut away.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    /// Items drawn on top of the path, in written order.
    pub items: Vec<Item>,
    /// Distance to remove from the path's start.
    pub trim_start: f32,
    /// Distance to remove from the path's end.
    pub trim_end: f32,
}

pub(crate) fn shape(name: &str, position: Position) -> Result<Spec, String> {
    let kind = parse_kind(name)?;
    Ok(Spec {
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
        line_width: None,
        fill: None,
        stroke: None,
        shorten: None,
    })
}

pub(crate) fn parse_kind(name: &str) -> Result<ShapeKind, String> {
    let name = name.trim();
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

/// Returns the outline, half length and anchor offset for path trimming.
pub(crate) fn at_point(
    spec: &Spec,
    style: &Style,
    hit: geom::Hit,
    opacity: f32,
) -> (Item, f32, f32) {
    let prepared = prepare(spec, style, hit.tangent, opacity);
    (prepared.at(hit.p), prepared.lx, prepared.ax)
}

/// One local outline and frame shared by all centers in a scatter run.
#[derive(Clone, Debug)]
pub(crate) struct Prepared {
    cmds: Vec<Cmd>,
    style: Style,
    lx: f32,
    ax: f32,
    slant: f32,
    ex: (f32, f32),
    ey: (f32, f32),
}

pub(crate) fn prepare(
    spec: &Spec,
    style: &Style,
    tangent: (f32, f32),
    opacity: f32,
) -> Prepared {
    // Only inherited stroke ink already includes the path's opacity.
    let fade = |c: Rgba| Rgba {
        a: c.a * opacity,
        ..c
    };
    let ink = style.stroke.unwrap_or_else(|| fade(palette::text()));
    let (length, width, inset) = shape_size(spec);
    let lx = length * 0.5;
    let ax = match spec.anchor {
        Anchor::Center => 0.0,
        Anchor::Tip => lx,
        Anchor::Base => -lx,
    };
    let ex = if spec.reversed {
        (-tangent.0, -tangent.1)
    } else {
        tangent
    };
    let left = (-ex.1, ex.0);
    let ey = if spec.flip { (-left.0, -left.1) } else { left };
    let cmds = outline(spec.kind, length, width, inset);
    let solid = is_solid(spec.kind);
    let fill = match spec.fill {
        Some(None) => None,
        Some(Some(c)) => Some(Paint::Solid(fade(c))),
        None if solid => Some(Paint::Solid(ink)),
        None => None,
    };
    let stroke = match spec.stroke {
        Some(None) => None,
        Some(Some(c)) => Some(fade(c)),
        None if solid => {
            if spec.line_width.is_some() {
                Some(ink)
            } else {
                None
            }
        }
        None => Some(ink),
    };
    let width = spec.line_width.unwrap_or(style.width);
    let mark_style = Style {
        stroke,
        fill,
        width,
        ..Style::default()
    };
    Prepared {
        cmds,
        style: mark_style,
        lx,
        ax,
        slant: spec.slant,
        ex,
        ey,
    }
}

impl Prepared {
    pub(crate) fn at(&self, center: P) -> Item {
        let (ax, ex, ey) = (self.ax, self.ex, self.ey);
        let map = |p: P| {
            let (mut x, y) = (p.x, p.y);
            x += self.slant * y;
            P::new(
                center.x + (x - ax) * ex.0 + y * ey.0,
                center.y + (x - ax) * ex.1 + y * ey.1,
            )
        };
        let mut subpaths: Vec<Subpath> = Vec::new();
        let mut cur: Option<Subpath> = None;
        for &cmd in &self.cmds {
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

        Item::Path {
            subpaths,
            style: self.style,
        }
    }
}

/// Places `specs` on `path`, returning the drawn items and any path trim.
///
/// Positions are measured on the path as written, before any trim this call
/// reports; the caller applies the trim to the host item.
pub(crate) fn place(
    path: &Path,
    style: &Style,
    specs: &[Spec],
    opacity: f32,
) -> Result<Placed, String> {
    let sampler = geom::PathSampler::new(path);
    let total = sampler.total;
    if !total.is_finite() || total <= 0.0 {
        return Err("`mark` requires a path with positive length".into());
    }
    let mut items = Vec::with_capacity(specs.len());
    let mut trim_start = None;
    let mut trim_end = None;
    for (i, spec) in specs.iter().enumerate() {
        let error = |msg: String| {
            if specs.len() > 1 {
                format!("{msg} in `mark` item {}", i + 1)
            } else {
                msg
            }
        };
        if path.closed && spec.shorten.is_some() {
            return Err(error(
                "A mark cannot shorten a closed path. It has no ends.".into(),
            ));
        }
        let distance = match spec.position {
            Position::Fraction(f) => f * total,
            Position::Length(d) if d > total => {
                return Err(error(format!(
                    "A mark at {d}px is past the path's end ({total}px)"
                )));
            }
            Position::Length(d) => d,
        };
        let hit = sampler.at_distance(distance).ok_or_else(|| {
            error("A mark cannot be placed on a path with no direction".into())
        })?;
        let (item, lx, ax) = at_point(spec, style, hit, opacity);
        items.push(item);
        if let Some(which) = spec.shorten {
            let direction = if spec.reversed { -1.0 } else { 1.0 };
            let center = distance - ax * direction;
            let (trim, end, cut) = match which {
                Shorten::Start => (&mut trim_start, "start", center + lx),
                Shorten::End => (&mut trim_end, "end", total - (center - lx)),
            };
            if trim.is_some() {
                return Err(error(format!(
                    "Only one mark may shorten the {end} of a path"
                )));
            }
            if cut < -1e-4 {
                return Err(error(format!(
                    "A mark at {distance}px cannot shorten the path's {end} by {}px",
                    -cut
                )));
            }
            *trim = Some(cut.max(0.0));
        }
    }
    let trim_start = trim_start.unwrap_or(0.0);
    let trim_end = trim_end.unwrap_or(0.0);
    if trim_start + trim_end >= total {
        return Err(format!(
            "Mark shortening removes {}px from a {}px path, leaving no path to draw",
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
