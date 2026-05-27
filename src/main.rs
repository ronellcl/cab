//! CIL — Collective Intelligence Layer
//!
//! 3-verb protocol (DECLARE, INQUIRE, FEEDBACK) for cross-agent learning.

use anyhow::Result;
use cil::bus;
use cil::index;
use cil::protocol::declare::{self as declare_mod, DeclareArgs};
use cil::protocol::feedback::{self as feedback_mod, FeedbackArgs};
use cil::protocol::inquire::{self as inquire_mod, InquireArgs};
use cil::snapshot;
use cil::{Feedback, FeedbackStatus, MasterIndex, Rating, Trace};
use clap::{Parser, Subcommand};

/// CIL — Collective Intelligence Layer for cross-agent learning.
#[derive(Parser)]
#[command(
    name = "cil",
    version = env!("CARGO_PKG_VERSION"),
    about = "Collective Intelligence Layer — 3-verb cross-agent learning protocol"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Register a decision trace (before executing an action)
    Declare {
        #[arg(long)]
        agent: String,
        #[arg(long)]
        action: String,
        #[arg(long)]
        target: String,
        /// Project namespace for context isolation (e.g., "siges-directivas")
        #[arg(long, default_value = "default")]
        project: String,
        /// Workspace namespace (e.g., "arica", "personal")
        #[arg(long, default_value = "default")]
        workspace: String,
        /// Channel where this trace originated
        #[arg(long)]
        channel: Option<String>,
        #[arg(long, value_parser = parse_json_value)]
        payload_schema: serde_json::Value,
        #[arg(long)]
        reasoning: String,
        #[arg(long, default_value = "{}", value_parser = parse_json_value)]
        context: serde_json::Value,
        #[arg(long)]
        session: Option<String>,
    },
    /// Query the collective memory for peer learnings
    Inquire {
        #[arg(long)]
        agent: String,
        #[arg(long)]
        action: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        agent_filter: Option<String>,
        /// Filter by project namespace (isolates contexts)
        #[arg(long)]
        project: Option<String>,
        /// Semantic search query (instead of exact field matching)
        #[arg(long)]
        search: Option<String>,
        #[arg(long)]
        since: Option<String>,
        #[arg(long, default_value = "10")]
        limit: usize,
        #[arg(long)]
        with_feedback: bool,
        #[arg(long)]
        patterns: bool,
        #[arg(long)]
        all: bool,
    },
    /// Annotate a peer agent's decision with feedback
    Feedback {
        #[arg(long)]
        agent: String,
        #[arg(long)]
        trace_id: String,
        #[arg(long)]
        rating: String,
        #[arg(long)]
        comment: String,
        #[arg(long, default_value = "{}", value_parser = parse_json_value)]
        suggestion: serde_json::Value,
        #[arg(long)]
        session: Option<String>,
    },
    /// Check bus health, integrity, and statistics
    BusHealth {
        #[arg(long)]
        stats: bool,
        #[arg(long)]
        integrity: bool,
        #[arg(long)]
        cleanup: bool,
    },
    /// Rollback the CIL bus to a previous snapshot
    Rollback {
        #[arg(long)]
        list: bool,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        summary: Option<String>,
        #[arg(long)]
        confirm: bool,
    },
    /// Start the CIL daemon for sub-ms IPC (38x faster)
    Daemon {
        /// Unix socket path (default: /tmp/cil.sock)
        #[arg(long, default_value = "/tmp/cil.sock")]
        socket: String,
        /// Also bind TCP for cross-container access (e.g., 127.0.0.1:9090)
        #[arg(long)]
        tcp: Option<String>,
        /// Run in foreground (for systemd, no double-fork)
        #[arg(long)]
        foreground: bool,
    },
    /// Mine patterns across all agent traces and feedback
    PatternMine,
    /// Archive traces older than N days
    Cleanup {
        /// Age threshold (e.g., 30d, 90d, 180d)
        #[arg(long, default_value = "90d")]
        older_than: String,
    },
    /// Show per-agent telemetry
    Telemetry,
    /// Resolve feedback (mark as addressed/resolved)
    FeedbackResolve {
        #[arg(long)]
        trace_id: String,
        /// New status: addressed, resolved, open
        #[arg(long, default_value = "addressed")]
        status: String,
    },
    /// Rate another agent's feedback quality (1-5)
    MetaFeedback {
        #[arg(long)]
        feedback_id: String,
        /// Usefulness score: 1 (useless) to 5 (very useful)
        #[arg(long)]
        score: u8,
        /// Flag: was the suggestion actually applied?
        #[arg(long, default_value_t = false)]
        useful: bool,
    },
    /// Show agent reputation scores
    Reputation {
        #[arg(long)]
        agent: Option<String>,
    },
    /// Bulk-declare multiple traces in a single call
    DeclareBatch {
        /// JSON array of declare items
        #[arg(long, value_parser = parse_json_value)]
        items: serde_json::Value,
    },
    /// Show recent activity across all agents
    Changelog {
        /// Time window (e.g., 1h, 30min, 7d, default: 24h)
        #[arg(long, default_value = "24h")]
        since: String,
    },
    /// Export entire bus to JSON (stdout)
    Export {
        /// Encrypt output with passphrase
        #[arg(long)]
        encrypt: Option<String>,
    },
    /// Import bus from JSON file
    Import {
        /// JSON file to import
        #[arg(long)]
        file: String,
        /// Decrypt with passphrase before import
        #[arg(long)]
        decrypt: Option<String>,
    },
    /// Check alert rules
    Alerts,
    /// Diff two snapshots
    SnapshotDiff {
        #[arg(long)]
        older: String,
        #[arg(long)]
        newer: String,
    },
    /// Structured query (project:X AND rating:improve)
    Query {
        /// Query string
        query: String,
    },
    /// Auto-integrate new skills into CIL
    Integrate {
        /// Integrate all non-integrated skills
        #[arg(long)]
        all: bool,
        /// Integrate a specific skill by name
        #[arg(long)]
        skill: Option<String>,
        /// Dry run — show what would be done
        #[arg(long)]
        dry_run: bool,
    },
    /// Security scan — detect malicious patterns in payloads
    GuardScan {
        #[arg(long)]
        agent: String,
        #[arg(long)]
        action: String,
        #[arg(long)]
        payload: String,
        #[arg(long, default_value = "")]
        reasoning: String,
    },
}

fn parse_json_value(s: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(s).map_err(|e| format!("Invalid JSON: {}", e))
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Auto-detect daemon: if socket exists and command is not Daemon itself,
    // forward to daemon for 100x speedup
    let socket_path = std::env::var("CIL_SOCKET").unwrap_or_else(|_| "/tmp/cil.sock".to_string());
    if !matches!(cli.command, Commands::Daemon { .. } | Commands::PatternMine | Commands::Cleanup { .. } | Commands::Telemetry | Commands::FeedbackResolve { .. } | Commands::MetaFeedback { .. } | Commands::Reputation { .. } | Commands::DeclareBatch { .. } | Commands::Changelog { .. } | Commands::Export { .. } | Commands::Import { .. } | Commands::Alerts | Commands::SnapshotDiff { .. } | Commands::Query { .. } | Commands::Integrate { .. } | Commands::GuardScan { .. }) && std::path::Path::new(&socket_path).exists() {
        let verb = match &cli.command {
            Commands::Declare { .. } => "declare",
            Commands::Inquire { .. } => "inquire",
            Commands::Feedback { .. } => "feedback",
            Commands::BusHealth { .. } => "stats",
            Commands::Rollback { .. } => "stats",
            Commands::Daemon { .. } => unreachable!(),
            Commands::PatternMine => unreachable!(),
            Commands::Cleanup { .. } => unreachable!(),
            Commands::Telemetry => unreachable!(),
            Commands::FeedbackResolve { .. } => unreachable!(),
            Commands::MetaFeedback { .. } => unreachable!(),
            Commands::Reputation { .. } => unreachable!(),
            Commands::DeclareBatch { .. } => unreachable!(),
            Commands::Changelog { .. } => unreachable!(),
            Commands::Export { .. } => unreachable!(),
            Commands::Import { .. } => unreachable!(),
            Commands::Alerts => unreachable!(),
            Commands::SnapshotDiff { .. } => unreachable!(),
            Commands::Query { .. } => unreachable!(),
            Commands::Integrate { .. } => unreachable!(),
            Commands::GuardScan { .. } => unreachable!(),
        };
        if let Ok(output) = send_to_daemon(&socket_path, verb, &cli.command) {
            println!("{}", output);
            return Ok(());
        }
        // Fall through to direct execution if daemon not responding
    }

    match cli.command {
        Commands::Declare {
            agent,
            action,
            target,
            project,
            workspace,
            channel,
            payload_schema,
            reasoning,
            context,
            session,
        } => {
            let trace = declare_mod::execute(DeclareArgs {
                agent,
                action,
                target,
                project,
                workspace,
                channel,
                payload_schema,
                reasoning,
                context,
                session,
            })?;
            println!("{}", serde_json::to_string_pretty(&trace)?);
        }

        Commands::Inquire {
            agent,
            action,
            target,
            agent_filter,
            project,
            search,
            since,
            limit,
            with_feedback,
            patterns,
            all,
        } => {
            // Semantic search mode — works standalone AND via daemon
            if let Some(ref query) = search {
                let results = cil::semantic_search::search(query, limit)?;
                println!("{}", serde_json::to_string_pretty(&results)?);
                return Ok(());
            }

            let result = inquire_mod::execute(InquireArgs {
                agent,
                action,
                target,
                agent_filter,
                project,
                since,
                limit,
                with_feedback,
                include_patterns: patterns,
                all,
            })?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }

        Commands::Feedback {
            agent,
            trace_id,
            rating,
            comment,
            suggestion,
            session,
        } => {
            let rating = FeedbackArgs::parse_rating(&rating)?;
            let feedback = feedback_mod::execute(FeedbackArgs {
                agent,
                trace_id,
                rating,
                comment,
                suggestion,
                session,
            })?;
            println!("{}", serde_json::to_string_pretty(&feedback)?);
        }

        Commands::BusHealth {
            stats: _stats,
            integrity,
            cleanup,
        } => {
            bus::ensure_dirs()?;
            if cleanup {
                let idx = index::rebuild_from_filesystem()?;
                index::save(&idx)?;
                println!(
                    "{{\"cleaned\": true, \"message\": \"Orphaned entries removed. Index rebuilt from filesystem.\"}}"
                );
            } else if integrity {
                let (_valid, orphaned) = index::check_feedback_integrity();
                let idx = index::load().unwrap_or_else(|_| MasterIndex {
                    traces: Vec::new(),
                    feedback: Vec::new(),
                    patterns: Vec::new(),
                    version: "1.0.0".to_string(),
                    created: snapshot::timestamp_now(),
                    updated: None,
                });
                let idx_trace_count = idx.traces.len();
                let fs_trace_count = bus::count_files(&bus::traces_dir())?;
                let mut issues: Vec<serde_json::Value> = Vec::new();
                if idx_trace_count != fs_trace_count {
                    issues.push(serde_json::json!({
                        "type": "index_mismatch",
                        "detail": format!(
                            "Index has {} traces, filesystem has {} (delta: {})",
                            idx_trace_count,
                            fs_trace_count,
                            fs_trace_count as isize - idx_trace_count as isize
                        ),
                        "severity": "warning"
                    }));
                }
                for oid in &orphaned {
                    issues.push(serde_json::json!({
                        "type": "orphaned_feedback",
                        "detail": format!("Feedback {} references missing trace", oid),
                        "severity": "warning"
                    }));
                }
                let healthy = issues.is_empty();
                let report = serde_json::json!({
                    "issues": issues,
                    "bus_size": format_bus_size()?,
                    "bus_dir": bus::bus_dir().to_string_lossy(),
                    "checked_at": snapshot::timestamp_now(),
                    "healthy": healthy
                });
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                let s = bus_stats()?;
                let (_, orphaned) = index::check_feedback_integrity();
                let healthy = orphaned.is_empty();
                let integ = serde_json::json!({
                    "issues": [],
                    "bus_size": format_bus_size()?,
                    "bus_dir": bus::bus_dir().to_string_lossy(),
                    "checked_at": snapshot::timestamp_now(),
                    "healthy": healthy
                });
                let report = serde_json::json!({ "stats": s, "integrity": integ });
                println!("{}", serde_json::to_string_pretty(&report)?);
            }
        }

        Commands::Rollback {
            list,
            to,
            summary,
            confirm,
        } => {
            bus::ensure_dirs()?;
            if list {
                let snapshots = snapshot::list()?;
                if snapshots.is_empty() {
                    println!("(no snapshots)");
                } else {
                    println!("CIL Snapshots (newest first):");
                    for snap in &snapshots {
                        let snap_dir = bus::snapshots_dir().join(snap);
                        let t =
                            bus::count_files(&snap_dir.join("traces")).unwrap_or(0);
                        let f =
                            bus::count_files(&snap_dir.join("feedback")).unwrap_or(0);
                        let sz = format_dir_size(&snap_dir);
                        println!("  {}  ({} traces, {} feedback, {})", snap, t, f, sz);
                    }
                }
            } else if let Some(ref snap_name) = summary {
                let snap_dir = bus::snapshots_dir().join(snap_name);
                if !snap_dir.exists() {
                    anyhow::bail!(
                        "Snapshot '{}' not found. Use --list to see available snapshots.",
                        snap_name
                    );
                }
                println!("Snapshot: {}", snap_name);
                println!("Size: {}", format_dir_size(&snap_dir));
                println!();
                let trace_dir = snap_dir.join("traces");
                if trace_dir.exists() {
                    let trace_files = bus::list_json_files(&trace_dir)?;
                    if trace_files.is_empty() {
                        println!("  (no traces)");
                    } else {
                        println!("Traces:");
                        for tf in &trace_files {
                            if let Ok(t) = bus::read_json::<Trace>(tf) {
                                println!(
                                    "  {}  {}  {}  {}",
                                    t.trace_id, t.agent, t.action, t.timestamp
                                );
                            }
                        }
                    }
                }
                let fb_dir = snap_dir.join("feedback");
                if fb_dir.exists() {
                    let fb_files = bus::list_json_files(&fb_dir)?;
                    if !fb_files.is_empty() {
                        println!("\nFeedback:");
                        for ff in &fb_files {
                            if let Ok(fb) = bus::read_json::<Feedback>(ff) {
                                println!(
                                    "  {}  {}  {:?}  {}",
                                    fb.feedback_id, fb.agent, fb.rating, fb.timestamp
                                );
                            }
                        }
                    }
                }
            } else if let Some(ref snap_name) = to {
                if !confirm {
                    let snap_dir = bus::snapshots_dir().join(snap_name);
                    if !snap_dir.exists() {
                        anyhow::bail!(
                            "Snapshot '{}' not found. Use --list to see available snapshots.",
                            snap_name
                        );
                    }
                    let cur_traces = bus::count_files(&bus::traces_dir())?;
                    let cur_fb = bus::count_files(&bus::feedback_dir())?;
                    let tgt_traces =
                        bus::count_files(&snap_dir.join("traces"))?;
                    let tgt_fb =
                        bus::count_files(&snap_dir.join("feedback"))?;
                    eprintln!("About to rollback CIL bus to: {}", snap_name);
                    eprintln!();
                    eprintln!("Current state:");
                    eprintln!("  Traces:  {}", cur_traces);
                    eprintln!("  Feedback: {}", cur_fb);
                    eprintln!();
                    eprintln!("Target state:");
                    eprintln!("  Traces:  {}", tgt_traces);
                    eprintln!("  Feedback: {}", tgt_fb);
                    eprintln!();
                    eprintln!("Add --confirm to execute the rollback.");
                    eprintln!("A safety snapshot will be created before rollback.");
                    std::process::exit(1);
                }
                snapshot::rollback(snap_name)?;
            } else {
                eprintln!("No action specified. Use --help for usage.");
                std::process::exit(1);
            }
        }

        Commands::Daemon { socket, tcp, foreground: _ } => {
            if let Err(e) = cil::daemon::start(&socket, tcp.as_deref()) {
                eprintln!("Daemon error: {}", e);
                std::process::exit(1);
            }
        }

        Commands::PatternMine => {
            let patterns = cil::pattern_miner::mine()?;
            println!("{}", serde_json::to_string_pretty(&patterns)?);
        }

        Commands::Cleanup { older_than } => {
            let report = cil::cleanup::cleanup_older_than(&older_than)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }

        Commands::Telemetry => {
            // Try daemon first, fall back to disk
            if let Ok(telemetry) = send_to_daemon_wrapper("telemetry", &cli.command) {
                println!("{}", telemetry);
            } else {
                let path = bus::bus_dir().join("telemetry.json");
                if path.exists() {
                    let data = bus::read_json::<serde_json::Value>(&path)?;
                    println!("{}", serde_json::to_string_pretty(&data)?);
                } else {
                    println!("{{\"message\": \"No telemetry data yet. Start the daemon to collect.\"}}");
                }
            }
        }

        Commands::FeedbackResolve { trace_id, status } => {
            let valid = matches!(status.as_str(), "addressed" | "resolved" | "open");
            if !valid {
                anyhow::bail!("Status must be: addressed, resolved, or open");
            }
            // Try daemon first
            let json = serde_json::json!({"verb":"feedback-resolve","args":{"trace_id":&trace_id,"status":&status}});
            if send_to_daemon_raw("/tmp/cil.sock", &serde_json::to_string(&json)?).is_ok() {
                return Ok(());
            }
            // Fallback: manual resolve on disk
            let fb_files = bus::list_json_files(&bus::feedback_dir())?;
            let mut resolved = 0u32;
            for file in &fb_files {
                let mut fb = bus::read_json::<Feedback>(file)?;
                if fb.trace_id == trace_id && fb.status == cil::FeedbackStatus::Open {
                    fb.status = match status.as_str() {
                        "resolved" => cil::FeedbackStatus::Resolved,
                        "addressed" => cil::FeedbackStatus::Addressed,
                        _ => cil::FeedbackStatus::Open,
                    };
                    if status == "resolved" {
                        fb.resolved_at = Some(snapshot::timestamp_now());
                    }
                    bus::atomic_write(file, &fb)?;
                    resolved += 1;
                }
            }
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({"resolved": resolved, "status": status, "trace_id": trace_id}))?);
        }

        Commands::MetaFeedback { feedback_id, score, useful } => {
            if score < 1 || score > 5 {
                anyhow::bail!("Score must be 1-5");
            }
            // Try daemon first
            let json = serde_json::json!({"verb":"meta-feedback","args":{"feedback_id":&feedback_id,"score":score,"useful":useful}});
            if send_to_daemon_raw("/tmp/cil.sock", &serde_json::to_string(&json)?).is_ok() {
                return Ok(());
            }
            // Standalone: record directly
            let store = cil::reputation::ReputationStore::new();
            let fb_files = bus::list_json_files(&bus::feedback_dir())?;
            for file in &fb_files {
                let fb = bus::read_json::<Feedback>(file)?;
                if fb.feedback_id == feedback_id {
                    store.record_meta_feedback(&fb.agent, useful, score);
                    let reps = store.all();
                    println!("{}", serde_json::to_string_pretty(&serde_json::json!({"rated": true, "feedback_id": feedback_id, "score": score, "reputation_updated": reps.first().map(|r| r.score).unwrap_or(50.0)}))?);
                    return Ok(());
                }
            }
            anyhow::bail!("Feedback '{}' not found", feedback_id);
        }

        Commands::Reputation { agent } => {
            let store = cil::reputation::ReputationStore::new();
            if let Some(ref a) = agent {
                println!("{}", serde_json::to_string_pretty(&store.get(a).unwrap_or_else(|| cil::reputation::Reputation::new(a)))?);
            } else {
                println!("{}", serde_json::to_string_pretty(&store.all())?);
            }
        }

        Commands::DeclareBatch { items } => {
            let items: Vec<cil::bulk::BulkDeclareItem> = serde_json::from_value(items)?;
            let traces = cil::bulk::declare_batch(&items)?;
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({"count": traces.len(), "traces": traces}))?);
        }

        Commands::Changelog { since } => {
            let changelog = cil::changelog::generate(&since)?;
            println!("{}", serde_json::to_string_pretty(&changelog)?);
        }

        Commands::Export { encrypt } => {
            let bundle = cil::export::export_all()?;
            let output = serde_json::to_string_pretty(&bundle)?;
            if let Some(ref pass) = encrypt {
                let enc = cil::encrypt::encrypt(&output, pass)?;
                println!("{}", serde_json::to_string_pretty(&enc)?);
            } else {
                println!("{}", output);
            }
        }

        Commands::Import { file, decrypt } => {
            let content = std::fs::read_to_string(&file)?;
            let bundle: cil::export::ExportBundle = if let Some(ref pass) = decrypt {
                let enc: cil::encrypt::EncryptedPayload = serde_json::from_str(&content)?;
                let plain = cil::encrypt::decrypt(&enc, pass)?;
                serde_json::from_str(&plain)?
            } else {
                serde_json::from_str(&content)?
            };
            let report = cil::export::import_bundle(&bundle)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }

        Commands::Alerts => {
            let alerts = cil::alerts::check_consecutive_improves()?;
            println!("{}", serde_json::to_string_pretty(&alerts)?);
        }

        Commands::SnapshotDiff { older, newer } => {
            let diff = snapshot::diff_snapshots(&older, &newer)?;
            println!("{}", serde_json::to_string_pretty(&diff)?);
        }

        Commands::Integrate { all, skill, dry_run } => {
            if let Some(ref name) = skill {
                let result = cil::integrate::integrate_one(name, dry_run)?;
                println!("{}", result);
            } else if all {
                let report = cil::integrate::integrate_all(dry_run)?;
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                anyhow::bail!("Use --all to integrate all skills or --skill <name> for one");
            }
        }

        Commands::GuardScan { agent, action, payload, reasoning } => {
            let result = cil::guard::scan(&agent, &action, &payload, &reasoning);
            println!("{}", serde_json::to_string_pretty(&result)?);
            if result.verdict == cil::guard::Verdict::Block {
                eprintln!("⚠️  BLOCKED: malicious pattern detected");
                std::process::exit(1);
            }
        }

        Commands::Query { query } => {
            let parsed = cil::query::parse(&query);
            let filters = &parsed.filters;
            // Use semantic search with structured filters
            let search_query = if !parsed.free_text.is_empty() {
                parsed.free_text
            } else {
                format!("{} {} {} {}",
                    filters.project.as_deref().unwrap_or(""),
                    filters.agent.as_deref().unwrap_or(""),
                    filters.action.as_deref().unwrap_or(""),
                    filters.target.as_deref().unwrap_or("")
                )
            };
            let results = cil::semantic_search::search(&search_query, 10)?;
            // Apply structured filters on top
            let filtered: Vec<_> = results.into_iter().filter(|r| {
                if let Some(ref p) = filters.project { if r.trace.project != *p { return false; } }
                if let Some(ref a) = filters.agent { if r.trace.agent != *a { return false; } }
                if let Some(ref act) = filters.action { if r.trace.action != *act { return false; } }
                if let Some(ref tgt) = filters.target { if r.trace.target != *tgt { return false; } }
                true
            }).collect();
            println!("{}", serde_json::to_string_pretty(&filtered)?);
        }
    }

    Ok(())
}

fn bus_stats() -> Result<serde_json::Value> {
    let trace_count = bus::count_files(&bus::traces_dir())?;
    let feedback_count = bus::count_files(&bus::feedback_dir())?;
    let pattern_count = bus::count_files(&bus::patterns_dir())?;
    let snap_count = snapshot::list()?.len();

    let mut good_count = 0u32;
    let mut neutral_count = 0u32;
    let mut improve_count = 0u32;
    let mut first_trace = "never".to_string();
    let mut last_trace = "never".to_string();

    let trace_files = bus::list_json_files(&bus::traces_dir())?;
    let mut timestamps: Vec<String> = Vec::new();
    for tf in &trace_files {
        if let Ok(t) = bus::read_json::<Trace>(tf) {
            timestamps.push(t.timestamp);
        }
    }
    timestamps.sort();
    if let Some(first) = timestamps.first() {
        first_trace = first.clone();
    }
    if let Some(last) = timestamps.last() {
        last_trace = last.clone();
    }

    let feedback_files = bus::list_json_files(&bus::feedback_dir())?;
    for ff in &feedback_files {
        if let Ok(fb) = bus::read_json::<Feedback>(ff) {
            match fb.rating {
                Rating::Good => good_count += 1,
                Rating::Neutral => neutral_count += 1,
                Rating::Improve => improve_count += 1,
            }
        }
    }

    Ok(serde_json::json!({
        "traces": trace_count,
        "feedback": feedback_count,
        "patterns": pattern_count,
        "snapshots": snap_count,
        "feedback_breakdown": {
            "good": good_count,
            "neutral": neutral_count,
            "improve": improve_count
        },
        "time_range": {
            "first_trace": first_trace,
            "last_trace": last_trace
        },
        "checked_at": snapshot::timestamp_now()
    }))
}

fn format_bus_size() -> Result<String> {
    let bus_path = bus::bus_dir();
    if !bus_path.exists() {
        return Ok("0B".to_string());
    }
    let mut total: u64 = 0;
    for entry in walkdir::WalkDir::new(&bus_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
    {
        total += entry.metadata().map(|m| m.len()).unwrap_or(0);
    }
    Ok(format_size(total))
}

fn format_dir_size(dir: &std::path::Path) -> String {
    if !dir.exists() {
        return "0B".to_string();
    }
    let mut total: u64 = 0;
    for entry in walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
    {
        total += entry.metadata().map(|m| m.len()).unwrap_or(0);
    }
    format_size(total)
}

fn format_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{}B", b),
        b if b < 1024 * 1024 => format!("{}K", b / 1024),
        _ => format!("{}M", bytes / (1024 * 1024)),
    }
}

/// Send a command to a running CIL daemon via Unix socket.
fn send_to_daemon(socket_path: &str, verb: &str, cmd: &Commands) -> Result<String> {
    use anyhow::Context;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    let mut stream = UnixStream::connect(socket_path)
        .with_context(|| format!("Failed to connect to daemon at {}", socket_path))?;

    let args = command_to_json(cmd);
    let request = serde_json::json!({"verb": verb, "args": args});
    let request_line = serde_json::to_string(&request)?;

    writeln!(stream, "{}", request_line)?;
    stream.flush()?;

    let mut reader = BufReader::new(&stream);
    let mut response = String::new();
    reader.read_line(&mut response)?;

    let resp: serde_json::Value = serde_json::from_str(&response)?;
    if resp.get("status").and_then(|v| v.as_str()) == Some("ok") {
        Ok(serde_json::to_string_pretty(&resp["data"])?)
    } else {
        anyhow::bail!("Daemon error: {}", resp.get("message").and_then(|v| v.as_str()).unwrap_or("unknown"))
    }
}

/// Convert a Commands variant to a flat JSON object of args for the daemon.
fn command_to_json(cmd: &Commands) -> serde_json::Value {
    match cmd {
        Commands::Declare { agent, action, target, project, workspace, channel, payload_schema, reasoning, context, session } => {
            serde_json::json!({
                "agent": agent, "action": action, "target": target,
                "project": project, "workspace": workspace,
                "channel": channel, "payload_schema": payload_schema,
                "reasoning": reasoning, "context": context, "session": session
            })
        }
        Commands::Inquire { agent, action, target, agent_filter, project, search: _, since, limit, with_feedback, patterns, all } => {
            serde_json::json!({
                "agent": agent, "action": action, "target": target,
                "agent_filter": agent_filter, "project": project,
                "since": since, "limit": limit,
                "with_feedback": with_feedback, "patterns": patterns, "all": all
            })
        }
        Commands::Feedback { agent, trace_id, rating, comment, suggestion, session } => {
            serde_json::json!({
                "agent": agent, "trace_id": trace_id, "rating": rating,
                "comment": comment, "suggestion": suggestion, "session": session
            })
        }
        Commands::FeedbackResolve { trace_id, status } => {
            serde_json::json!({"trace_id": trace_id, "status": status})
        }
        _ => serde_json::json!({}),
    }
}

/// Send a raw JSON string to the daemon and return the data field.
fn send_to_daemon_raw(socket_path: &str, json: &str) -> Result<String> {
    use anyhow::Context;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    let mut stream = UnixStream::connect(socket_path)
        .with_context(|| format!("Failed to connect to daemon at {}", socket_path))?;
    writeln!(stream, "{}", json)?;
    stream.flush()?;
    let mut reader = BufReader::new(&stream);
    let mut response = String::new();
    reader.read_line(&mut response)?;
    let resp: serde_json::Value = serde_json::from_str(&response)?;
    if resp.get("status").and_then(|v| v.as_str()) == Some("ok") {
        Ok(serde_json::to_string_pretty(&resp["data"])?)
    } else {
        anyhow::bail!("Daemon error: {}", resp.get("message").and_then(|v| v.as_str()).unwrap_or("unknown"))
    }
}

/// Wrapper to send a command to daemon, returning the pretty-printed result.
fn send_to_daemon_wrapper(verb: &str, cmd: &Commands) -> Result<String> {
    let socket_path = std::env::var("CIL_SOCKET").unwrap_or_else(|_| "/tmp/cil.sock".to_string());
    let args = command_to_json(cmd);
    let request = serde_json::json!({"verb": verb, "args": args});
    let request_line = serde_json::to_string(&request)?;
    send_to_daemon_raw(&socket_path, &request_line)
}
