use super::{HeaderSlot, child_indices, column, rows, run_start, window_offset};
use crate::tree::query::long_list::fake::{FIRST, FakeList, SHOWN, TOTAL, failing};

#[test]
fn only_an_unbroken_run_inside_the_table_has_an_offset() {
    for total in 0..7_usize {
        for first in 0..8 {
            for last in 0..8 {
                for shown in 0..8 {
                    let consistent = shown > 0
                        && last + 1 == first + shown
                        && shown < total
                        && first + shown <= total;
                    let expected = consistent.then_some(first);
                    assert_eq!(
                        window_offset(first, last, shown, total),
                        expected,
                        "first {first} last {last} shown {shown} total {total}"
                    );
                }
            }
        }
    }
}

#[test]
fn header_slot_decides_the_source_index_a_ref_path_addresses() {
    let after = child_indices(100, 3, Some(HeaderSlot::AfterRows(105)));
    assert_eq!(after.index_of(0), 100);
    assert_eq!(after.index_of(2), 102);
    assert_eq!(after.index_of(3), 105);

    let before = child_indices(100, 3, Some(HeaderSlot::BeforeRows));
    let ordered: Vec<usize> = (0..4).map(|position| before.index_of(position)).collect();
    assert_eq!(ordered, [0, 101, 102, 103]);
    assert!(ordered.windows(2).all(|pair| pair[0] < pair[1]));

    let plain = child_indices(100, 3, None);
    assert_eq!(plain.index_of(0), 100);
    assert_eq!(plain.index_of(2), 102);
}

#[test]
fn a_column_starts_at_its_first_item_on_screen_after_a_few_reads() {
    for first in [0, 1, 2_000, 4_645] {
        let mut reads = 0;
        let start = run_start(14, 4_659, |index| {
            reads += 1;
            Some(index < first)
        });

        assert_eq!(start, Some(first));
        assert!(reads <= 13, "{reads} reads");
    }
}

#[test]
fn a_column_without_a_hidden_or_a_readable_item_has_no_start() {
    assert_eq!(run_start(3, 3, |_| Some(false)), None, "all shown");
    assert_eq!(run_start(0, 3, |_| Some(false)), None, "none shown");
    assert_eq!(run_start(1, 3, |_| None), None, "an unreadable item");
}

fn assert_never_whole(list: &FakeList) {
    assert!(list.whole_reads.borrow().is_empty(), "{}", list.fails);
    assert!(
        list.built.get() <= 16,
        "{}: {} items built",
        list.fails,
        list.built.get()
    );
}

#[test]
fn a_long_table_gives_its_rows_on_screen() {
    let list = failing("nothing");
    let read = rows(&list, 4_096).unwrap();

    assert!(read.complete && read.misses_only_offscreen());
    assert_eq!((read.elements.len(), read.total_count), (SHOWN, TOTAL));
    assert_eq!(read.source_indices.index_of(0), FIRST);
    assert_never_whole(&list);
}

#[test]
fn a_long_table_is_never_read_whole_after_a_failed_read() {
    for fails in [
        "count AXChildren",
        "count AXRows",
        "AXVisibleRows",
        "no AXVisibleRows",
        "index",
        "child_at",
        "header",
    ] {
        let list = failing(fails);
        let read = rows(&list, 4_096).unwrap_or_else(|| panic!("{fails}: reads every row"));

        assert!(!read.complete, "{fails}");
        assert_never_whole(&list);
    }
}

#[test]
fn a_long_column_is_never_read_whole_after_a_failed_read() {
    for fails in [
        "count AXChildren",
        "AXVisibleChildren",
        "no AXVisibleChildren",
        "top",
        "child_at",
    ] {
        let list = failing(fails);
        let read = column(&list).unwrap_or_else(|| panic!("{fails}: reads every item"));

        assert!(!read.complete, "{fails}");
        assert_never_whole(&list);
    }
    for fine in ["nothing", "column"] {
        let list = failing(fine);
        let read = column(&list).unwrap();

        assert!(read.complete, "{fine}");
        assert_eq!(read.source_indices.index_of(0), FIRST);
        assert_never_whole(&list);
    }
}

#[test]
fn a_list_is_read_whole_only_when_short_or_without_the_attribute() {
    let short = FakeList {
        total: 16,
        ..failing("AXVisibleRows")
    };
    assert!(rows(&short, 4_096).is_none());
    assert!(column(&short).is_none());
    assert!(rows(&failing("without AXVisibleRows"), 4_096).is_none());
    assert!(column(&failing("without AXVisibleChildren")).is_none());
}

#[test]
fn more_rows_on_screen_than_the_budget_are_kept_and_cut_off() {
    for read in [
        |list: &FakeList| rows(list, 4_096),
        |list: &FakeList| column(list),
    ] {
        let list = FakeList {
            total: 9_000,
            on_screen: 5_000,
            ..failing("nothing")
        };
        let read = read(&list).unwrap();

        assert!(read.complete && read.truncated());
        assert!(
            !read.misses_only_offscreen(),
            "rows on screen are missing too"
        );
        assert_eq!((read.elements.len(), read.total_count), (4_096, 9_000));
        assert_eq!(read.source_indices.index_of(0), FIRST);
        assert_never_whole(&list);
    }
}

#[test]
fn a_table_that_shows_every_row_is_read_normally_past_the_budget() {
    let list = FakeList {
        total: 5_000,
        on_screen: 5_000,
        ..failing("nothing")
    };
    assert!(rows(&list, 4_096).is_none());
    assert!(column(&list).is_none());
}

#[test]
fn a_long_list_that_shows_nothing_is_read_and_has_items_off_screen() {
    for read in [
        |list: &FakeList| rows(list, 4_096),
        |list: &FakeList| column(list),
    ] {
        let list = FakeList {
            on_screen: 0,
            ..failing("nothing")
        };
        let read = read(&list).unwrap();

        assert!(read.elements.is_empty() && read.misses_only_offscreen());
        assert_eq!(read.total_count, TOTAL);
        assert_never_whole(&list);
    }
}
