use super::{tests::args, *};
use crate::locator::live_locator::{LocatorResolutionMeta, LocatorStats};

#[test]
fn a_search_where_a_page_may_be_missing_does_not_report_absence_as_complete() {
    for count in [false, true] {
        let answer = |missing| {
            let mut stats = LocatorStats::default();
            stats.activation.page_may_be_missing = missing;
            let mut args = args(None);
            args.selection.count = count;
            let resolution = LocatorResolution {
                matches: Vec::new(),
                refmap: None,
                stats,
                meta: LocatorResolutionMeta {
                    total_matches: 0,
                    complete: true,
                    selection_complete: true,
                    truncated: false,
                    offscreen_items_unread: false,
                    roles_present: Vec::new(),
                },
            };
            format_response(&args, &LocatorQuery::default(), resolution, None).unwrap()
        };
        assert_eq!(answer(true)["complete"], false);
        assert_eq!(answer(true)["page_may_be_missing"], true);
        assert!(answer(false).get("complete").is_none());
    }
}

#[test]
fn a_search_that_left_items_off_screen_unread_says_so() {
    for (count, first) in [(false, false), (true, false), (false, true)] {
        let mut args = args(None);
        args.selection.count = count;
        args.selection.first = first;
        let resolution = LocatorResolution {
            matches: Vec::new(),
            refmap: None,
            stats: LocatorStats::default(),
            meta: LocatorResolutionMeta {
                total_matches: 0,
                complete: true,
                selection_complete: true,
                truncated: false,
                offscreen_items_unread: true,
                roles_present: Vec::new(),
            },
        };
        let answer = format_response(&args, &LocatorQuery::default(), resolution, None).unwrap();

        assert_eq!(answer["complete"], false);
        assert_eq!(answer["offscreen_items_unread"], true);
        assert!(answer["offscreen_items_unread_reason"].is_string());
    }
}
