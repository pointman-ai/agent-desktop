//! A section of a collection view, such as the icons of a Finder window.
//!
//! It counts every item but holds only the ones on screen. A ranged read past
//! those makes the application lay out and build the items it asks for, and
//! still returns only the ones on screen: Finder grew by 1.6 GB for one such
//! read of a folder of 4,659 files. So a section is read by its visible items,
//! each at its own index.

#[cfg(any(target_os = "macos", test))]
const SECTION_SUBROLE: &str = "AXSectionList";

/// A section this small is read whole: few enough items to build at worst.
#[cfg(any(target_os = "macos", test))]
const WHOLE_SECTION_LIMIT: usize = 16;

#[cfg(any(target_os = "macos", test))]
fn may_be_lazy(attribute: &str, count: usize, max_elements: usize) -> bool {
    attribute == "AXChildren" && max_elements > 0 && count > WHOLE_SECTION_LIMIT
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

/// Reads the items on screen when `element` is a long section. `None` leaves
/// the normal read to the caller.
#[cfg(target_os = "macos")]
pub(super) fn read(
    element: &crate::tree::AXElement,
    attribute: &str,
    (count, max_elements): (usize, usize),
    deadline: agent_desktop_core::Deadline,
) -> Option<super::child_read::ChildRead> {
    use super::{child_read::ChildRead, child_source::ChildIndices};

    if !may_be_lazy(attribute, count, max_elements)
        || crate::tree::surface_read::string(element, "AXSubrole", deadline)
            .ok()?
            .as_deref()
            != Some(SECTION_SUBROLE)
    {
        return None;
    }
    let shown = super::child_read::read_attribute_children(
        element,
        "AXVisibleChildren",
        max_elements,
        deadline,
    );
    let settled = shown.complete && !shown.truncated();
    let items = shown
        .elements
        .into_iter()
        .map(|item| {
            let index =
                crate::tree::properties::grid_position::read_count(&item, "AXIndex", deadline)
                    .and_then(|index| usize::try_from(index).ok());
            (item, index)
        })
        .collect();
    let (elements, indices, all) = addressed(items, count);
    Some(ChildRead {
        elements,
        total_count: count,
        complete: settled && all,
        source_indices: ChildIndices::OnScreen(indices),
        source_availability: super::child_source_availability::ChildSourceAvailability::Available,
        prefix_certain: settled && all,
        status: shown.status,
    })
}

#[cfg(test)]
#[path = "lazy_section_tests.rs"]
mod tests;
