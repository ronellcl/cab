//! Telemetry — Usage counters per agent and per verb.
//!
//! Tracks DECLARE/INQUIRE/FEEDBACK counts per agent in memory.
//! Flushed to bus/telemetry.json periodically.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Atomic counters for thread-safe increment.
pub struct AgentCounters {
    pub declares: AtomicU64,
    pub inquires: AtomicU64,
    pub feedbacks: AtomicU64,
}

impl AgentCounters {
    pub fn new() -> Self {
        AgentCounters {
            declares: AtomicU64::new(0),
            inquires: AtomicU64::new(0),
            feedbacks: AtomicU64::new(0),
        }
    }
}

/// Serializable telemetry snapshot for disk persistence.
#[derive(Debug, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub agents: HashMap<String, AgentStats>,
    pub updated: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AgentStats {
    pub declares: u64,
    pub inquires: u64,
    pub feedbacks: u64,
    pub total: u64,
}

/// Collect telemetry from in-memory counters.
pub fn collect(
    counters: &std::sync::Arc<
        std::sync::Mutex<HashMap<String, AgentCounters>>
    >,
) -> TelemetrySnapshot {
    let map = counters.lock().unwrap();
    let mut agents = HashMap::new();
    for (agent, c) in map.iter() {
        let d = c.declares.load(Ordering::Relaxed);
        let i = c.inquires.load(Ordering::Relaxed);
        let f = c.feedbacks.load(Ordering::Relaxed);
        agents.insert(agent.clone(), AgentStats {
            declares: d,
            inquires: i,
            feedbacks: f,
            total: d + i + f,
        });
    }
    TelemetrySnapshot {
        agents,
        updated: crate::snapshot::timestamp_now(),
    }
}

/// Increment DECLARE counter for an agent.
pub fn inc_declare(
    counters: &std::sync::Arc<std::sync::Mutex<HashMap<String, AgentCounters>>>,
    agent: &str,
) {
    let mut map = counters.lock().unwrap();
    map.entry(agent.to_string())
        .or_insert_with(AgentCounters::new)
        .declares
        .fetch_add(1, Ordering::Relaxed);
}

/// Increment INQUIRE counter.
pub fn inc_inquire(
    counters: &std::sync::Arc<std::sync::Mutex<HashMap<String, AgentCounters>>>,
    agent: &str,
) {
    let mut map = counters.lock().unwrap();
    map.entry(agent.to_string())
        .or_insert_with(AgentCounters::new)
        .inquires
        .fetch_add(1, Ordering::Relaxed);
}

/// Increment FEEDBACK counter.
pub fn inc_feedback(
    counters: &std::sync::Arc<std::sync::Mutex<HashMap<String, AgentCounters>>>,
    agent: &str,
) {
    let mut map = counters.lock().unwrap();
    map.entry(agent.to_string())
        .or_insert_with(AgentCounters::new)
        .feedbacks
        .fetch_add(1, Ordering::Relaxed);
}
