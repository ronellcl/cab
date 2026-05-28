//! Master index management.
//!
//! The master index is a JSON file mapping all traces, feedback, and patterns
//! in the bus. It's rebuilt from the filesystem when integrity is in doubt.

use crate::bus;
use crate::{FeedbackIndexEntry, MasterIndex, PatternIndexEntry, TraceIndexEntry};
use anyhow::Result;

/// Load the master index from disk.
pub fn load() -> Result<MasterIndex> {
    bus::read_json(&bus::index_file())
}

/// Save the master index to disk (atomically).
pub fn save(index: &MasterIndex) -> Result<()> {
    bus::atomic_write(&bus::index_file(), index)
}

/// Append a trace entry to the master index.
pub fn append_trace(index: &mut MasterIndex, entry: TraceIndexEntry) -> Result<()> {
    index.traces.push(entry);
    index.updated = Some(crate::snapshot::timestamp_now());
    save(index)
}

/// Append a feedback entry to the master index.
pub fn append_feedback(index: &mut MasterIndex, entry: FeedbackIndexEntry) -> Result<()> {
    index.feedback.push(entry);
    index.updated = Some(crate::snapshot::timestamp_now());
    save(index)
}

/// Rebuild the master index from the filesystem.
/// This is used during bus-health --cleanup to fix inconsistencies.
pub fn rebuild_from_filesystem() -> Result<MasterIndex> {
    let trace_files = bus::list_json_files(&bus::traces_dir())?;
    let feedback_files = bus::list_json_files(&bus::feedback_dir())?;
    let pattern_files = bus::list_json_files(&bus::patterns_dir())?;

    let mut traces = Vec::new();
    for file in &trace_files {
        if let Ok(trace) = bus::read_json::<crate::Trace>(file) {
            traces.push(TraceIndexEntry {
                trace_id: trace.trace_id,
                agent: trace.agent,
                action: trace.action,
                target: trace.target,
                project: trace.project,
                timestamp: trace.timestamp,
            });
        }
    }

    let mut feedback = Vec::new();
    for file in &feedback_files {
        if let Ok(fb) = bus::read_json::<crate::Feedback>(file) {
            feedback.push(FeedbackIndexEntry {
                feedback_id: fb.feedback_id,
                trace_id: fb.trace_id,
                agent: fb.agent,
                rating: fb.rating,
                timestamp: fb.timestamp,
            });
        }
    }

    let mut patterns = Vec::new();
    for file in &pattern_files {
        if let Ok(pat) = bus::read_json::<crate::Pattern>(file) {
            patterns.push(PatternIndexEntry {
                pattern_id: pat.pattern_id,
                title: pat.title,
                discovered_at: pat.discovered_at,
            });
        }
    }

    Ok(MasterIndex {
        traces,
        feedback,
        patterns,
        version: "1.0.0".to_string(),
        created: crate::snapshot::timestamp_now(),
        updated: Some(crate::snapshot::timestamp_now()),
    })
}

/// Find all feedback for a specific trace_id by scanning the feedback directory.
pub fn find_feedback_for_trace(trace_id: &str) -> Result<Vec<crate::Feedback>> {
    let feedback_files = bus::list_json_files(&bus::feedback_dir())?;
    let mut result = Vec::new();

    for file in &feedback_files {
        let file_name = file.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if file_name.starts_with(trace_id) {
            if let Ok(fb) = bus::read_json::<crate::Feedback>(file) {
                result.push(fb);
            }
        }
    }

    Ok(result)
}

/// Check if a trace exists on disk.
pub fn trace_exists(trace_id: &str) -> bool {
    let path = bus::traces_dir().join(format!("{}.json", trace_id));
    path.exists()
}

/// Validate that all feedback entries reference existing traces.
pub fn check_feedback_integrity() -> (Vec<String>, Vec<String>) {
    let mut orphaned = Vec::new();
    let mut valid = Vec::new();

    if let Ok(files) = bus::list_json_files(&bus::feedback_dir()) {
        for file in &files {
            if let Ok(fb) = bus::read_json::<crate::Feedback>(file) {
                if trace_exists(&fb.trace_id) {
                    valid.push(fb.feedback_id);
                } else {
                    orphaned.push(fb.feedback_id);
                }
            }
        }
    }

    (valid, orphaned)
}
