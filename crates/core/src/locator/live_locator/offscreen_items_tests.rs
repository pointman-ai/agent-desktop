use super::test_support::evidence;
use super::{
    LocatorMaterialization, LocatorResolveRequest, LocatorSelection, ObservationSource,
    ObservedSubtree, ObservedTree, evaluate_locator_tree,
};
use crate::locator::{IdentityPredicate, LocatorQuery};

fn window_with_list(unread: bool) -> ObservedTree {
    let row = |name| ObservedSubtree::new(evidence("row", Some(name)), Vec::new(), true, None);
    let list = ObservedSubtree::new(
        evidence("table", None),
        vec![row("a").with_source_child_index(40)],
        true,
        unread.then_some(4_659),
    )
    .with_offscreen_items_unread(unread);
    let button = ObservedSubtree::new(evidence("button", Some("Ok")), Vec::new(), true, None);
    let window = ObservedSubtree::new(
        evidence("window", Some("Fixture")),
        vec![list, button],
        true,
        None,
    );
    ObservedTree::from_roots(
        vec![window],
        ObservationSource::Window {
            surface: crate::SnapshotSurface::Window,
            renderer_accessibility_forced: false,
            window: super::test_support::window(),
        },
        Default::default(),
        true,
    )
    .unwrap()
}

fn search(name: &str, selection: LocatorSelection) -> super::LocatorResolution {
    let query = LocatorQuery {
        identity: IdentityPredicate {
            name: Some(name.into()),
            ..Default::default()
        },
        ..Default::default()
    };
    evaluate_locator_tree(
        window_with_list(true),
        &query,
        &LocatorResolveRequest {
            selection,
            deadline: crate::Deadline::standard().unwrap(),
            max_raw_depth: 50,
            surface: None,
            materialization: LocatorMaterialization::None,
        },
    )
    .unwrap()
}

#[test]
fn a_search_of_the_items_on_screen_ends_and_says_what_it_left_out() {
    for (name, matches) in [("a", 1), ("elsewhere", 0)] {
        for selection in [LocatorSelection::Count, LocatorSelection::Last] {
            let meta = search(name, selection).meta;
            assert_eq!(meta.total_matches, matches);
            assert!(meta.selection_complete && meta.offscreen_items_unread);
        }
    }
}

#[test]
fn a_window_with_unread_items_proves_no_ref_unique_and_marks_the_way_to_them() {
    let mut tree = window_with_list(true);
    assert!(tree.is_complete() && !tree.is_exhaustive());
    assert!(tree.clone().into_accessibility_tree().is_err());

    let (window, _, _) = tree.project_partial().unwrap();
    assert!(window.subtree_truncated);
    assert!(window.children[0].subtree_truncated);
    assert_eq!(window.children[0].children_count, Some(4_659));
    assert!(!window.children[1].subtree_truncated);

    let whole = window_with_list(false);
    assert!(whole.is_exhaustive() && !whole.offscreen_items_unread());
}
