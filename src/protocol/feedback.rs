//! FEEDBACK verb — Annotate a peer agent's decision trace.
//!
//! An agent calls FEEDBACK after processing a peer's work to record:
//! - what went well / poorly
//! - what could have been better
//! - a concrete improvement suggestion
//!
//! This is how the collective learns from each agent's experience.

use crate::{bus, index, snapshot};
use crate::{Feedback, FeedbackIndexEntry, MasterIndex, Rating};
use anyhow::{Context, Result};

/// Arguments for the FEEDBACK verb.
pub struct FeedbackArgs {
    /// Your agent identifier
    pub agent: String,
    /// The trace_id from a previous DECLARE
    pub trace_id: String,
    /// Rating: good, neutral, or improve
    pub rating: Rating,
    /// Human-readable feedback comment
    pub comment: String,
    /// JSON with concrete improvement suggestion (optional)
    pub suggestion: serde_json::Value,
    /// Session identifier (optional)
    pub session: Option<String>,
}

impl FeedbackArgs {
    /// Parse rating from a string. Returns error if invalid.
    pub fn parse_rating(s: &str) -> Result<Rating> {
        match s.to_lowercase().as_str() {
            "good" => Ok(Rating::Good),
            "neutral" => Ok(Rating::Neutral),
            "improve" => Ok(Rating::Improve),
            other => anyhow::bail!(
                "Invalid rating '{}'. Must be one of: good, neutral, improve",
                other
            ),
        }
    }
}

/// Execute the FEEDBACK verb: validate, save, update index.
pub fn execute(args: FeedbackArgs) -> Result<Feedback> {
    bus::ensure_dirs()?;

    // Validate that the referenced trace exists
    if !index::trace_exists(&args.trace_id) {
        anyhow::bail!(
            "Trace '{}' not found. Use 'cil inquire --all' to list available traces.",
            args.trace_id
        );
    }

    let timestamp = snapshot::timestamp_now();
    let feedback_id = bus::make_feedback_id(&args.trace_id, &args.agent, &timestamp);

    // Snapshot before mutation
    let snap_name = bus::snapshot_before_mutation(
        &format!("feedback_{}_{}", args.agent, args.trace_id),
    )?;

    let feedback = Feedback {
        feedback_id: feedback_id.clone(),
        trace_id: args.trace_id.clone(),
        agent: args.agent.clone(),
        rating: args.rating,
        comment: args.comment,
        suggestion: args.suggestion,
        session: args.session,
        timestamp: timestamp.clone(),
        snapshot: snap_name,
        version: "1.0.0".to_string(),
        status: crate::FeedbackStatus::Open,
        resolved_at: None,
    };

    // Write feedback file atomically
    let fb_path = bus::feedback_dir().join(format!("{}.json", feedback_id));
    bus::atomic_write(&fb_path, &feedback)
        .with_context(|| format!("Failed to write feedback: {}", fb_path.display()))?;

    // Update master index
    let mut index = index::load().unwrap_or_else(|_| MasterIndex {
        traces: Vec::new(),
        feedback: Vec::new(),
        patterns: Vec::new(),
        version: "1.0.0".to_string(),
        created: timestamp.clone(),
        updated: None,
    });

    let entry = FeedbackIndexEntry {
        feedback_id: feedback_id.clone(),
        trace_id: args.trace_id,
        agent: args.agent,
        rating: feedback.rating.clone(),
        timestamp,
    };

    index::append_feedback(&mut index, entry)?;

    Ok(feedback)
}
