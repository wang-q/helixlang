//! Resolve the same world-space regions as clips, retaining explicit closure.
use crate::compile::{Compiler, Diag, layout::bounds::subpaths_of};
use crate::{Item, P, Seg, Subpath, ir::FillRule};
use kurbo::{BezPath, ParamCurve, PathSeg, Point, Shape};
use linesweeper::topology::{BinaryWindingNumber, Topology};

impl Compiler<'_> {
    pub(in crate::compile) fn boolean_input(
        &mut self,
        name: &str,
        line: u32,
    ) -> Option<Item> {
        let item = self.region_named(name, line)?;
        if self.paths.get(name).is_some_and(|p| !p.geometry.closed)
            || matches!(self.regions.get(name),Some(Item::Path{subpaths,..}) if subpaths.iter().any(|s|!s.closed))
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("Boolean operand `{name}` must be closed"),
            });
            return None;
        }
        Some(item)
    }
}

const EPS: f64 = 1e-6;
fn input(item: &Item) -> Result<(BezPath, FillRule), String> {
    let xy = |p: P| Point::new(p.x.into(), p.y.into());
    let mut path = BezPath::new();
    for sub in subpaths_of(item).ok_or("Empty boolean operand")? {
        let mut part = BezPath::new();
        part.move_to(xy(sub.start));
        let mut last = sub.start;
        for seg in sub.segs {
            match seg {
                Seg::Line(p) => {
                    if p == last {
                        return Err("Zero-length boolean edge".into());
                    }
                    part.line_to(xy(p));
                    last = p;
                }
                Seg::Curve { c1, c2, to } => {
                    if c1 == last && c2 == last && to == last {
                        return Err("Zero-length boolean edge".into());
                    }
                    part.curve_to(xy(c1), xy(c2), xy(to));
                    last = to;
                }
            }
        }
        part.close_path();
        if !part.is_finite() || part.area().abs() <= EPS * EPS {
            return Err("Invalid or zero-area boolean contour".into());
        }
        let graph = Topology::<i32>::from_path(&part, EPS).map_err(|e| e.to_string())?;
        let mut degrees = std::collections::BTreeMap::new();
        for edge in graph.segment_indices() {
            for end in [edge.first_half(), edge.second_half()] {
                let count = degrees.entry(*graph.point(end)).or_insert(0);
                *count += 1;
                if *count > 2 {
                    return Err("Self-intersecting boolean contour".into());
                }
            }
        }
        path.extend(part);
    }
    Ok((path, item.style().ok_or("Missing region style")?.fillrule))
}

pub(in crate::compile) fn combine(
    op: &str,
    a: &Item,
    b: &Item,
) -> Result<Vec<Subpath>, String> {
    let test: fn(bool, bool) -> bool = match op {
        "union" => |a, b| a || b,
        "intersection" => |a, b| a && b,
        "difference" => |a, b| a && !b,
        "xor" => |a, b| a != b,
        _ => return Err(format!("Unknown boolean operation `{op}`")),
    };
    let inside = |w: i32, rule: FillRule| match rule {
        FillRule::EvenOdd => w % 2 != 0,
        FillRule::NonZero => w != 0,
    };
    // Use both winding numbers independently, as in CeTZ's boolean engine.
    let contours = std::panic::catch_unwind(|| {
        let (left, ra) = input(a)?;
        let (right, rb) = input(b)?;
        let graph = Topology::from_paths_binary(&left, &right, EPS)
            .map_err(|e| e.to_string())?;
        Ok::<_, String>(graph.contours(|w: &BinaryWindingNumber| {
            test(inside(w.shape_a, ra), inside(w.shape_b, rb))
        }))
    })
    .map_err(|_| "Boolean engine failed on degenerate geometry")??;
    let to_p = |p: Point| P::new(p.x as f32, p.y as f32);
    let mut out = vec![];
    for c in contours.contours() {
        // At tangencies the sweep can leave a sliver narrower than its tolerance.
        let bounds = c.path.bounding_box();
        if c.path.area().abs() <= EPS * bounds.width().max(bounds.height()).max(EPS) {
            continue;
        }
        let start = c
            .path
            .segments()
            .next()
            .ok_or("Empty boolean contour")?
            .start();
        let segs = c
            .path
            .segments()
            .map(|s| match s {
                PathSeg::Line(l) => Seg::Line(to_p(l.p1)),
                _ => {
                    let curve = s.to_cubic();
                    Seg::Curve {
                        c1: to_p(curve.p1),
                        c2: to_p(curve.p2),
                        to: to_p(curve.p3),
                    }
                }
            })
            .collect();
        out.push(Subpath::new(to_p(start), segs, true));
    }
    if out.is_empty() {
        return Err("Boolean result is empty".into());
    }
    Ok(out)
}
