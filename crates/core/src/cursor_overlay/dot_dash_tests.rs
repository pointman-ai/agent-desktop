use super::super::{CursorMotion, CursorMotionProfile, CursorPose};
use super::*;

const START: Point = Point { x: 100.0, y: 400.0 };
const END: Point = Point { x: 500.0, y: 100.0 };

fn motion(start: Point, destination: Point) -> CursorMotion {
    let mut profile = CursorMotionProfile::default();
    profile.set_dot_dash(true);
    CursorMotion::shaped(start, destination, &profile, 0)
}

#[test]
fn it_folds_into_a_dot_flies_straight_and_opens_as_the_arrow() {
    let motion = motion(START, END);
    assert_eq!(motion.duration_ms(), DOT_DASH_MS);
    assert_eq!(motion.pose(0).point, START);
    assert_eq!((motion.pose(0).fold, motion.pose(0).dot), (0.0, 0.0));

    let flying = motion.pose(87);
    assert_eq!((flying.fold, flying.dot), (1.0, 1.0));
    assert!((flying.pull - STRETCH).abs() < 1e-9);
    assert!((flying.point.x - 300.0).abs() < 1e-9 && (flying.point.y - 250.0).abs() < 1e-9);
    assert!((flying.angle - (-300.0_f64).atan2(400.0)).abs() < 1e-9);

    let landed = motion.pose(150);
    assert_eq!(landed.point, END, "on the target halfway through");
    assert_eq!((landed.fold, landed.dot), (1.0, 1.0));
    assert!(landed.pull.abs() < 1e-9);
    assert_eq!(motion.pose(DOT_DASH_MS), CursorPose::still(END));
}

#[test]
fn the_arrow_never_jumps_in_size_between_frames() {
    let motion = motion(START, END);
    for ms in 1..=DOT_DASH_MS {
        let (before, after) = (motion.pose(ms - 1), motion.pose(ms));
        assert!((before.fold - after.fold).abs() < 0.05, "{ms} ms");
        assert!((before.dot - after.dot).abs() < 0.05, "{ms} ms");
    }
}

#[test]
fn a_move_that_goes_nowhere_keeps_the_arrow() {
    let motion = motion(END, END);
    for ms in 0..=motion.total_ms() {
        let pose = motion.pose(ms);
        assert_eq!((pose.fold, pose.dot, pose.pull), (0.0, 0.0, 0.0));
    }
}
