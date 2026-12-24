//! Path constructors store points and steps without resolving names or
//! walking a path. The compiler still sees the same path AST.

use super::{
    Graphic, Key, Stmt, Value, ast, coordinates, kind, shapes, string, take_key,
};
use crate::ast::{Coord, Leg, Value as OptionValue};

pub(super) const GRID_STEP: &str = "`grid` requires a number or a pair for its step. Use `| step(40)` or `| step([40,60])`.";

// The expression engine charges the returned record against a million
// work units. Repeated references to a shared list can exceed that budget
// before the host even returns. Check the expanded length before copying.
const MAX_POINTS: usize = 1_000_000;
fn point_limit() -> String {
    format!("Path point limit exceeded ({MAX_POINTS})")
}

// Flatten point arrays at the argument boundary only. A coordinate record,
// a segment and a single numeric point each occupy one slot.
pub(super) fn points(args: &[Value]) -> Result<Value, String> {
    let parts = args.iter().map(|arg| match arg {
        Value::List(list)
            if !list.is_empty()
                && kind(arg).is_none()
                && coordinates::is_collection(arg) =>
        {
            list.as_slice()
        }
        _ => std::slice::from_ref(arg),
    });
    let remaining = parts.clone().try_fold(MAX_POINTS, |remaining, part| {
        remaining.checked_sub(part.len()).ok_or_else(point_limit)
    })?;
    let mut points = Vec::with_capacity(MAX_POINTS - remaining);
    for part in parts {
        points.extend_from_slice(part);
    }
    Ok(Value::List(points.into()))
}

fn leg(name: &str) -> Option<Leg> {
    Some(match name {
        "hv" => Leg::Across,
        "vh" => Leg::Down,
        "sine" => Leg::Sin,
        "cosine" => Leg::Cos,
        _ => return None,
    })
}

pub(super) fn number(keys: &mut Vec<Key>, name: &str) -> Result<Option<f32>, String> {
    let Some(key) = take_key(keys, name) else {
        return Ok(None);
    };
    match key.value {
        Some(OptionValue::Num(n)) if (n as f32).is_finite() => Ok(Some(n as f32)),
        _ => Err(format!("`{name}` must be a finite number.")),
    }
}

fn coord(keys: &mut Vec<Key>, name: &str) -> Result<Option<Coord>, String> {
    let Some(key) = take_key(keys, name) else {
        return Ok(None);
    };
    match key.value {
        Some(OptionValue::Coord(p)) => Ok(Some(p)),
        _ => Err(format!("`{name}` requires a point.")),
    }
}

impl Graphic<'_> {
    pub(super) fn leg_target(&self) -> Result<Vec<Coord>, String> {
        if self.fields.len() != 1 {
            return Err(format!(
                "`{}` takes only a target point or array.",
                self.kind
            ));
        }
        let target = &self.fields["at"];
        if let Some(second) = kind(target) {
            return Err(format!(
                "A path segment cannot use both `{}` and `{second}`.",
                self.kind
            ));
        }
        coordinates::points(target.clone())
    }

    pub(super) fn path_points(&self) -> Result<(Vec<Coord>, Vec<Leg>), String> {
        let Value::List(items) = &self.fields["points"] else {
            return Err(format!("`{}` requires an array of points.", self.kind));
        };
        // A single step may also contain a whole list of targets.
        let mut count = items.len();
        if self.kind == "line" {
            for item in items {
                if kind(item).and_then(leg).is_some()
                    && let Some(target @ Value::List(points)) =
                        crate::vars::field(item, "at")
                    && coordinates::is_collection(target)
                {
                    count = count.saturating_add(points.len().saturating_sub(1));
                    if count > MAX_POINTS {
                        return Err(point_limit());
                    }
                }
            }
        }
        let mut pts = Vec::with_capacity(count);
        let mut steps = vec![];
        for item in items {
            if let Some(name) = kind(item)
                && let Some(step) = leg(name)
            {
                if self.kind != "line" {
                    return Err(format!("`{name}` can be used only in `line`."));
                }
                if pts.is_empty() {
                    return Err(format!("`{name}` has no preceding coordinate."));
                }
                let targets = Graphic::read(item)?.leg_target()?;
                steps.push(step);
                steps.resize(steps.len() + targets.len() - 1, Leg::Line);
                pts.extend(targets);
            } else {
                if !pts.is_empty() {
                    steps.push(Leg::Line);
                }
                if matches!(item, Value::List(values) if values.is_empty()) {
                    return Err("Expected a nonempty array of points".into());
                }
                pts.push(
                    coordinates::point(item)
                        .map_err(|e| format!("Point {}: {e}", pts.len() + 1))?,
                );
            }
        }
        let n = pts.len();
        match self.kind {
            "curve" if n < 4 || (n - 1) % 3 != 0 => Err(format!(
                "`curve` requires four coordinates, then three more per segment. Found {n}."
            )),
            "line" if matches!(pts.first(), Some(Coord::Turn { .. })) => {
                Ok((pts, steps))
            }
            _ if n < 2 => Err(format!(
                "`{}` requires at least two coordinates. Found {n}.",
                self.kind
            )),
            _ => Ok((pts, steps)),
        }
    }

    pub(super) fn pair(&self) -> Result<(Coord, Coord), String> {
        Ok((
            coordinates::point(&self.fields["a"])?,
            coordinates::point(&self.fields["b"])?,
        ))
    }

    pub(super) fn names(&self) -> Result<(&str, &str), String> {
        match (&self.fields["a"], &self.fields["b"]) {
            (Value::Text(a), Value::Text(b)) if !a.is_empty() && !b.is_empty() => {
                Ok((a, b))
            }
            _ => Err(format!("`{}` requires two nonempty text names.", self.kind)),
        }
    }

    pub(super) fn path(&self, mut keys: Vec<Key>, line: u32) -> Result<Stmt, String> {
        Ok(match self.kind {
            "line" => {
                let (pts, steps) = self.path_points()?;
                let closed = take_key(&mut keys, "close").is_some();
                Stmt::Line {
                    pts,
                    steps,
                    closed,
                    keys,
                    line,
                }
            }
            "curve" => Stmt::Curve {
                pts: self.path_points()?.0,
                keys,
                line,
            },
            "spline" => {
                let (pts, _) = self.path_points()?;
                for (key, reason) in [
                    ("corner", "has no straight corner to round"),
                    ("wave", "has no straight chord for `wave`"),
                ] {
                    if self.fields.contains_key(key) {
                        return Err(format!(
                            "`{key}` cannot be used with `spline`. A spline {reason}."
                        ));
                    }
                }
                let closed = take_key(&mut keys, "close").is_some();
                Stmt::Spline {
                    pts,
                    closed,
                    keys,
                    line,
                }
            }
            "bend" => {
                let (from, to) = self.pair()?;
                let angle = number(&mut keys, "angle")?;
                let out = number(&mut keys, "out")?;
                let far = number(&mut keys, "in")?;
                if angle.is_some() && (out.is_some() || far.is_some()) {
                    return Err("`bend` accepts either `angle` or `out` / `in`. Using both is ambiguous.".into());
                }
                let out_deg = out.or(angle).unwrap_or(30.);
                let in_deg = far.unwrap_or(180. - out_deg);
                let loose = number(&mut keys, "looseness")?.unwrap_or(1.);
                let loose_out = number(&mut keys, "outloose")?.unwrap_or(loose);
                let loose_in = number(&mut keys, "inloose")?.unwrap_or(loose);
                let min_dist = number(&mut keys, "mindist")?.unwrap_or(0.);
                for (n, key) in [
                    (loose, "looseness"),
                    (loose_out, "outloose"),
                    (loose_in, "inloose"),
                    (min_dist, "mindist"),
                ] {
                    if n < 0. {
                        return Err(format!("`bend` `{key}` cannot be negative."));
                    }
                }
                Stmt::Bend {
                    from,
                    to,
                    out_deg,
                    in_deg,
                    loose_out,
                    loose_in,
                    min_dist,
                    keys,
                    line,
                }
            }
            "parabola" => {
                let (from, to) = self.pair()?;
                let apex = coord(&mut keys, "apex")?;
                let at = number(&mut keys, "bendpos")?;
                let height = number(&mut keys, "height")?;
                if apex.is_some() && (at.is_some() || height.is_some()) {
                    return Err(
                        "`parabola` cannot combine `apex` with `bendpos` or `height`."
                            .into(),
                    );
                }
                let at = at.unwrap_or(if height.is_some() { 0.5 } else { 0. });
                if !(0.0..=1.0).contains(&at) {
                    return Err(format!(
                        "`parabola` `bendpos` must be in `0..=1`. Found {at}."
                    ));
                }
                Stmt::Parabola {
                    from,
                    to,
                    apex,
                    at,
                    height: height.unwrap_or(0.),
                    keys,
                    line,
                }
            }
            "brace" => {
                let (from, to) = self.pair()?;
                let amp = number(&mut keys, "amp")?.unwrap_or(10.);
                let aspect = number(&mut keys, "aspect")?.unwrap_or(0.5);
                let mirror = take_key(&mut keys, "mirror").is_some();
                if amp <= 0. {
                    return Err("`brace` `amp` must be greater than zero.".into());
                }
                if !(0.0..=1.0).contains(&aspect) {
                    return Err("`brace` `aspect` must be in `0..=1`.".into());
                }
                Stmt::Brace {
                    from,
                    to,
                    amp,
                    aspect,
                    mirror,
                    keys,
                    line,
                }
            }
            "arc" | "wedge" => {
                let center = coord(&mut keys, "center")?;
                let mut param = |name: &str| {
                    number(&mut keys, name)?.ok_or_else(|| {
                        format!("`{}` requires numeric `{name}`.", self.kind)
                    })
                };
                let from = param("from")?;
                let to = param("to")?;
                if self.kind == "arc" {
                    let r = param("r")?;
                    if r <= 0. {
                        return Err("`arc` `r` must be positive.".into());
                    }
                    Stmt::Arc {
                        center,
                        r,
                        from,
                        to,
                        keys,
                        line,
                    }
                } else {
                    let center = center.ok_or("`wedge` requires a center.")?;
                    let inner = param("inner")?;
                    let outer = param("outer")?;
                    if inner < 0. {
                        return Err("`wedge` `inner` cannot be negative.".into());
                    }
                    if inner >= outer {
                        return Err(
                            "`wedge` `inner` must be smaller than `outer`.".into()
                        );
                    }
                    Stmt::Wedge {
                        center,
                        inner,
                        outer,
                        from,
                        to,
                        keys,
                        line,
                    }
                }
            }
            "grid" => {
                let (a, b) = self.pair()?;
                let step = match take_key(&mut keys, "step").and_then(|k| k.value) {
                    Some(OptionValue::Num(n)) => (n as f32, n as f32),
                    Some(OptionValue::Coord(Coord::Abs(x, y))) => (x, y),
                    _ => {
                        return Err(GRID_STEP.into());
                    }
                };
                Stmt::Grid {
                    a,
                    b,
                    step,
                    keys,
                    line,
                }
            }
            "meet" => {
                let (a, b) = self.names()?;
                let name = shapes::declared_name(&mut keys, "meet")?;
                let take = take_key(&mut keys, "take")
                    .map(|key| {
                        if let Some(OptionValue::Ident(word)) = key.value
                            && let Some(direction) = ast::dir_of(&word)
                        {
                            return Ok(direction);
                        }
                        Err("`take_side` requires `above`, `below`, `left`, or `right`.")
                    })
                    .transpose()?;
                if let Some(key) = keys.first() {
                    return Err(format!(
                        "`meet` accepts only `take_side` and `name`. Unexpected option `{}`.",
                        key.name
                    ));
                }
                Stmt::Meet {
                    a: Coord::Named(a.into()),
                    b: Coord::Named(b.into()),
                    take,
                    name,
                    line,
                }
            }
            "boolean" => {
                let (a, b) = self.names()?;
                let op = string(&self.fields["op"])?;
                ast::boolean_operation(op)?;
                Stmt::Boolean {
                    op: op.into(),
                    a: a.into(),
                    b: b.into(),
                    keys,
                    line,
                }
            }
            _ => unreachable!("expected a path"),
        })
    }
}
