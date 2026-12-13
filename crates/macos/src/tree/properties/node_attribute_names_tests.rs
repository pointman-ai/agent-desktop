use super::*;
use crate::tree::properties::node_attribute_status::{
    AX_DOM_IDENTIFIER, AX_IDENTIFIER, DESCRIPTION, LABEL, PLACEHOLDER, POSITION, ROLE, SIZE,
    SUBROLE, TITLE, TITLE_ELEMENT, VALUE,
};
use agent_desktop_core::EvidenceRequirements;

#[test]
fn role_plan_requests_role_and_subrole_instead_of_every_attribute() {
    let requirements = EvidenceRequirements {
        role: true,
        ..EvidenceRequirements::default()
    };

    assert_eq!(attribute_mask(requirements).count_ones(), 2);
    assert_eq!(
        attribute_mask(EvidenceRequirements::snapshot()).count_ones(),
        NODE_ATTRIBUTE_COUNT as u32
    );
}

#[test]
fn name_plan_avoids_actions_bounds_states_and_identifiers() {
    let requirements = EvidenceRequirements {
        role: true,
        name: true,
        ..EvidenceRequirements::default()
    };
    let requested = requested_indices(attribute_mask(requirements)).collect::<Vec<_>>();

    assert_eq!(
        requested,
        [
            ROLE,
            TITLE,
            DESCRIPTION,
            VALUE,
            LABEL,
            PLACEHOLDER,
            TITLE_ELEMENT,
            SUBROLE
        ]
    );
}

#[test]
fn role_only_selected_anchor_plan_is_exactly_six_cheap_attributes() {
    let mut requirements = EvidenceRequirements {
        role: true,
        identifiers: true,
        ..EvidenceRequirements::default()
    };
    requirements.ref_evidence.bounds = true;
    let requested = requested_indices(attribute_mask(requirements)).collect::<Vec<_>>();

    assert_eq!(
        requested,
        [
            ROLE,
            AX_IDENTIFIER,
            AX_DOM_IDENTIFIER,
            POSITION,
            SIZE,
            SUBROLE
        ]
    );
}

#[test]
fn value_plan_never_fetches_secure_text_content() {
    let requirements = EvidenceRequirements::snapshot();

    assert!(!should_read_value(
        requirements,
        Some("AXTextField"),
        Some("AXSecureTextField"),
        true,
        true,
    ));
    assert!(should_read_value(
        requirements,
        Some("AXTextField"),
        None,
        true,
        true,
    ));
    assert!(!should_read_value(requirements, None, None, false, true,));
    assert!(!should_read_value(
        requirements,
        Some("AXTextField"),
        None,
        true,
        false,
    ));
    assert_eq!(
        safe_attribute_mask(requirements)
            & crate::tree::properties::node_attribute_status::attribute_bit(
                crate::tree::properties::node_attribute_status::VALUE
            ),
        0
    );
}

#[test]
fn structural_roles_never_pay_for_an_empty_value_read() {
    let requirements = EvidenceRequirements::snapshot();
    let roles = [
        "AXApplication",
        "AXWindow",
        "AXScrollArea",
        "AXToolbar",
        "AXMenu",
        "AXSheet",
        "AXDrawer",
        "AXPopover",
        "AXWebArea",
        "AXImage",
        "AXLink",
        "AXList",
        "AXTable",
        "AXOutline",
        "AXColumn",
        "AXTabGroup",
        "AXRadioGroup",
        "AXRuler",
        "AXMatte",
        "AXLayoutItem",
        "AXSeparator",
    ];

    for role in roles {
        assert!(
            !should_read_value(requirements, Some(role), None, true, true),
            "{role} is structural and carries no AXValue, so reading one is a wasted round trip"
        );
    }
}

#[test]
fn structural_subroles_skip_the_value_read_too() {
    let requirements = EvidenceRequirements::snapshot();
    let subroles = [
        "AXLandmarkBanner",
        "AXLandmarkComplementary",
        "AXLandmarkContentInfo",
        "AXLandmarkForm",
        "AXLandmarkMain",
        "AXLandmarkNavigation",
        "AXLandmarkSearch",
        "AXDocumentRegion",
        "AXDocumentArticle",
        "AXTabPanel",
        "AXSeparatorDockItem",
    ];

    for subrole in subroles {
        assert!(
            !should_read_value(requirements, Some("AXGroup"), Some(subrole), true, true),
            "{subrole} canonicalises to a structural role and must skip the value read"
        );
    }
}

#[test]
fn value_carrying_roles_still_read_their_value() {
    let requirements = EvidenceRequirements::snapshot();
    let roles = [
        "AXButton",
        "AXTextField",
        "AXStaticText",
        "AXCheckBox",
        "AXRadioButton",
        "AXSlider",
        "AXScrollBar",
        "AXHandle",
        "AXComboBox",
        "AXSplitter",
        "AXHeading",
        "AXMenuItem",
        "AXValueIndicator",
        "AXSwitch",
        "AXGroup",
        "AXCell",
        "AXRow",
        "AXOutlineRow",
        "AXUnknown",
    ];

    for role in roles {
        assert!(
            should_read_value(requirements, Some(role), None, true, true),
            "{role} can publish state or content through AXValue and must keep reading it"
        );
    }
}

#[test]
fn a_switch_subrole_on_a_group_is_not_treated_as_structural() {
    let requirements = EvidenceRequirements::snapshot();

    assert!(should_read_value(
        requirements,
        Some("AXGroup"),
        Some("AXSwitch"),
        true,
        true
    ));
    assert!(should_read_value(
        requirements,
        Some("AXGroup"),
        Some("AXToggle"),
        true,
        true
    ));
    assert!(should_read_value(
        requirements,
        Some("AXGroup"),
        None,
        true,
        true
    ));
}
