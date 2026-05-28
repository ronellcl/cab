//! Bulk operations — Batch DECLARE for mass operations.
//!
//! Allows registering multiple traces in a single call.
//! Essential for migrations, load testing, and bulk imports.

use crate::bus;
use crate::snapshot;
use crate::Trace;
use anyhow::Result;
use serde_json::Value;

/// Single item in a bulk declare request.
#[derive(Debug, serde::Deserialize)]
pub struct BulkDeclareItem {
    pub agent: String,
    pub action: String,
    pub target: String,
    #[serde(default = "default_project")]
    pub project: String,
    #[serde(default = "default_workspace")]
    pub workspace: String,
    #[serde(default)]
    pub payload_schema: Value,
    pub reasoning: String,
}

fn default_project() -> String { "default".to_string() }
fn default_workspace() -> String { "default".to_string() }

/// Execute a batch of DECLAREs.
pub fn declare_batch(items: &[BulkDeclareItem]) -> Result<Vec<Trace>> {
    bus::ensure_dirs()?;
    let mut traces = Vec::with_capacity(items.len());

    // Single snapshot for entire batch
    let snap_name = bus::snapshot_before_mutation("bulk_declare")?;
    let timestamp = snapshot::timestamp_now();

    for item in items {
        let trace_id = bus::make_trace_id(&item.agent, &item.action, &item.target, &timestamp);
        let trace = Trace {
            trace_id,
            agent: item.agent.clone(),
            action: item.action.clone(),
            target: item.target.clone(),
            project: item.project.clone(),
            workspace: item.workspace.clone(),
            payload_schema: item.payload_schema.clone(),
            reasoning: item.reasoning.clone(),
            context: Value::Null,
            session: None,
            channel: None,
            timestamp: timestamp.clone(),
            snapshot: snap_name.clone(),
            version: "1.0.0".to_string(),
        };

        let path = bus::traces_dir().join(format!("{}.json", trace.trace_id));
        bus::atomic_write(&path, &trace)?;
        traces.push(trace);
    }

    // Rebuild index once after batch
    let index = crate::index::rebuild_from_filesystem()?;
    crate::index::save(&index)?;

    Ok(traces)
}
