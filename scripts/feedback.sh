#!/usr/bin/env bash
# feedback.sh — FEEDBACK verb: Annotate a peer agent's decision trace.
#
# An agent calls FEEDBACK after processing a peer's work to record:
#   - what went well / poorly
#   - what could have been better (payload, reasoning, timing)
#   - a concrete improvement suggestion
#
# This is how the collective learns from each agent's experience.
#
# Usage:
#   feedback.sh --agent <id> --trace-id <trace_id> \
#               --rating <good|neutral|improve> \
#               --comment '<text>' \
#               [--suggestion '<json>'] [--session <id>]
#
#   feedback.sh --help
#
# Examples:
#   feedback.sh --agent php-full-stack --trace-id iac_audit_sql_abc123 \
#     --rating improve \
#     --comment "Only needed db_host and db_name, not full credentials" \
#     --suggestion '{"use_only":["db_host","db_name"]}'
#
#   feedback.sh --agent iac --trace-id php_deploy_def456 \
#     --rating good \
#     --comment "Branch info was exactly what I needed"
#
# Output: JSON feedback object

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# ── Help ─────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    echo "FEEDBACK — Annotate a peer agent's decision trace."
    echo ""
    echo "Usage:"
    echo "  feedback.sh --agent <id> --trace-id <trace_id> \\"
    echo "              --rating <good|neutral|improve> \\"
    echo "              --comment '<text>' \\"
    echo "              [--suggestion '<json>'] [--session <id>]"
    echo ""
    echo "Required:"
    echo "  --agent        Your agent identifier"
    echo "  --trace-id     The trace_id from a previous DECLARE"
    echo "  --rating       One of: good, neutral, improve"
    echo "  --comment      Human-readable feedback"
    echo ""
    echo "Optional:"
    echo "  --suggestion   JSON with concrete improvement (e.g., schema changes)"
    echo ""
    echo "Example:"
    echo "  feedback.sh --agent php-full-stack \\"
    echo "    --trace-id iac_audit_sql_abc123 \\"
    echo "    --rating improve \\"
    echo "    --comment 'Only needed host and name' \\"
    echo "    --suggestion '{\"use_only\":[\"db_host\",\"db_name\"]}'"
    exit 0
fi

# ── Parse arguments ──────────────────────────────────────────────────
AGENT=""
TRACE_ID=""
RATING=""
COMMENT=""
SUGGESTION="{}"
SESSION=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --agent)       AGENT="$2"; shift 2 ;;
        --trace-id)    TRACE_ID="$2"; shift 2 ;;
        --rating)      RATING="$2"; shift 2 ;;
        --comment)     COMMENT="$2"; shift 2 ;;
        --suggestion)  SUGGESTION="$2"; shift 2 ;;
        --session)     SESSION="$2"; shift 2 ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

# ── Validate required fields ─────────────────────────────────────────
if [[ -z "$AGENT" || -z "$TRACE_ID" || -z "$RATING" || -z "$COMMENT" ]]; then
    echo "ERROR: Missing required arguments. Use --help for usage." >&2
    exit 1
fi

# Validate rating
if [[ "$RATING" != "good" && "$RATING" != "neutral" && "$RATING" != "improve" ]]; then
    echo "ERROR: Rating must be one of: good, neutral, improve. Got: $RATING" >&2
    exit 1
fi

# Validate JSON
if ! cab_validate_json "$SUGGESTION"; then exit 1; fi

# Validate trace exists
TRACE_FILE="$TRACES_DIR/${TRACE_ID}.json"
if [[ ! -f "$TRACE_FILE" ]]; then
    echo "ERROR: Trace '$TRACE_ID' not found. Use 'inquire.sh --all' to list traces." >&2
    exit 1
fi

# ── Snapshot before mutation ─────────────────────────────────────────
SNAP_NAME=$(cab_snapshot "feedback_${AGENT}_${TRACE_ID}")

# ── Build feedback object ─────────────────────────────────────────────
TIMESTAMP=$(cab_timestamp)
FB_ID="${TRACE_ID}_${AGENT}_$(cab_hash "${TIMESTAMP}${AGENT}${TRACE_ID}")"

FEEDBACK=$(jq -n \
    --arg feedback_id "$FB_ID" \
    --arg trace_id "$TRACE_ID" \
    --arg agent "$AGENT" \
    --arg rating "$RATING" \
    --arg comment "$COMMENT" \
    --argjson suggestion "$SUGGESTION" \
    --arg session "$SESSION" \
    --arg timestamp "$TIMESTAMP" \
    --arg snap_name "$SNAP_NAME" \
    '{
        feedback_id: $feedback_id,
        trace_id: $trace_id,
        agent: $agent,
        rating: $rating,
        comment: $comment,
        suggestion: $suggestion,
        session: (if $session == "" then null else $session end),
        timestamp: $timestamp,
        snapshot: $snap_name,
        version: "1.0.0"
    }')

# ── Write feedback file ──────────────────────────────────────────────
FB_FILE="$FEEDBACK_DIR/${FB_ID}.json"
cab_atomic_write "$FEEDBACK" "$FB_FILE"

# ── Update index ─────────────────────────────────────────────────────
INDEX_ENTRY=$(jq -n \
    --arg feedback_id "$FB_ID" \
    --arg trace_id "$TRACE_ID" \
    --arg agent "$AGENT" \
    --arg rating "$RATING" \
    --arg timestamp "$TIMESTAMP" \
    '{feedback_id: $feedback_id, trace_id: $trace_id, agent: $agent, rating: $rating, timestamp: $timestamp}')

cab_index_append "feedback" "$INDEX_ENTRY"

# ── Output ───────────────────────────────────────────────────────────
echo "$FEEDBACK"
