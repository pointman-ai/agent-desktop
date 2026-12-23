//! `--answer-first`: what is left of a command once its answer is out.

use agent_desktop_core::{LaterWatch, PlatformAdapter};

/// Ends the output, so whoever reads the answer stops waiting for more, and
/// then finishes the front watch the action left.
pub(crate) fn finish(later: &LaterWatch, adapter: &dyn PlatformAdapter) {
    if later.is_waiting() {
        end_output();
        later.finish(adapter);
    }
}

/// Points the output streams at `/dev/null` rather than closing them: a file
/// opened later would otherwise take their numbers.
#[cfg(unix)]
fn end_output() {
    use std::os::fd::AsRawFd;
    let Ok(null) = std::fs::OpenOptions::new().write(true).open("/dev/null") else {
        return;
    };
    for stream in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        unsafe { libc::dup2(null.as_raw_fd(), stream) };
    }
}

#[cfg(not(unix))]
fn end_output() {}
