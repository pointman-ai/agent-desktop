//! The children a surface search looks below. A menu or a popover hangs from
//! something on screen, and opening the rows that are not makes the
//! application build each of them.

use super::{AXElement, surface_inventory::ANCHOR_CHILD_LIMIT, surface_read};
use agent_desktop_core::{AdapterError, Deadline};

/// Reads the children of `element`. A long table or outline gives its rows on
/// screen and what it lists after its rows, where a menu or popover of its own
/// sits. A long column of a browser gives its items on screen.
pub(super) fn children(
    element: &AXElement,
    role: Option<&str>,
    deadline: Deadline,
) -> Result<Vec<AXElement>, AdapterError> {
    let shown = match role {
        Some("AXTable" | "AXOutline") => rows_and_tail(element, deadline),
        Some("AXList") => column_items(element, deadline),
        _ => None,
    };
    match shown {
        Some(shown) => Ok(shown),
        None => surface_read::elements(element, "AXChildren", deadline),
    }
}

fn rows_and_tail(table: &AXElement, deadline: Deadline) -> Option<Vec<AXElement>> {
    let rows = count(table, "AXRows", deadline)?;
    if rows <= ANCHOR_CHILD_LIMIT {
        return None;
    }
    let mut shown = surface_read::elements(table, "AXVisibleRows", deadline).ok()?;
    if shown.is_empty() || shown.len() >= rows {
        return None;
    }
    for index in tail(rows, count(table, "AXChildren", deadline)?)? {
        shown
            .extend(super::query::child_read::read_child_at(table, None, index, deadline).elements);
    }
    Some(shown)
}

fn column_items(list: &AXElement, deadline: Deadline) -> Option<Vec<AXElement>> {
    if count(list, "AXChildren", deadline)? <= ANCHOR_CHILD_LIMIT
        || !super::query::visible_rows::is_browser_column(list, deadline)
    {
        return None;
    }
    surface_read::elements(list, "AXVisibleChildren", deadline)
        .ok()
        .filter(|shown| !shown.is_empty())
}

/// The indices of what a table lists after its rows: columns, a header, a menu.
/// `None` when the children are not the rows and a few more.
fn tail(rows: usize, children: usize) -> Option<std::ops::Range<usize>> {
    const MAX_TAIL: usize = 128;
    (children.checked_sub(rows)? <= MAX_TAIL).then_some(rows..children)
}

fn count(element: &AXElement, attribute: &str, deadline: Deadline) -> Option<usize> {
    let read = super::query::child_read::read_attribute_children(element, attribute, 0, deadline);
    read.complete.then_some(read.total_count)
}

#[cfg(test)]
mod tests {
    use super::tail;

    #[test]
    fn what_a_table_lists_after_its_rows_is_read() {
        assert_eq!(tail(4_659, 4_661), Some(4_659..4_661));
        assert_eq!(tail(20, 20), Some(20..20));
        assert_eq!(tail(20, 5), None, "children are not the rows");
        assert_eq!(tail(20, 4_659), None, "too many to read one by one");
    }
}
