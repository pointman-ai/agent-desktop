//! The address of the web page an element is in, from the page itself: the
//! closest web area above it. A frame from another site has a web area of its
//! own, so its fields give that site's address and not the tab's. The title and
//! the address bar are never asked, since a page or a person can write those.

use agent_desktop_core::{AdapterError, Deadline, actions::page_origin::PageOrigin};

use super::{AXElement, surface_read};

const PAGE_ANCESTOR_WALK: usize = 200;

/// Refuses unless the page `element` is in is on `origin`.
pub(crate) fn ensure_on(
    element: &AXElement,
    origin: &PageOrigin,
    deadline: Deadline,
) -> Result<(), AdapterError> {
    let page = page_url(element, deadline)?;
    if page.as_deref().is_some_and(|url| origin.is_of(url)) {
        return Ok(());
    }
    Err(origin.refusal(page.as_deref()))
}

/// An ancestor that gives no role may be another site's frame, so it ends the
/// walk without an address and is never passed over.
fn page_url(element: &AXElement, deadline: Deadline) -> Result<Option<String>, AdapterError> {
    let mut current = surface_read::element(element, "AXParent", deadline)?;
    for _ in 0..PAGE_ANCESTOR_WALK {
        let Some(ancestor) = current else {
            return Ok(None);
        };
        match surface_read::string(&ancestor, "AXRole", deadline)?.as_deref() {
            Some("AXWebArea") => return Ok(url(&ancestor, deadline)),
            None | Some("AXWindow" | "AXApplication") => return Ok(None),
            _ => {}
        }
        current = surface_read::element(&ancestor, "AXParent", deadline)?;
    }
    Ok(None)
}

fn url(page: &AXElement, deadline: Deadline) -> Option<String> {
    use core_foundation::{
        base::{CFType, TCFType},
        string::CFString,
        url::CFURL,
    };
    let attribute = CFString::new("AXURL");
    let (error, value) = super::properties::ax_ipc::copy_attribute_value(
        page,
        attribute.as_concrete_TypeRef(),
        deadline,
    );
    if value.is_null() {
        return None;
    }
    let value = unsafe { CFType::wrap_under_create_rule(value) };
    if error != accessibility_sys::kAXErrorSuccess {
        return None;
    }
    let url = value.downcast::<CFURL>()?;
    Some(url.absolute().get_string().to_string())
}
