//! A section of a collection view, such as the icons of a Finder window.
//!
//! It counts every item but holds only the ones on screen. A ranged read past
//! those makes the application lay out and build the items it asks for, and
//! still returns only the ones on screen: Finder grew by 1.6 GB for one such
//! read of a folder of 4,659 files. So a section is read by its visible items,
//! each at its own index. A long column of a browser is read the same way.

#[cfg(any(target_os = "macos", test))]
const SECTION_SUBROLE: &str = "AXSectionList";

#[cfg(any(target_os = "macos", test))]
fn may_be_lazy(attribute: &str, count: usize, max_elements: usize) -> bool {
    attribute == "AXChildren" && max_elements > 0 && count > super::long_list::SHORT_LIST
}

/// The leading items whose index is known, with those indices. Indices that do
/// not rise inside the section address nothing, so the read stops there.
#[cfg(any(target_os = "macos", test))]
fn addressed<T>(shown: Vec<(T, Option<usize>)>, count: usize) -> (Vec<T>, Vec<usize>, bool) {
    let expected = shown.len();
    let mut next = 0;
    let (elements, indices): (Vec<_>, Vec<_>) = shown
        .into_iter()
        .map_while(|(element, index)| {
            let index = index.filter(|index| (next..count).contains(index))?;
            next = index + 1;
            Some((element, index))
        })
        .unzip();
    let all = elements.len() == expected;
    (elements, indices, all)
}

/// Reads the items on screen when `list` is a long section or a long column of
/// a browser. `None` leaves the normal read to the caller, so it is only for
/// what is known to be neither.
#[cfg(any(target_os = "macos", test))]
pub(super) fn read(
    list: &impl super::long_list::LongList,
    attribute: &str,
    (count, max_elements): (usize, usize),
) -> Option<super::child_read::ChildRead> {
    use super::{child_read::ChildRead, child_source::ChildIndices, long_list};

    if !may_be_lazy(attribute, count, max_elements) {
        return None;
    }
    if !may_be_section(list) {
        return super::visible_rows::column(list);
    }
    let shown = match long_list::shown(list, "AXVisibleChildren") {
        long_list::Shown::Items(shown) => shown,
        long_list::Shown::Failed(status) => return Some(long_list::unread(count, status)),
        long_list::Shown::Unsupported => {
            return Some(long_list::unread(count, Default::default()));
        }
    };
    let cut_off = shown.truncated();
    let items = shown
        .elements
        .into_iter()
        .map(|item| {
            let index = list.index_of(&item);
            (item, index)
        })
        .collect();
    let (elements, indices, all) = addressed(items, count);
    Some(ChildRead {
        elements,
        total_count: count,
        complete: all,
        source_indices: if cut_off {
            ChildIndices::Explicit(indices)
        } else {
            ChildIndices::OnScreen(indices)
        },
        source_availability: super::child_source_availability::ChildSourceAvailability::Available,
        prefix_certain: all,
        status: shown.status,
    })
}

/// Whether children that could not be counted are left unread, because they may
/// be those of a section.
#[cfg(target_os = "macos")]
pub(super) fn stays_unread(
    list: &impl super::long_list::LongList,
    attribute: &str,
    status: &super::child_read_status::ChildReadStatus,
) -> bool {
    attribute == "AXChildren"
        && !status.invalid_element
        && !status.api_disabled
        && may_be_section(list)
}

/// Whether `list` is a section or failed to say.
#[cfg(any(target_os = "macos", test))]
pub(super) fn may_be_section(list: &impl super::long_list::LongList) -> bool {
    list.subrole()
        .map_or(true, |subrole| subrole.as_deref() == Some(SECTION_SUBROLE))
}

#[cfg(test)]
#[path = "lazy_section_tests.rs"]
mod tests;
