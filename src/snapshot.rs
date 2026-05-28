//! Snapshot and rollback engine.
//!
//! Every mutation (DECLARE, FEEDBACK) creates a snapshot first.
//! Snapshots are full copies of the bus directory structure.
//! The rollback system allows restoring to any previous snapshot.

use crate::bus;
use anyhow::{Context, Result};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// Generate an ISO 8601 timestamp string.
pub fn timestamp_now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Generate a compact timestamp for snapshot names.
pub fn timestamp_compact() -> String {
    Utc::now().format("%Y%m%dT%H%M%SZ").to_string()
}

/// Create a snapshot of the current bus state.
///
/// Copies all traces, feedback, patterns, and the index file
/// into a timestamped snapshot directory.
pub fn create(label: &str) -> Result<String> {
    let snap_name = format!("{}_{}", timestamp_compact(), label);
    let snap_dir = bus::snapshots_dir().join(&snap_name);

    fs::create_dir_all(snap_dir.join("traces"))
        .context("Failed to create snapshot traces dir")?;
    fs::create_dir_all(snap_dir.join("feedback"))
        .context("Failed to create snapshot feedback dir")?;
    fs::create_dir_all(snap_dir.join("patterns"))
        .context("Failed to create snapshot patterns dir")?;

    // Copy index
    let index_path = bus::index_file();
    if index_path.exists() {
        fs::copy(&index_path, snap_dir.join("index.json"))
            .context("Failed to copy index to snapshot")?;
    }

    // Copy traces
    copy_dir_contents(&bus::traces_dir(), &snap_dir.join("traces"))?;

    // Copy feedback
    copy_dir_contents(&bus::feedback_dir(), &snap_dir.join("feedback"))?;

    // Copy patterns
    copy_dir_contents(&bus::patterns_dir(), &snap_dir.join("patterns"))?;

    // Prune old snapshots (keep last 20)
    prune_snapshots(20)?;

    Ok(snap_name)
}

/// Copy all files from src_dir to dst_dir.
fn copy_dir_contents(src: &Path, dst: &Path) -> Result<()> {
    if !src.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(src)
        .with_context(|| format!("Failed to read dir: {}", src.display()))?
    {
        let entry = entry?;
        let src_path = entry.path();
        if src_path.is_file() {
            let file_name = src_path.file_name().unwrap();
            fs::copy(&src_path, dst.join(file_name))
                .with_context(|| format!("Failed to copy: {}", src_path.display()))?;
        }
    }
    Ok(())
}

/// Prune snapshots, keeping only the most recent `keep` entries.
fn prune_snapshots(keep: usize) -> Result<()> {
    let snap_dir = bus::snapshots_dir();
    if !snap_dir.exists() {
        return Ok(());
    }

    let mut snapshots: Vec<PathBuf> = fs::read_dir(&snap_dir)
        .context("Failed to read snapshots dir")?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();

    // Sort by name descending (newest first, since names are timestamps)
    snapshots.sort_by(|a, b| b.file_name().cmp(&a.file_name()));

    // Remove everything after `keep`
    for old in snapshots.iter().skip(keep) {
        fs::remove_dir_all(old)
            .with_context(|| format!("Failed to remove old snapshot: {}", old.display()))?;
    }

    Ok(())
}

/// Rollback the bus to a specific snapshot.
///
/// Clears current bus state and restores from the snapshot.
pub fn rollback(snap_name: &str) -> Result<()> {
    let snap_dir = bus::snapshots_dir().join(snap_name);

    if !snap_dir.exists() {
        anyhow::bail!(
            "Snapshot '{}' not found. Use 'cab rollback --list' to see available snapshots.",
            snap_name
        );
    }

    // Create safety snapshot BEFORE rolling back
    let safety = create("PRE_ROLLBACK_safety")?;

    // Clear current bus
    clear_dir(&bus::traces_dir())?;
    clear_dir(&bus::feedback_dir())?;
    clear_dir(&bus::patterns_dir())?;
    let index_path = bus::index_file();
    if index_path.exists() {
        fs::remove_file(&index_path)?;
    }

    // Restore index
    let snap_index = snap_dir.join("index.json");
    if snap_index.exists() {
        fs::copy(&snap_index, &index_path)?;
    }

    // Restore traces, feedback, patterns
    copy_dir_contents(&snap_dir.join("traces"), &bus::traces_dir())?;
    copy_dir_contents(&snap_dir.join("feedback"), &bus::feedback_dir())?;
    copy_dir_contents(&snap_dir.join("patterns"), &bus::patterns_dir())?;

    eprintln!("Rolled back to snapshot: {}", snap_name);
    eprintln!("Safety snapshot created: {} (to undo, run: cab rollback --to {} --confirm)", safety, safety);

    Ok(())
}

/// Clear all files in a directory (but keep the directory itself).
fn clear_dir(dir: &Path) -> Result<()> {
    if !dir.exists() {
        fs::create_dir_all(dir)?;
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            fs::remove_file(&path)?;
        } else if path.is_dir() {
            fs::remove_dir_all(&path)?;
        }
    }
    Ok(())
}

/// List all snapshots, newest first.
pub fn list() -> Result<Vec<String>> {
    let snap_dir = bus::snapshots_dir();
    if !snap_dir.exists() {
        return Ok(Vec::new());
    }

    let mut snapshots: Vec<String> = fs::read_dir(&snap_dir)
        .context("Failed to read snapshots dir")?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n != "." && n != "..")
        .collect();

    snapshots.sort_by(|a, b| b.cmp(a));
    Ok(snapshots)
}

/// Diff two snapshots: what traces/feedback were added between them.
#[derive(Debug, serde::Serialize)]
pub struct SnapshotDiff {
    pub older: String,
    pub newer: String,
    pub traces_added: Vec<String>,
    pub feedback_added: Vec<String>,
    pub traces_removed: Vec<String>,
    pub feedback_removed: Vec<String>,
}

pub fn diff_snapshots(older: &str, newer: &str) -> Result<SnapshotDiff> {
    let older_dir = bus::snapshots_dir().join(older);
    let newer_dir = bus::snapshots_dir().join(newer);

    if !older_dir.exists() { anyhow::bail!("Snapshot '{}' not found", older); }
    if !newer_dir.exists() { anyhow::bail!("Snapshot '{}' not found", newer); }

    let older_traces: std::collections::HashSet<String> = list_files_in(&older_dir.join("traces"))
        .into_iter().map(|f| f.trim_end_matches(".json").to_string()).collect();
    let newer_traces: std::collections::HashSet<String> = list_files_in(&newer_dir.join("traces"))
        .into_iter().map(|f| f.trim_end_matches(".json").to_string()).collect();
    let older_fb: std::collections::HashSet<String> = list_files_in(&older_dir.join("feedback"))
        .into_iter().map(|f| f.trim_end_matches(".json").to_string()).collect();
    let newer_fb: std::collections::HashSet<String> = list_files_in(&newer_dir.join("feedback"))
        .into_iter().map(|f| f.trim_end_matches(".json").to_string()).collect();

    Ok(SnapshotDiff {
        older: older.to_string(),
        newer: newer.to_string(),
        traces_added: newer_traces.difference(&older_traces).cloned().collect(),
        feedback_added: newer_fb.difference(&older_fb).cloned().collect(),
        traces_removed: older_traces.difference(&newer_traces).cloned().collect(),
        feedback_removed: older_fb.difference(&newer_fb).cloned().collect(),
    })
}

fn list_files_in(dir: &std::path::Path) -> Vec<String> {
    let mut files = Vec::new();
    if dir.exists() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    files.push(name.to_string());
                }
            }
        }
    }
    files
}
