use super::render;
use crate::{
    AccessibilityNode, ElementIdentifier, IdentifierKind, NodeIdentity, NodePresentation, Rect,
};

fn node(role: &str) -> AccessibilityNode {
    AccessibilityNode {
        ref_id: None,
        role: role.into(),
        identity: NodeIdentity::default(),
        presentation: NodePresentation::default(),
        children_count: None,
        subtree_truncated: false,
        children: Vec::new(),
    }
}

#[test]
fn every_rendered_field_keeps_its_json_string_boundaries() {
    let mut save = node("button");
    save.ref_id = Some("@s1:e1".into());
    save.identity.name = Some("Save \"note\"".into());
    save.identity.description = Some("Save the note".into());
    save.identity.value = Some("ignored while named".into());
    save.presentation.states = vec!["focused".into(), "disabled".into()];
    save.presentation.bounds = Some(Rect {
        x: 12.0,
        y: 8.0,
        width: 64.0,
        height: 28.0,
    });

    let mut field = node("textfield");
    field.ref_id = Some("@s1:e2".into());
    field.identity.name = Some("Title".into());
    field.identity.value = Some("Meeting\nnotes".into());
    field.presentation.descriptors.placeholder = Some("Untitled".into());
    field.presentation.descriptors.shortcut = Some("cmd+n".into());

    let mut unnamed = node("scrollarea");
    unnamed.ref_id = Some("@s1:e3".into());
    unnamed.presentation.states = vec!["offscreen".into()];
    unnamed.identity.native_id = Some(ElementIdentifier {
        kind: IdentifierKind::AxIdentifier,
        value: "history".into(),
    });

    let mut table = node("table");
    table.children_count = Some(24);
    table.subtree_truncated = true;
    table.presentation.descriptors.subrole = Some("grid".into());
    table.presentation.descriptors.role_description = Some("Results grid".into());
    table.presentation.descriptors.row_count = Some(6);
    table.presentation.descriptors.column_count = Some(4);

    let mut root = node("window");
    root.identity.name = Some("Notes".into());
    root.children = vec![save, field, unnamed, table];

    assert_eq!(
        render(&root, "s1"),
        concat!(
            "snapshot @s1\n",
            "- window \"Notes\"\n",
            "  - button \"Save \\\"note\\\"\" [ref=e1, focused, disabled] value=\"ignored while named\" description=\"Save the note\" bounds=12,8,64,28\n",
            "  - textfield \"Title\" [ref=e2] value=\"Meeting\\nnotes\" placeholder=\"Untitled\" shortcut=\"cmd+n\"\n",
            "  - scrollarea [ref=e3, offscreen]\n",
            "  - table subrole=\"grid\" role_description=\"Results grid\" rows=6 cols=4 children=24 truncated"
        )
    );
}

#[test]
fn an_empty_tree_renders_the_header_and_one_line() {
    let mut root = node("window");
    root.identity.name = Some("Empty".into());
    assert_eq!(render(&root, "s9"), "snapshot @s9\n- window \"Empty\"");
}
