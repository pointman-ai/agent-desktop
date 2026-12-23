//! The dot-dash move: the arrow folds into a dot, the dot darts straight to the
//! target, and the arrow springs back out of it.

use super::CursorPose;
use crate::Point;

pub(super) const DOT_DASH_MS: u64 = 300;
const FOLDED: f64 = 0.133;
const DEPARTS: f64 = 0.08;
const ARRIVES: f64 = 0.5;
const STRETCH: f64 = 0.9;

/// The cursor at `t`, from 0 at the start of the move to 1 at its end.
pub(super) fn pose(start: &Point, destination: &Point, t: f64) -> CursorPose {
    if t >= 1.0 {
        return CursorPose::still(destination.clone());
    }
    let (dx, dy) = (destination.x - start.x, destination.y - start.y);
    let flight = ((t - DEPARTS) / (ARRIVES - DEPARTS)).clamp(0.0, 1.0);
    let at = ease_in_out(flight);
    let (fold, dot) = if t < ARRIVES {
        let folded = (t / FOLDED).clamp(0.0, 1.0);
        (folded, folded)
    } else {
        let open = (t - ARRIVES) / (1.0 - ARRIVES);
        (1.0 - spring(open), (1.0 - open * 1.8).max(0.0))
    };
    CursorPose {
        point: Point {
            x: start.x + dx * at,
            y: start.y + dy * at,
        },
        ripple: 0.0,
        fold,
        dot,
        pull: (std::f64::consts::PI * flight).sin() * STRETCH,
        angle: dy.atan2(dx),
    }
}

fn ease_in_out(v: f64) -> f64 {
    if v < 0.5 {
        4.0 * v.powi(3)
    } else {
        1.0 - (2.0 - 2.0 * v).powi(3) / 2.0
    }
}

fn spring(v: f64) -> f64 {
    if v <= 0.0 {
        return 0.0;
    }
    1.0 + 2.2 * (v - 1.0).powi(3) + 1.2 * (v - 1.0).powi(2)
}

#[cfg(test)]
#[path = "dot_dash_tests.rs"]
mod tests;
