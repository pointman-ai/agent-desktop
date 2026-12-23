use super::*;

const COVERED: fn() -> bool = || true;
const VISIBLE: fn() -> bool = || false;

fn not_asked() -> bool {
    panic!("a window whose page was read must not pay for a look at what covers it")
}

#[test]
fn a_window_with_its_page_is_read_without_asking_whether_it_is_covered() {
    assert_eq!(verdict(false, false, false, not_asked), Verdict::Read);
}

#[test]
fn a_covered_window_that_must_have_a_page_is_refused_as_hidden() {
    let hidden = |hidden| Verdict::Activate { hidden };

    assert_eq!(verdict(true, true, false, COVERED), hidden(true));
    assert_eq!(verdict(true, true, false, VISIBLE), hidden(false));
}

#[test]
fn a_covered_browser_window_without_a_page_is_read_with_a_warning() {
    assert_eq!(verdict(false, true, false, COVERED), Verdict::MayLackPage);
    assert_eq!(verdict(false, true, true, COVERED), Verdict::MayLackPage);
}

#[test]
fn a_browser_window_in_sight_without_a_page_is_read_without_one() {
    assert_eq!(verdict(false, true, false, VISIBLE), Verdict::Read);
}

#[test]
fn a_native_panel_or_a_page_to_activate_keeps_its_wait() {
    let waits = Verdict::Activate { hidden: false };

    assert_eq!(verdict(true, true, true, not_asked), waits);
    assert_eq!(verdict(true, false, false, not_asked), waits);
}
