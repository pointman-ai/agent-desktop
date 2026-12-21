use super::{PresentationTiming, SnapshotDelta, SnapshotPresentation};
use crate::snapshot::{SnapshotFormat, SnapshotResult, since::Baseline};
use crate::{
    ProcessId, RefMap, SnapshotOwner, WindowInfo, WindowState, adapter::minimal_accessibility_node,
};

fn form(value: &str) -> SnapshotResult {
    let mut button = minimal_accessibility_node("button", "Save");
    button.ref_id = Some("@s1:e1".into());
    let mut field = minimal_accessibility_node("textfield", "Name");
    field.identity.value = Some(value.into());
    let mut root = minimal_accessibility_node("window", "Doc");
    root.children = vec![button, field];
    SnapshotResult {
        tree: root,
        refmap: RefMap::new(),
        owner: SnapshotOwner::Window(WindowInfo {
            id: "w-1".into(),
            title: "Doc".into(),
            app: "Fixture".into(),
            pid: ProcessId::new(1),
            process_instance: None,
            bounds: None,
            state: WindowState::default(),
        }),
        snapshot_id: Some("s1".into()),
        complete: true,
        nodes_observed: 1,
        identity_unproven: None,
    }
}

fn baseline_of(result: &SnapshotResult) -> Baseline {
    let bytes =
        Baseline::capture(result, &Default::default()).expect("the fixture fits a baseline");
    serde_json::from_slice(&bytes).expect("the baseline parses")
}

fn request<'a>(
    format: SnapshotFormat,
    baseline: Option<&'a Baseline>,
) -> Result<SnapshotPresentation<'a>, crate::AppError> {
    SnapshotPresentation::request(format, baseline.map(|value| value as &dyn SnapshotDelta))
}

#[test]
fn an_outline_presentation_moves_once_to_the_outline_body() {
    let live = form("Ada");
    let mut presentation = request(SnapshotFormat::Outline, None).unwrap();
    let body = presentation
        .on_snapshot(&live, PresentationTiming::default())
        .unwrap();
    assert_eq!(body["format"], "outline");
    assert!(body.get("tree").is_none());
    let outline = body["outline"].as_str().unwrap();
    assert!(
        outline.starts_with("snapshot @s1\n- window \"Doc\"\n"),
        "{outline}"
    );
    assert!(
        outline.contains("  - button \"Save\" [ref=e1]\n"),
        "{outline}"
    );
    assert!(
        outline.contains("  - textfield \"Name\" value=\"Ada\""),
        "{outline}"
    );
    let second = presentation
        .on_snapshot(&live, PresentationTiming::default())
        .unwrap_err();
    assert_eq!(second.code(), "INTERNAL");
}

#[test]
fn a_json_presentation_keeps_the_tree_and_wait_fields() {
    let live = form("Ada");
    let mut presentation = request(SnapshotFormat::Json, None).unwrap();
    let body = presentation
        .on_snapshot(
            &live,
            PresentationTiming {
                elapsed_ms: Some(12),
                matched_selector: Some("button:Save"),
            },
        )
        .unwrap();
    assert_eq!(body["tree"]["role"], "window");
    assert_eq!(body["elapsed_ms"], 12);
    assert_eq!(body["matched_selector"], "button:Save");
    assert!(body.get("outline").is_none() && body.get("format").is_none());
}

#[test]
fn a_baseline_request_presents_a_delta_and_refuses_an_absent_result() {
    let baseline = baseline_of(&form("Ada"));
    assert_eq!(
        request(SnapshotFormat::Outline, Some(&baseline))
            .err()
            .expect("outline rejects the delta")
            .code(),
        "INVALID_ARGS"
    );
    let mut delta = request(SnapshotFormat::Json, Some(&baseline)).unwrap();
    let body = delta
        .on_snapshot(&form("Grace"), PresentationTiming::default())
        .unwrap();
    assert!(body.get("tree").is_none() && body.get("outline").is_none());
    assert_eq!(body["delta"]["updated"].as_array().unwrap().len(), 1);
    let mut absent = request(SnapshotFormat::Json, Some(&baseline)).unwrap();
    assert_eq!(
        absent.on_absent(4, "button:Missing").unwrap_err().code(),
        "INTERNAL"
    );
}

#[test]
fn an_absent_presentation_is_terminal_in_either_format() {
    for format in [SnapshotFormat::Json, SnapshotFormat::Outline] {
        let mut presentation = request(format, None).unwrap();
        let body = presentation.on_absent(12, "button:Save").unwrap();
        assert_eq!(body["target_absent"], true);
        assert_eq!(body["gone"], true);
        assert_eq!(body["elapsed_ms"], 12);
        assert_eq!(body["matched_selector"], "button:Save");
        assert!(body.get("outline").is_none() && body.get("tree").is_none());
        assert_eq!(
            presentation
                .on_absent(12, "button:Save")
                .unwrap_err()
                .code(),
            "INTERNAL"
        );
    }
}
