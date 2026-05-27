//! CIL — Collective Intelligence Layer
//!
//! A 3-verb protocol (DECLARE, INQUIRE, FEEDBACK) for cross-agent learning.
//! Agents register decision traces, query peer history, and annotate
//! each other's decisions. This is how agents learn collectively,
//! not just coordinate.
//!
//! # Architecture
//!
//! ```text
//! Agent A ──▶ 🧠 CIL ──▶ Orchestration ──▶ Agent B
//!                │
//!                ├─ DECLARE:  "I'm about to do X with this payload schema"
//!                ├─ INQUIRE:  "Has anyone done X before? What feedback exists?"
//!                └─ FEEDBACK: "That decision could be improved like this"
//! ```
//!
//! # Bus Layout
//!
//! ```text
//! $CIL_HOME/bus/
//! ├── index.json          # Master index
//! ├── traces/             # Decision traces (one per DECLARE)
//! ├── feedback/           # Peer annotations (one per FEEDBACK)
//! ├── patterns/           # Mined cross-agent patterns (future)
//! └── snapshots/          # Pre-mutation snapshots for rollback
//! ```

pub mod alerts;
pub mod bulk;
pub mod bus;
pub mod changelog;
pub mod cleanup;
pub mod daemon;
pub mod encrypt;
pub mod export;
pub mod guard;
pub mod http_api;
pub mod index;
pub mod integrate;
pub mod journal;
pub mod pattern_miner;
pub mod protocol;
pub mod query;
pub mod reputation;
pub mod semantic_search;
pub mod snapshot;
pub mod telemetry;

use serde::{Deserialize, Serialize};

/// A decision trace registered by an agent via DECLARE.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub trace_id: String,
    pub agent: String,
    pub action: String,
    pub target: String,
    /// Project namespace for context isolation (e.g., "siges-directivas")
    #[serde(default)]
    pub project: String,
    /// Workspace namespace (e.g., "arica", "personal")
    #[serde(default)]
    pub workspace: String,
    pub payload_schema: serde_json::Value,
    pub reasoning: String,
    #[serde(default)]
    pub context: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Channel where this trace originated (e.g., "webchat", "discord", "telegram")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    pub timestamp: String,
    pub snapshot: String,
    #[serde(default = "default_version")]
    pub version: String,
}

/// A feedback annotation on a peer's decision trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feedback {
    pub feedback_id: String,
    pub trace_id: String,
    pub agent: String,
    pub rating: Rating,
    pub comment: String,
    #[serde(default)]
    pub suggestion: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    pub timestamp: String,
    pub snapshot: String,
    #[serde(default = "default_version")]
    pub version: String,
    /// Feedback lifecycle status: open, addressed, resolved
    #[serde(default)]
    pub status: FeedbackStatus,
    /// When this feedback was resolved (if resolved)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_at: Option<String>,
}

/// Feedback rating for a peer's decision.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Rating {
    Good,
    Neutral,
    Improve,
}

/// Feedback lifecycle status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FeedbackStatus {
    Open,
    Addressed,
    Resolved,
}

impl Default for FeedbackStatus {
    fn default() -> Self {
        FeedbackStatus::Open
    }
}

/// A mined cross-agent pattern (future: pattern miner).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub pattern_id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub agents_involved: Vec<String>,
    pub discovered_at: String,
    #[serde(default = "default_version")]
    pub version: String,
}

/// Master index entry for a trace (lightweight reference).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceIndexEntry {
    pub trace_id: String,
    pub agent: String,
    pub action: String,
    pub target: String,
    #[serde(default)]
    pub project: String,
    pub timestamp: String,
}

/// Master index entry for a feedback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackIndexEntry {
    pub feedback_id: String,
    pub trace_id: String,
    pub agent: String,
    pub rating: Rating,
    pub timestamp: String,
}

/// Master index entry for a pattern.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternIndexEntry {
    pub pattern_id: String,
    pub title: String,
    pub discovered_at: String,
}

/// Master index of all traces, feedback, and patterns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterIndex {
    pub traces: Vec<TraceIndexEntry>,
    pub feedback: Vec<FeedbackIndexEntry>,
    pub patterns: Vec<PatternIndexEntry>,
    pub version: String,
    pub created: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}
