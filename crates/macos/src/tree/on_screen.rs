//! The children a surface search looks below. A menu or a popover hangs from
//! something on screen, and opening the rows that are not makes the
//! application build each of them.

use super::{
    AXElement,
    query::{
        child_read::ChildRead,
        child_source_availability::ChildSourceAvailability::Unavailable,
        long_list::{LongList, NativeList, SHORT_LIST, Shown, shown},
    },
    surface_read,
};
use agent_desktop_core::{AdapterError, Deadline, ErrorCode};

/// Reads the children of `element`. A long table or outline gives its rows on
/// screen and what it lists after its rows, where a menu or popover of its own
/// sits. A long column of a browser gives its items on screen. When those can't
/// be read the search is incomplete: the whole list is never read instead.
pub(super) fn children(
    element: &AXElement,
    role: Option<&str>,
    deadline: Deadline,
) -> Result<Vec<AXElement>, AdapterError> {
    listed(element, role, deadline).map(|(items, _)| items)
}

/// The same children, and whether the list has items off screen besides them.
pub(crate) fn listed(
    element: &AXElement,
    role: Option<&str>,
    deadline: Deadline,
) -> Result<(Vec<AXElement>, bool), AdapterError> {
    let budget = agent_desktop_core::ObservationBudget::default().max_children_per_node;
    let list = NativeList::new(element, role, budget.into(), deadline);
    let shown = match role {
        Some("AXTable" | "AXOutline") => rows_and_tail(&list)?,
        Some("AXList") => column_items(&list)?,
        _ => None,
    };
    match shown {
        Some(shown) => Ok((shown, true)),
        None => surface_read::listed(element, "AXChildren", deadline),
    }
}

/// `None` when the table may be read whole.
fn rows_and_tail(table: &impl LongList) -> Result<Option<Vec<AXElement>>, AdapterError> {
    let Some(children) = long_count(table, "AXChildren")? else {
        return Ok(None);
    };
    let rows = table.count("AXRows");
    if rows.source_availability == Unavailable && !table.has("AXRows") {
        return Ok(None);
    }
    if !rows.complete {
        return Err(unread(&rows));
    }
    let rows = rows.total_count;
    let mut items = match shown(table, "AXVisibleRows") {
        Shown::Unsupported => return Ok(None),
        Shown::Failed(status) => return Err(unread_after(&status)),
        Shown::Items(read) if read.truncated() => return Err(incomplete(false)),
        Shown::Items(read) if read.total_count >= rows => return Ok(None),
        Shown::Items(read) => read.elements,
    };
    let tail = tail(rows, children).ok_or_else(|| incomplete(false))?;
    for index in tail {
        items.push(table.child_at(index).ok_or_else(|| incomplete(true))?);
    }
    Ok(Some(items))
}

/// `None` when the list is not a long column of a browser.
fn column_items(list: &impl LongList) -> Result<Option<Vec<AXElement>>, AdapterError> {
    if list.is_browser_column() == Some(false) || long_count(list, "AXChildren")?.is_none() {
        return Ok(None);
    }
    match shown(list, "AXVisibleChildren") {
        Shown::Unsupported => Ok(None),
        Shown::Failed(status) => Err(unread_after(&status)),
        Shown::Items(read) if read.truncated() => Err(incomplete(false)),
        Shown::Items(read) => Ok(Some(read.elements)),
    }
}

/// The size of a long list, or `None` when it is short or has no such attribute.
fn long_count(list: &impl LongList, attribute: &str) -> Result<Option<usize>, AdapterError> {
    let read = list.count(attribute);
    if read.source_availability == Unavailable {
        return Ok(None);
    }
    if !read.complete {
        return Err(unread(&read));
    }
    Ok((read.total_count > SHORT_LIST).then_some(read.total_count))
}

fn unread(read: &ChildRead) -> AdapterError {
    unread_after(&read.status)
}

fn unread_after(status: &super::query::child_read_status::ChildReadStatus) -> AdapterError {
    if status.api_disabled {
        return surface_read::map_error("AXChildren", accessibility_sys::kAXErrorAPIDisabled);
    }
    if status.invalid_element {
        return surface_read::map_error("AXChildren", accessibility_sys::kAXErrorInvalidUIElement);
    }
    incomplete(status.count_changed || status.health.cannot_complete > 0)
}

fn incomplete(retryable: bool) -> AdapterError {
    AdapterError::new(
        ErrorCode::AppUnresponsive,
        "The items on screen of a long list could not be read",
    )
    .with_details(serde_json::json!({
        "kind": "surface_array_incomplete",
        "complete": false,
        "retryable": retryable,
    }))
}

/// The indices of what a table lists after its rows: columns, a header, a menu.
/// `None` when the children are not the rows and a few more.
fn tail(rows: usize, children: usize) -> Option<std::ops::Range<usize>> {
    const MAX_TAIL: usize = 128;
    (children.checked_sub(rows)? <= MAX_TAIL).then_some(rows..children)
}

#[cfg(test)]
#[path = "on_screen_tests.rs"]
mod tests;
