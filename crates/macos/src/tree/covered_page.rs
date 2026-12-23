//! A web page in a window nobody can see. A renderer draws no frames while
//! other windows cover all of its window, and it publishes accessibility
//! changes with a frame, so its tree stays as it was before the last action
//! until something else is asked of the page. A press then looks as if it did
//! nothing, and the next one looks as if it did what this one asked for. A hit
//! test asks the page without changing it, and the page publishes before it
//! answers. Only a page out of sight is asked, so nothing else pays for it. A
//! minimized window is at no point on screen, so its page can't be asked, and
//! its tree is read as it is.

use agent_desktop_core::{Point, Rect};

#[cfg(target_os = "macos")]
mod imp {
    use std::time::Duration;

    use agent_desktop_core::{Deadline, Point};

    use crate::system::window::{cg_window_stack, window_resolve};
    use crate::tree::{AXElement, element_bounds, hit_test, properties::ax_ipc, surface_read};

    /// How long a page gets to publish after it was asked. In 25 measured runs
    /// on a busy machine it took 8 ms at the median and 40 ms at most.
    const PUBLISH_WAIT: Duration = Duration::from_millis(80);
    const PAGE_ANCESTOR_WALK: usize = 60;

    pub(crate) struct CoveredPage {
        application: AXElement,
        point: Point,
    }

    impl CoveredPage {
        /// The page in the window of `element`. `None` when any of the window
        /// can be seen, when no web page is found in it, or when that cannot be
        /// read: the tree is then read as it is.
        pub(crate) fn of(element: &AXElement, deadline: Deadline) -> Option<Self> {
            let window = window_of(element, deadline)?;
            let bounds = hidden_bounds(&window, deadline)?;
            let application = crate::tree::element_for_pid(ax_ipc::pid(&window, deadline).ok()?);
            super::probe_points(bounds)
                .into_iter()
                .find(|point| shows_page(&application, &window, point, deadline))
                .map(|point| Self { application, point })
        }

        /// Asks the page to publish what changed. It answers on its own time.
        pub(crate) fn publish(&self, deadline: Deadline) {
            hit_test::hit_at_position(&self.application, &self.point, deadline);
        }
    }

    /// Whether the window of `element` is known to be out of sight.
    pub(crate) fn hides(element: &AXElement, deadline: Deadline) -> bool {
        window_of(element, deadline)
            .and_then(|window| hidden_bounds(&window, deadline))
            .is_some()
    }

    /// Where the window is, when none of it can be seen.
    fn hidden_bounds(window: &AXElement, deadline: Deadline) -> Option<agent_desktop_core::Rect> {
        let bounds = element_bounds::read_bounds_with_deadline(window, deadline).ok()??;
        let number = window_resolve::ax_window_id_with_deadline(window, deadline).ok()??;
        let stack = cg_window_stack::capture_stack_once(deadline).ok()?;
        super::out_of_sight(number, bounds, &stack, &displays()).then_some(bounds)
    }

    /// `element` with its tree up to date, ready to be read. Finding a covered
    /// page already asked it to publish, so only the wait is left.
    pub(crate) fn refreshed(element: AXElement, deadline: Deadline) -> AXElement {
        if CoveredPage::of(&element, deadline).is_some() {
            std::thread::sleep(deadline.remaining().min(PUBLISH_WAIT));
        }
        element
    }

    fn window_of(element: &AXElement, deadline: Deadline) -> Option<AXElement> {
        if surface_read::string(element, "AXRole", deadline)
            .ok()?
            .as_deref()
            == Some("AXWindow")
        {
            return Some(element.clone());
        }
        surface_read::element(element, "AXWindow", deadline).ok()?
    }

    /// Whether the application's element at `point` is part of a web page in
    /// `window`, and not in another of its windows at the same place.
    fn shows_page(
        application: &AXElement,
        window: &AXElement,
        point: &Point,
        deadline: Deadline,
    ) -> bool {
        let Some(hit) = hit_test::hit_at_position(application, point, deadline) else {
            return false;
        };
        window_of(&hit, deadline).is_some_and(|owner| crate::tree::same_element(&owner, window))
            && in_page(hit, deadline)
    }

    fn in_page(hit: AXElement, deadline: Deadline) -> bool {
        let mut current = hit;
        for _ in 0..PAGE_ANCESTOR_WALK {
            match surface_read::string(&current, "AXRole", deadline) {
                Ok(Some(role)) if role == "AXWebArea" => return true,
                Ok(Some(role)) if role == "AXWindow" => return false,
                Ok(_) => {}
                Err(_) => return false,
            }
            match surface_read::element(&current, "AXParent", deadline) {
                Ok(Some(parent)) => current = parent,
                _ => return false,
            }
        }
        false
    }

    fn displays() -> Vec<agent_desktop_core::Rect> {
        use core_graphics::display::CGDisplay;
        CGDisplay::active_displays()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|id| {
                let bounds = CGDisplay::new(id).bounds();
                element_bounds::rect_from_parts(bounds.origin, bounds.size)
            })
            .collect()
    }
}

#[cfg(target_os = "macos")]
pub(crate) use imp::{CoveredPage, hides, refreshed};

use crate::system::window::{cg_window_listing::DOCK_WINDOW_LEVEL, stack_window::StackWindow};

/// Whether no part of the window shows: it is not in the on-screen stack (it is
/// minimized, hidden or on another space), or the windows in front of it cover
/// all of it that lies on a display. Only windows below the Dock's level cover:
/// the system keeps see-through ones over the whole display above it. Another
/// see-through window counts, and the page is then asked when it needn't be.
fn out_of_sight(number: i64, bounds: Rect, stack: &[StackWindow], displays: &[Rect]) -> bool {
    let Some(depth) = stack
        .iter()
        .position(|window| window.window_number == number && window.visible)
    else {
        return true;
    };
    let mut showing: Vec<Rect> = displays
        .iter()
        .filter_map(|display| overlap(bounds, *display))
        .collect();
    for front in &stack[..depth] {
        if front.visible && front.alpha > 0.0 && front.layer < DOCK_WINDOW_LEVEL {
            showing = showing
                .into_iter()
                .flat_map(|part| without(part, front.bounds))
                .collect();
        }
    }
    showing.is_empty()
}

/// Where a page is looked for: the middle first, then towards the corners, for
/// a window whose middle is not a page or is under another of the same
/// application's windows.
fn probe_points(bounds: Rect) -> Vec<Point> {
    [
        (0.5, 0.5),
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
    ]
    .into_iter()
    .map(|(across, down)| Point {
        x: bounds.x + bounds.width * across,
        y: bounds.y + bounds.height * down,
    })
    .collect()
}

fn overlap(left: Rect, right: Rect) -> Option<Rect> {
    let x = left.x.max(right.x);
    let y = left.y.max(right.y);
    let width = (left.x + left.width).min(right.x + right.width) - x;
    let height = (left.y + left.height).min(right.y + right.height) - y;
    (width > 0.0 && height > 0.0).then_some(Rect {
        x,
        y,
        width,
        height,
    })
}

/// The parts of `part` that `cover` leaves showing: above, below, left, right.
fn without(part: Rect, cover: Rect) -> Vec<Rect> {
    let Some(hidden) = overlap(part, cover) else {
        return vec![part];
    };
    let (right, bottom) = (part.x + part.width, part.y + part.height);
    let (hidden_right, hidden_bottom) = (hidden.x + hidden.width, hidden.y + hidden.height);
    [
        (part.x, part.y, right, hidden.y),
        (part.x, hidden_bottom, right, bottom),
        (part.x, hidden.y, hidden.x, hidden_bottom),
        (hidden_right, hidden.y, right, hidden_bottom),
    ]
    .into_iter()
    .filter(|(x, y, right, bottom)| right > x && bottom > y)
    .map(|(x, y, right, bottom)| Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
    .collect()
}

#[cfg(test)]
#[path = "covered_page_tests.rs"]
mod tests;
