//! INQUIRE verb — Query the CAB collective memory.
//!
//! An agent calls INQUIRE before acting to learn from peers:
//! - Has anyone done this before?
//! - What payload schemas did they use?
//! - What feedback exists for this type of action?
//! - What patterns have been discovered?

use crate::{bus, index, snapshot};
use crate::{Feedback, Pattern, Trace};
use anyhow::Result;
use serde::Serialize;

/// Arguments for the INQUIRE verb.
pub struct InquireArgs {
    /// Your agent identifier (used for logging)
    pub agent: String,
    /// Filter by action type (optional)
    pub action: Option<String>,
    /// Filter by target (optional)
    pub target: Option<String>,
    /// Filter by peer agent (optional)
    pub agent_filter: Option<String>,
    /// Filter by project namespace (optional)
    pub project: Option<String>,
    /// Only traces after this ISO timestamp (optional)
    pub since: Option<String>,
    /// Maximum results to return
    pub limit: usize,
    /// Include feedback annotations
    pub with_feedback: bool,
    /// Also search mined patterns
    pub include_patterns: bool,
    /// Return all traces (no filter)
    pub all: bool,
}

/// A trace with its associated feedback.
#[derive(Debug, Serialize)]
pub struct TraceWithFeedback {
    #[serde(flatten)]
    pub trace: Trace,
    pub feedback: Vec<Feedback>,
}

/// Result of an INQUIRE query.
#[derive(Debug, Serialize)]
pub struct InquireResult {
    pub traces: Vec<TraceWithFeedback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Vec<Pattern>>,
    pub query_agent: String,
    pub queried_at: String,
}

/// Execute the INQUIRE verb: search traces, attach feedback if requested.
pub fn execute(args: InquireArgs) -> Result<InquireResult> {
    bus::ensure_dirs()?;

    let trace_files = bus::list_json_files(&bus::traces_dir())?;
    let mut traces: Vec<TraceWithFeedback> = Vec::new();

    for file in &trace_files {
        let trace: Trace = match bus::read_json(file) {
            Ok(t) => t,
            Err(_) => continue,
        };

        // Apply filters
        if !args.all {
            if let Some(ref action) = args.action {
                if trace.action != *action {
                    continue;
                }
            }
            if let Some(ref target) = args.target {
                if trace.target != *target {
                    continue;
                }
            }
            if let Some(ref agent_filter) = args.agent_filter {
                if trace.agent != *agent_filter {
                    continue;
                }
            }
            if let Some(ref project) = args.project {
                if trace.project != *project {
                    continue;
                }
            }
            if let Some(ref since) = args.since {
                if trace.timestamp < *since {
                    continue;
                }
            }
        }

        // Attach feedback if requested
        let feedback = if args.with_feedback {
            index::find_feedback_for_trace(&trace.trace_id).unwrap_or_default()
        } else {
            Vec::new()
        };

        traces.push(TraceWithFeedback { trace, feedback });
    }

    // Sort by timestamp descending (newest first)
    traces.sort_by(|a, b| b.trace.timestamp.cmp(&a.trace.timestamp));

    // Apply limit
    if traces.len() > args.limit {
        traces.truncate(args.limit);
    }

    // Include patterns if requested
    let patterns = if args.include_patterns {
        let pattern_files = bus::list_json_files(&bus::patterns_dir())?;
        let mut pats: Vec<Pattern> = Vec::new();
        for file in pattern_files.iter().take(args.limit) {
            if let Ok(p) = bus::read_json::<Pattern>(file) {
                pats.push(p);
            }
        }
        Some(pats)
    } else {
        None
    };

    Ok(InquireResult {
        traces,
        patterns,
        query_agent: args.agent,
        queried_at: snapshot::timestamp_now(),
    })
}
