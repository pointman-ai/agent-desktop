use super::*;

const DISPLAY: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 2000.0,
    height: 1000.0,
};
const PAGE: i64 = 7;

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn window(window_number: i64, bounds: Rect) -> StackWindow {
    StackWindow {
        pid: 1,
        window_number,
        bounds,
        visible: true,
        alpha: 1.0,
        layer: 0,
    }
}

/// Whether a page at `bounds` is out of sight behind windows at `fronts`.
fn hidden_behind(bounds: Rect, fronts: &[Rect]) -> bool {
    let mut stack: Vec<_> = (100..)
        .zip(fronts)
        .map(|(number, front)| window(number, *front))
        .collect();
    stack.push(window(PAGE, bounds));
    out_of_sight(PAGE, bounds, &stack, &[DISPLAY])
}

#[test]
fn a_window_with_nothing_in_front_is_in_sight() {
    assert!(!hidden_behind(rect(100.0, 100.0, 800.0, 600.0), &[]));
}

#[test]
fn a_window_under_a_larger_one_is_out_of_sight() {
    assert!(hidden_behind(
        rect(100.0, 100.0, 800.0, 600.0),
        &[rect(50.0, 50.0, 900.0, 700.0)]
    ));
}

#[test]
fn a_strip_that_shows_keeps_the_window_in_sight() {
    assert!(!hidden_behind(
        rect(100.0, 100.0, 800.0, 600.0),
        &[rect(141.0, 50.0, 900.0, 700.0)]
    ));
}

#[test]
fn two_windows_can_cover_it_together() {
    let page = rect(100.0, 100.0, 800.0, 600.0);
    let left = rect(0.0, 0.0, 500.0, 900.0);
    let right = rect(500.0, 0.0, 500.0, 900.0);
    assert!(hidden_behind(page, &[left, right]));
    assert!(!hidden_behind(page, &[left]));
    assert!(!hidden_behind(page, &[right]));
}

#[test]
fn a_hole_between_windows_keeps_it_in_sight() {
    let page = rect(100.0, 100.0, 300.0, 300.0);
    let around = [
        rect(100.0, 100.0, 300.0, 100.0),
        rect(100.0, 300.0, 300.0, 100.0),
        rect(100.0, 200.0, 100.0, 100.0),
        rect(300.0, 200.0, 100.0, 100.0),
    ];
    assert!(!hidden_behind(page, &around));
}

#[test]
fn the_part_past_the_edge_of_the_display_does_not_show() {
    assert!(hidden_behind(
        rect(1800.0, 100.0, 800.0, 600.0),
        &[rect(1700.0, 50.0, 300.0, 700.0)]
    ));
}

#[test]
fn windows_behind_it_and_invisible_ones_cover_nothing() {
    let bounds = rect(100.0, 100.0, 800.0, 600.0);
    let clear = StackWindow {
        alpha: 0.0,
        ..window(1, DISPLAY)
    };
    let stack = [clear, window(PAGE, bounds), window(2, DISPLAY)];
    assert!(!out_of_sight(PAGE, bounds, &stack, &[DISPLAY]));
}

#[test]
fn only_windows_below_the_dock_cover_it() {
    let bounds = rect(100.0, 100.0, 800.0, 600.0);
    let hidden_by = |layer| {
        let front = StackWindow {
            layer,
            ..window(1, DISPLAY)
        };
        out_of_sight(PAGE, bounds, &[front, window(PAGE, bounds)], &[DISPLAY])
    };
    assert!(
        hidden_by(0) && hidden_by(3),
        "a normal and a floating window"
    );
    assert!(
        !hidden_by(23),
        "Notification Center's, over the whole display"
    );
    assert!(!hidden_by(102), "the agent cursor's");
}

#[test]
fn a_window_that_is_not_on_screen_is_out_of_sight() {
    let bounds = rect(100.0, 100.0, 800.0, 600.0);
    assert!(out_of_sight(PAGE, bounds, &[], &[DISPLAY]));
}

#[test]
fn the_page_is_looked_for_in_the_middle_first_and_inside_the_window() {
    let bounds = rect(100.0, 100.0, 800.0, 600.0);
    let points = probe_points(bounds);
    assert_eq!((points[0].x, points[0].y), (500.0, 400.0));
    assert!(points.iter().all(|point| bounds.contains(point)));
}
