use super::{addressed, may_be_lazy, may_be_section, read};
use crate::tree::query::long_list::fake::{FIRST, SHOWN, TOTAL, failing};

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

#[test]
fn a_long_section_is_never_read_whole_after_a_failed_read() {
    for fails in [
        "subrole",
        "AXVisibleChildren",
        "without AXVisibleChildren",
        "index",
        "nothing",
    ] {
        let list = failing(fails);
        let read = read(&list, "AXChildren", (TOTAL, 4_096))
            .unwrap_or_else(|| panic!("{fails}: reads every item"));

        let fine = matches!(fails, "nothing" | "subrole");
        assert_eq!(read.complete, fine, "{fails}");
        assert_eq!(read.elements.len(), if fine { SHOWN } else { 0 }, "{fails}");
        assert_eq!(
            read.source_indices.index_of(0),
            if fine { FIRST } else { 0 }
        );
        assert_eq!(list.built.get(), 0);
        assert!(list.whole_reads.borrow().is_empty());
    }
    assert!(may_be_section(&failing("subrole")), "no answer is not a no");
}

#[test]
fn a_long_browser_column_is_read_by_its_items_on_screen_too() {
    let list = failing("no section");
    let shown = read(&list, "AXChildren", (TOTAL, 4_096)).unwrap();

    assert!(shown.misses_only_offscreen());
    assert_eq!(shown.elements.len(), SHOWN);
    assert_eq!(shown.source_indices.index_of(0), FIRST);
    assert!(list.whole_reads.borrow().is_empty() && list.built.get() <= 16);
}

#[test]
fn a_section_cut_off_by_the_budget_misses_items_on_screen() {
    let list = crate::tree::query::long_list::fake::FakeList {
        budget: 5,
        ..failing("nothing")
    };
    let cut = read(&list, "AXChildren", (TOTAL, 5)).unwrap();

    assert_eq!(cut.elements.len(), 5);
    assert!(cut.truncated() && !cut.misses_only_offscreen());
}
