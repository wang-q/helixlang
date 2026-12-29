//! SVG path data only. Resolve relative coordinates before the group transform.
use crate::{P, Seg, Subpath, geom};

type Result<T> = std::result::Result<T, (usize, &'static str)>;

struct Reader<'a> {
    data: &'a str,
    pos: usize,
    comma: bool,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.data.as_bytes().get(self.pos).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn separator(&mut self) {
        self.space();
        if self.comma && self.peek() == Some(b',') {
            self.pos += 1;
            self.space();
        }
        self.comma = true;
    }

    fn flag(&mut self) -> Result<bool> {
        self.separator();
        match self.peek() {
            Some(b @ (b'0' | b'1')) => {
                self.pos += 1;
                Ok(b == b'1')
            }
            _ => Err((self.pos, "expected an arc flag (0 or 1)")),
        }
    }

    fn digits(&mut self) -> bool {
        let start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        self.pos != start
    }

    fn sign(&mut self) {
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.pos += 1;
        }
    }

    fn number(&mut self) -> Result<f32> {
        self.separator();
        let start = self.pos;
        self.sign();
        let mut digits = self.digits();
        if self.peek() == Some(b'.') {
            self.pos += 1;
            digits |= self.digits();
        }
        if !digits {
            return Err((start, "expected a number"));
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            self.sign();
            if !self.digits() {
                return Err((self.pos, "expected exponent digits"));
            }
        }
        self.data[start..self.pos]
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or((start, "expected a finite number"))
    }

    fn point(&mut self, base: P) -> Result<P> {
        Ok(base.shifted(self.number()?, self.number()?))
    }
}

pub(crate) fn parse(data: &str) -> Result<Vec<Subpath>> {
    let mut r = Reader {
        data,
        pos: 0,
        comma: false,
    };
    let mut paths = Vec::new();
    let mut at = P::new(0., 0.);
    let mut start = at;
    let mut segs = Vec::new();
    let mut command = b' ';
    let mut cubic = None;
    let mut quadratic = None;
    r.space();
    if !matches!(r.peek(), Some(b'M' | b'm')) {
        return Err((r.pos, "expected an initial M or m"));
    }
    loop {
        r.space();
        let Some(next) = r.peek() else { break };
        let offset = r.pos;
        if next.is_ascii_alphabetic() {
            command = next;
            r.pos += 1;
            r.comma = false;
        } else if command == b' ' {
            return Err((offset, "expected a command after closepath"));
        }
        let relative = command.is_ascii_lowercase();
        let base = if relative { at } else { P::new(0., 0.) };
        let prev_cubic = cubic.take();
        let prev_quad = quadratic.take();
        let reflect = |p: P| at.shifted(at.x - p.x, at.y - p.y);
        let before = segs.len();
        match command.to_ascii_uppercase() {
            b'M' | b'Z' => {
                let closed = command.eq_ignore_ascii_case(&b'Z');
                if !segs.is_empty() {
                    paths.push(Subpath::new(start, std::mem::take(&mut segs), closed));
                }
                if closed {
                    command = b' ';
                } else {
                    start = r.point(base)?;
                    command = if relative { b'l' } else { b'L' };
                }
                at = start;
            }
            b'L' => segs.push(Seg::Line(r.point(base)?)),
            b'H' => segs.push(Seg::Line(P::new(base.x + r.number()?, at.y))),
            b'V' => segs.push(Seg::Line(P::new(at.x, base.y + r.number()?))),
            b'C' | b'S' => {
                let c1 = if command.eq_ignore_ascii_case(&b'S') {
                    prev_cubic.map_or(at, reflect)
                } else {
                    r.point(base)?
                };
                let c2 = r.point(base)?;
                let to = r.point(base)?;
                cubic = Some(c2);
                segs.push(Seg::Curve { c1, c2, to });
            }
            b'Q' | b'T' => {
                let control = if command.eq_ignore_ascii_case(&b'T') {
                    prev_quad.map_or(at, reflect)
                } else {
                    r.point(base)?
                };
                let to = r.point(base)?;
                quadratic = Some(control);
                // CeTZ bezier.typ:180, two thirds of each leg toward the control.
                let handle = |p: P| {
                    p.shifted(
                        (control.x - p.x) * (2. / 3.),
                        (control.y - p.y) * (2. / 3.),
                    )
                };
                segs.push(Seg::Curve {
                    c1: handle(at),
                    c2: handle(to),
                    to,
                });
            }
            b'A' => {
                let radii = P::new(r.number()?.abs(), r.number()?.abs());
                let angle = r.number()?;
                let large = r.flag()?;
                let sweep = r.flag()?;
                let to = r.point(base)?;
                arc(&mut segs, at, to, radii, angle, large, sweep);
            }
            _ => return Err((offset, "unknown command")),
        }
        for seg in segs.iter().skip(before) {
            at = match *seg {
                Seg::Line(p) => p,
                Seg::Curve { c1, c2, to } => {
                    if !crate::ir::point_is_finite(c1) || !crate::ir::point_is_finite(c2)
                    {
                        return Err((offset, "non-finite control point"));
                    }
                    to
                }
            };
        }
        if !crate::ir::point_is_finite(at) {
            return Err((offset, "non-finite coordinate"));
        }
    }
    if !segs.is_empty() {
        paths.push(Subpath::new(start, segs, false));
    }
    if paths.is_empty() {
        return Err((r.pos, "no drawable segments"));
    }
    Ok(paths)
}

// PGF pgfpatharcto (pgfcorepathconstruct.code.tex:460), SVG F.6.5.
// Normalize the ellipse and solve for the centre in the unit circle.
fn arc(
    segs: &mut Vec<Seg>,
    from: P,
    to: P,
    radii: P,
    angle: f32,
    large: bool,
    sweep: bool,
) {
    if from == to {
        return;
    }
    if radii.x == 0. || radii.y == 0. {
        segs.push(Seg::Line(to));
        return;
    }
    let (sin, cos) = f64::from(angle % 360.).to_radians().sin_cos();
    let (rx, ry) = (f64::from(radii.x), f64::from(radii.y));
    let dx = (f64::from(from.x) - f64::from(to.x)) * 0.5;
    let dy = (f64::from(from.y) - f64::from(to.y)) * 0.5;
    let x = (cos * dx + sin * dy) / rx;
    let y = (-sin * dx + cos * dy) / ry;
    let length = x.hypot(y);
    let scale = length.max(1.);
    let half = length.min(1.);
    // Keep the exact squared length of a quarter arc. Squaring the
    // rounded hypotenuse bends the tangent across a coordinate axis.
    let height = (1. - (x * x + y * y))
        .max(0.)
        .sqrt()
        .copysign(if large == sweep { -1. } else { 1. });
    // Unit vector from the centre to the start.
    let ux = x / scale - height * y / length;
    let uy = y / scale + height * x / length;
    let short = 2. * half.asin().to_degrees();
    let degrees = if large { 360. - short } else { short };
    let delta = if sweep { degrees } else { -degrees };
    // Rotate the unit arc onto that vector, then stretch and rotate the ellipse.
    let map = |p: P| {
        let a = f64::from(p.x) - 1.;
        let b = f64::from(p.y);
        let x = scale * rx * (ux * a - uy * b);
        let y = scale * ry * (uy * a + ux * b);
        P::new(
            (f64::from(from.x) + cos * x - sin * y) as f32,
            (f64::from(from.y) + sin * x + cos * y) as f32,
        )
    };
    let parts = geom::arc_cubics(P::new(0., 0.), 1., 0., delta as f32);
    for (i, (_, a, b, end)) in parts.iter().enumerate() {
        segs.push(Seg::Curve {
            c1: map(*a),
            c2: map(*b),
            to: if i + 1 == parts.len() { to } else { map(*end) },
        });
    }
}
