use crate::{Item, P, Seg, Style, Subpath};

/// One command of a marker or arrow tip outline in its local frame.
///
/// The frame has its origin at the tip, the line running along `−x` behind it
/// and `+y` across to its left. The writer only places it; the shape is here.
#[derive(Clone, Copy, Debug)]
pub enum OutlineCommand {
    /// Start a new piece.
    Move(P),
    /// Straight on.
    Line(P),
    /// Cubic Bézier.
    Curve(P, P, P),
    /// Back to where the piece started.
    Close,
}

/// One local outline and frame shared by all centers in a scatter run.
#[derive(Clone, Debug)]
pub struct MarkerOutline {
    pub cmds: Vec<OutlineCommand>,
    pub style: Style,
    /// Half the length along the local horizontal axis.
    pub lx: f32,
    /// Anchor offset along that axis.
    pub ax: f32,
    /// Horizontal shear per unit of local height.
    pub slant: f32,
    /// Local horizontal direction in figure coordinates.
    pub ex: (f32, f32),
    /// Local vertical direction, including reflection.
    pub ey: (f32, f32),
}

impl MarkerOutline {
    pub fn at(&self, center: P) -> Item {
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
                OutlineCommand::Move(p) => {
                    if let Some(done) = cur.take() {
                        subpaths.push(done);
                    }
                    cur = Some(Subpath::new(map(p), Vec::new(), false));
                }
                OutlineCommand::Line(p) => {
                    if let Some(path) = cur.as_mut() {
                        path.segs.push(Seg::Line(map(p)));
                    }
                }
                OutlineCommand::Curve(a, b, p) => {
                    if let Some(path) = cur.as_mut() {
                        path.segs.push(Seg::Curve {
                            c1: map(a),
                            c2: map(b),
                            to: map(p),
                        });
                    }
                }
                OutlineCommand::Close => {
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
            style: self.style.clone(),
        }
    }
}
