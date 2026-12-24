//! A snapshot of a long table or outline reads only the rows on screen plus any
//! `AXHeader`, keeping each row's native index. Tables whose rows all fit on
//! screen are read through normal children instead.
//!
//! The columns of a browser, such as Finder's column view, are read the same
//! way by every child read. Each one lists a whole parent folder, and reading
//! an item makes the application build it.
//!
//! Once a list is known to be long, a read that fails gives a partial answer:
//! reading the whole list instead would make the application build every row.

use super::{
    child_read::ChildRead, child_read_budget::ChildReadBudget, child_source::ChildIndices,
};
#[cfg(any(target_os = "macos", test))]
use super::{
    child_read_status::ChildReadStatus,
    child_source_availability::ChildSourceAvailability::{Available, Unavailable},
    long_list::{LongList, SHORT_LIST, Shown, shown, unread},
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
    if !enabled || budget.max_elements == 0 {
        return None;
    }
    let list = super::long_list::NativeList::new(element, role, budget, deadline);
    ROW_CONTAINERS
        .contains(&role?)
        .then(|| rows(&list, budget.max_elements))
        .flatten()
}

#[cfg(any(target_os = "macos", test))]
fn shows_nothing(read: &ChildRead) -> bool {
    read.source_availability == Available && read.total_count == 0
}

/// A long list that shows no item, such as one in a closed split pane.
#[cfg(any(target_os = "macos", test))]
fn all_offscreen(total: usize, status: ChildReadStatus) -> ChildRead {
    ChildRead {
        total_count: total,
        source_indices: ChildIndices::OnScreen(Vec::new()),
        status,
        ..ChildRead::empty(true)
    }
}

/// The indices of a read that holds every item on screen.
#[cfg(any(target_os = "macos", test))]
fn on_screen(read: &ChildRead) -> ChildIndices {
    ChildIndices::OnScreen(
        (0..read.elements.len())
            .map(|position| read.source_indices.index_of(position))
            .collect(),
    )
}

/// The rows on screen of a long table or outline. `None` when it may be read
/// whole: it is short, shows every row, or cannot say which rows it shows.
#[cfg(any(target_os = "macos", test))]
fn rows(list: &impl LongList, max_elements: usize) -> Option<ChildRead> {
    let children = list.count("AXChildren");
    if children.source_availability == Unavailable
        || (children.complete && children.total_count <= SHORT_LIST)
    {
        return None;
    }
    let (child_count, mut status) = (children.total_count, children.status);
    if !children.complete {
        return Some(unread(child_count, status));
    }
    let rows = list.count("AXRows");
    if rows.source_availability == Unavailable && !list.has("AXRows") {
        return None;
    }
    let row_count = rows.total_count;
    let total = child_count.max(row_count);
    status.merge(rows.status);
    if !rows.complete {
        return Some(unread(total, status));
    }
    let mut read = match shown(list, "AXVisibleRows") {
        Shown::Unsupported => return None,
        Shown::Failed(failed) => {
            status.merge(failed);
            return Some(unread(total, status));
        }
        Shown::Items(read) if read.total_count >= row_count => return None,
        Shown::Items(read) if shows_nothing(&read) => return Some(all_offscreen(total, status)),
        Shown::Items(read) => read,
    };
    let mut cut_off = read.truncated();
    status.merge(std::mem::take(&mut read.status));
    let same = |index: usize, target: &AXElement| {
        index < child_count
            && list
                .child_at(index)
                .is_some_and(|found| crate::tree::same_element(&found, target))
    };
    let header = list.header();
    status.attempts += 2;
    let shown_rows = read.elements.len();
    let placed = read.elements.first().zip(read.elements.last());
    let placed = placed.and_then(|(first, last)| {
        let start = window_offset(
            list.index_of(first)?,
            list.index_of(last)?,
            shown_rows,
            row_count,
        )?;
        let header = header.as_ref().ok().and_then(Option::as_ref);
        if same(start, first) {
            let after = header.and_then(|header| {
                [child_count.checked_sub(1), Some(row_count)]
                    .into_iter()
                    .flatten()
                    .find(|&candidate| candidate >= start + shown_rows && same(candidate, header))
                    .map(HeaderSlot::AfterRows)
            });
            return Some((start, start, after));
        }
        let next = start + 1;
        (same(0, header?) && same(next, first)).then_some((
            start,
            next,
            Some(HeaderSlot::BeforeRows),
        ))
    });
    let Some((start, row_start, slot)) = placed else {
        return Some(unread(total, status));
    };
    read.complete = header.is_ok();
    match (header.ok().flatten(), slot) {
        (Some(header), Some(slot)) if shown_rows < max_elements && shown_rows + 1 < total => {
            match slot {
                HeaderSlot::BeforeRows => read.elements.insert(0, header),
                HeaderSlot::AfterRows(_) => read.elements.push(header),
            }
            read.source_indices = child_indices(start, shown_rows, Some(slot));
        }
        (Some(_), Some(_)) => {
            cut_off = true;
            read.source_indices = ChildIndices::Contiguous(row_start);
        }
        _ => read.source_indices = ChildIndices::Contiguous(row_start),
    }
    if !cut_off {
        read.source_indices = on_screen(&read);
    }
    read.total_count = total;
    read.status = status;
    Some(read)
}

/// The items on screen of a long browser column. `None` when the list is not
/// one, is short, or shows every item.
#[cfg(any(target_os = "macos", test))]
pub(super) fn column(list: &impl LongList) -> Option<ChildRead> {
    let all = list.count("AXChildren");
    if all.source_availability == Unavailable
        || (all.complete && all.total_count <= SHORT_LIST)
        || list.is_browser_column() == Some(false)
    {
        return None;
    }
    let (total, mut status) = (all.total_count, all.status);
    if !all.complete {
        return Some(unread(total, status));
    }
    let mut read = match shown(list, "AXVisibleChildren") {
        Shown::Unsupported => return None,
        Shown::Failed(failed) => {
            status.merge(failed);
            return Some(unread(total, status));
        }
        Shown::Items(read) if read.total_count >= total => return None,
        Shown::Items(read) if shows_nothing(&read) => return Some(all_offscreen(total, status)),
        Shown::Items(read) => read,
    };
    let cut_off = read.truncated();
    status.merge(std::mem::take(&mut read.status));
    let ends = read.elements.first().zip(read.elements.last());
    let start = ends.and_then(|(first, last)| {
        let first_top = list.top_of(first)?;
        let start = run_start(read.elements.len(), total, |index| {
            status.attempts += 1;
            Some(list.top_of(&list.child_at(index)?)? < first_top)
        })?;
        let end = start + read.elements.len() - 1;
        status.attempts += 2;
        (crate::tree::same_element(&list.child_at(start)?, first)
            && crate::tree::same_element(&list.child_at(end)?, last))
        .then_some(start)
    });
    let Some(start) = start else {
        return Some(unread(total, status));
    };
    read.source_indices = ChildIndices::Contiguous(start);
    if !cut_off {
        read.source_indices = on_screen(&read);
    }
    read.total_count = total;
    read.status = status;
    Some(read)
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
