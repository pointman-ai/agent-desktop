//! Which items of a list are selected, as the list itself reports it.
//!
//! The items of some lists don't say, such as the files in a Finder column.
//! Reading a selected item makes the application build it, so only so many are
//! read; a list whose every item is selected needs none of them read.

use super::long_list::LongList;
use crate::tree::AXElement;

const ATTRIBUTE: &str = "AXSelectedChildren";

/// At most this many selected items are read from one list.
pub(crate) const MAX_SELECTED_READ: usize = 128;

/// The selection that applies to the elements at one place in the tree.
#[derive(Clone, Default)]
pub(crate) enum ListSelection {
    #[default]
    Nothing,
    Everything,
    Items(Vec<AXElement>),
}

impl ListSelection {
    pub(crate) fn holds(&self, element: &AXElement) -> bool {
        match self {
            Self::Nothing => false,
            Self::Everything => true,
            Self::Items(items) => items
                .iter()
                .any(|item| crate::tree::same_element(item, element)),
        }
    }

    /// The selection for the children of `parent`. A selected group has no
    /// name to be found by, so what it holds counts as selected with it.
    pub(crate) fn below(&self, parent: &AXElement, native_role: Option<&str>) -> Self {
        if !self.holds(parent) {
            self.clone()
        } else if native_role == Some("AXGroup") {
            Self::Everything
        } else {
            Self::Nothing
        }
    }
}

/// `None` when the list reports no selected item, so an outer list may still
/// have the answer.
pub(crate) fn read(list: &impl LongList, total: usize) -> Option<ListSelection> {
    let counted = list.count(ATTRIBUTE);
    if !counted.complete || counted.total_count == 0 {
        return None;
    }
    if counted.total_count > MAX_SELECTED_READ && counted.total_count == total {
        return Some(ListSelection::Everything);
    }
    let selected = list.elements(ATTRIBUTE).elements;
    (!selected.is_empty()).then_some(ListSelection::Items(selected))
}

#[cfg(target_os = "macos")]
pub(crate) use live::{of_children, selected_by_list};

#[cfg(target_os = "macos")]
mod live {
    use super::{ListSelection, MAX_SELECTED_READ, read};
    use crate::tree::{AXElement, properties::attributes::copy_element_attr_result};
    use agent_desktop_core::Deadline;

    const LIST: &str = "AXList";
    /// A group, a section and the list that holds it.
    const MAX_ANCESTORS: usize = 3;

    /// What `element`, with `total` children, reports as selected if it is a
    /// list.
    pub(crate) fn of_children(
        element: &AXElement,
        native_role: Option<&str>,
        total: usize,
        deadline: Deadline,
    ) -> Option<ListSelection> {
        if native_role != Some(LIST) {
            return None;
        }
        let budget = crate::tree::query::child_read_budget::ChildReadBudget {
            max_elements: MAX_SELECTED_READ,
            boundary: false,
        };
        let list =
            crate::tree::query::long_list::NativeList::new(element, native_role, budget, deadline);
        read(&list, total)
    }

    /// Whether a list above `element` reports it, or the group it is in, as
    /// selected.
    pub(crate) fn selected_by_list(element: &AXElement, deadline: Deadline) -> bool {
        let mut items = vec![element.clone()];
        let mut current = element.clone();
        for depth in 0..MAX_ANCESTORS {
            let Ok(Some(parent)) = copy_element_attr_result(&current, "AXParent", deadline) else {
                return false;
            };
            match crate::tree::surface_read::string(&parent, "AXRole", deadline)
                .ok()
                .flatten()
                .as_deref()
            {
                Some("AXGroup") if depth == 0 => items.push(parent.clone()),
                Some(LIST) => {
                    let total = crate::tree::query::long_list::child_count(&parent, deadline);
                    if let Some(selection) = of_children(&parent, Some(LIST), total, deadline) {
                        return items.iter().any(|item| selection.holds(item));
                    }
                }
                _ => return false,
            }
            current = parent;
        }
        false
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "list_selection_tests.rs"]
mod tests;
