use super::*;

#[test]
fn omitted_child_cannot_leave_its_parent_subtree_complete() {
    let mut request = ObservationRequest::snapshot(
        &agent_desktop_core::TreeOptions::default(),
        Deadline::after(1_000).unwrap(),
    );
    request.budget.max_nodes = 1;
    let mut traversal = LocatorTraversal::new(
        &request,
        crate::tree::TreeBuildContext::empty(false),
        Deadline::after(1000).unwrap(),
    );
    assert!(traversal.usage.claim_node());
    traversal.arena.add_handles(1);
    let mut read = ChildRead::empty(true);
    read.elements.push(AXElement(std::ptr::null_mut()));
    read.total_count = 1;

    let (children, complete) = traversal.visit_children(read, (1, 0)).unwrap();

    assert!(children.is_empty());
    assert!(!complete);
    assert!(!traversal.arena.structurally_complete);
    assert!(traversal.arena.finish().is_ok());
}

#[test]
fn a_saturated_read_without_a_count_publishes_no_children_count() {
    let mut read = ChildRead::empty(false);
    read.elements.push(AXElement(std::ptr::null_mut()));
    read.total_count = 2;
    assert_eq!(published_child_count(&read), None);
    read.complete = true;
    assert_eq!(published_child_count(&read), Some(2));
}

#[test]
fn uncertain_source_prefix_marks_retained_edge_uncertain() {
    let mut prefix_certain = false;

    assert!(!retained_edge_certainty(&mut prefix_certain, true));
}

#[test]
fn omitted_native_predecessor_marks_later_retained_edge_uncertain() {
    let mut prefix_certain = true;

    assert!(retained_edge_certainty(&mut prefix_certain, false));
    assert!(!retained_edge_certainty(&mut prefix_certain, true));
}

fn skeleton_request() -> ObservationRequest {
    ObservationRequest::snapshot(
        &agent_desktop_core::TreeOptions {
            skeleton: true,
            ..agent_desktop_core::TreeOptions::default()
        },
        Deadline::after(1_000).unwrap(),
    )
}

#[test]
fn skeleton_boundary_nodes_request_label_children_at_any_depth() {
    let request = skeleton_request();

    assert_eq!(
        boundary_label_elements(&request, 0),
        crate::tree::child_labels::MAX_LABEL_ELEMENTS
    );
    assert_eq!(
        boundary_label_elements(&request, 2),
        crate::tree::child_labels::MAX_LABEL_ELEMENTS
    );
}

#[test]
fn non_skeleton_snapshot_only_hydrates_a_selected_root_not_every_boundary() {
    let request = ObservationRequest::snapshot(
        &agent_desktop_core::TreeOptions::default(),
        Deadline::after(1_000).unwrap(),
    );

    assert_eq!(boundary_label_elements(&request, 0), 0);
    assert_eq!(boundary_label_elements(&request, 2), 0);
}
