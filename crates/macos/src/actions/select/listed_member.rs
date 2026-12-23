//! Which element a selection write names. `AXSelectedRows` takes rows, and a
//! collection view takes the items its sections list, and the column of a
//! browser takes the items it lists itself. A write that names what
//! is drawn inside one is accepted and changes nothing, or fails with a code
//! that proves nothing, and either ends the search. So the row or the item is
//! the only candidate where there is one.

/// Picks from `candidates`, ordered from the member outwards to the child of
/// the container. `lists_items` says that child is the item itself.
#[cfg(any(target_os = "macos", test))]
fn listed_or_all<T>(
    mut candidates: Vec<T>,
    takes_rows: bool,
    lists_items: bool,
    is_row: impl Fn(&T) -> bool,
    is_section: impl Fn(&T) -> bool,
) -> Vec<T> {
    let listed = if takes_rows {
        candidates.iter().position(is_row)
    } else if lists_items {
        candidates.len().checked_sub(1)
    } else {
        candidates
            .iter()
            .position(is_section)
            .and_then(|section| section.checked_sub(1))
    };
    match listed {
        Some(index) => vec![candidates.swap_remove(index)],
        None => candidates,
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use agent_desktop_core::Deadline;

    use crate::tree::AXElement;

    pub(crate) fn worth_writing(
        container: &AXElement,
        candidates: Vec<AXElement>,
        attribute: &str,
        deadline: Deadline,
    ) -> Vec<AXElement> {
        super::listed_or_all(
            candidates,
            attribute == "AXSelectedRows",
            attribute == "AXSelectedChildren"
                && crate::tree::query::visible_rows::is_browser_column(container, deadline),
            |candidate| reads(candidate, "AXRole", "AXRow", deadline),
            |candidate| is_section(candidate, deadline),
        )
    }

    pub(crate) fn is_section(element: &AXElement, deadline: Deadline) -> bool {
        reads(element, "AXSubrole", "AXSectionList", deadline)
    }

    fn reads(element: &AXElement, attribute: &str, expected: &str, deadline: Deadline) -> bool {
        crate::tree::surface_read::string(element, attribute, deadline)
            .ok()
            .flatten()
            .as_deref()
            == Some(expected)
    }
}

#[cfg(target_os = "macos")]
pub(crate) use imp::{is_section, worth_writing};

#[cfg(test)]
#[path = "listed_member_tests.rs"]
mod tests;
