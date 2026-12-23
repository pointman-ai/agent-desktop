use std::time::{Duration, Instant};

use super::tests::{Desk, lease};
use super::*;
use crate::system::later_watch::LaterWatch;

const SETTLE: Duration = Duration::from_millis(400);

fn act(desk: &Desk, fails: bool) -> (Duration, Option<FrontPending>) {
    let lease = lease(desk);
    let watch = FrontWatch {
        target: FrontTarget::program("fixture"),
        settle: SETTLE,
        after_release: true,
    };
    let started = Instant::now();
    let (_, _, pending) =
        guarded_deferred(desk, InteractionPolicy::headless(), &lease, watch, |mark| {
            mark.dispatched();
            if fails {
                mark.failed();
            }
        })
        .unwrap();
    (started.elapsed(), pending)
}

#[test]
fn an_action_gives_the_lease_back_before_its_settle_has_run() {
    let (held, pending) = act(&Desk::new(true), false);
    assert!(held < SETTLE / 2, "the lease was held for {held:?}");
    assert!(pending.is_some());
}

#[test]
fn an_action_that_failed_settles_under_the_lease() {
    let (held, _) = act(&Desk::new(true), true);
    assert!(held >= SETTLE, "the watch ended after {held:?}");
}

#[test]
fn a_window_that_takes_the_focus_after_the_answer_is_given_back() {
    let desk = Desk::new(true);
    let (_, pending) = act(&desk, false);
    let later = LaterWatch::default();
    let started = Instant::now();
    let (answer, resolution) = pending.unwrap().run_around(&desk, Some(&later), || 7);
    let answered = started.elapsed();
    assert_eq!(answer, 7);
    assert_eq!(resolution.outcome, FrontOutcome::Clean);
    assert!(answered < SETTLE / 2, "the answer waited {answered:?}");
    assert!(later.is_waiting());
    desk.intrude();
    later.finish(&desk);
    assert_eq!(desk.calls(), ["keep_below new user", "give_back user"]);
    assert!(!later.is_waiting());
}

#[test]
fn a_watch_left_for_later_still_runs_its_whole_settle() {
    let desk = Desk::new(true);
    let started = Instant::now();
    let (_, pending) = act(&desk, false);
    let later = LaterWatch::default();
    pending.unwrap().run_around(&desk, Some(&later), || ());
    later.finish(&desk);
    assert!(started.elapsed() >= SETTLE - Duration::from_millis(20));
}
