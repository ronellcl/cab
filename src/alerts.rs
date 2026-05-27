//! Alerts — Rule-based alerting for cross-agent patterns.
//!
//! Detects: consecutive "improve" ratings, agent inactivity, pattern spikes.

use crate::bus;
use crate::{Feedback, Rating};
use anyhow::Result;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Alert {
    pub level: String, // "warning" | "critical"
    pub agent: String,
    pub message: String,
    pub evidence: String,
}

/// Check for agents receiving 3+ consecutive "improve" ratings.
pub fn check_consecutive_improves() -> Result<Vec<Alert>> {
    let fb_files = bus::list_json_files(&bus::feedback_dir())?;
    let mut feedbacks: Vec<Feedback> = Vec::new();
    for file in &fb_files {
        if let Ok(f) = bus::read_json::<Feedback>(file) {
            feedbacks.push(f);
        }
    }
    feedbacks.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    let mut alerts = Vec::new();
    let mut agent_improves: std::collections::HashMap<String, u32> = std::collections::HashMap::new();

    // Count recent "improve" per agent receiving feedback
    for fb in &feedbacks {
        if fb.rating == Rating::Improve {
            let trace = bus::read_json::<crate::Trace>(
                &bus::traces_dir().join(format!("{}.json", fb.trace_id))
            ).ok();
            if let Some(t) = trace {
                let count = agent_improves.entry(t.agent.clone()).or_default();
                *count += 1;
                if *count >= 3 {
                    alerts.push(Alert {
                        level: "warning".to_string(),
                        agent: t.agent.clone(),
                        message: format!("Agent '{}' received {} consecutive 'improve' ratings", t.agent, count),
                        evidence: format!("Latest: {}", fb.comment),
                    });
                    *count = 0; // Reset after alert
                }
            }
        }
    }

    Ok(alerts)
}
