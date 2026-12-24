use agent_desktop_core::{AdapterError, Deadline, DeliverySemantics, ErrorCode};

use crate::tree::{AXElement, on_screen, surface_read};

/// What `find_named_descendant` is looking for. An open-menu search takes the
/// first matching item, while a collection search must see every candidate to
/// prove the match is unique — so only a collection search still reads children
/// at the depth cap, where they decide whether the search can fail closed.
///
/// A collection search reads the items on screen of a long list, because
/// reading the others makes the application build them. It notes when a list
/// had others.
pub(crate) enum SelectSearch<'a> {
    MenuItem,
    Collection(&'a mut bool),
}

impl SelectSearch<'_> {
    pub(super) fn takes_first(&self) -> bool {
        matches!(self, Self::MenuItem)
    }

    pub(super) fn children(
        &mut self,
        element: &AXElement,
        deadline: Deadline,
    ) -> Result<Vec<AXElement>, AdapterError> {
        let Self::Collection(offscreen_unread) = self else {
            return surface_read::elements(element, "AXChildren", deadline);
        };
        let role = surface_read::string(element, "AXRole", deadline)?;
        let (items, unread) = on_screen::listed(element, role.as_deref(), deadline)?;
        **offscreen_unread |= unread;
        Ok(items)
    }
}

pub(super) fn no_item(value: &str, offscreen_unread: bool) -> AdapterError {
    let requested = value.chars().count();
    let error = if offscreen_unread {
        AdapterError::new(
            ErrorCode::ElementNotFound,
            format!("No item on screen matched the requested value ({requested} chars)"),
        )
        .with_suggestion(
            "The list has more items off screen, which were not searched. Scroll the list until the item shows, then select it.",
        )
        .with_details(serde_json::json!({
            "kind": "select_item_not_on_screen",
            "complete": false,
            "offscreen_items_unread": true,
        }))
    } else {
        AdapterError::new(
            ErrorCode::ElementNotFound,
            format!("No collection item matched the requested value ({requested} chars)"),
        )
        .with_suggestion("Use find to inspect the collection's available items.")
    };
    error.with_disposition(DeliverySemantics::not_delivered())
}
