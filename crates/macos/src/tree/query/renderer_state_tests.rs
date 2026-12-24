use super::*;

const YES: fn() -> bool = || true;
const NO: fn() -> bool = || false;

fn not_asked() -> bool {
    panic!("a walk that settles this must not pay for another look")
}

#[test]
fn a_window_with_its_page_is_read_without_asking_anything_else() {
    assert_eq!(
        verdict(false, false, false, not_asked, not_asked),
        Verdict::Read
    );
}

#[test]
fn a_covered_window_that_must_have_a_page_is_refused_as_hidden() {
    let hidden = |hidden| Verdict::Activate { hidden };

    assert_eq!(verdict(true, true, false, YES, YES), hidden(true));
    assert_eq!(verdict(true, true, false, YES, NO), hidden(false));
    assert_eq!(verdict(true, true, false, NO, not_asked), hidden(false));
}

#[test]
fn a_browser_window_without_a_page_always_warns_covered_or_not() {
    for native_content in [false, true] {
        assert_eq!(
            verdict(false, true, native_content, YES, not_asked),
            Verdict::MayLackPage
        );
    }
}

#[test]
fn an_application_that_draws_no_pages_is_read_without_a_warning() {
    assert_eq!(verdict(false, true, false, NO, not_asked), Verdict::Read);
}

#[test]
fn a_native_panel_or_a_page_to_activate_keeps_its_wait() {
    let waits = Verdict::Activate { hidden: false };

    assert_eq!(verdict(true, true, true, not_asked, not_asked), waits);
    assert_eq!(verdict(true, false, false, not_asked, not_asked), waits);
}
