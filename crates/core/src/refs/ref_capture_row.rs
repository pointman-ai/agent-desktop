//! The row each captured element sits in, recorded so a ref can tell later that
//! an app reused the row for something else.

use super::CaptureProof;
use crate::{
    RefEntryIdentity, ScopeChain,
    locator::{LocatorQuery, live_locator::materialize_ref_entry},
    refs::ref_identity::{
        element_token, has_stable_text_identity, ref_positional_id::is_collection_item_role,
    },
    refs::scope_chain::{chain_slots_bytes, identity_memory_bytes},
    tree::accname::non_blank,
};

impl CaptureProof<'_> {
    /// The nearest named row around node `index`; without one, the nearest named
    /// cell; without either, the nearest named group, `index` itself included,
    /// that has another named group beside it, as rows an app draws itself have.
    pub(super) fn row_of(&self, index: usize) -> ScopeChain {
        let nearest = |from: Option<usize>, is_slot: fn(&str) -> bool| {
            std::iter::successors(from, |at| self.parent_of(*at))
                .filter(|at| self.role_at(*at).is_some_and(is_slot))
                .map(|at| self.row_identity(at))
                .find(|row| !row.is_empty())
        };
        let parent = self.parent_of(index);
        nearest(parent, |role| {
            is_collection_item_role(role) && role != "cell"
        })
        .or_else(|| nearest(parent, |role| role == "cell"))
        .or_else(|| nearest(Some(index), |role| role == "group"))
        .unwrap_or_default()
    }

    fn role_at(&self, index: usize) -> Option<&str> {
        self.observed.nodes[index]
            .evidence
            .role
            .known()
            .map(String::as_str)
    }

    /// Whether another named group shares the parent of the group at `index`. A
    /// lone group is a pane or a toolbar, whose name may change in place.
    fn has_named_group_beside(&self, index: usize) -> bool {
        self.parent_of(index).is_some_and(|parent| {
            self.observed.nodes[parent].children.iter().any(|child| {
                let child = *child as usize;
                let name = self.observed.nodes[child].evidence.name.known();
                child != index
                    && self.role_at(child) == Some("group")
                    && non_blank(name.map(String::as_str)).is_some()
            })
        })
    }

    /// The one identity recorded for the row at `index`, charged to the same
    /// memory budget as the scope chains; a row past the budget is not recorded.
    fn row_identity(&self, index: usize) -> ScopeChain {
        let Ok(mut scoped) = self.scoped.lock() else {
            return ScopeChain::default();
        };
        if let Some(known) = scoped.rows.get(&index) {
            return known.clone();
        }
        let source = &self.observed.source;
        let entry = materialize_ref_entry(
            &self.observed.nodes[index],
            source,
            &LocatorQuery::default(),
        );
        let identity = RefEntryIdentity {
            native_id: None,
            ..entry.identity.clone()
        };
        let named = element_token(&entry).is_some()
            && has_stable_text_identity(&entry)
            && (entry.identity.role != "group" || self.has_named_group_beside(index));
        let bytes = identity_memory_bytes(&identity) + chain_slots_bytes(1);
        let row = if named && scoped.try_charge(bytes) {
            ScopeChain::from_owned(vec![identity])
        } else {
            ScopeChain::default()
        };
        scoped.rows.insert(index, row.clone());
        row
    }
}
