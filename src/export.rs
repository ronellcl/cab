//! Export/Import — Full bus backup and restore.
//!
//! Export serializes the entire bus to a single JSON file.
//! Import restores from an export file (merging with existing data).

use crate::bus;
use crate::{Feedback, Pattern, Trace};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportBundle {
    pub version: String,
    pub exported_at: String,
    pub traces: Vec<Trace>,
    pub feedback: Vec<Feedback>,
    pub patterns: Vec<Pattern>,
    pub index: crate::MasterIndex,
    pub stats: ExportStats,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportStats {
    pub trace_count: usize,
    pub feedback_count: usize,
    pub pattern_count: usize,
}

/// Export the entire bus to a JSON bundle.
pub fn export_all() -> Result<ExportBundle> {
    bus::ensure_dirs()?;

    let trace_files = bus::list_json_files(&bus::traces_dir())?;
    let mut traces = Vec::new();
    for file in &trace_files {
        if let Ok(t) = bus::read_json::<Trace>(file) {
            traces.push(t);
        }
    }

    let fb_files = bus::list_json_files(&bus::feedback_dir())?;
    let mut feedback = Vec::new();
    for file in &fb_files {
        if let Ok(f) = bus::read_json::<Feedback>(file) {
            feedback.push(f);
        }
    }

    let pat_files = bus::list_json_files(&bus::patterns_dir())?;
    let mut patterns = Vec::new();
    for file in &pat_files {
        if let Ok(p) = bus::read_json::<Pattern>(file) {
            patterns.push(p);
        }
    }

    let index = crate::index::load().unwrap_or_else(|_| crate::MasterIndex {
        traces: Vec::new(),
        feedback: Vec::new(),
        patterns: Vec::new(),
        version: "1.0.0".to_string(),
        created: crate::snapshot::timestamp_now(),
        updated: None,
    });

    let stats = ExportStats {
        trace_count: traces.len(),
        feedback_count: feedback.len(),
        pattern_count: patterns.len(),
    };

    Ok(ExportBundle {
        version: "1.0.0".to_string(),
        exported_at: crate::snapshot::timestamp_now(),
        traces,
        feedback,
        patterns,
        index,
        stats,
    })
}

/// Import a bundle into the bus (merges with existing data).
pub fn import_bundle(bundle: &ExportBundle) -> Result<ImportReport> {
    bus::ensure_dirs()?;

    let snap = bus::snapshot_before_mutation("import")?;
    let mut added = ImportReport { traces: 0, feedback: 0, patterns: 0, snapshot: snap };

    for trace in &bundle.traces {
        let path = bus::traces_dir().join(format!("{}.json", trace.trace_id));
        if !path.exists() {
            bus::atomic_write(&path, trace)?;
            added.traces += 1;
        }
    }

    for fb in &bundle.feedback {
        let path = bus::feedback_dir().join(format!("{}.json", fb.feedback_id));
        if !path.exists() {
            bus::atomic_write(&path, fb)?;
            added.feedback += 1;
        }
    }

    for pat in &bundle.patterns {
        let path = bus::patterns_dir().join(format!("{}.json", pat.pattern_id));
        if !path.exists() {
            bus::atomic_write(&path, pat)?;
            added.patterns += 1;
        }
    }

    // Rebuild index after import
    let index = crate::index::rebuild_from_filesystem()?;
    crate::index::save(&index)?;

    Ok(added)
}

#[derive(Debug, Serialize)]
pub struct ImportReport {
    pub traces: usize,
    pub feedback: usize,
    pub patterns: usize,
    pub snapshot: String,
}
