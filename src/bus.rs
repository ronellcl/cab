//! Filesystem bus for the CAB collective memory.
//!
//! Handles atomic reads/writes, directory structure, and snapshot creation.
//! All mutations go through atomic writes (write-to-tmp, rename) to prevent corruption.

use crate::snapshot;
use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Resolve the CAB home directory.
/// Priority: `CAB_HOME` env var > `$HOME/cab`
pub fn cil_home() -> PathBuf {
    if let Ok(home) = std::env::var("CAB_HOME") {
        PathBuf::from(home)
    } else {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home).join("cab")
    }
}

/// Resolve the bus root directory (`$CAB_HOME/bus`).
pub fn bus_dir() -> PathBuf {
    cil_home().join("bus")
}

/// Resolve the traces directory.
pub fn traces_dir() -> PathBuf {
    bus_dir().join("traces")
}

/// Resolve the feedback directory.
pub fn feedback_dir() -> PathBuf {
    bus_dir().join("feedback")
}

/// Resolve the patterns directory.
pub fn patterns_dir() -> PathBuf {
    bus_dir().join("patterns")
}

/// Resolve the snapshots directory.
pub fn snapshots_dir() -> PathBuf {
    bus_dir().join("snapshots")
}

/// Resolve the master index file path.
pub fn index_file() -> PathBuf {
    bus_dir().join("index.json")
}

/// Ensure all bus directories exist. Creates them if missing.
/// Also initializes the master index if it doesn't exist.
pub fn ensure_dirs() -> Result<()> {
    let dirs = [traces_dir(), feedback_dir(), patterns_dir(), snapshots_dir()];
    for dir in &dirs {
        fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create directory: {}", dir.display()))?;
    }

    let index_path = index_file();
    if !index_path.exists() {
        let index = crate::MasterIndex {
            traces: Vec::new(),
            feedback: Vec::new(),
            patterns: Vec::new(),
            version: "1.0.0".to_string(),
            created: crate::snapshot::timestamp_now(),
            updated: None,
        };
        atomic_write(&index_path, &index)?;
    }

    Ok(())
}

/// Write data to a file atomically.
///
/// Writes to a `.tmp` file first, then renames to the target.
/// This prevents corruption from partial writes or crashes.
pub fn atomic_write<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(data)
        .with_context(|| format!("Failed to serialize data for {}", path.display()))?;

    let tmp_path = path.with_extension(format!(
        "tmp.{}",
        std::process::id()
    ));

    fs::write(&tmp_path, json.as_bytes())
        .with_context(|| format!("Failed to write tmp file: {}", tmp_path.display()))?;

    fs::rename(&tmp_path, path)
        .with_context(|| format!("Failed to rename {} -> {}", tmp_path.display(), path.display()))?;

    Ok(())
}

/// Read and deserialize a JSON file.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse JSON from {}", path.display()))
}

/// Count files matching a glob pattern in a directory.
pub fn count_files(dir: &Path) -> Result<usize> {
    if !dir.exists() {
        return Ok(0);
    }
    let count = fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?
        .filter(|e| {
            e.as_ref()
                .map(|entry| entry.path().extension().map_or(false, |ext| ext == "json"))
                .unwrap_or(false)
        })
        .count();
    Ok(count)
}

/// List all JSON files in a directory, sorted by name.
pub fn list_json_files(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |ext| ext == "json"))
        .collect();
    files.sort();
    Ok(files)
}

/// Create a snapshot before mutation (for rollback safety).
/// Returns the snapshot name.
pub fn snapshot_before_mutation(label: &str) -> Result<String> {
    let snap_name = snapshot::create(label)
        .context("Failed to create pre-mutation snapshot")?;
    Ok(snap_name)
}

/// Generate a unique trace ID from agent, action, and a hash of the inputs.
pub fn make_trace_id(agent: &str, action: &str, target: &str, timestamp: &str) -> String {
    use sha2::{Digest, Sha256};
    let input = format!("{}{}{}{}", timestamp, agent, action, target);
    let hash = Sha256::digest(input.as_bytes());
    let hash_hex = format!("{:x}", hash);
    format!("{}_{}_{}", agent, action, &hash_hex[..12])
}

/// Generate a unique feedback ID.
pub fn make_feedback_id(trace_id: &str, agent: &str, timestamp: &str) -> String {
    use sha2::{Digest, Sha256};
    let input = format!("{}{}{}", timestamp, agent, trace_id);
    let hash = Sha256::digest(input.as_bytes());
    let hash_hex = format!("{:x}", hash);
    format!("{}_{}_{}", trace_id, agent, &hash_hex[..12])
}
