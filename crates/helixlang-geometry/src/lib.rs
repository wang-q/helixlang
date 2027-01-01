//! Geometry and measurement of resolved drawing instructions.
pub mod axis;
pub mod bounds;
pub mod geom;
pub mod palette;
mod path;
pub mod scatter;
pub mod units;

pub use bounds::bounds_of;
pub use font::Font;
pub use helixdraw_ir as ir;
pub use ir::{Bounds, P, Seg, Subpath, font};
pub use path::{mark, tips};
