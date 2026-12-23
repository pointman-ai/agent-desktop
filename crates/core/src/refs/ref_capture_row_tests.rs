//! A ref with an element token, taken inside a row an app may reuse.

use super::test_support::{RuleAdapter, capture, node, resolve, tree_with};
use crate::adapter::{ActionOps, InputOps, NativeHandle, ObservationOps, SystemOps};
use crate::{
    AccessibilityNode, AdapterError, Deadline, ElementState, ErrorCode, IdentifierEvidence,
    LiveElement, LiveIdentity, LocatorField, RefEntry, RefMap,
};

fn tokened(role: &str, name: &str, token: &str) -> AccessibilityNode {
    let mut node = node(role, name);
    node.identity.retained_object = Some(format!("token:{token}"));
    node
}

fn row(name: &str, token: &str) -> AccessibilityNode {
    let mut row = tokened("row", name, token);
    row.presentation.available_actions = vec!["Click".into()];
    row.children = vec![tokened("button", "Delete", &format!("{token}-delete"))];
    row
}

fn group(name: &str, token: &str) -> AccessibilityNode {
    AccessibilityNode {
        role: "group".into(),
        ..row(name, token)
    }
}

fn delete_of(token: &str) -> RefEntry {
    delete_in(vec![row("Ann", "r1"), row("Bob", "r2")], token)
}

fn delete_in(nodes: Vec<AccessibilityNode>, token: &str) -> RefEntry {
    let tree = tree_with(nodes);
    super::test_support::capture_by(tree, |entry| {
        entry.identity.retained_object.as_deref() == Some(&format!("token:{token}-delete"))
    })
}

/// Every token still resolves; the row behind `r1` now reads `row_name`.
struct ReusedRows {
    row_name: LocatorField<String>,
}

impl ObservationOps for ReusedRows {
    fn resolve_element_strict(
        &self,
        entry: &RefEntry,
        _deadline: Deadline,
    ) -> Result<NativeHandle, AdapterError> {
        Ok(NativeHandle::new(entry.clone()))
    }

    fn get_live_element(
        &self,
        handle: &NativeHandle,
        _deadline: Deadline,
    ) -> Result<LiveElement, AdapterError> {
        let entry = handle.downcast_ref::<RefEntry>().expect("a saved entry");
        let token = entry.identity.retained_object.clone().expect("a token");
        Ok(LiveElement {
            identity: LiveIdentity {
                name: self.row_name.clone(),
                description: LocatorField::Absent,
                identifiers: IdentifierEvidence::absent().with_retained_object(token),
            },
            state: ElementState {
                role: entry.identity.role.clone(),
                states: Vec::new(),
                value: None,
                enabled: Some(true),
                hidden: Some(false),
                offscreen: Some(false),
            },
            states_complete: true,
            bounds: None,
            available_actions: Vec::new(),
        })
    }
}

impl ActionOps for ReusedRows {}
impl InputOps for ReusedRows {}
impl SystemOps for ReusedRows {}

fn resolve_when_row_reads(name: &str, entry: &RefEntry) -> Result<NativeHandle, AdapterError> {
    let adapter = ReusedRows {
        row_name: LocatorField::Known(name.into()),
    };
    super::resolve_saved_ref(&adapter, entry, Deadline::standard().unwrap(), None)
}

#[test]
fn a_ref_records_the_named_row_it_was_captured_in() {
    let entry = delete_of("r2");
    assert_eq!(entry.scope.row.len(), 1);
    assert_eq!(entry.scope.row[0].name.as_deref(), Some("Bob"));
    let outside = capture(tree_with(vec![tokened("button", "Add", "add")]), "Add");
    assert!(outside.scope.row.is_empty());
}

#[test]
fn a_ref_whose_row_now_holds_something_else_is_stale() {
    let entry = delete_of("r1");
    assert!(resolve_when_row_reads("Ann", &entry).is_ok());
    let error = resolve_when_row_reads("NEW", &entry)
        .err()
        .expect("the row was reused");
    assert_eq!(error.code, ErrorCode::StaleRef);
    assert!(!error.permits_retry_by_default(), "waiting does not help");
}

#[test]
fn a_ref_to_the_row_itself_is_stale_once_the_row_is_reused() {
    let entry = capture(tree_with(vec![row("Ann", "r1"), row("Bob", "r2")]), "Ann");
    assert_eq!(entry.identity.role, "row");
    assert!(resolve_when_row_reads("Ann", &entry).is_ok());
    let error = resolve_when_row_reads("NEW", &entry)
        .err()
        .expect("the row was reused");
    assert_eq!(error.code, ErrorCode::StaleRef);
    assert!(!error.permits_retry_by_default(), "waiting does not help");
}

#[test]
fn an_element_outside_any_row_may_change_its_name() {
    let play = capture(tree_with(vec![tokened("button", "Play", "play")]), "Play");
    assert!(resolve_when_row_reads("Pause", &play).is_ok());
}

#[test]
fn an_unnamed_row_leaves_the_token_rule_as_it_was() {
    let mut unnamed = row("", "r1");
    unnamed.identity.name = None;
    let entry = capture(tree_with(vec![unnamed]), "Delete");
    assert!(entry.scope.row.is_empty());
    assert!(resolve(&RuleAdapter::new(node("group", "Window")), &entry).is_ok());
}

#[test]
fn rows_survive_the_stored_form_and_are_written_once() {
    let mut map = RefMap::new();
    for _ in 0..3 {
        map.try_allocate(delete_of("r1")).unwrap();
    }
    let stored = serde_json::to_string(&map).unwrap();
    assert_eq!(stored.matches("\"token:r1\"").count(), 1, "{stored}");
    let loaded: RefMap = serde_json::from_str(&stored).unwrap();
    assert_eq!(loaded.get("@e2"), map.get("@e2"));
    assert_eq!(
        loaded.get("@e2").unwrap().scope.row[0].name.as_deref(),
        Some("Ann")
    );
}

#[test]
fn named_groups_side_by_side_are_rows() {
    let groups = || vec![group("Ann", "r1"), group("Bob", "r2")];
    let row_ref = capture(tree_with(groups()), "Ann");
    assert_eq!(row_ref.identity.role, "group");
    for entry in [delete_in(groups(), "r1"), row_ref] {
        assert!(resolve_when_row_reads("Ann", &entry).is_ok());
        let error = resolve_when_row_reads("NEW", &entry)
            .err()
            .expect("the group was reused");
        assert_eq!(error.code, ErrorCode::StaleRef);
        assert!(!error.permits_retry_by_default(), "waiting does not help");
    }
}

#[test]
fn a_lone_named_group_may_change_its_name() {
    let mut unnamed = group("", "r2");
    unnamed.identity.name = None;
    let nodes = vec![group("Inbox", "r1"), unnamed, tokened("button", "Add", "a")];
    let entry = delete_in(nodes, "r1");
    assert!(entry.scope.row.is_empty());
    assert!(resolve_when_row_reads("Inbox, 1 unread", &entry).is_ok());
}

#[test]
fn a_named_row_is_recorded_before_the_groups_inside_it() {
    let mut ann = row("Ann", "r1");
    ann.children = vec![group("Left", "g1"), group("Right", "g2")];
    let entry = delete_in(vec![ann, row("Bob", "r2")], "g1");
    assert_eq!(entry.scope.row[0].name.as_deref(), Some("Ann"));
}
