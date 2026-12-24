//! The reads that find what a long list shows. Reading a long list whole makes
//! the application build every item, so once a list is long a read that fails
//! ends in a partial answer, never in the whole list.

use super::{
    child_read::ChildRead,
    child_read_status::ChildReadStatus,
    child_source::ChildIndices,
    child_source_availability::ChildSourceAvailability::{Available, Unavailable},
};
use crate::tree::AXElement;

/// A list with no more children than this may be read whole.
pub(crate) const SHORT_LIST: usize = crate::tree::surface_inventory::ANCHOR_CHILD_LIMIT;

/// One list and the reads it answers. Each can fail on its own.
pub(crate) trait LongList {
    /// The size of an array attribute, with no elements.
    fn count(&self, attribute: &str) -> ChildRead;
    fn elements(&self, attribute: &str) -> ChildRead;
    fn child_at(&self, index: usize) -> Option<AXElement>;
    /// Whether the list has the attribute, with or without a value. A failure
    /// to answer counts as having it.
    fn has(&self, attribute: &str) -> bool;
    fn subrole(&self) -> Result<Option<String>, ()>;
    fn header(&self) -> Result<Option<AXElement>, ()>;
    /// Whether the list is a column of a browser; `None` when that is unknown.
    fn is_browser_column(&self) -> Option<bool>;
    fn index_of(&self, item: &AXElement) -> Option<usize>;
    fn top_of(&self, item: &AXElement) -> Option<f64>;
}

/// The items on screen, or how the read ended without them.
pub(crate) enum Shown {
    /// The list has no such attribute, so it can only be read whole.
    Unsupported,
    Failed(ChildReadStatus),
    Items(ChildRead),
}

/// Reads the items on screen. More of them than the budget allows are cut off,
/// so `truncated` says whether these are all.
pub(crate) fn shown(list: &impl LongList, attribute: &str) -> Shown {
    let read = list.elements(attribute);
    if read.source_availability == Unavailable {
        return if list.has(attribute) {
            Shown::Items(read)
        } else {
            Shown::Unsupported
        };
    }
    if read.source_availability != Available || !read.complete {
        return Shown::Failed(read.status);
    }
    Shown::Items(read)
}

/// What stands in for a long list whose items on screen could not be placed.
pub(crate) fn unread(total: usize, status: ChildReadStatus) -> ChildRead {
    ChildRead {
        total_count: total,
        source_indices: ChildIndices::OnScreen(Vec::new()),
        source_availability: Available,
        status,
        ..ChildRead::empty(false)
    }
}

#[cfg(target_os = "macos")]
pub(crate) struct NativeList<'a> {
    element: &'a AXElement,
    role: Option<&'a str>,
    budget: super::child_read_budget::ChildReadBudget,
    deadline: agent_desktop_core::Deadline,
}

#[cfg(target_os = "macos")]
impl<'a> NativeList<'a> {
    pub(crate) fn new(
        element: &'a AXElement,
        role: Option<&'a str>,
        budget: super::child_read_budget::ChildReadBudget,
        deadline: agent_desktop_core::Deadline,
    ) -> Self {
        Self {
            element,
            role,
            budget,
            deadline,
        }
    }
}

#[cfg(target_os = "macos")]
impl LongList for NativeList<'_> {
    fn count(&self, attribute: &str) -> ChildRead {
        let count_only = super::child_read_budget::ChildReadBudget {
            max_elements: 0,
            boundary: false,
        };
        super::child_read::read_attribute_children(
            self.element,
            attribute,
            count_only,
            self.deadline,
        )
    }

    fn elements(&self, attribute: &str) -> ChildRead {
        super::child_read::read_attribute_children(
            self.element,
            attribute,
            self.budget,
            self.deadline,
        )
    }

    fn child_at(&self, index: usize) -> Option<AXElement> {
        let mut elements =
            super::child_read::read_child_at(self.element, self.role, index, self.deadline)
                .elements
                .into_iter();
        elements.next().filter(|_| elements.next().is_none())
    }

    fn has(&self, attribute: &str) -> bool {
        use accessibility_sys::{kAXErrorAttributeUnsupported, kAXErrorNotImplemented};
        let answer = crate::tree::properties::attributes::copy_element_attr_answered_result(
            self.element,
            attribute,
            self.deadline,
        );
        !matches!(answer, Err(error) if error == kAXErrorAttributeUnsupported || error == kAXErrorNotImplemented)
    }

    fn subrole(&self) -> Result<Option<String>, ()> {
        crate::tree::surface_read::string(self.element, "AXSubrole", self.deadline).map_err(|_| ())
    }

    fn header(&self) -> Result<Option<AXElement>, ()> {
        crate::tree::properties::attributes::copy_element_attr_result(
            self.element,
            "AXHeader",
            self.deadline,
        )
        .map_err(|_| ())
    }

    fn is_browser_column(&self) -> Option<bool> {
        browser_column(self.element, self.deadline)
    }

    fn index_of(&self, item: &AXElement) -> Option<usize> {
        crate::tree::properties::grid_position::read_count(item, "AXIndex", self.deadline)
            .and_then(|index| usize::try_from(index).ok())
    }

    fn top_of(&self, item: &AXElement) -> Option<f64> {
        crate::tree::element_bounds::read_bounds_with_deadline(item, self.deadline)
            .ok()
            .flatten()
            .map(|bounds| bounds.y)
    }
}

/// How many children an element has, or 0 when it can't say.
#[cfg(target_os = "macos")]
pub(crate) fn child_count(element: &AXElement, deadline: agent_desktop_core::Deadline) -> usize {
    NativeList::new(element, None, 0.into(), deadline)
        .count("AXChildren")
        .total_count
}

/// Whether an element is a list in the scroll areas of an `AXBrowser`. `None`
/// when a read on the way up fails.
#[cfg(target_os = "macos")]
fn browser_column(list: &AXElement, deadline: agent_desktop_core::Deadline) -> Option<bool> {
    use crate::tree::properties::attributes::copy_element_attr_result;
    let role = crate::tree::surface_read::string(list, "AXRole", deadline).ok()?;
    if role.as_deref() != Some("AXList") {
        return Some(false);
    }
    let mut current = copy_element_attr_result(list, "AXParent", deadline);
    for _ in 0..3 {
        let Some(parent) = current.ok()? else {
            return Some(false);
        };
        match crate::tree::surface_read::string(&parent, "AXRole", deadline)
            .ok()?
            .as_deref()
        {
            Some("AXBrowser") => return Some(true),
            Some("AXScrollArea") => {}
            _ => return Some(false),
        }
        current = copy_element_attr_result(&parent, "AXParent", deadline);
    }
    Some(false)
}

#[cfg(target_os = "macos")]
pub(crate) fn is_browser_column(list: &AXElement, deadline: agent_desktop_core::Deadline) -> bool {
    browser_column(list, deadline) == Some(true)
}

#[cfg(all(test, target_os = "macos"))]
#[path = "long_list_fake.rs"]
pub(crate) mod fake;
