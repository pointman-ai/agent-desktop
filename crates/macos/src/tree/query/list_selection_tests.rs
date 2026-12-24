use super::{ListSelection, MAX_SELECTED_READ, read};
use crate::tree::query::long_list::fake::{FIRST, FakeList, TOTAL, failing, item};

fn selecting(selected: usize) -> FakeList {
    FakeList {
        selected,
        budget: MAX_SELECTED_READ,
        ..failing("")
    }
}

#[test]
fn only_the_items_the_list_reports_are_selected() {
    let list = selecting(2);
    let selection = read(&list, TOTAL).unwrap();
    assert!(selection.holds(&item(FIRST)));
    assert!(selection.holds(&item(FIRST + 1)));
    assert!(!selection.holds(&item(FIRST + 2)));
    assert_eq!(list.built.get(), 2);
}

#[test]
fn a_list_with_no_selection_leaves_the_answer_to_an_outer_one() {
    assert!(read(&selecting(0), TOTAL).is_none());
    assert!(
        read(
            &FakeList {
                selected: 2,
                ..failing("count AXSelectedChildren")
            },
            TOTAL
        )
        .is_none()
    );
    assert!(
        read(
            &FakeList {
                selected: 2,
                ..failing("AXSelectedChildren")
            },
            TOTAL
        )
        .is_none()
    );
}

#[test]
fn a_wholly_selected_long_list_is_answered_without_building_an_item() {
    let list = selecting(TOTAL);
    assert!(matches!(
        read(&list, TOTAL),
        Some(ListSelection::Everything)
    ));
    assert_eq!(list.built.get(), 0);
}

#[test]
fn a_large_selection_builds_no_more_than_the_limit() {
    let list = selecting(2_000);
    let selection = read(&list, TOTAL).unwrap();
    assert!(selection.holds(&item(FIRST)));
    assert_eq!(list.built.get(), MAX_SELECTED_READ);
}

#[test]
fn the_sections_of_a_list_are_not_taken_for_its_selected_items() {
    let selection = read(&selecting(3), 1).unwrap();
    assert!(!selection.holds(&item(0)));
    assert!(selection.holds(&item(FIRST)));
}

#[test]
fn what_a_selected_group_holds_is_selected_and_what_a_named_item_holds_is_not() {
    let selection = ListSelection::Items(vec![item(1)]);
    let child = item(9);
    assert!(selection.below(&item(1), Some("AXGroup")).holds(&child));
    assert!(!selection.below(&item(1), Some("AXRow")).holds(&child));
    assert!(!selection.below(&item(2), Some("AXGroup")).holds(&child));
    assert!(selection.below(&item(2), Some("AXList")).holds(&item(1)));
}
