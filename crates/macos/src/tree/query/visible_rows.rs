//! A snapshot of a long table or outline reads only the rows on screen plus any
//! `AXHeader`, keeping each row's native index. Tables whose rows all fit on
//! screen are read through normal children instead.
//!
//! The columns of a browser, such as Finder's column view, are read the same
//! way. Each one lists a whole parent folder, and reading them all can use up
//! the deadline before the last column, the folder that is open.

use super::{
    child_read::ChildRead, child_read_budget::ChildReadBudget, child_source::ChildIndices,
};
use crate::tree::AXElement;
use agent_desktop_core::Deadline;

const ROW_CONTAINERS: [&str; 2] = ["AXTable", "AXOutline"];

/// Where an `AXHeader` was proven to sit among the container's `AXChildren`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderSlot {
    BeforeRows,
    AfterRows(usize),
}

/// Table index of the first shown row when the shown rows form a strict subset
/// run inside `total`. Returns `None` when every row is already visible.
pub(crate) fn window_offset(
    first: usize,
    last: usize,
    shown: usize,
    total: usize,
) -> Option<usize> {
    let run = last.checked_sub(first)?.checked_add(1)?;
    (shown > 0 && run == shown && shown < total && first.checked_add(shown)? <= total)
        .then_some(first)
}

/// Index of the first of `shown` items on screen in a column of `total`, found
/// by halving: reading every item makes the application build every one.
/// `above` says whether the item at an index lies above the screen's first.
/// `None` when all are on screen or an item can't be read.
pub(crate) fn run_start(
    shown: usize,
    total: usize,
    mut above: impl FnMut(usize) -> Option<bool>,
) -> Option<usize> {
    let mut end = total
        .checked_sub(shown)
        .filter(|&end| shown > 0 && end > 0)?;
    let mut start = 0;
    while start < end {
        let middle = start + (end - start) / 2;
        if above(middle)? {
            start = middle + 1;
        } else {
            end = middle;
        }
    }
    Some(start)
}

/// The source index each shown element maps to, including a located header.
/// `first` is the table index of the first shown row and `shown_rows` counts the
/// rows before the header is inserted.
pub(crate) fn child_indices(
    first: usize,
    shown_rows: usize,
    header: Option<HeaderSlot>,
) -> ChildIndices {
    let shift = |offset: usize| first.saturating_add(offset);
    match header {
        None => ChildIndices::Contiguous(first),
        Some(HeaderSlot::BeforeRows) => {
            let mut indices = Vec::with_capacity(shown_rows + 1);
            indices.push(0);
            indices.extend((1..=shown_rows).map(shift));
            ChildIndices::Explicit(indices)
        }
        Some(HeaderSlot::AfterRows(index)) => {
            let mut indices: Vec<usize> = (0..shown_rows).map(shift).collect();
            indices.push(index);
            ChildIndices::Explicit(indices)
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn read(
    element: &AXElement,
    role: Option<&str>,
    budget: ChildReadBudget,
    enabled: bool,
    deadline: Deadline,
) -> Option<ChildRead> {
    use super::child_source_availability::ChildSourceAvailability::Available;
    if enabled && budget.max_elements > 0 && role == Some("AXList") {
        return read_browser_column(element, budget, deadline);
    }
    if !enabled || budget.max_elements == 0 || !role.is_some_and(|r| ROW_CONTAINERS.contains(&r)) {
        return None;
    }
    let mut shown =
        super::child_read::read_attribute_children(element, "AXVisibleRows", budget, deadline);
    if shown.source_availability != Available || !shown.complete || shown.truncated() {
        return None;
    }
    let count_only = ChildReadBudget {
        max_elements: 0,
        boundary: false,
    };
    let rows = super::child_read::read_attribute_children(element, "AXRows", count_only, deadline);
    if rows.source_availability != Available || !rows.complete {
        return None;
    }
    let children =
        super::child_read::read_attribute_children(element, "AXChildren", count_only, deadline);
    if children.source_availability != Available || !children.complete {
        return None;
    }
    let index = |row: Option<&AXElement>| {
        let value = crate::tree::properties::grid_position::read_count(row?, "AXIndex", deadline)?;
        usize::try_from(value).ok()
    };
    let (first, last) = (
        index(shown.elements.first())?,
        index(shown.elements.last())?,
    );
    let start = window_offset(first, last, shown.elements.len(), rows.total_count)?;
    let shown_first = shown.elements.first()?;
    let shown_rows = shown.elements.len();
    let total_count = children.total_count.max(rows.total_count);
    let header = crate::tree::properties::attributes::copy_element_attr_result(
        element, "AXHeader", deadline,
    )
    .ok()?;
    let child_at = |index: usize| {
        let mut elements = super::child_read::read_child_at(element, role, index, deadline)
            .elements
            .into_iter();
        elements.next().filter(|_| elements.next().is_none())
    };
    let same = |index: usize, target: &AXElement| {
        index < children.total_count
            && child_at(index).is_some_and(|found| crate::tree::same_element(&found, target))
    };
    let (row_start, slot) = if same(start, shown_first) {
        let after = header.as_ref().and_then(|header| {
            [children.total_count.checked_sub(1), Some(rows.total_count)]
                .into_iter()
                .flatten()
                .find(|&candidate| candidate > last && same(candidate, header))
                .map(HeaderSlot::AfterRows)
        });
        (start, after)
    } else if let (Some(header_el), Some(next)) = (header.as_ref(), start.checked_add(1))
        && same(0, header_el)
        && same(next, shown_first)
    {
        (next, Some(HeaderSlot::BeforeRows))
    } else {
        return None;
    };
    match (header, slot) {
        (Some(header), Some(slot))
            if shown_rows < budget.max_elements && shown_rows + 1 < total_count =>
        {
            match slot {
                HeaderSlot::BeforeRows => shown.elements.insert(0, header),
                HeaderSlot::AfterRows(_) => shown.elements.push(header),
            }
            shown.source_indices = child_indices(start, shown_rows, Some(slot));
        }
        _ => shown.source_indices = ChildIndices::Contiguous(row_start),
    }
    shown.total_count = total_count;
    shown.status.attempts += rows.status.attempts + children.status.attempts + 2;
    Some(shown)
}

#[cfg(target_os = "macos")]
fn read_browser_column(
    element: &AXElement,
    budget: ChildReadBudget,
    deadline: Deadline,
) -> Option<ChildRead> {
    use super::child_source_availability::ChildSourceAvailability::Available;
    if !is_browser_column(element, deadline) {
        return None;
    }
    let mut shown =
        super::child_read::read_attribute_children(element, "AXVisibleChildren", budget, deadline);
    if shown.source_availability != Available || !shown.complete || shown.truncated() {
        return None;
    }
    let count_only = ChildReadBudget {
        max_elements: 0,
        boundary: false,
    };
    let all =
        super::child_read::read_attribute_children(element, "AXChildren", count_only, deadline);
    if all.source_availability != Available || !all.complete {
        return None;
    }
    let (first, last) = (shown.elements.first()?, shown.elements.last()?);
    let top = |item: &AXElement| {
        crate::tree::element_bounds::read_bounds_with_deadline(item, deadline)
            .ok()
            .flatten()
            .map(|bounds| bounds.y)
    };
    let first_top = top(first)?;
    let mut reads = 0;
    let mut child_at = |index| {
        reads += 1;
        super::child_read::read_child_at(element, Some("AXList"), index, deadline)
            .elements
            .into_iter()
            .next()
    };
    let start = run_start(shown.elements.len(), all.total_count, |index| {
        Some(top(&child_at(index)?)? < first_top)
    })?;
    let end = start + shown.elements.len() - 1;
    if !crate::tree::same_element(&child_at(start)?, first)
        || !crate::tree::same_element(&child_at(end)?, last)
    {
        return None;
    }
    shown.source_indices = ChildIndices::Contiguous(start);
    shown.total_count = all.total_count;
    shown.status.attempts += all.status.attempts + reads;
    Some(shown)
}

/// Whether an element is a list in the scroll areas of an `AXBrowser`.
#[cfg(target_os = "macos")]
pub(crate) fn is_browser_column(list: &AXElement, deadline: Deadline) -> bool {
    use crate::tree::properties::attributes::copy_element_attr_result;
    let mut current = copy_element_attr_result(list, "AXParent", deadline);
    for _ in 0..3 {
        let Ok(Some(parent)) = current else {
            return false;
        };
        match crate::tree::surface_read::string(&parent, "AXRole", deadline) {
            Ok(Some(role)) if role == "AXBrowser" => return true,
            Ok(Some(role)) if role == "AXScrollArea" => {}
            _ => return false,
        }
        current = copy_element_attr_result(&parent, "AXParent", deadline);
    }
    false
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn read(
    _element: &AXElement,
    _role: Option<&str>,
    _budget: ChildReadBudget,
    _enabled: bool,
    _deadline: Deadline,
) -> Option<ChildRead> {
    None
}

#[cfg(test)]
#[path = "visible_rows_tests.rs"]
mod tests;
