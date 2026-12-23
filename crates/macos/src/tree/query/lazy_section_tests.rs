use super::{addressed, may_be_lazy};

#[test]
fn only_the_children_of_a_long_list_are_checked() {
    assert!(may_be_lazy("AXChildren", 17, 4_096));
    assert!(!may_be_lazy("AXChildren", 16, 4_096), "read whole");
    assert!(!may_be_lazy("AXVisibleChildren", 17, 4_096));
    assert!(
        !may_be_lazy("AXChildren", 4_659, 0),
        "a count alone builds nothing"
    );
}

#[test]
fn items_on_screen_keep_their_index_in_the_section() {
    let shown = vec![("a", Some(40)), ("b", Some(41)), ("c", Some(43))];
    assert_eq!(
        addressed(shown, 100),
        (vec!["a", "b", "c"], vec![40, 41, 43], true)
    );
}

#[test]
fn an_item_without_a_usable_index_ends_an_incomplete_read() {
    for bad in [None, Some(40), Some(100)] {
        let shown = vec![("a", Some(40)), ("b", bad), ("c", Some(42))];
        assert_eq!(addressed(shown, 100), (vec!["a"], vec![40], false));
    }
}
