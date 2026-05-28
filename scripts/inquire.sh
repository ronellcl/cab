#!/usr/bin/env bash
# inquire.sh — INQUIRE verb: Query the CAB collective memory.
#
# An agent calls INQUIRE before acting to learn from peers:
#   - Has anyone done this before?
#   - What payload schemas did they use?
#   - What feedback exists for this type of action?
#   - What patterns have been discovered?
#
# Usage:
#   inquire.sh --agent <id> [filters...]
#
#   Filters (at least one recommended):
#     --action <action>       Filter by action type
#     --target <target>       Filter by target
#     --agent <peer>          Filter by peer agent
#     --since <iso-timestamp> Traces after this time
#     --limit <n>             Max results (default: 10)
#     --with-feedback         Include feedback annotations
#     --patterns              Also search mined patterns
#     --all                   Return all traces (no filter)
#
#   inquire.sh --help
#
# Examples:
#   inquire.sh --agent iac --action audit_sql --target V1
#   inquire.sh --agent php-full-stack --target V2 --with-feedback
#   inquire.sh --agent iac --patterns --limit 5
#
# Output: JSON array of matching traces/patterns

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# ── Help ─────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    echo "INQUIRE — Query the CAB collective memory for peer learnings."
    echo ""
    echo "Usage:"
    echo "  inquire.sh --agent <id> [filters...]"
    echo ""
    echo "Filters:"
    echo "  --action <action>     Filter by action type"
    echo "  --target <target>     Filter by target"
    echo "  --agent-filter <id>   Filter by peer agent"
    echo "  --since <ts>          Traces after ISO timestamp"
    echo "  --limit <n>           Max results (default: 10)"
    echo "  --with-feedback       Include peer feedback annotations"
    echo "  --patterns            Also search mined patterns"
    echo "  --all                 Return all traces"
    echo ""
    echo "Examples:"
    echo "  inquire.sh --agent iac --action audit_sql --target V1"
    echo "  inquire.sh --agent php-full-stack --target V2 --with-feedback"
    exit 0
fi

# ── Parse arguments ──────────────────────────────────────────────────
AGENT=""
FILTER_ACTION=""
FILTER_TARGET=""
FILTER_AGENT=""
FILTER_SINCE=""
LIMIT="10"
WITH_FEEDBACK="false"
INCLUDE_PATTERNS="false"
SHOW_ALL="false"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --agent)          AGENT="$2"; shift 2 ;;
        --action)         FILTER_ACTION="$2"; shift 2 ;;
        --target)         FILTER_TARGET="$2"; shift 2 ;;
        --agent-filter)   FILTER_AGENT="$2"; shift 2 ;;
        --since)          FILTER_SINCE="$2"; shift 2 ;;
        --limit)          LIMIT="$2"; shift 2 ;;
        --with-feedback)  WITH_FEEDBACK="true"; shift ;;
        --patterns)       INCLUDE_PATTERNS="true"; shift ;;
        --all)            SHOW_ALL="true"; shift ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

# ── Build jq filter ──────────────────────────────────────────────────
JQ_FILTER="."

# Filter by agent (peer)
if [[ -n "$FILTER_AGENT" ]]; then
    JQ_FILTER="$JQ_FILTER | select(.agent == \"$FILTER_AGENT\")"
fi

# Filter by action
if [[ -n "$FILTER_ACTION" ]]; then
    JQ_FILTER="$JQ_FILTER | select(.action == \"$FILTER_ACTION\")"
fi

# Filter by target
if [[ -n "$FILTER_TARGET" ]]; then
    JQ_FILTER="$JQ_FILTER | select(.target == \"$FILTER_TARGET\")"
fi

# Filter by timestamp
if [[ -n "$FILTER_SINCE" ]]; then
    JQ_FILTER="$JQ_FILTER | select(.timestamp >= \"$FILTER_SINCE\")"
fi

# ── Query traces ─────────────────────────────────────────────────────
RESULTS="[]"

if [[ -d "$TRACES_DIR" ]] && compgen -G "$TRACES_DIR/*.json" > /dev/null 2>&1; then
    if [[ "$SHOW_ALL" == "true" ]]; then
        # No filter, get all
        RESULTS=$(jq -s 'sort_by(.timestamp) | reverse' "$TRACES_DIR"/*.json 2>/dev/null || echo "[]")
    else
        # Apply filters
        RESULTS=$(jq -s "
            map(select(${JQ_FILTER#. | }))
            | sort_by(.timestamp)
            | reverse
            | .[0:${LIMIT}]
        " "$TRACES_DIR"/*.json 2>/dev/null || echo "[]")
    fi
fi

# ── Attach feedback if requested ─────────────────────────────────────
if [[ "$WITH_FEEDBACK" == "true" && "$RESULTS" != "[]" ]]; then
    # Build a JSON object mapping trace_id -> [feedback_objects]
    FB_MAP="{}"
    while IFS= read -r tid; do
        [[ -z "$tid" ]] && continue
        FB_ARR="[]"
        for fb_file in "$FEEDBACK_DIR/${tid}_"*.json; do
            [[ -f "$fb_file" ]] || continue
            fb_content=$(cat "$fb_file" 2>/dev/null || true)
            [[ -z "$fb_content" ]] && continue
            FB_ARR=$(echo "$FB_ARR" | jq ". + [$(echo "$fb_content")]" 2>/dev/null || echo "$FB_ARR")
        done
        if [[ "$FB_ARR" != "[]" ]]; then
            FB_MAP=$(echo "$FB_MAP" | jq --arg tid "$tid" --argjson arr "$FB_ARR" '. + {($tid): $arr}')
        fi
    done <<< "$(echo "$RESULTS" | jq -r '.[].trace_id' 2>/dev/null)"

    # Merge feedback into each trace
    RESULTS=$(echo "$RESULTS" | jq --argjson fb_map "$FB_MAP" '
        map(
            . + {
                feedback: ($fb_map[.trace_id] // [])
            }
        )
    ' 2>/dev/null || echo "$RESULTS")
fi

# ── Include patterns if requested ────────────────────────────────────
if [[ "$INCLUDE_PATTERNS" == "true" ]]; then
    PATTERNS="[]"
    if [[ -d "$PATTERNS_DIR" ]] && compgen -G "$PATTERNS_DIR/*.json" > /dev/null 2>&1; then
        PATTERNS=$(jq -s 'sort_by(.discovered_at) | reverse | .[0:'"$LIMIT"']' "$PATTERNS_DIR"/*.json 2>/dev/null || echo "[]")
    fi
    RESULTS=$(jq -n --argjson traces "$RESULTS" --argjson patterns "$PATTERNS" '{
        traces: $traces,
        patterns: $patterns,
        query_agent: "'"$AGENT"'",
        queried_at: "'"$(cab_timestamp)"'"
    }')
fi

# ── Output ───────────────────────────────────────────────────────────
echo "$RESULTS"
