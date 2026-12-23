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
};

impl CaptureProof<'_> {
    /// The nearest named row around node `index`, or the nearest named cell when
    /// no row around it has a name.
    pub(super) fn row_of(&self, index: usize) -> ScopeChain {
        let around = |cells: bool| {
            std::iter::successors(self.parent_of(index), |at| self.parent_of(*at))
                .filter(|at| {
                    let role = self.observed.nodes[*at].evidence.role.known();
                    role.is_some_and(|role| {
                        is_collection_item_role(role) && (role == "cell") == cells
                    })
                })
                .map(|at| self.row_identity(at))
                .find(|row| !row.is_empty())
        };
        around(false).or_else(|| around(true)).unwrap_or_default()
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
        let named = element_token(&entry).is_some() && has_stable_text_identity(&entry);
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
