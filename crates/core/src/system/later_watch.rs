//! The end of a front watch, left for after the answer. A caller that looks at
//! the window next anyway can have a command's answer as soon as the action is
//! done, while the command goes on giving the focus back to the user until the
//! watch has run.

use std::sync::{Arc, Mutex, PoisonError};

use super::front_pending::FrontPending;
use crate::adapter::PlatformAdapter;

/// Holds the newest watch left unfinished. A batch leaves one for each action:
/// the next action's own guard covers the time after the one before it.
#[derive(Clone, Default)]
pub struct LaterWatch(Arc<Mutex<Option<FrontPending>>>);

impl std::fmt::Debug for LaterWatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LaterWatch")
    }
}

impl LaterWatch {
    pub(super) fn leave(&self, pending: FrontPending) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(pending);
    }

    /// Whether a watch is waiting to be finished.
    pub fn is_waiting(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    /// Finishes the watch that was left, if one was.
    pub fn finish(&self, adapter: &dyn PlatformAdapter) {
        let left = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(pending) = left {
            pending.finish(adapter);
        }
    }
}
