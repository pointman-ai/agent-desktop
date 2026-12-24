//! A long list in which any one read can be made to fail. It counts the items
//! it was asked for, as an application counts the ones it builds.

use super::{super::child_read::ChildRead, LongList};
use crate::tree::{AXElement, query::child_source_availability::ChildSourceAvailability};
use std::cell::{Cell, RefCell};

pub(crate) const TOTAL: usize = 4_659;
pub(crate) const FIRST: usize = 2_000;
pub(crate) const SHOWN: usize = 14;

pub(crate) struct FakeList {
    pub(crate) fails: &'static str,
    pub(crate) total: usize,
    pub(crate) tail: usize,
    pub(crate) on_screen: usize,
    pub(crate) budget: usize,
    pub(crate) selected: usize,
    pub(crate) built: Cell<usize>,
    pub(crate) whole_reads: RefCell<Vec<String>>,
}

pub(crate) fn failing(fails: &'static str) -> FakeList {
    FakeList {
        fails,
        total: TOTAL,
        tail: 0,
        on_screen: SHOWN,
        budget: 4_096,
        selected: 0,
        built: Cell::new(0),
        whole_reads: RefCell::default(),
    }
}

/// An element that stands for the item at `index`. No read is sent to it.
pub(crate) fn item(index: usize) -> AXElement {
    let pid = 1_000_000 + i32::try_from(index).unwrap();
    AXElement(unsafe { accessibility_sys::AXUIElementCreateApplication(pid) })
}

fn index(item: &AXElement) -> usize {
    let mut pid = 0;
    unsafe { accessibility_sys::AXUIElementGetPid(item.0, &mut pid) };
    usize::try_from(pid - 1_000_000).unwrap()
}

impl FakeList {
    fn failed(&self, read: &str) -> bool {
        self.fails == read
    }

    fn shown(&self) -> usize {
        self.on_screen.min(self.total)
    }

    fn first(&self) -> usize {
        FIRST.min(self.total - self.shown())
    }
}

impl LongList for FakeList {
    fn count(&self, attribute: &str) -> ChildRead {
        if self.failed(&format!("count {attribute}")) {
            return ChildRead::empty(false);
        }
        if attribute == "AXSelectedChildren" {
            return ChildRead {
                total_count: self.selected,
                ..ChildRead::empty(true)
            };
        }
        let tail = if attribute == "AXChildren" {
            self.tail
        } else {
            0
        };
        ChildRead {
            total_count: self.total + tail,
            ..ChildRead::empty(true)
        }
    }

    fn elements(&self, attribute: &str) -> ChildRead {
        if self.failed(attribute) {
            return ChildRead::empty(false);
        }
        if self.failed(&format!("no {attribute}")) || self.failed(&format!("without {attribute}")) {
            return ChildRead {
                source_availability: ChildSourceAvailability::Unavailable,
                ..ChildRead::empty(true)
            };
        }
        if attribute == "AXSelectedChildren" {
            let read = self.selected.min(self.budget);
            self.built.set(self.built.get() + read);
            return ChildRead {
                elements: (FIRST..FIRST + read).map(item).collect(),
                total_count: self.selected,
                ..ChildRead::empty(true)
            };
        }
        if !attribute.starts_with("AXVisible") {
            self.whole_reads.borrow_mut().push(attribute.into());
        }
        ChildRead {
            elements: (self.first()..self.first() + self.shown().min(self.budget))
                .map(item)
                .collect(),
            total_count: self.shown(),
            ..ChildRead::empty(true)
        }
    }

    fn child_at(&self, index: usize) -> Option<AXElement> {
        self.built.set(self.built.get() + 1);
        (!self.failed("child_at")).then(|| item(index))
    }

    fn has(&self, attribute: &str) -> bool {
        !self.failed(&format!("without {attribute}"))
    }

    fn subrole(&self) -> Result<Option<String>, ()> {
        if self.failed("subrole") {
            return Err(());
        }
        Ok((!self.failed("no section")).then(|| "AXSectionList".into()))
    }

    fn header(&self) -> Result<Option<AXElement>, ()> {
        if self.failed("header") {
            Err(())
        } else {
            Ok(None)
        }
    }

    fn is_browser_column(&self) -> Option<bool> {
        (!self.failed("column")).then_some(true)
    }

    fn index_of(&self, item: &AXElement) -> Option<usize> {
        (!self.failed("index")).then(|| index(item))
    }

    fn top_of(&self, item: &AXElement) -> Option<f64> {
        (!self.failed("top")).then(|| index(item) as f64)
    }
}
