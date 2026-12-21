use clap::{Parser, ValueEnum};
use serde::Deserialize;

use super::{Surface, WindowScope, snapshot_tree::SnapshotTreeArgs};

#[derive(ValueEnum, Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SnapshotFormat {
    #[default]
    Json,
    Outline,
}

impl SnapshotFormat {
    pub(crate) fn to_core(self) -> agent_desktop_core::snapshot::SnapshotFormat {
        match self {
            Self::Json => agent_desktop_core::snapshot::SnapshotFormat::Json,
            Self::Outline => agent_desktop_core::snapshot::SnapshotFormat::Outline,
        }
    }
}

#[derive(Parser, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SnapshotArgs {
    #[command(flatten)]
    #[serde(flatten)]
    pub scope: WindowScope,
    #[command(flatten)]
    #[serde(flatten)]
    pub tree: SnapshotTreeArgs,
    #[arg(
        long,
        value_enum,
        default_value_t = Surface::Window,
        help = "Surface to snapshot"
    )]
    #[serde(default)]
    pub surface: Surface,
    #[arg(long, help = "Start traversal from this ref instead of window root")]
    pub root: Option<String>,
    #[arg(
        long,
        value_name = "MS",
        help = "Observation deadline in milliseconds (default 3000; raise for slow Chromium settles)"
    )]
    pub timeout_ms: Option<u64>,
    #[arg(
        long,
        help = "Assume Chromium renderer accessibility is forced (skips activation guidance)"
    )]
    #[serde(default)]
    pub force_electron_a11y: bool,
    #[arg(
        long,
        value_name = "SNAPSHOT_ID",
        help = "Return only what changed since this snapshot of the same target"
    )]
    pub since: Option<String>,
    #[arg(
        long,
        value_enum,
        default_value_t = SnapshotFormat::Json,
        help = "Output format: json tree, or a compact text outline for LLM context"
    )]
    #[serde(default)]
    pub format: SnapshotFormat,
}
