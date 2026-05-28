#!/usr/bin/env bash
# bus-health.sh — Check CAB bus health, integrity, and statistics.
#
# Usage:
#   bus-health.sh              Full health report (JSON)
#   bus-health.sh --stats      Stats only
#   bus-health.sh --integrity  Integrity check only
#   bus-health.sh --cleanup    Remove orphaned entries
#   bus-health.sh --help
#
# Output: JSON health report

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# ── Help ─────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    echo "CAB Bus Health — Check the Collective AI Bridge bus."
    echo ""
    echo "Usage:"
    echo "  bus-health.sh              Full health report (JSON)"
    echo "  bus-health.sh --stats      Statistics only"
    echo "  bus-health.sh --integrity  Integrity check only"
    echo "  bus-health.sh --cleanup    Remove orphaned entries"
    exit 0
fi

MODE="${1:-full}"

# ── Stats ────────────────────────────────────────────────────────────
STATS() {
    local trace_count=0 feedback_count=0 pattern_count=0 snap_count=0
    local good_count=0 neutral_count=0 improve_count=0
    local first_trace="never" last_trace="never"

    if [[ -d "$TRACES_DIR" ]]; then
        trace_count=$(cab_count_files "$TRACES_DIR/*.json")
        if [[ "$trace_count" -gt 0 ]]; then
            first_trace=$(jq -r '.timestamp' "$TRACES_DIR"/*.json 2>/dev/null | sort | head -1)
            last_trace=$(jq -r '.timestamp' "$TRACES_DIR"/*.json 2>/dev/null | sort | tail -1)
        fi
    fi

    if [[ -d "$FEEDBACK_DIR" ]]; then
        feedback_count=$(cab_count_files "$FEEDBACK_DIR/*.json")
        good_count=$(jq -r 'select(.rating=="good") | .rating' "$FEEDBACK_DIR"/*.json 2>/dev/null | wc -l)
        neutral_count=$(jq -r 'select(.rating=="neutral") | .rating' "$FEEDBACK_DIR"/*.json 2>/dev/null | wc -l)
        improve_count=$(jq -r 'select(.rating=="improve") | .rating' "$FEEDBACK_DIR"/*.json 2>/dev/null | wc -l)
    fi

    if [[ -d "$PATTERNS_DIR" ]]; then
        pattern_count=$(cab_count_files "$PATTERNS_DIR/*.json")
    fi

    if [[ -d "$SNAPSHOTS_DIR" ]]; then
        snap_count=$(cab_count_dirs "$SNAPSHOTS_DIR/*/")
    fi

    jq -n \
        --arg trace_count "$trace_count" \
        --arg feedback_count "$feedback_count" \
        --arg pattern_count "$pattern_count" \
        --arg snap_count "$snap_count" \
        --arg good "$good_count" \
        --arg neutral "$neutral_count" \
        --arg improve "$improve_count" \
        --arg first_trace "$first_trace" \
        --arg last_trace "$last_trace" \
        --arg checked_at "$(cab_timestamp)" \
        '{
            traces: $trace_count | tonumber,
            feedback: $feedback_count | tonumber,
            patterns: $pattern_count | tonumber,
            snapshots: $snap_count | tonumber,
            feedback_breakdown: {
                good: $good | tonumber,
                neutral: $neutral | tonumber,
                improve: $improve | tonumber
            },
            time_range: {
                first_trace: $first_trace,
                last_trace: $last_trace
            },
            checked_at: $checked_at
        }'
}

# ── Integrity ────────────────────────────────────────────────────────
INTEGRITY() {
    local issues="[]"

    # Check index matches filesystem
    if [[ -f "$INDEX_FILE" ]]; then
        local idx_count
        idx_count=$(jq '.traces | length' "$INDEX_FILE" 2>/dev/null || echo 0)
        local fs_count
        fs_count=$(cab_count_files "$TRACES_DIR/*.json")

        if [[ "$idx_count" -ne "$fs_count" ]]; then
            orphaned=$((fs_count - idx_count))
            issues=$(echo "$issues" | jq ". + [{
                type: \"index_mismatch\",
                detail: \"Index has $idx_count traces, filesystem has $fs_count (delta: $orphaned)\",
                severity: \"warning\"
            }]")
        fi

        # Check for traces in index with no file
        jq -r '.traces[].trace_id' "$INDEX_FILE" 2>/dev/null | while read -r tid; do
            if [[ ! -f "$TRACES_DIR/${tid}.json" ]]; then
                issues=$(echo "$issues" | jq ". + [{
                    type: \"orphaned_index_entry\",
                    detail: \"Trace $tid in index but missing on disk\",
                    severity: \"warning\"
                }]")
            fi
        done
    fi

    # Check feedback references valid traces
    if [[ -d "$FEEDBACK_DIR" ]]; then
        for fb in "$FEEDBACK_DIR"/*.json; do
            [[ -f "$fb" ]] || continue
            local ref_tid
            ref_tid=$(jq -r '.trace_id' "$fb" 2>/dev/null)
            if [[ -n "$ref_tid" && ! -f "$TRACES_DIR/${ref_tid}.json" ]]; then
                issues=$(echo "$issues" | jq ". + [{
                    type: \"orphaned_feedback\",
                    detail: \"Feedback $(basename "$fb") references missing trace $ref_tid\",
                    severity: \"warning\"
                }]")
            fi
        done
    fi

    # Check disk usage
    local bus_size
    bus_size=$(du -sh "$BUS_DIR" 2>/dev/null | cut -f1)

    jq -n \
        --argjson issues "$issues" \
        --arg bus_size "$bus_size" \
        --arg bus_dir "$BUS_DIR" \
        --arg checked_at "$(cab_timestamp)" \
        '{
            issues: $issues,
            bus_size: $bus_size,
            bus_dir: $bus_dir,
            checked_at: $checked_at,
            healthy: ($issues | length == 0)
        }'
}

# ── Cleanup ──────────────────────────────────────────────────────────
CLEANUP() {
    local cleaned=0

    # Remove feedback referencing missing traces
    if [[ -d "$FEEDBACK_DIR" ]]; then
        for fb in "$FEEDBACK_DIR"/*.json; do
            [[ -f "$fb" ]] || continue
            local ref_tid
            ref_tid=$(jq -r '.trace_id' "$fb" 2>/dev/null)
            if [[ -n "$ref_tid" && ! -f "$TRACES_DIR/${ref_tid}.json" ]]; then
                rm "$fb"
                cleaned=$((cleaned + 1))
            fi
        done
    fi

    # Remove index entries with no file
    if [[ -f "$INDEX_FILE" ]]; then
        jq '.traces' "$INDEX_FILE" > /tmp/cab_traces_clean.json
        # Rebuild index from filesystem
        local new_index="[]"
        if [[ -d "$TRACES_DIR" ]]; then
            for t in "$TRACES_DIR"/*.json; do
                [[ -f "$t" ]] || continue
                local entry
                entry=$(jq '{trace_id, agent, action, target, timestamp}' "$t")
                new_index=$(echo "$new_index" | jq ". + [$entry]")
            done
        fi
        local fb_index="[]"
        if [[ -d "$FEEDBACK_DIR" ]]; then
            for f in "$FEEDBACK_DIR"/*.json; do
                [[ -f "$f" ]] || continue
                local fentry
                fentry=$(jq '{feedback_id, trace_id, agent, rating, timestamp}' "$f")
                fb_index=$(echo "$fb_index" | jq ". + [$fentry]")
            done
        fi
        local pat_index="[]"
        if [[ -d "$PATTERNS_DIR" ]]; then
            for p in "$PATTERNS_DIR"/*.json; do
                [[ -f "$p" ]] || continue
                local pentry
                pentry=$(jq '{pattern_id, title, discovered_at}' "$p")
                pat_index=$(echo "$pat_index" | jq ". + [$pentry]")
            done
        fi

        jq -n \
            --argjson traces "$new_index" \
            --argjson feedback "$fb_index" \
            --argjson patterns "$pat_index" \
            --arg updated "$(cab_timestamp)" \
            '{
                traces: $traces,
                feedback: $feedback,
                patterns: $patterns,
                version: "1.0.0",
                created: .created,
                updated: $updated
            }' > "$INDEX_FILE"
        cleaned=$((cleaned + 1))
    fi

    echo "{\"cleaned\": $cleaned, \"message\": \"Orphaned entries removed. Index rebuilt from filesystem.\"}"
}

# ── Full report ──────────────────────────────────────────────────────
FULL() {
    local stats integrity
    stats=$(STATS)
    integrity=$(INTEGRITY)
    jq -n \
        --argjson stats "$stats" \
        --argjson integrity "$integrity" \
        '{
            stats: $stats,
            integrity: $integrity
        }'
}

# ── Dispatch ─────────────────────────────────────────────────────────
case "$MODE" in
    --stats)     STATS ;;
    --integrity) INTEGRITY ;;
    --cleanup)   CLEANUP ;;
    full|*)      FULL ;;
esac
