use super::imp::{ValueSlot, read_value_slot};
use crate::tree::{
    observation_usage::ObservationUsage, properties::node_attribute_status::NodeAttributeStatus,
};
use accessibility_sys::{
    AXError, AXUIElementCreateApplication, AXValueCreate, kAXErrorCannotComplete,
    kAXErrorIllegalArgument, kAXErrorNoValue, kAXValueTypeAXError,
};
use core_foundation::{
    array::CFArray,
    base::{CFType, TCFType},
    string::CFString,
};

fn read(item: Option<CFType>) -> (ValueSlot, NodeAttributeStatus) {
    let mut usage = ObservationUsage::new(agent_desktop_core::ObservationBudget::default());
    let mut status = NodeAttributeStatus::default();
    let slot = read_value_slot(item.as_ref(), &mut usage, &mut status);
    (slot, status)
}

fn error_item(error: AXError) -> CFType {
    unsafe {
        CFType::wrap_under_create_rule(AXValueCreate(
            kAXValueTypeAXError,
            &error as *const _ as *const std::ffi::c_void,
        ) as _)
    }
}

#[test]
fn an_element_value_is_a_complete_read_without_text() {
    let element = unsafe {
        CFType::wrap_under_create_rule(AXUIElementCreateApplication(std::process::id() as _) as _)
    };

    let (slot, status) = read(Some(element));

    assert_eq!(slot, ValueSlot::default());
    assert!(!status.value_unknown());
    assert_eq!(status.native_read_failures, 0);
}

#[test]
fn a_read_error_still_leaves_the_value_unknown() {
    let (slot, status) = read(Some(error_item(kAXErrorIllegalArgument)));
    assert_eq!(slot, ValueSlot::default());
    assert!(status.value_unknown());
    assert_eq!(status.native_read_failures, 1);

    let (_, status) = read(Some(error_item(kAXErrorCannotComplete)));
    assert!(status.value_unknown());
    assert!(status.cannot_complete);
}

#[test]
fn an_unfamiliar_type_or_a_missing_slot_still_leaves_the_value_unknown() {
    let array = CFArray::from_CFTypes(&[CFString::new("one")]).into_CFType();

    for item in [Some(array), None] {
        let (slot, status) = read(item);
        assert_eq!(slot, ValueSlot::default());
        assert!(status.value_unknown());
        assert_eq!(status.native_read_failures, 1);
    }
}

#[test]
fn text_and_absent_values_keep_their_meaning() {
    let (slot, status) = read(Some(CFString::new("one").into_CFType()));
    assert_eq!(slot.text.as_deref(), Some("one"));
    assert!(!slot.absent && !status.value_unknown());

    let null = unsafe { CFType::wrap_under_get_rule(core_foundation_sys::base::kCFNull as _) };
    for item in [null, error_item(kAXErrorNoValue)] {
        let (slot, status) = read(Some(item));
        assert!(slot.absent && slot.text.is_none());
        assert!(!status.value_unknown());
    }
}
