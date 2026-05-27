//! Query language — Structured query syntax for INQUIRE.
//!
//! Supports: `project:X AND rating:improve`, `agent:iac OR agent:nginx`
//! Falls back to semantic search for natural language queries.

/// Parse a structured query string and return filter components.
pub fn parse(query: &str) -> ParsedQuery {
    let mut filters = QueryFilters::default();
    let mut free_text = Vec::new();

    for part in query.split_whitespace() {
        if part.contains(':') {
            let (key, value) = part.split_once(':').unwrap_or((part, ""));
            match key.to_lowercase().as_str() {
                "project" => filters.project = Some(value.to_string()),
                "agent" => filters.agent = Some(value.to_string()),
                "action" => filters.action = Some(value.to_string()),
                "target" => filters.target = Some(value.to_string()),
                "rating" => filters.rating = Some(value.to_string()),
                "workspace" => filters.workspace = Some(value.to_string()),
                _ => free_text.push(part.to_string()),
            }
        } else if part.to_uppercase() == "AND" || part.to_uppercase() == "OR" {
            filters.operator = Some(part.to_uppercase());
        } else {
            free_text.push(part.to_string());
        }
    }

    ParsedQuery {
        filters,
        free_text: free_text.join(" "),
    }
}

#[derive(Debug, Default)]
pub struct QueryFilters {
    pub project: Option<String>,
    pub agent: Option<String>,
    pub action: Option<String>,
    pub target: Option<String>,
    pub rating: Option<String>,
    pub workspace: Option<String>,
    pub operator: Option<String>, // "AND" | "OR"
}

#[derive(Debug)]
pub struct ParsedQuery {
    pub filters: QueryFilters,
    pub free_text: String,
}
