use super::*;
use crate::{ProcessId, RefMap, SnapshotOwner, WindowInfo, adapter::minimal_accessibility_node};

fn result() -> snapshot::SnapshotResult {
    snapshot::SnapshotResult {
        tree: minimal_accessibility_node("window", "Doc"),
        refmap: RefMap::new(),
        owner: SnapshotOwner::Window(WindowInfo {
            id: "w-1".into(),
            title: "Doc".into(),
            app: "Fixture".into(),
            pid: ProcessId::new(1),
            process_instance: None,
            bounds: None,
            state: Default::default(),
        }),
        snapshot_id: None,
        complete: true,
        nodes_observed: 1,
        identity_unproven: None,
    }
}

#[test]
fn a_delta_presentation_never_serializes_the_tree() {
    let old = result();
    let bytes = snapshot::since::Baseline::capture(&old, &Default::default())
        .expect("the fixture fits a baseline");
    let baseline: snapshot::since::Baseline =
        serde_json::from_slice(&bytes).expect("the baseline parses");
    let mut presentation =
        SnapshotPresentation::request(SnapshotFormat::Json, Some(&baseline)).unwrap();
    let body = presentation
        .on_snapshot(&old, PresentationTiming::default())
        .unwrap();
    assert!(body.get("tree").is_none());
    assert!(body.get("outline").is_none());
}
