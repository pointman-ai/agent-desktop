use super::*;
use agent_desktop_core::{
    CursorMotionProfile, CursorOverlayConfig, CursorOverlayInstruction, CursorPhase, Point,
};
use std::io::Read;
use std::path::PathBuf;

struct Fixture {
    inbox: Inbox,
    socket: PathBuf,
}

impl Fixture {
    fn open(tag: &str) -> Self {
        let socket = PathBuf::from(format!("/tmp/ci-{}-{tag}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        let inbox = Inbox::open(listener, &present(0.0, CursorPhase::Travel, false));
        Self { inbox, socket }
    }

    fn send(&self, control: &CursorOverlayControl) -> UnixStream {
        let mut stream = UnixStream::connect(&self.socket).unwrap();
        stream
            .write_all(&serde_json::to_vec(control).unwrap())
            .unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        stream
    }

    fn drawn(&mut self) -> Vec<(f64, CursorPhase)> {
        let mut drawn = Vec::new();
        while let Received::Control(control, _) = self.inbox.next(Duration::from_millis(200)) {
            let instruction = control.instruction().unwrap();
            drawn.push((instruction.destination().x, instruction.phase()));
        }
        drawn
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket);
    }
}

fn present(x: f64, phase: CursorPhase, no_wait: bool) -> CursorOverlayControl {
    let config = CursorOverlayConfig::enabled(None, 6).unwrap();
    let instruction = CursorOverlayInstruction::new(Point { x, y: 0.0 }, &config, false)
        .unwrap()
        .with_phase(phase);
    let mut motion = CursorMotionProfile::default();
    motion.set_no_wait(no_wait);
    CursorOverlayControl::present("run-inbox".into(), instruction).with_motion(motion)
}

fn acknowledged(mut stream: UnixStream) -> bool {
    stream.read_exact(&mut [0_u8; 1]).is_ok()
}

#[test]
fn a_no_wait_control_is_acknowledged_before_anything_is_drawn() {
    let mut fixture = Fixture::open("ack");
    let sent = fixture.send(&present(1.0, CursorPhase::Travel, true));
    assert!(acknowledged(sent), "nothing has taken it off the inbox yet");
    assert_eq!(fixture.drawn(), [(1.0, CursorPhase::Travel)]);
}

#[test]
fn a_control_that_waits_is_acknowledged_only_by_the_drawing() {
    let fixture = Fixture::open("wait");
    let sent = fixture.send(&present(1.0, CursorPhase::Travel, false));
    assert!(!acknowledged(sent));
}

#[test]
fn a_cursor_that_fell_behind_skips_to_the_newest_target() {
    let mut fixture = Fixture::open("skip");
    for (x, phase) in [
        (1.0, CursorPhase::Travel),
        (1.0, CursorPhase::Effect),
        (2.0, CursorPhase::Travel),
        (2.0, CursorPhase::Effect),
    ] {
        assert!(acknowledged(fixture.send(&present(x, phase, true))));
    }
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(
        fixture.drawn(),
        [(2.0, CursorPhase::Travel), (2.0, CursorPhase::Effect)]
    );
}

#[test]
fn a_travel_someone_waits_on_skips_the_moves_nobody_does() {
    let mut fixture = Fixture::open("clear");
    for phase in [CursorPhase::Travel, CursorPhase::Effect] {
        assert!(acknowledged(fixture.send(&present(1.0, phase, true))));
    }
    let waits = fixture.send(&present(2.0, CursorPhase::Travel, false));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(fixture.drawn(), [(2.0, CursorPhase::Travel)]);
    drop(waits);
}

#[test]
fn a_control_someone_waits_on_is_never_skipped() {
    let mut fixture = Fixture::open("keep");
    let waits = fixture.send(&present(1.0, CursorPhase::Travel, false));
    assert!(acknowledged(fixture.send(&present(
        2.0,
        CursorPhase::Travel,
        true
    ))));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(
        fixture.drawn(),
        [(1.0, CursorPhase::Travel), (2.0, CursorPhase::Travel)]
    );
    drop(waits);
}

#[test]
fn another_sessions_control_is_ignored() {
    let mut fixture = Fixture::open("other");
    let config = CursorOverlayConfig::enabled(None, 6).unwrap();
    let instruction =
        CursorOverlayInstruction::new(Point { x: 1.0, y: 0.0 }, &config, false).unwrap();
    fixture.send(&CursorOverlayControl::present(
        "run-other".into(),
        instruction,
    ));
    assert!(fixture.drawn().is_empty());
}
