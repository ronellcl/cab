//! Semantic Search — Meaning-based trace discovery.
//!
//! Extends INQUIRE with a `--search` flag that uses TF-IDF-like
//! keyword relevance scoring instead of exact field matching.
//! This allows agents to find traces by meaning, not just by
//! exact action/target/project names.
//!
//! Example:
//!   cab inquire --search "rate limiting nginx hardening"
//!   → Finds traces about config_rate_limit, security_audit, etc.
//!   even if the exact action names don't match.

use crate::bus;
use crate::Trace;
use anyhow::Result;
use serde::Serialize;
use std::collections::HashMap;

/// A scored search result.
#[derive(Debug, Serialize)]
pub struct ScoredTrace {
    #[serde(flatten)]
    pub trace: Trace,
    pub score: f64,
    pub matched_terms: Vec<String>,
}

/// Perform semantic search across all traces.
pub fn search(query: &str, limit: usize) -> Result<Vec<ScoredTrace>> {
    let traces = load_all_traces()?;
    let query_terms = tokenize(query);

    if query_terms.is_empty() {
        return Ok(Vec::new());
    }

    // Build TF-IDF-like scores
    let doc_count = traces.len() as f64;
    let mut term_doc_freq: HashMap<String, usize> = HashMap::new();

    // First pass: compute document frequency for each term
    for trace in &traces {
        let doc_terms = extract_searchable_text(trace);
        for term in &query_terms {
            if doc_terms.contains(term) {
                *term_doc_freq.entry(term.clone()).or_default() += 1;
            }
        }
    }

    // Second pass: score each trace
    let mut scored: Vec<ScoredTrace> = traces
        .iter()
        .map(|trace| {
            let doc_terms = extract_searchable_text(trace);
            let mut score = 0.0;
            let mut matched = Vec::new();

            for term in &query_terms {
                if doc_terms.contains(term) {
                    // TF: how many times the term appears in this doc
                    let tf = doc_terms.iter().filter(|t| t == &term).count() as f64;
                    // IDF: log(total_docs / docs_containing_term)
                    let df = *term_doc_freq.get(term).unwrap_or(&1) as f64;
                    let idf = ((doc_count + 1.0) / (df + 1.0)).ln() + 1.0;
                    let term_score = tf * idf;

                    // Boost exact matches on action/target/project
                    let boost = if trace.action.to_lowercase().contains(term)
                        || trace.target.to_lowercase().contains(term)
                        || trace.project.to_lowercase().contains(term)
                    {
                        2.0
                    } else {
                        1.0
                    };

                    score += term_score * boost;
                    matched.push(term.clone());
                }
            }

            ScoredTrace {
                trace: trace.clone(),
                score,
                matched_terms: matched,
            }
        })
        .filter(|s| s.score > 0.0)
        .collect();

    // Sort by score descending
    scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(limit);

    Ok(scored)
}

/// Tokenize a search query into lowercase terms.
fn tokenize(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .filter(|w| w.len() >= 2)
        .collect()
}

/// Extract all searchable text from a trace (action, target, project, reasoning, agent).
fn extract_searchable_text(trace: &Trace) -> Vec<String> {
    let mut terms = Vec::new();

    // Action words
    terms.extend(tokenize(&trace.action));
    // Target words
    terms.extend(tokenize(&trace.target));
    // Project words
    terms.extend(tokenize(&trace.project));
    // Agent words
    terms.extend(tokenize(&trace.agent));
    // Reasoning words
    terms.extend(tokenize(&trace.reasoning));
    // Workspace
    terms.extend(tokenize(&trace.workspace));

    terms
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
