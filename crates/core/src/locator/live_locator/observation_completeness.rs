#[derive(Debug, Clone, Copy)]
pub(crate) struct ObservationCompleteness {
    pub(crate) subtree_complete: bool,
    pub(crate) predecessors_complete: bool,
    /// Items of a list here or below were left unread because they are off
    /// screen. Everything on screen was read, so the subtree stays complete.
    pub(crate) offscreen_items_unread: bool,
}

impl ObservationCompleteness {
    pub(crate) fn new(subtree_complete: bool) -> Self {
        Self {
            subtree_complete,
            predecessors_complete: true,
            offscreen_items_unread: false,
        }
    }
}
