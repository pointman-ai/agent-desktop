use crate::Point;

/// One drawn frame of the cursor. `fold`, `dot`, `pull` and `angle` are zero for the plain arrow.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorPose {
    pub point: Point,
    pub ripple: f64,
    /// How far the arrow has shrunk into its tip: 1 is gone, below 0 is larger than at rest.
    pub fold: f64,
    /// The size of the dot drawn on the tip, from 0 to 1.
    pub dot: f64,
    /// How far the cursor is stretched along `angle`, as a fraction of its size.
    pub pull: f64,
    /// The direction of travel in radians, clockwise from rightwards.
    pub angle: f64,
}

impl CursorPose {
    pub const fn still(point: Point) -> Self {
        Self {
            point,
            ripple: 0.0,
            fold: 0.0,
            dot: 0.0,
            pull: 0.0,
            angle: 0.0,
        }
    }
}
