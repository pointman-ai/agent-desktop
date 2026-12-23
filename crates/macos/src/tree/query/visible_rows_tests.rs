use super::{HeaderSlot, child_indices, run_start, window_offset};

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
fn a_column_starts_where_its_shown_items_run_in_the_whole_list() {
    let start = |shown: &[u8], all: &[u8]| run_start(shown, all, |a, b| a == b);

    assert_eq!(start(&[3, 4], &[1, 2, 3, 4, 5]), Some(2));
    assert_eq!(start(&[1, 2], &[1, 2, 3]), Some(0));
    assert_eq!(start(&[1, 2, 3], &[1, 2, 3]), None, "all shown");
    assert_eq!(start(&[1, 3], &[1, 2, 3]), None, "a gap");
    assert_eq!(start(&[3, 4], &[1, 2, 3]), None, "runs past the end");
    assert_eq!(start(&[9], &[1, 2]), None, "not in the list");
    assert_eq!(start(&[], &[1, 2]), None);
}
