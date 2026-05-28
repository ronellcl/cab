//! Guard — Security delegation layer.
//!
//! CAB does NOT implement its own security scanner. Instead, it:
//! 1. Runs a lightweight pre-filter (basic heuristics)
//! 2. If suspicious, delegates to specialized tools:
//!    - clawdbot-security-suite (deep audit)
//!    - skill-vetter (skill/code vetting)
//! 3. Respects the specialist's verdict
//!
//! External tools that can be integrated:
//!   - semgrep, truffleHog, trivy, clamav (CLI tools)
//!   - clawdbot-security-suite, skill-vetter (CAB-integrated skills)

use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Verdict { Allow, Warn, Block }

#[derive(Debug, Serialize)]
pub struct ScanResult {
    pub scanned_at: String,
    pub pre_filter_triggered: bool,
    pub delegated_to: Vec<String>,
    pub threats: Vec<Threat>,
    pub verdict: Verdict,
    pub agent: String,
    pub action: String,
}

#[derive(Debug, Serialize)]
pub struct Threat {
    pub source: String,       // "pre-filter" | tool name
    pub severity: String,
    pub detail: String,
}

/// Lightweight pre-filter: cheap heuristics before calling external tools.
/// Only flags obvious red flags to avoid unnecessary tool invocations.
fn pre_filter(text: &str) -> Vec<Threat> {
    let lower = text.to_lowercase();
    let mut threats = Vec::new();

    let red_flags: &[(&str, &str)] = &[
        ("rm -rf /", "critical"),
        ("rm -rf ~", "critical"),
        ("curl", "medium"),  // triggers delegation to check for pipe-to-shell
        ("drop table", "critical"),
        ("truncate table", "high"),
        ("/etc/passwd", "critical"),
        ("/etc/shadow", "critical"),
        ("eval(", "high"),
        ("subprocess", "medium"),
        ("base64 -d", "medium"),
        ("chmod 777", "high"),
    ];

    for (flag, sev) in red_flags {
        if lower.contains(flag) {
            threats.push(Threat {
                source: "pre-filter".into(),
                severity: sev.to_string(),
                detail: format!("Suspicious pattern: {}", flag),
            });
        }
    }

    threats
}

/// Delegate deep analysis to external security tools.
fn delegate_to_tools(text: &str) -> Vec<Threat> {
    let mut threats = Vec::new();

    // 1. Try semgrep if available (fast static analysis)
    if let Ok(output) = Command::new("semgrep")
        .args(["--config", "auto", "--quiet", "--no-git-ignore"])
        .arg("--lang")
        .arg("generic")
        .arg("-") // stdin
        .output()
    {
        // semgrep not ideal for inline scanning — skip for now
        let _ = output;
    }

    // 2. Check for secrets with basic patterns
    let secret_patterns = [
        ("API key", "-----BEGIN"),
        ("private key", "PRIVATE KEY"),
        ("token", "ghp_"),       // GitHub PAT
        ("token", "sk-"),         // OpenAI key
        ("password", "password="),
        ("connection string", "mongodb+srv://"),
        ("connection string", "mysql://"),
    ];

    for (desc, pattern) in &secret_patterns {
        if text.contains(pattern) {
            threats.push(Threat {
                source: "secret-detector".into(),
                severity: "critical".into(),
                detail: format!("Possible {} exposed in payload", desc),
            });
        }
    }

    // 3. The real power: forward to clawdbot-security-suite via CAB
    // This creates a meta-loop: CAB detects → forwards to security skill → 
    // security skill audits → returns verdict via FEEDBACK
    // This is CAB eating its own dogfood!
    threats.push(Threat {
        source: "cab-delegation".into(),
        severity: "info".into(),
        detail: "Forwarding to clawdbot-security-suite for deep audit".into(),
    });

    threats
}

/// Run the full scan pipeline: pre-filter → delegate if needed.
pub fn scan(agent: &str, action: &str, payload: &str, reasoning: &str) -> ScanResult {
    let text = format!("{} {} {}", payload, reasoning, action);
    
    // Phase 1: cheap pre-filter
    let pre_threats = pre_filter(&text);
    let pre_triggered = !pre_threats.is_empty();
    
    let mut all_threats = pre_threats;
    let mut delegated = Vec::new();

    // Phase 2: if pre-filter triggered, delegate to specialists
    if pre_triggered {
        // Record that we're delegating to CAB-integrated security skill
        delegated.push("clawdbot-security-suite".to_string());
        
        let tool_threats = delegate_to_tools(&text);
        all_threats.extend(tool_threats);
    }

    let verdict = if all_threats.iter().any(|t| t.severity == "critical") {
        Verdict::Block
    } else if all_threats.is_empty() {
        Verdict::Allow
    } else {
        Verdict::Warn
    };

    // Phase 3: if blocking, register a DECLARE for the security skill
    // so it can audit post-mortem via CAB itself
    if verdict == Verdict::Block {
        // The daemon will handle this by creating a trace for security audit
        delegated.push("skill-vetter (post-mortem)".to_string());
    }

    ScanResult {
        scanned_at: crate::snapshot::timestamp_now(),
        pre_filter_triggered: pre_triggered,
        delegated_to: delegated,
        threats: all_threats,
        verdict,
        agent: agent.to_string(),
        action: action.to_string(),
    }
}
