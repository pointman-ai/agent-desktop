//! Which native ids of one sibling list are row positions, not identity.

use crate::{AccessibilityNode, RefEntry};

#[cfg(test)]
#[path = "ref_positional_id_tests.rs"]
mod tests;

pub(crate) fn mark_positional_native_ids(siblings: &mut [AccessibilityNode]) {
    let evidence: Vec<(&str, Option<&str>)> = siblings
        .iter()
        .map(|sibling| {
            (
                sibling.role.as_str(),
                sibling
                    .identity
                    .native_id
                    .as_ref()
                    .map(|id| id.value.as_str()),
            )
        })
        .collect();
    let flags = positional_flags(&evidence);
    for (sibling, positional) in siblings.iter_mut().zip(flags) {
        sibling.identity.native_id_is_positional |= positional;
    }
}

pub(crate) fn positional_flags(siblings: &[(&str, Option<&str>)]) -> Vec<bool> {
    let mut flags = vec![false; siblings.len()];
    let mut roles: Vec<&str> = Vec::new();
    for (role, _) in siblings {
        if is_collection_item_role(role) && !roles.contains(role) {
            roles.push(role);
        }
    }
    for role in roles {
        let members: Vec<usize> = (0..siblings.len())
            .filter(|index| siblings[*index].0 == role)
            .collect();
        let ids: Vec<Option<u64>> = members
            .iter()
            .map(|index| siblings[*index].1.and_then(canonical_decimal))
            .collect();
        let equals_ordinal = |base: u64| {
            ids.iter()
                .zip(0u64..)
                .all(|(id, ordinal)| *id == Some(ordinal + base))
        };
        if members.len() >= 2 && (equals_ordinal(0) || equals_ordinal(1)) {
            for index in members {
                flags[index] = true;
            }
        }
    }
    flags
}

/// Whether the element is a place an app may fill with something else while its
/// token stays the same, so the token alone does not say what it holds.
pub(crate) fn is_reusable_slot(entry: &RefEntry) -> bool {
    super::records_grid_position(entry)
        || is_its_own_row(entry)
        || (is_collection_item_role(&entry.identity.role) && super::has_stable_text_identity(entry))
}

/// Whether the capture recorded the element as the row it sits in.
pub(crate) fn is_its_own_row(entry: &RefEntry) -> bool {
    entry
        .scope
        .row
        .first()
        .is_some_and(|row| row.retained_object == entry.identity.retained_object)
}

pub(crate) fn is_collection_item_role(role: &str) -> bool {
    matches!(
        crate::Role::from_token(role),
        crate::Role::Option | crate::Role::TreeItem | crate::Role::Row | crate::Role::Cell
    )
}

fn canonical_decimal(text: &str) -> Option<u64> {
    let canonical = !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    canonical.then(|| text.parse().ok()).flatten()
}
