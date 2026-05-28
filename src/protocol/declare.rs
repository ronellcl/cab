//! DECLARE verb — Register a decision trace in the CAB bus.
//!
//! An agent calls DECLARE before executing an action to record:
//! - what it's about to do
//! - the payload schema (structure, NOT data)
//! - the reasoning behind the decision
//!
//! This becomes inspectable by other agents via INQUIRE.

use crate::{bus, index, snapshot};
use crate::{MasterIndex, Trace, TraceIndexEntry};
use anyhow::{Context, Result};

/// Arguments for the DECLARE verb.
pub struct DeclareArgs {
    /// Agent identifier (e.g., "iac", "php-full-stack")
    pub agent: String,
    /// Action being performed (e.g., "audit_sql", "deploy")
    pub action: String,
    /// Target of the action (e.g., "V1", "richardonell.cl")
    pub target: String,
    /// Project namespace for context isolation
    pub project: String,
    /// Workspace namespace
    pub workspace: String,
    /// Channel where this trace originated
    pub channel: Option<String>,
    /// JSON describing the payload STRUCTURE (not actual data)
    pub payload_schema: serde_json::Value,
    /// Why this action is being taken with this payload
    pub reasoning: String,
    /// Additional context as JSON (optional)
    pub context: serde_json::Value,
    /// Session identifier (optional)
    pub session: Option<String>,
}

/// Execute the DECLARE verb: create a trace, save it, and update the index.
pub fn execute(args: DeclareArgs) -> Result<Trace> {
    bus::ensure_dirs()?;

    let timestamp = snapshot::timestamp_now();
    let trace_id = bus::make_trace_id(&args.agent, &args.action, &args.target, &timestamp);

    // Snapshot before mutation
    let snap_name = bus::snapshot_before_mutation(
        &format!("declare_{}_{}", args.agent, args.action),
    )?;

    let trace = Trace {
        trace_id: trace_id.clone(),
        agent: args.agent.clone(),
        action: args.action.clone(),
        target: args.target.clone(),
        project: args.project.clone(),
        workspace: args.workspace.clone(),
        payload_schema: args.payload_schema,
        reasoning: args.reasoning,
        context: args.context,
        session: args.session,
        channel: args.channel.clone(),
        timestamp: timestamp.clone(),
        snapshot: snap_name,
        version: "1.0.0".to_string(),
    };

    // Write trace file atomically
    let trace_path = bus::traces_dir().join(format!("{}.json", trace_id));
    bus::atomic_write(&trace_path, &trace)
        .with_context(|| format!("Failed to write trace: {}", trace_path.display()))?;

    // Update master index
    let mut index = index::load().unwrap_or_else(|_| MasterIndex {
        traces: Vec::new(),
        feedback: Vec::new(),
        patterns: Vec::new(),
        version: "1.0.0".to_string(),
        created: timestamp.clone(),
        updated: None,
    });

    let entry = TraceIndexEntry {
        trace_id: trace_id.clone(),
        agent: args.agent,
        action: args.action,
        target: args.target,
        project: args.project,
        timestamp,
    };

    index::append_trace(&mut index, entry)?;

    Ok(trace)
}
