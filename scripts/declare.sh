#!/usr/bin/env bash
# declare.sh — DECLARE verb: Register a decision trace in the CAB bus.
#
# An agent calls DECLARE before executing an action to record:
#   - what it's about to do
#   - the payload schema (NOT the data, just structure)
#   - the reasoning behind the decision
#
# This becomes inspectable by other agents via INQUIRE.
#
# Usage:
#   declare.sh --agent <id> --action <action> --target <target> \
#              --payload-schema '<json>' --reasoning '<text>' \
#              [--context '<json>'] [--session <id>]
#
#   declare.sh --help
#
# Examples:
#   declare.sh --agent iac --action audit_sql --target V1 \
#     --payload-schema '{"db_host":"string","db_name":"string"}' \
#     --reasoning "Full connection info needed for pentest coverage"
#
#   declare.sh --agent php-full-stack --action deploy --target V2 \
#     --payload-schema '{"branch":"string","commit":"string"}' \
#     --reasoning "Deploying after security audit passed"
#
# Output: JSON trace object with trace_id

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# ── Help ─────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    echo "DECLARE — Register a decision trace in the CAB collective memory."
    echo ""
    echo "Usage:"
    echo "  declare.sh --agent <id> --action <action> --target <target> \\"
    echo "             --payload-schema '<json>' --reasoning '<text>' \\"
    echo "             [--context '<json>'] [--session <id>]"
    echo ""
    echo "Required:"
    echo "  --agent            Agent identifier (e.g., iac, php-full-stack)"
    echo "  --action           Action being performed (e.g., audit_sql, deploy)"
    echo "  --target           Target of the action (e.g., V1, richardonell.cl)"
    echo "  --payload-schema   JSON describing the payload STRUCTURE (not data)"
    echo "  --reasoning        Why this action is being taken with this payload"
    echo ""
    echo "Optional:"
    echo "  --context          Additional context as JSON"
    echo "  --session          Session identifier"
    echo ""
    echo "Example:"
    echo "  declare.sh --agent iac --action audit_sql --target V1 \\"
    echo "    --payload-schema '{\"db_host\":\"string\",\"db_name\":\"string\"}' \\"
    echo "    --reasoning 'Full connection info needed for pentest coverage'"
    exit 0
fi

# ── Parse arguments ──────────────────────────────────────────────────
AGENT=""
ACTION=""
TARGET=""
PAYLOAD_SCHEMA=""
REASONING=""
CONTEXT="{}"
SESSION=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --agent)          AGENT="$2"; shift 2 ;;
        --action)         ACTION="$2"; shift 2 ;;
        --target)         TARGET="$2"; shift 2 ;;
        --payload-schema) PAYLOAD_SCHEMA="$2"; shift 2 ;;
        --reasoning)      REASONING="$2"; shift 2 ;;
        --context)        CONTEXT="$2"; shift 2 ;;
        --session)        SESSION="$2"; shift 2 ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

# ── Validate required fields ─────────────────────────────────────────
if [[ -z "$AGENT" || -z "$ACTION" || -z "$TARGET" || -z "$PAYLOAD_SCHEMA" || -z "$REASONING" ]]; then
    echo "ERROR: Missing required arguments. Use --help for usage." >&2
    exit 1
fi

# Validate JSON inputs
if ! cab_validate_json "$PAYLOAD_SCHEMA"; then exit 1; fi
if ! cab_validate_json "$CONTEXT"; then exit 1; fi

# ── Snapshot before mutation ─────────────────────────────────────────
SNAP_NAME=$(cab_snapshot "declare_${AGENT}_${ACTION}")

# ── Build trace object ───────────────────────────────────────────────
TIMESTAMP=$(cab_timestamp)
TRACE_ID="${AGENT}_${ACTION}_$(cab_hash "${TIMESTAMP}${AGENT}${ACTION}${TARGET}")"

TRACE=$(jq -n \
    --arg trace_id "$TRACE_ID" \
    --arg agent "$AGENT" \
    --arg action "$ACTION" \
    --arg target "$TARGET" \
    --argjson payload_schema "$PAYLOAD_SCHEMA" \
    --arg reasoning "$REASONING" \
    --argjson context "$CONTEXT" \
    --arg session "$SESSION" \
    --arg timestamp "$TIMESTAMP" \
    --arg snap_name "$SNAP_NAME" \
    '{
        trace_id: $trace_id,
        agent: $agent,
        action: $action,
        target: $target,
        payload_schema: $payload_schema,
        reasoning: $reasoning,
        context: $context,
        session: (if $session == "" then null else $session end),
        timestamp: $timestamp,
        snapshot: $snap_name,
        version: "1.0.0"
    }')

# ── Write trace file ─────────────────────────────────────────────────
TRACE_FILE="$TRACES_DIR/${TRACE_ID}.json"
cab_atomic_write "$TRACE" "$TRACE_FILE"

# ── Update index ─────────────────────────────────────────────────────
INDEX_ENTRY=$(jq -n \
    --arg trace_id "$TRACE_ID" \
    --arg agent "$AGENT" \
    --arg action "$ACTION" \
    --arg target "$TARGET" \
    --arg timestamp "$TIMESTAMP" \
    '{trace_id: $trace_id, agent: $agent, action: $action, target: $target, timestamp: $timestamp}')

cab_index_append "traces" "$INDEX_ENTRY"

# ── Output ───────────────────────────────────────────────────────────
echo "$TRACE"
