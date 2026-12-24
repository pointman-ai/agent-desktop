use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LocatorResolutionMeta {
    pub total_matches: u32,
    pub complete: bool,
    pub selection_complete: bool,
    pub truncated: bool,
    /// The search read only the items on screen of a longer list, so an item
    /// that is off screen can be missing from the result.
    pub offscreen_items_unread: bool,
    pub roles_present: Vec<String>,
}
