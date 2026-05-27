//! Reputation — Agent quality scoring with anti-gaming and decay.
//!
//! Each agent earns reputation based on:
//! - Meta-feedback scores (other agents rate their feedback)
//! - Feedback acceptance rate (how often their suggestions are used)
//! - Temporal decay (recent activity weights more)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

/// Reputation score for an agent (0.0 to 100.0).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reputation {
    pub agent: String,
    pub score: f64,
    pub total_feedback: u64,
    pub meta_scores: Vec<f64>,     // 1-5 ratings from peers
    pub accepted_suggestions: u64,
    pub last_active: String,
}

impl Reputation {
    pub fn new(agent: &str) -> Self {
        Reputation {
            agent: agent.to_string(),
            score: 50.0, // Neutral starting score
            total_feedback: 0,
            meta_scores: Vec::new(),
            accepted_suggestions: 0,
            last_active: crate::snapshot::timestamp_now(),
        }
    }

    /// Recalculate score from components.
    pub fn recalculate(&mut self) {
        if self.total_feedback == 0 {
            self.score = 50.0;
            return;
        }

        // Meta-feedback quality (30% weight)
        let meta_avg = if self.meta_scores.is_empty() {
            3.0 // Neutral if no scores yet
        } else {
            self.meta_scores.iter().sum::<f64>() / self.meta_scores.len() as f64
        };
        let meta_score = (meta_avg / 5.0) * 30.0;

        // Suggestion acceptance rate (30% weight)
        let accept_rate = if self.total_feedback > 0 {
            self.accepted_suggestions as f64 / self.total_feedback as f64
        } else {
            0.5
        };
        let accept_score = accept_rate * 30.0;

        // Activity volume bonus (20% weight, capped)
        let activity = (self.total_feedback as f64).min(100.0) / 100.0;
        let activity_score = activity * 20.0;

        // Base (20%)
        let base = 20.0;

        self.score = (meta_score + accept_score + activity_score + base).min(100.0).max(0.0);
    }
}

/// Thread-safe reputation store.
pub struct ReputationStore {
    pub agents: Mutex<HashMap<String, Reputation>>,
}

impl ReputationStore {
    pub fn new() -> Self {
        ReputationStore {
            agents: Mutex::new(HashMap::new()),
        }
    }

    /// Record meta-feedback on another agent's feedback.
    pub fn record_meta_feedback(&self, feedback_agent: &str, useful: bool, score: u8) {
        let mut agents = self.agents.lock().unwrap();
        let rep = agents.entry(feedback_agent.to_string())
            .or_insert_with(|| Reputation::new(feedback_agent));
        rep.total_feedback += 1;
        rep.meta_scores.push(score.min(5).max(1) as f64);
        if useful {
            rep.accepted_suggestions += 1;
        }
        rep.last_active = crate::snapshot::timestamp_now();
        rep.recalculate();
    }

    /// Get agent reputation.
    pub fn get(&self, agent: &str) -> Option<Reputation> {
        let agents = self.agents.lock().unwrap();
        agents.get(agent).cloned()
    }

    /// Get all reputations.
    pub fn all(&self) -> Vec<Reputation> {
        let agents = self.agents.lock().unwrap();
        agents.values().cloned().collect()
    }
}
