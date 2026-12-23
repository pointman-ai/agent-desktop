use super::{column_items, rows_and_tail, tail};
use crate::tree::query::long_list::fake::{FakeList, SHOWN, failing};

#[test]
fn what_a_table_lists_after_its_rows_is_read() {
    assert_eq!(tail(4_659, 4_661), Some(4_659..4_661));
    assert_eq!(tail(20, 20), Some(20..20));
    assert_eq!(tail(20, 5), None, "children are not the rows");
    assert_eq!(tail(20, 4_659), None, "too many to read one by one");
}

#[test]
fn a_search_looks_below_the_rows_on_screen_and_the_tail() {
    let list = FakeList {
        tail: 2,
        ..failing("nothing")
    };
    assert_eq!(rows_and_tail(&list).unwrap().unwrap().len(), SHOWN + 2);
    assert_eq!(list.built.get(), 2);
    assert_eq!(
        column_items(&failing("column")).unwrap().unwrap().len(),
        SHOWN
    );
}

#[test]
fn a_failed_read_leaves_the_search_incomplete_and_never_reads_the_whole_list() {
    for fails in [
        "count AXChildren",
        "count AXRows",
        "AXVisibleRows",
        "child_at",
    ] {
        let list = FakeList {
            tail: 1,
            ..failing(fails)
        };
        let error = rows_and_tail(&list)
            .err()
            .unwrap_or_else(|| panic!("{fails}"));
        assert_eq!(error.details.unwrap()["complete"], false);
        assert!(list.whole_reads.borrow().is_empty() && list.built.get() <= 1);
    }
    for fails in ["count AXChildren", "AXVisibleChildren"] {
        let list = failing(fails);
        assert!(column_items(&list).is_err(), "{fails}");
        assert!(list.whole_reads.borrow().is_empty() && list.built.get() == 0);
    }
    let none_shown = rows_and_tail(&failing("no AXVisibleRows"));
    assert!(none_shown.unwrap().unwrap().is_empty());
}

#[test]
fn more_items_on_screen_than_the_budget_leave_the_search_incomplete() {
    for total in [5_000, 9_000] {
        let list = FakeList {
            total,
            on_screen: 5_000,
            ..failing("nothing")
        };
        for error in [rows_and_tail(&list).err(), column_items(&list).err()] {
            assert_eq!(error.unwrap().details.unwrap()["complete"], false);
        }
        assert!(list.whole_reads.borrow().is_empty());
    }
}
