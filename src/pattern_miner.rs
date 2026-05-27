//! Pattern Miner — Automatic cross-agent pattern discovery.
//!
//! Analyzes all traces and feedback in the CIL bus to discover:
//! 1. Over-provisioned payloads (agent X → agent Y sends too many fields)
//! 2. Common improvement themes across feedback
//! 3. Successful patterns (rated "good" by multiple peers)
//! 4. Agent pair efficiency insights
//!
//! Results are written to bus/patterns/ as JSON files.

use crate::bus;
use crate::{Feedback, Pattern, Rating, Trace};
use anyhow::Result;
use serde::Serialize;
use std::collections::HashMap;

/// Mined insight about agent behavior.
#[derive(Debug, Serialize)]
pub struct MinedInsight {
    pub pattern_type: String,
    pub title: String,
    pub description: String,
    pub agents_involved: Vec<String>,
    pub confidence: f64,
    pub evidence_count: usize,
}

/// Run the pattern miner across all traces and feedback.
pub fn mine() -> Result<Vec<Pattern>> {
    bus::ensure_dirs()?;

    let traces = load_all_traces()?;
    let feedbacks = load_all_feedback()?;

    let mut patterns = Vec::new();

    // 1. Over-provisioning detection
    patterns.extend(detect_overprovisioning(&traces, &feedbacks));

    // 2. Common improvement themes
    patterns.extend(detect_improvement_themes(&feedbacks));

    // 3. Successful patterns
    patterns.extend(detect_successful_patterns(&traces, &feedbacks));

    // 4. Save to disk
    for pattern in &patterns {
        let path = bus::patterns_dir().join(format!("{}.json", pattern.pattern_id));
        bus::atomic_write(&path, pattern)?;
    }

    Ok(patterns)
}

fn load_all_traces() -> Result<Vec<Trace>> {
    let files = bus::list_json_files(&bus::traces_dir())?;
    let mut traces = Vec::new();
    for file in &files {
        if let Ok(t) = bus::read_json::<Trace>(file) {
            traces.push(t);
        }
    }
    Ok(traces)
}

fn load_all_feedback() -> Result<Vec<Feedback>> {
    let files = bus::list_json_files(&bus::feedback_dir())?;
    let mut feedbacks = Vec::new();
    for file in &files {
        if let Ok(f) = bus::read_json::<Feedback>(file) {
            feedbacks.push(f);
        }
    }
    Ok(feedbacks)
}

/// Detect agents that consistently send over-provisioned payloads.
fn detect_overprovisioning(traces: &[Trace], feedbacks: &[Feedback]) -> Vec<Pattern> {
    let mut patterns = Vec::new();

    // Group feedback by trace_id
    let mut fb_by_trace: HashMap<String, Vec<&Feedback>> = HashMap::new();
    for fb in feedbacks {
        fb_by_trace.entry(fb.trace_id.clone()).or_default().push(fb);
    }

    // Find traces that received "improve" feedback about payload size
    let mut overprovisioned: HashMap<String, Vec<(String, usize)>> = HashMap::new(); // agent_pair -> [(trace_id, field_count)]
    
    for trace in traces {
        if let Some(fbs) = fb_by_trace.get(&trace.trace_id) {
            for fb in fbs {
                if fb.rating == Rating::Improve {
                    // Check if suggestion mentions use_only (payload reduction)
                    let suggestion_str = serde_json::to_string(&fb.suggestion).unwrap_or_default();
                    if suggestion_str.contains("use_only") || suggestion_str.contains("payload") {
                        let pair_key = format!("{}→{}", trace.agent, fb.agent);
                        let field_count = trace.payload_schema.as_object()
                            .map(|o| o.len())
                            .unwrap_or(0);
                        overprovisioned.entry(pair_key).or_default()
                            .push((trace.trace_id.clone(), field_count));
                    }
                }
            }
        }
    }

    // Generate patterns for pairs with 2+ over-provisioned traces
    for (pair, entries) in &overprovisioned {
        if entries.len() >= 2 {
            let parts: Vec<&str> = pair.split('→').collect();
            let avg_fields = entries.iter().map(|(_, c)| c).sum::<usize>() as f64 / entries.len() as f64;
            
            patterns.push(Pattern {
                pattern_id: format!("overprovision_{}", pair.replace('→', "_to_")),
                title: format!("Over-provisioning: {}", pair),
                description: format!(
                    "Agent {} sent over-provisioned payloads to {} in {} traces (avg {:.0} fields). \
                     Feedback consistently suggests reducing to minimal required fields.",
                    parts.first().unwrap_or(&"?"), parts.get(1).unwrap_or(&"?"), entries.len(), avg_fields
                ),
                agents_involved: parts.iter().map(|s| s.to_string()).collect(),
                discovered_at: crate::snapshot::timestamp_now(),
                version: "1.0.0".to_string(),
            });
        }
    }

    patterns
}

/// Detect common themes in improvement feedback.
fn detect_improvement_themes(feedbacks: &[Feedback]) -> Vec<Pattern> {
    let mut patterns = Vec::new();
    let mut themes: HashMap<String, usize> = HashMap::new();

    for fb in feedbacks {
        if fb.rating != Rating::Improve {
            continue;
        }
        let comment_lower = fb.comment.to_lowercase();
        
        // Keyword-based theme detection
        if comment_lower.contains("payload") || comment_lower.contains("field") || comment_lower.contains("schema") {
            *themes.entry("payload_optimization".to_string()).or_default() += 1;
        }
        if comment_lower.contains("healthcheck") || comment_lower.contains("verify") || comment_lower.contains("test") {
            *themes.entry("missing_verification".to_string()).or_default() += 1;
        }
        if comment_lower.contains("viewport") || comment_lower.contains("responsive") || comment_lower.contains("mobile") {
            *themes.entry("responsive_testing".to_string()).or_default() += 1;
        }
        if comment_lower.contains("fail2ban") || comment_lower.contains("rate_limit") || comment_lower.contains("harden") {
            *themes.entry("security_gaps".to_string()).or_default() += 1;
        }
        if comment_lower.contains("slow") || comment_lower.contains("performance") || comment_lower.contains("optimize") {
            *themes.entry("performance_issues".to_string()).or_default() += 1;
        }
    }

    for (theme, count) in &themes {
        if *count >= 2 {
            let (title, desc) = match theme.as_str() {
                "payload_optimization" => (
                    "Payload Optimization Needed",
                    format!("{} feedback entries suggest payload schemas are over-provisioned. Agents should use INQUIRE to learn minimal required fields.", count)
                ),
                "missing_verification" => (
                    "Missing Post-Action Verification",
                    format!("{} feedback entries indicate missing healthchecks, tests, or verification steps after deployments.", count)
                ),
                "responsive_testing" => (
                    "Responsive/Viewport Testing Gaps",
                    format!("{} feedback entries point to missing responsive design or viewport testing.", count)
                ),
                "security_gaps" => (
                    "Security Hardening Gaps",
                    format!("{} feedback entries identify missing security measures (fail2ban, rate limiting, hardening).", count)
                ),
                "performance_issues" => (
                    "Recurring Performance Issues",
                    format!("{} feedback entries flag performance bottlenecks that need attention.", count)
                ),
                _ => continue,
            };
            patterns.push(Pattern {
                pattern_id: format!("theme_{}", theme),
                title: title.to_string(),
                description: desc.to_string(),
                agents_involved: vec![],
                discovered_at: crate::snapshot::timestamp_now(),
                version: "1.0.0".to_string(),
            });
        }
    }

    patterns
}

/// Detect patterns that received "good" ratings from multiple agents.
fn detect_successful_patterns(traces: &[Trace], feedbacks: &[Feedback]) -> Vec<Pattern> {
    let mut patterns = Vec::new();
    let mut good_pairs: HashMap<(String, String), usize> = HashMap::new(); // (agent, action) -> good_count

    for fb in feedbacks {
        if fb.rating == Rating::Good {
            // Find the original trace
            if let Some(trace) = traces.iter().find(|t| t.trace_id == fb.trace_id) {
                let key = (trace.agent.clone(), trace.action.clone());
                *good_pairs.entry(key).or_default() += 1;
            }
        }
    }

    for ((agent, action), count) in &good_pairs {
        if *count >= 2 {
            patterns.push(Pattern {
                pattern_id: format!("success_{}_{}", agent, action),
                title: format!("Proven Pattern: {}::{}", agent, action),
                description: format!(
                    "Agent '{}' consistently executes '{}' well — {} peer agents rated it 'good'. \
                     This is a reliable pattern worth reusing.",
                    agent, action, count
                ),
                agents_involved: vec![agent.clone()],
                discovered_at: crate::snapshot::timestamp_now(),
                version: "1.0.0".to_string(),
            });
        }
    }

    patterns
}
