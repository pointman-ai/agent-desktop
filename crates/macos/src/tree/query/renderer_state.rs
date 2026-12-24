//! What a finished walk says about the application's web page: published, still
//! to be asked for, or perhaps missing.

use crate::tree::{AXElement, covered_page, renderer_evidence::RendererEvidence, renderer_probe};
use agent_desktop_core::{AdapterError, Deadline, LocatorStats, ObservedTree};
use serde_json::json;

pub(super) struct Walk<'a> {
    pub(super) window: AXElement,
    pub(super) pid: i32,
    pub(super) process_instance: Option<&'a str>,
    pub(super) activation_eligible: bool,
    pub(super) reached_end: bool,
    pub(super) web_surface: bool,
    pub(super) native_content: bool,
    pub(super) stats: LocatorStats,
}

/// The tree, unless the renderer has to be asked for its page first.
pub(super) fn settle(
    tree: ObservedTree,
    walk: Walk<'_>,
    deadline: Deadline,
) -> Result<ObservedTree, AdapterError> {
    let absence_proven = tree.is_complete() && walk.reached_end;
    let eligible = walk.web_surface || (walk.activation_eligible && tree.is_complete());
    let must_activate = match walk.process_instance {
        Some(instance) if eligible => renderer_probe::activation_required(
            walk.pid,
            instance,
            RendererEvidence {
                web_surface: walk.web_surface,
                absence_proven,
                native_content: walk.native_content,
            },
            || draws_pages(&walk),
            deadline,
        )?,
        _ => false,
    };
    let no_page = walk.activation_eligible && !walk.web_surface && absence_proven;
    match verdict(
        must_activate,
        no_page,
        walk.native_content,
        || draws_pages(&walk),
        || covered_page::hides(&walk.window, deadline),
    ) {
        Verdict::Read => Ok(tree),
        Verdict::MayLackPage => Ok(tree.with_page_may_be_missing()),
        Verdict::Activate { hidden } => Err(activation_required(walk.pid, hidden, walk.stats)),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Read,
    /// The application may really have no page here, so what was read is given.
    MayLackPage,
    /// The application must have a page. `hidden` says it cannot publish one.
    Activate {
        hidden: bool,
    },
}

/// `draws_pages` looks at the application's bundle and `covered` at the window
/// stack, so only a walk without a page asks. A browser's window without one
/// says so even in sight, where its page may only be late.
fn verdict(
    must_activate: bool,
    no_page: bool,
    native_content: bool,
    draws_pages: impl FnOnce() -> bool,
    covered: impl FnOnce() -> bool,
) -> Verdict {
    if must_activate {
        let hidden = no_page && !native_content && draws_pages() && covered();
        return Verdict::Activate { hidden };
    }
    if no_page && draws_pages() {
        return Verdict::MayLackPage;
    }
    Verdict::Read
}

fn draws_pages(walk: &Walk<'_>) -> bool {
    crate::system::renderer_kind::draws_chromium_pages(walk.pid)
}

fn activation_required(pid: i32, hidden: bool, stats: LocatorStats) -> AdapterError {
    let mut error = AdapterError::renderer_accessibility_activation_required(
        "The application requires accessibility activation before its surface is ready",
    );
    if let Some(details) = error
        .details
        .as_mut()
        .and_then(serde_json::Value::as_object_mut)
    {
        details.insert("pid".into(), json!(pid));
        details.insert("complete".into(), json!(true));
        details.insert("renderer_ready".into(), json!(false));
        details.insert(agent_desktop_core::PAGE_HIDDEN.into(), json!(hidden));
        details.insert("query_stats".into(), json!(stats));
    }
    error
}

#[cfg(test)]
#[path = "renderer_state_tests.rs"]
mod tests;
