use crate::{
    AppError, PlatformAdapter,
    locator::live_locator::{ObservationRequest, ObservationRoot, ObservedTree},
};

/// A renderer that has not published its accessibility tree yet is discovered
/// by walking the tree and failing, so every retry here costs a full
/// observation. Polling that at a fixed short interval spends the whole budget
/// re-walking a tree that is not ready — on a large renderer it burns dozens of
/// complete walks and returns nothing. The wait backs off instead, so a
/// renderer that activates quickly is still caught quickly while one that never
/// activates is retried a handful of times rather than continuously.
const INITIAL_ACTIVATION_RETRY: std::time::Duration = std::time::Duration::from_millis(25);
pub const MAX_ACTIVATION_RETRY: std::time::Duration = std::time::Duration::from_millis(400);

/// How long a page in a window out of sight gets to publish once accessibility
/// is on. It publishes with a frame and draws none there, so waiting longer
/// changes nothing; this covers a window that went out of sight just now.
const HIDDEN_PAGE_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// Observes through the adapter, settling a renderer that has not published
/// its accessibility tree yet. `lease` is the interaction lease the caller
/// already holds, if any: activation reuses it rather than queueing behind the
/// same process's non-reentrant lease until the deadline expires.
pub(crate) fn observe_tree(
    adapter: &dyn PlatformAdapter,
    root: ObservationRoot<'_>,
    request: &ObservationRequest,
    lease: Option<&crate::InteractionLease>,
) -> Result<ObservedTree, AppError> {
    let mut request = request.clone();
    let mut activated: Option<std::time::Instant> = None;
    let mut retry_delay = INITIAL_ACTIVATION_RETRY;
    loop {
        match adapter.observe_tree(root, &request) {
            Ok(tree) => return Ok(tree),
            Err(error) if error.requires_renderer_accessibility_activation() => {
                let since = match activated {
                    Some(since) => since,
                    None => {
                        request.deadline = activate(adapter, root, request.deadline, lease)?;
                        *activated.insert(crate::wait::deadline::now())
                    }
                };
                let mut remaining = request.deadline.remaining();
                if reports_hidden_page(&error) {
                    let waited = crate::wait::deadline::now().saturating_duration_since(since);
                    if waited >= HIDDEN_PAGE_WAIT {
                        return Err(page_not_drawn().into());
                    }
                    remaining = remaining.min(HIDDEN_PAGE_WAIT.saturating_sub(waited));
                }
                if remaining.is_zero() {
                    return Err(request.deadline.timeout_error().into());
                }
                crate::wait::deadline::sleep(remaining.min(retry_delay));
                retry_delay = retry_delay.saturating_mul(2).min(MAX_ACTIVATION_RETRY);
            }
            Err(error) => return Err(AppError::Adapter(error)),
        }
    }
}

/// The adapter's word that the page it waits for is in a window out of sight.
pub const PAGE_HIDDEN: &str = "page_hidden";

fn reports_hidden_page(error: &crate::AdapterError) -> bool {
    error
        .details
        .as_ref()
        .is_some_and(|details| details[PAGE_HIDDEN] == true)
}

pub(crate) const PAGE_NOT_DRAWN: &str = "page_not_drawn";

impl crate::AdapterError {
    /// The page can be read as soon as its window is shown: a wait keeps
    /// polling for that, while a single read reports it.
    pub(crate) fn is_page_not_drawn(&self) -> bool {
        self.details
            .as_ref()
            .is_some_and(|details| details["kind"] == PAGE_NOT_DRAWN)
    }
}

/// Accessibility was turned on first, so that the page publishes as soon as the
/// window shows. The words hold after an action too: only the disposition, which
/// a caller that has acted replaces, says whether anything was done.
fn page_not_drawn() -> crate::AdapterError {
    crate::AdapterError::new(
        crate::ErrorCode::ActionFailed,
        "The window's page can't be read: the window is covered or off screen, and its page \
         hasn't been drawn since accessibility was turned on",
    )
    .with_suggestion(
        "Have the window shown in front for about a second, then take a new snapshot. After \
         that it can be read while covered. Reading it again without showing it gives the same \
         error.",
    )
    .with_details(serde_json::json!({ "kind": PAGE_NOT_DRAWN, "complete": false }))
    .with_disposition(crate::DeliverySemantics::not_delivered())
}

fn activate(
    adapter: &dyn PlatformAdapter,
    root: ObservationRoot<'_>,
    observing: crate::Deadline,
    lease: Option<&crate::InteractionLease>,
) -> Result<crate::Deadline, AppError> {
    let started = crate::wait::deadline::now();
    switch_on(adapter, root, lease).map_err(|error| match error {
        AppError::Adapter(ref adapter_error) if adapter_error.code == crate::ErrorCode::Timeout => {
            observing.timeout_error().into()
        }
        other => other,
    })?;
    Ok(observing.extended_by(crate::wait::deadline::now().saturating_duration_since(started)))
}

fn switch_on(
    adapter: &dyn PlatformAdapter,
    root: ObservationRoot<'_>,
    lease: Option<&crate::InteractionLease>,
) -> Result<(), AppError> {
    let process = root_process(root)?;
    match lease {
        Some(lease) => adapter.activate_renderer_accessibility(process, lease)?,
        None => {
            let acquired = adapter.acquire_interaction_lease(crate::Deadline::standard()?)?;
            adapter.activate_renderer_accessibility(process, &acquired)?;
        }
    }
    Ok(())
}

fn root_process(root: ObservationRoot<'_>) -> Result<crate::ProcessIdentity, AppError> {
    match root {
        ObservationRoot::Application { app, .. } => app
            .process_instance
            .as_deref()
            .map(|instance| crate::ProcessIdentity::new(app.pid, instance)),
        ObservationRoot::Window(window) => window
            .process_instance
            .as_deref()
            .map(|instance| crate::ProcessIdentity::new(window.pid, instance)),
        ObservationRoot::Element { entry, .. } => entry.process.identity(),
    }
    .ok_or_else(|| {
        crate::AdapterError::stale_ref_because("renderer process instance is unavailable").into()
    })
}

#[cfg(test)]
#[path = "renderer_accessibility_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "hidden_page_tests.rs"]
pub(crate) mod hidden_page_tests;
