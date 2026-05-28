//! Journal — Write-ahead log for incremental snapshots.
//!
//! Instead of copying the entire bus directory for each snapshot,
//! this journal records only the delta (what changed) since the
//! last snapshot. Rollback replays the journal in reverse.
//!
//! Journal entries are appended to bus/journal.jsonl

use crate::bus;
use crate::snapshot;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;

/// A single journal entry representing a mutation.
#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEntry {
    /// Sequence number (monotonic)
    pub seq: u64,
    /// Operation type
    pub op: String, // "declare" | "feedback" | "feedback_resolve"
    /// The trace or feedback ID
    pub entity_id: String,
    /// The full JSON content (for recovery)
    pub content: String,
    /// Timestamp
    pub timestamp: String,
}

/// Append a journal entry.
pub fn append(op: &str, entity_id: &str, content: &str) -> std::io::Result<()> {
    let journal_path = bus::bus_dir().join("journal.jsonl");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&journal_path)?;

    let seq = next_seq(&journal_path);
    let entry = JournalEntry {
        seq,
        op: op.to_string(),
        entity_id: entity_id.to_string(),
        content: content.to_string(),
        timestamp: snapshot::timestamp_now(),
    };

    let line = serde_json::to_string(&entry)?;
    writeln!(file, "{}", line)?;
    file.flush()?;
    Ok(())
}

/// Get the next sequence number from the journal.
fn next_seq(journal_path: &std::path::Path) -> u64 {
    if !journal_path.exists() {
        return 1;
    }
    // Read last line
    if let Ok(content) = std::fs::read_to_string(journal_path) {
        if let Some(last_line) = content.lines().last() {
            if let Ok(entry) = serde_json::from_str::<JournalEntry>(last_line) {
                return entry.seq + 1;
            }
        }
    }
    1
}

/// Replay journal entries since a given snapshot.
/// Returns all entries newer than the snapshot timestamp.
pub fn replay_since(snapshot_ts: &str) -> std::io::Result<Vec<JournalEntry>> {
    let journal_path = bus::bus_dir().join("journal.jsonl");
    if !journal_path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(&journal_path)?;
    let entries: Vec<JournalEntry> = content
        .lines()
        .filter_map(|line| serde_json::from_str::<JournalEntry>(line).ok())
        .filter(|e| e.timestamp.as_str() > snapshot_ts)
        .collect();
    Ok(entries)
}

/// Compact the journal (keep only entries since last snapshot).
pub fn compact() -> std::io::Result<u64> {
    let journal_path = bus::bus_dir().join("journal.jsonl");
    if !journal_path.exists() {
        return Ok(0);
    }
    let content = std::fs::read_to_string(&journal_path)?;
    let lines: Vec<&str> = content.lines().collect();
    let kept = lines.len();

    // Keep only last 1000 entries
    if kept > 1000 {
        let start = kept - 1000;
        let mut file = std::fs::File::create(&journal_path)?;
        for line in &lines[start..] {
            writeln!(file, "{}", line)?;
        }
        return Ok((kept - 1000) as u64);
    }
    Ok(0)
}
