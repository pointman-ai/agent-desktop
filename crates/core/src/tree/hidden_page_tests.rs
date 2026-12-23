use super::*;
use crate::adapter::{ActionOps, InputOps, ObservationOps, SystemOps};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// A renderer whose page publishes on walk `publishes_on`, if ever, in a
/// window that is out of sight until walk `shown_on`, if ever.
struct Page {
    publishes_on: u32,
    shown_on: u32,
    walks: AtomicU32,
    activations: AtomicU32,
}

const NEVER: u32 = u32::MAX;

/// What an adapter says of a page that has not published its tree yet.
pub(crate) fn not_published(out_of_sight: bool) -> crate::AdapterError {
    let mut error =
        crate::AdapterError::renderer_accessibility_activation_required("not published");
    error.details.as_mut().unwrap()[PAGE_HIDDEN] = serde_json::json!(out_of_sight);
    error
}

impl Page {
    fn new(publishes_on: u32, shown_on: u32) -> Self {
        Self {
            publishes_on,
            shown_on,
            walks: AtomicU32::new(0),
            activations: AtomicU32::new(0),
        }
    }
}

impl ObservationOps for Page {
    fn list_windows(
        &self,
        _filter: &crate::adapter::WindowFilter,
        _deadline: crate::Deadline,
    ) -> Result<Vec<crate::WindowInfo>, crate::AdapterError> {
        Ok(vec![window()])
    }

    fn observe_tree(
        &self,
        root: ObservationRoot<'_>,
        request: &ObservationRequest,
    ) -> Result<ObservedTree, crate::AdapterError> {
        if request.deadline.is_expired() {
            return Err(
                crate::AdapterError::timeout("Live locator deadline exhausted")
                    .with_details(serde_json::json!({ "kind": "locator_deadline_exhausted" })),
            );
        }
        let walk = self.walks.fetch_add(1, Ordering::SeqCst) + 1;
        if walk < self.publishes_on {
            return Err(not_published(walk < self.shown_on));
        }
        crate::adapter::observed_tree(
            &root,
            crate::AccessibilityNode {
                ref_id: None,
                role: "window".into(),
                identity: crate::NodeIdentity {
                    name: Some("Loaded".into()),
                    ..Default::default()
                },
                presentation: Default::default(),
                children_count: None,
                subtree_truncated: false,
                children: Vec::new(),
            },
        )
    }
}

impl ActionOps for Page {}
impl InputOps for Page {}

impl SystemOps for Page {
    fn acquire_interaction_lease(
        &self,
        deadline: crate::Deadline,
    ) -> Result<crate::InteractionLease, crate::AdapterError> {
        crate::InteractionLease::guarded(deadline, ())
    }

    fn activate_renderer_accessibility(
        &self,
        _process: crate::ProcessIdentity,
        _lease: &crate::InteractionLease,
    ) -> Result<(), crate::AdapterError> {
        self.activations.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

fn window() -> crate::WindowInfo {
    crate::WindowInfo {
        id: "w-1".into(),
        title: "Page".into(),
        app: "Page".into(),
        pid: crate::ProcessId::new(42),
        process_instance: Some("instance-1".into()),
        bounds: None,
        state: Default::default(),
    }
}

/// The answer, and how long it took.
fn observe(page: &Page) -> (Result<ObservedTree, AppError>, Duration) {
    let window = window();
    let deadline = crate::Deadline::after(3_000).unwrap();
    let request = ObservationRequest::snapshot(&crate::TreeOptions::default(), deadline)
        .validate()
        .unwrap();
    let started = crate::wait::deadline::now();
    let answer = observe_tree(page, ObservationRoot::Window(&window), &request, None);
    (answer, crate::wait::deadline::now() - started)
}

#[test]
fn a_page_out_of_sight_is_refused_long_before_the_deadline_and_after_activation() {
    let _clock = crate::wait::deadline::VirtualClock::freeze();
    let page = Page::new(NEVER, NEVER);

    let (answer, took) = observe(&page);

    let AppError::Adapter(error) = answer.unwrap_err() else {
        panic!("expected an adapter error");
    };
    assert_eq!(error.code, crate::ErrorCode::ActionFailed);
    assert_eq!(error.details.unwrap()["kind"], "page_not_drawn");
    assert_eq!(error.disposition, crate::DeliverySemantics::not_delivered());
    assert_eq!(took, HIDDEN_PAGE_WAIT);
    assert_eq!(page.activations.load(Ordering::SeqCst), 1);
}

#[test]
fn a_page_out_of_sight_that_still_publishes_is_read() {
    let _clock = crate::wait::deadline::VirtualClock::freeze();

    assert!(observe(&Page::new(4, NEVER)).0.is_ok());
}

#[test]
fn a_page_in_sight_keeps_the_whole_deadline() {
    let _clock = crate::wait::deadline::VirtualClock::freeze();

    let (answer, took) = observe(&Page::new(NEVER, 0));

    assert_eq!(answer.unwrap_err().code(), "TIMEOUT");
    assert!(took >= Duration::from_millis(3_000), "{took:?}");
}

#[test]
fn a_page_shown_while_it_is_waited_for_keeps_the_whole_deadline() {
    let _clock = crate::wait::deadline::VirtualClock::freeze();

    assert!(observe(&Page::new(9, 3)).0.is_ok());
}

/// A selector wait and a text wait for `name`; the page's one element is "Loaded".
fn waits(
    page: impl Fn() -> Page,
    name: &str,
    timeout_ms: u64,
) -> [Result<serde_json::Value, AppError>; 2] {
    let _home = crate::refs::refs_test_support::HomeGuard::new();
    let context = crate::context::CommandContext::default();
    let selector = crate::commands::wait_selector::WaitSelectorInput {
        query_raw: format!("window:{name}"),
        gone: false,
        app: Some("Page".into()),
        window_id: None,
        opts: Default::default(),
        timeout_ms,
    };
    let text = crate::commands::wait::WaitArgs {
        mode: crate::commands::wait::WaitModeArgs {
            text: Some(name.into()),
            ..Default::default()
        },
        predicate: crate::commands::wait::WaitPredicateArgs {
            predicate: None,
            value: None,
            action: None,
            count: None,
        },
        timeout_ms,
        app: Some("Page".into()),
    };
    let by_selector = {
        let _clock = crate::wait::deadline::VirtualClock::freeze();
        crate::commands::wait_selector::execute(selector, &page(), &context)
    };
    let _clock = crate::wait::deadline::VirtualClock::freeze();
    [
        by_selector,
        crate::commands::wait::execute(text, &page(), &context),
    ]
}

#[test]
fn a_wait_outlasts_a_page_that_is_shown_while_it_waits() {
    for answer in waits(|| Page::new(9, 8), "Loaded", 5_000) {
        assert!(answer.is_ok(), "{:?}", answer.unwrap_err());
    }
}

#[test]
fn a_wait_for_a_page_that_is_never_shown_times_out_and_says_why() {
    for timeout_ms in [5_000, 5_200] {
        for answer in waits(|| Page::new(NEVER, NEVER), "Loaded", timeout_ms) {
            let AppError::Adapter(error) = answer.unwrap_err() else {
                panic!("expected an adapter error");
            };
            assert_eq!(error.code, crate::ErrorCode::Timeout);
            let details = error.details.unwrap();
            assert_eq!(details["kind"], "wait_timeout");
            assert_eq!(details["last_error"]["kind"], "page_not_drawn", "{details}");
        }
    }
}

#[test]
fn a_wait_for_what_a_drawn_page_lacks_does_not_blame_the_window() {
    for answer in waits(|| Page::new(9, 8), "Missing", 5_000) {
        let AppError::Adapter(error) = answer.unwrap_err() else {
            panic!("expected an adapter error");
        };
        let details = error.details.unwrap();
        assert_eq!(details["kind"], "wait_timeout");
        assert_ne!(details["last_error"]["kind"], "page_not_drawn", "{details}");
    }
}
