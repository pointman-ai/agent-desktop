use super::*;

#[test]
fn a_tree_whose_page_may_be_missing_is_not_reported_complete_or_cut_short() {
    let answer = |missing, offscreen| {
        let result = snapshot::SnapshotResult {
            tree: crate::AccessibilityNode {
                ref_id: None,
                role: "window".into(),
                identity: Default::default(),
                presentation: Default::default(),
                children_count: None,
                subtree_truncated: false,
                children: Vec::new(),
            },
            refmap: crate::refs::RefMap::new(),
            owner: crate::SnapshotOwner::Window(crate::WindowInfo {
                id: "w-1".into(),
                title: "Fixture".into(),
                app: "Fixture".into(),
                pid: crate::ProcessId::new(1),
                process_instance: None,
                bounds: None,
                state: Default::default(),
            }),
            snapshot_id: None,
            complete: true,
            nodes_observed: 1,
            identity_unproven: None,
            page_may_be_missing: missing,
            offscreen_items_unread: offscreen,
        };
        format_snapshot_fields(&result, None, None).unwrap()
    };

    assert_eq!(answer(true, false)["complete"], false);
    assert_eq!(answer(true, false)["page_may_be_missing"], true);
    assert!(answer(true, false)["page_may_be_missing_reason"].is_string());
    assert!(answer(true, false).get("truncated").is_none());
    assert_eq!(answer(false, false)["complete"], true);
    assert!(answer(false, false).get("page_may_be_missing").is_none());
    let unread = answer(false, true);
    assert_eq!(unread["complete"], false);
    assert_eq!(unread["truncated"], true);
    assert_eq!(unread["offscreen_items_unread"], true);
}
