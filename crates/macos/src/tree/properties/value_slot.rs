#[cfg(target_os = "macos")]
mod imp {
    use crate::tree::{
        observation_usage::ObservationUsage,
        properties::{
            ax_value::retained_ax_element,
            node_attribute_decode,
            node_attribute_status::{NodeAttributeStatus, VALUE},
        },
    };
    use accessibility_sys::{kAXErrorFailure, kAXErrorNoValue};
    use core_foundation::base::CFType;

    #[derive(Debug, Default, PartialEq, Eq)]
    pub(crate) struct ValueSlot {
        pub(crate) text: Option<String>,
        pub(crate) absent: bool,
    }

    /// A radio group's value is its selected button. That is a complete read of a value with no
    /// text; any other type that doesn't decode is a failed one.
    pub(crate) fn read_value_slot(
        item: Option<&CFType>,
        usage: &mut ObservationUsage,
        status: &mut NodeAttributeStatus,
    ) -> ValueSlot {
        let mut slot = ValueSlot::default();
        let Some(item) = item else {
            status.record_slot_error(VALUE, kAXErrorFailure);
            return slot;
        };
        if node_attribute_decode::is_null(item) {
            slot.absent = true;
            return slot;
        }
        if let Some(error) = node_attribute_decode::slot_error(item) {
            status.record_native_slot_error(VALUE, error);
            slot.absent = error == kAXErrorNoValue;
            return slot;
        }
        match node_attribute_decode::text(VALUE, item, usage) {
            Some(value) if value.complete => slot.text = Some(value.value),
            Some(_) => status.record_truncated(VALUE),
            None if retained_ax_element(item).is_some() => {}
            None => status.record_slot_error(VALUE, kAXErrorFailure),
        }
        slot
    }
}

#[cfg(target_os = "macos")]
pub(crate) use imp::read_value_slot;

#[cfg(all(test, target_os = "macos"))]
#[path = "value_slot_tests.rs"]
mod tests;
