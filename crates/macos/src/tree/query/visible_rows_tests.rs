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
