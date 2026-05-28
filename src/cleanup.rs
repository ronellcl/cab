//! Cleanup — TTL-based trace archival.
//!
//! Prevents unbounded bus growth by archiving or deleting
//! traces older than a configurable threshold.

use crate::bus;
use crate::snapshot;
use crate::Trace;
use anyhow::Result;
use chrono::{DateTime, Duration, Utc};

/// Archive traces older than the given duration string.
/// Duration format: 30d, 90d, 180d, 365d
pub fn cleanup_older_than(duration_str: &str) -> Result<CleanupReport> {
    bus::ensure_dirs()?;

    let days: i64 = duration_str
        .trim_end_matches('d')
        .parse()
        .unwrap_or(90);

    let cutoff = Utc::now() - Duration::days(days);
    let traces_dir = bus::traces_dir();
    let archive_dir = bus::bus_dir().join("archives");

    let mut archived = 0u64;
    let mut skipped = 0u64;

    if traces_dir.exists() {
        for entry in std::fs::read_dir(&traces_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().map_or(true, |e| e != "json") {
                continue;
            }

            if let Ok(trace) = bus::read_json::<Trace>(&path) {
                if let Ok(ts) = DateTime::parse_from_rfc3339(&trace.timestamp) {
                    if ts.with_timezone(&Utc) < cutoff {
                        // Archive (don't delete — keep for future analysis)
                        std::fs::create_dir_all(&archive_dir)?;
                        let dest = archive_dir.join(path.file_name().unwrap());
                        std::fs::rename(&path, &dest)?;
                        archived += 1;
                    } else {
                        skipped += 1;
                    }
                }
            }
        }
    }

    // Rebuild index after archival
    let index = crate::index::rebuild_from_filesystem()?;
    crate::index::save(&index)?;

    Ok(CleanupReport {
        archived,
        skipped,
        cutoff: cutoff.to_rfc3339(),
        archive_dir: archive_dir.to_string_lossy().to_string(),
        timestamp: snapshot::timestamp_now(),
    })
}

#[derive(Debug, serde::Serialize)]
pub struct CleanupReport {
    pub archived: u64,
    pub skipped: u64,
    pub cutoff: String,
    pub archive_dir: String,
    pub timestamp: String,
}
