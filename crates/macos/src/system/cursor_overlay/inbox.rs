//! The renderer's controls, read off its socket on a thread of their own.
//!
//! Drawing holds the main thread for as long as a cursor travels. Reading
//! beside it lets a control that asks not to wait be acknowledged the moment
//! it arrives, and lets a cursor that has fallen behind skip to the newest
//! target instead of replaying every move in between.

use agent_desktop_core::CursorOverlayControl;
use std::collections::VecDeque;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

type Delivery = std::io::Result<(CursorOverlayControl, UnixStream)>;

pub(super) enum Received {
    Control(Box<CursorOverlayControl>, UnixStream),
    Nothing,
    Failed(std::io::Error),
}

pub(super) struct Inbox {
    arriving: Receiver<Delivery>,
    waiting: VecDeque<(CursorOverlayControl, UnixStream)>,
    failed: Option<std::io::Error>,
}

impl Inbox {
    /// Reads the controls meant for the renderer `initial` started.
    pub(super) fn open(listener: UnixListener, initial: &CursorOverlayControl) -> Self {
        let (sender, arriving) = channel();
        let session = initial.session_id().to_owned();
        let agent = initial.agent_id().map(str::to_owned);
        std::thread::spawn(move || read_all(&listener, &session, agent.as_deref(), &sender));
        Self {
            arriving,
            waiting: VecDeque::new(),
            failed: None,
        }
    }

    /// The next control to draw, waiting up to `timeout` for one. A control
    /// already acknowledged is dropped when a later travel is waiting too.
    pub(super) fn next(&mut self, timeout: Duration) -> Received {
        if self.waiting.is_empty() && self.failed.is_none() {
            match self.arriving.recv_timeout(timeout) {
                Ok(delivery) => self.keep(delivery),
                Err(RecvTimeoutError::Timeout) => return Received::Nothing,
                Err(RecvTimeoutError::Disconnected) => {
                    return Received::Failed(std::io::ErrorKind::BrokenPipe.into());
                }
            }
        }
        while let Ok(delivery) = self.arriving.try_recv() {
            self.keep(delivery);
        }
        if let Some((control, stream)) = self.waiting.pop_front() {
            return Received::Control(Box::new(control), stream);
        }
        self.failed
            .take()
            .map_or(Received::Nothing, Received::Failed)
    }

    fn keep(&mut self, delivery: Delivery) {
        match delivery {
            Ok((control, stream)) => {
                if control.is_no_wait() && control.is_travel() {
                    self.waiting.retain(|(earlier, _)| !earlier.is_no_wait());
                }
                self.waiting.push_back((control, stream));
            }
            Err(error) => self.failed = Some(error),
        }
    }
}

fn read_all(
    listener: &UnixListener,
    session: &str,
    agent: Option<&str>,
    sender: &Sender<Delivery>,
) {
    loop {
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                let _ = sender.send(Err(error));
                return;
            }
        };
        if prepare_stream(&stream).is_err() {
            continue;
        }
        let Ok(control) = super::child::read_control(&mut stream) else {
            continue;
        };
        if !is_for(&control, session, agent) {
            continue;
        }
        if control.is_no_wait() {
            let _ = stream.write_all(&[1]);
        }
        if sender.send(Ok((control, stream))).is_err() {
            return;
        }
    }
}

fn is_for(control: &CursorOverlayControl, session: &str, agent: Option<&str>) -> bool {
    control.session_id() == session
        && (control.agent_id() == agent
            || (control.agent_id().is_none() && (control.is_transient() || control.is_disable())))
}

pub(super) fn prepare_stream(stream: &UnixStream) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    stream.set_write_timeout(Some(Duration::from_secs(1)))
}

#[cfg(test)]
#[path = "inbox_tests.rs"]
mod tests;
