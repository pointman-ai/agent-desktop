use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LocatorActivationStats {
    pub attempted: bool,
    pub succeeded: bool,
    pub ready: bool,
    /// No web page was read in a window out of sight of an application that
    /// draws them. A page draws nothing there, so one may be missing.
    pub page_may_be_missing: bool,
}
