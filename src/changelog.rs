//! Changelog — Human-readable activity feed.
//!
//! Shows recent DECLARE/FEEDBACK activity across the ecosystem.

use crate::bus;
use crate::{Feedback, Trace};
use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ChangelogEntry {
    pub timestamp: String,
    pub event_type: String, // "declare" | "feedback"
    pub agent: String,
    pub action: String,
    pub target: String,
    pub project: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct Changelog {
    pub entries: Vec<ChangelogEntry>,
    pub since: String,
    pub generated_at: String,
}

/// Generate changelog since a relative time.
pub fn generate(since_str: &str) -> Result<Changelog> {
    bus::ensure_dirs()?;

    let since = parse_relative(since_str);
    let cutoff = Utc::now() - since;

    let mut entries = Vec::new();

    // Scan traces
    let trace_files = bus::list_json_files(&bus::traces_dir())?;
    for file in &trace_files {
        if let Ok(t) = bus::read_json::<Trace>(file) {
            if let Ok(ts) = DateTime::parse_from_rfc3339(&t.timestamp) {
                if ts.with_timezone(&Utc) >= cutoff {
                    entries.push(ChangelogEntry {
                        timestamp: t.timestamp.clone(),
                        event_type: "declare".to_string(),
                        agent: t.agent.clone(),
                        action: t.action.clone(),
                        target: t.target.clone(),
                        project: t.project.clone(),
                        detail: t.reasoning.chars().take(80).collect(),
                    });
                }
            }
        }
    }

    // Scan feedback
    let fb_files = bus::list_json_files(&bus::feedback_dir())?;
    for file in &fb_files {
        if let Ok(fb) = bus::read_json::<Feedback>(file) {
            if let Ok(ts) = DateTime::parse_from_rfc3339(&fb.timestamp) {
                if ts.with_timezone(&Utc) >= cutoff {
                    entries.push(ChangelogEntry {
                        timestamp: fb.timestamp.clone(),
                        event_type: "feedback".to_string(),
                        agent: fb.agent.clone(),
                        action: format!("{:?}", fb.rating),
                        target: fb.trace_id.chars().take(20).collect(),
                        project: "".to_string(),
                        detail: fb.comment.chars().take(80).collect(),
                    });
                }
            }
        }
    }

    entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    Ok(Changelog {
        entries,
        since: since_str.to_string(),
        generated_at: crate::snapshot::timestamp_now(),
    })
}

fn parse_relative(s: &str) -> Duration {
    let s = s.trim();
    if let Ok(mins) = s.trim_end_matches("min").parse::<i64>() {
        Duration::minutes(mins)
    } else if let Ok(hours) = s.trim_end_matches('h').parse::<i64>() {
        Duration::hours(hours)
    } else if let Ok(days) = s.trim_end_matches('d').parse::<i64>() {
        Duration::days(days)
    } else {
        Duration::hours(24) // default: last 24h
    }
}
