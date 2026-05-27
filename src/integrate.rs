//! Auto-integration — Detect and integrate new skills into CIL.
//!
//! Scans installed skills and adds CIL integration blocks
//! to any SKILL.md that doesn't have one yet.

use anyhow::Result;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

/// Result of an integration scan.
#[derive(Debug, Serialize)]
pub struct IntegrationReport {
    pub total_skills: usize,
    pub already_integrated: usize,
    pub newly_integrated: Vec<String>,
    pub failed: Vec<String>,
    pub scanned_at: String,
}

/// Scan all installed skills and integrate missing ones.
pub fn integrate_all(dry_run: bool) -> Result<IntegrationReport> {
    let workspace = resolve_workspace();
    let skills_dir = workspace.join("skills");

    if !skills_dir.exists() {
        anyhow::bail!("Skills directory not found: {}", skills_dir.display());
    }

    let mut report = IntegrationReport {
        total_skills: 0,
        already_integrated: 0,
        newly_integrated: Vec::new(),
        failed: Vec::new(),
        scanned_at: crate::snapshot::timestamp_now(),
    };

    for entry in fs::read_dir(&skills_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let skill_md = path.join("SKILL.md");
        if !skill_md.exists() {
            continue;
        }

        report.total_skills += 1;
        let skill_name = path.file_name().unwrap().to_string_lossy().to_string();

        // Skip CIL itself
        if skill_name == "cil" {
            report.already_integrated += 1;
            continue;
        }

        let content = match fs::read_to_string(&skill_md) {
            Ok(c) => c,
            Err(e) => {
                report.failed.push(format!("{} (read error: {})", skill_name, e));
                continue;
            }
        };

        // Check if already integrated
        if content.contains("CIL Integration") {
            report.already_integrated += 1;
            continue;
        }

        // Detect category and generate CIL block
        let category = detect_category(&skill_name, &content);
        let cil_block = generate_cil_block(&skill_name, category);

        if dry_run {
            report.newly_integrated.push(format!("{} [DRY RUN — would add {} category block]", skill_name, category_name(category)));
        } else {
            // Append CIL block
            let new_content = format!("{}\n{}", content, cil_block);
            if let Err(e) = fs::write(&skill_md, &new_content) {
                report.failed.push(format!("{} (write error: {})", skill_name, e));
            } else {
                report.newly_integrated.push(skill_name);
            }
        }
    }

    Ok(report)
}

/// Integrate a single skill by name.
pub fn integrate_one(skill_name: &str, dry_run: bool) -> Result<String> {
    let workspace = resolve_workspace();
    let skill_md = workspace.join("skills").join(skill_name).join("SKILL.md");

    if !skill_md.exists() {
        anyhow::bail!("Skill '{}' not found at {}", skill_name, skill_md.display());
    }

    let content = fs::read_to_string(&skill_md)?;

    if content.contains("CIL Integration") {
        return Ok(format!("Skill '{}' already has CIL integration", skill_name));
    }

    let category = detect_category(skill_name, &content);
    let cil_block = generate_cil_block(skill_name, category);

    if dry_run {
        return Ok(format!("[DRY RUN] Would add CIL integration to '{}' ({})", skill_name, category_name(category)));
    }

    let new_content = format!("{}\n{}", content, cil_block);
    fs::write(&skill_md, &new_content)?;

    Ok(format!("Integrated '{}' into CIL ({})", skill_name, category_name(category)))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SkillCategory {
    Infra,      // docker, nginx, cloudflare
    Security,   // security-suite, skill-vetter
    Language,   // rust, python, go, php
    Browser,    // playwright, selenium
    Design,     // ui-ux, frontend
    Meta,       // self-improving, proactivity, ontology
    Domain,     // zofri, google-stitch
    Data,       // mysql, postgres
    Util,       // memu, other utilities
    Unknown,
}

fn category_name(c: SkillCategory) -> &'static str {
    match c {
        SkillCategory::Infra => "infra",
        SkillCategory::Security => "security",
        SkillCategory::Language => "language",
        SkillCategory::Browser => "browser",
        SkillCategory::Design => "design",
        SkillCategory::Meta => "meta",
        SkillCategory::Domain => "domain",
        SkillCategory::Data => "data",
        SkillCategory::Util => "utility",
        SkillCategory::Unknown => "generic",
    }
}

fn detect_category(name: &str, content: &str) -> SkillCategory {
    let lower_name = name.to_lowercase();
    let lower_content = content.to_lowercase();

    if lower_name.contains("docker") || lower_name.contains("nginx") || lower_name.contains("cloudflare") || lower_name.contains("infra") {
        return SkillCategory::Infra;
    }
    if lower_name.contains("security") || lower_name.contains("vetter") || lower_name.contains("audit") || lower_name.contains("pentest") {
        return SkillCategory::Security;
    }
    if lower_name.contains("rust") || lower_name.contains("python") || lower_name.contains("golang") || lower_name.contains("php") || lower_name.contains("javascript") {
        return SkillCategory::Language;
    }
    if lower_name.contains("playwright") || lower_name.contains("selenium") || lower_name.contains("browser") {
        return SkillCategory::Browser;
    }
    if lower_name.contains("ui") || lower_name.contains("frontend") || lower_name.contains("design") {
        return SkillCategory::Design;
    }
    if lower_name.contains("self-improving") || lower_name.contains("proactiv") || lower_name.contains("ontology") || lower_name.contains("memory") {
        return SkillCategory::Meta;
    }
    if lower_name.contains("mysql") || lower_name.contains("postgres") || lower_name.contains("database") || lower_name.contains("sql") {
        return SkillCategory::Data;
    }
    if lower_name.contains("zofri") || lower_name.contains("stitch") || lower_name.contains("google") {
        return SkillCategory::Domain;
    }
    if lower_name.contains("memu") || lower_content.contains("utility") {
        return SkillCategory::Util;
    }

    SkillCategory::Unknown
}

fn generate_cil_block(agent: &str, category: SkillCategory) -> String {
    let action_examples = match category {
        SkillCategory::Infra => "deploy | config_change",
        SkillCategory::Security => "audit | scan | vet",
        SkillCategory::Language => "build | refactor | compile",
        SkillCategory::Browser => "navigate | scrape | e2e_test",
        SkillCategory::Design => "design | component | layout",
        SkillCategory::Meta => "correction | learning | pattern",
        SkillCategory::Domain => "workflow | process",
        SkillCategory::Data => "query_optimize | schema_change | index_design",
        SkillCategory::Util | SkillCategory::Unknown => "action",
    };

    format!(r#"
## 🧠 CIL Integration (Collective Intelligence Layer)

This skill participates in the CIL cross-agent learning protocol. Register decisions, query peer experiences, and leave feedback.

### Cycle
```bash
# Before acting: learn from peers
cil inquire --agent {agent} --action <{actions}> --target <target> --with-feedback

# After deciding: register the decision
cil declare \
  --agent {agent} \
  --action <action> \
  --target <target> \
  --payload-schema '<json>' \
  --reasoning '<why>'

# After receiving peer work: leave feedback
cil feedback \
  --agent {agent} \
  --trace-id <tid> \
  --rating <good|neutral|improve> \
  --comment '<concrete feedback>' \
  --suggestion '<json>'
```"#,
        agent = agent,
        actions = action_examples,
    )
}

fn resolve_workspace() -> PathBuf {
    if let Ok(ws) = std::env::var("OPENCLAW_WORKSPACE") {
        PathBuf::from(ws)
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".openclaw").join("workspace")
    } else {
        PathBuf::from(".")
    }
}
