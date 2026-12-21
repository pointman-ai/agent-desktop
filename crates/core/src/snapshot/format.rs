//! How a snapshot response presents its accessibility tree, and the request
//! rule that depends on the format.

use crate::AppError;

/// The shape of the snapshot body a caller asks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SnapshotFormat {
    /// The nested JSON tree in `data.tree`.
    #[default]
    Json,
    /// The compact indented outline in `data.outline`.
    Outline,
}

impl SnapshotFormat {
    /// Refuses an outline against a delta baseline: a delta carries no tree to
    /// outline, so the caller must ask for the JSON delta instead.
    pub fn validate_delta(self, has_delta: bool) -> Result<(), AppError> {
        if self == Self::Outline && has_delta {
            return Err(AppError::invalid_input_with_suggestion(
                "--format outline cannot be combined with --since",
                "Use the default json format with --since, or take a full snapshot for the outline.",
            ));
        }
        Ok(())
    }
}
