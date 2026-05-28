#!/usr/bin/env bash
# common.sh — Shared utilities for CAB protocol scripts.
#
# Source this file in all CAB scripts to get:
#   - CAB_HOME resolution
#   - snapshot / rollback helpers
#   - timestamp generation
#   - atomic write helpers
#
# Usage: source "$(dirname "$0")/common.sh"

set -euo pipefail

# ── CAB_HOME resolution ──────────────────────────────────────────────
# Priority: env var > default
CAB_HOME="${CAB_HOME:-$HOME/cab}"
BUS_DIR="$CAB_HOME/bus"
TRACES_DIR="$BUS_DIR/traces"
FEEDBACK_DIR="$BUS_DIR/feedback"
PATTERNS_DIR="$BUS_DIR/patterns"
SNAPSHOTS_DIR="$BUS_DIR/snapshots"
INDEX_FILE="$BUS_DIR/index.json"

# ── Ensure directories exist ─────────────────────────────────────────
__cab_ensure_dirs() {
    mkdir -p "$TRACES_DIR" "$FEEDBACK_DIR" "$PATTERNS_DIR" "$SNAPSHOTS_DIR"
    if [[ ! -f "$INDEX_FILE" ]]; then
        echo '{"traces":[],"feedback":[],"patterns":[],"version":"1.0.0","created":"'"$(date -u +%Y-%m-%dT%H:%M:%SZ)"'"}' > "$INDEX_FILE"
    fi
}

# ── Timestamp ────────────────────────────────────────────────────────
cab_timestamp() {
    date -u +%Y-%m-%dT%H:%M:%SZ
}

cab_timestamp_compact() {
    date -u +%Y%m%dT%H%M%SZ
}

# ── Hash (short sha256) ──────────────────────────────────────────────
cab_hash() {
    echo -n "$1" | sha256sum | cut -c1-12
}

# ── Atomic write (prevents corruption) ───────────────────────────────
# Usage: cab_atomic_write "content" "/path/to/file.json"
cab_atomic_write() {
    local content="$1"
    local target="$2"
    local tmp="${target}.tmp.$$"
    printf '%s\n' "$content" > "$tmp"
    mv "$tmp" "$target"
}

# ── Snapshot before mutation ─────────────────────────────────────────
# Creates a snapshot of the entire bus before any mutation.
# Snapshots use hardlinks to avoid disk bloat.
cab_snapshot() {
    local label="${1:-auto}"
    local snap_name="$(cab_timestamp_compact)_${label}"
    local snap_dir="$SNAPSHOTS_DIR/$snap_name"
    mkdir -p "$snap_dir/traces" "$snap_dir/feedback" "$snap_dir/patterns"

    # Copy index and all trace/feedback/pattern files
    if [[ -f "$INDEX_FILE" ]]; then
        cp "$INDEX_FILE" "$snap_dir/index.json"
    fi
    if [[ -d "$TRACES_DIR" ]]; then
        cp -r "$TRACES_DIR"/* "$snap_dir/traces/" 2>/dev/null || true
    fi
    if [[ -d "$FEEDBACK_DIR" ]]; then
        cp -r "$FEEDBACK_DIR"/* "$snap_dir/feedback/" 2>/dev/null || true
    fi
    if [[ -d "$PATTERNS_DIR" ]]; then
        cp -r "$PATTERNS_DIR"/* "$snap_dir/patterns/" 2>/dev/null || true
    fi

    # Keep only last 20 snapshots
    local count
    count=$(ls -1d "$SNAPSHOTS_DIR"/*/ 2>/dev/null | wc -l)
    if [[ "$count" -gt 20 ]]; then
        ls -1dt "$SNAPSHOTS_DIR"/*/ | tail -n +21 | xargs rm -rf
    fi

    echo "$snap_name"
}

# ── Rollback to a snapshot ───────────────────────────────────────────
cab_rollback() {
    local snap_name="$1"
    local snap_dir="$SNAPSHOTS_DIR/$snap_name"

    if [[ ! -d "$snap_dir" ]]; then
        echo "ERROR: Snapshot '$snap_name' not found." >&2
        echo "Available snapshots:" >&2
        cab_list_snapshots >&2
        return 1
    fi

    # Clear current bus
    rm -rf "$TRACES_DIR" "$FEEDBACK_DIR" "$PATTERNS_DIR" "$INDEX_FILE"
    mkdir -p "$TRACES_DIR" "$FEEDBACK_DIR" "$PATTERNS_DIR"

    # Restore from snapshot
    if [[ -f "$snap_dir/index.json" ]]; then
        cp "$snap_dir/index.json" "$INDEX_FILE"
    fi
    if [[ -d "$snap_dir/traces" ]]; then
        cp -r "$snap_dir/traces"/* "$TRACES_DIR/" 2>/dev/null || true
    fi
    if [[ -d "$snap_dir/feedback" ]]; then
        cp -r "$snap_dir/feedback"/* "$FEEDBACK_DIR/" 2>/dev/null || true
    fi
    if [[ -d "$snap_dir/patterns" ]]; then
        cp -r "$snap_dir/patterns"/* "$PATTERNS_DIR/" 2>/dev/null || true
    fi

    echo "Rolled back to snapshot: $snap_name"
}

# ── List snapshots ───────────────────────────────────────────────────
cab_list_snapshots() {
    if [[ -d "$SNAPSHOTS_DIR" ]]; then
        ls -1dt "$SNAPSHOTS_DIR"/*/ 2>/dev/null | while read -r d; do
            echo "  $(basename "$d")"
        done
    else
        echo "  (no snapshots yet)"
    fi
}

# ── Update index (append to array) ───────────────────────────────────
cab_index_append() {
    local section="$1"  # "traces" | "feedback" | "patterns"
    local entry="$2"    # JSON string with the new entry

    local tmp
    tmp=$(mktemp)
    jq --argjson entry "$entry" ".${section} += [\$entry] | .updated = \"$(cab_timestamp)\"" "$INDEX_FILE" > "$tmp"
    mv "$tmp" "$INDEX_FILE"
}

# ── Get agent ID from env or default ─────────────────────────────────
cab_agent_id() {
    echo "${CIL_AGENT_ID:-unknown}"
}

# ── Validate JSON ────────────────────────────────────────────────────
cab_validate_json() {
    local data="$1"
    if ! echo "$data" | jq empty 2>/dev/null; then
        echo "ERROR: Invalid JSON input" >&2
        return 1
    fi
    return 0
}

# ── Safe file count (handles empty directories) ──────────────────────
# Usage: cab_count_files "/path/*.json"
# Returns: count (0 if no matches)
cab_count_files() {
    local pattern="$1"
    local count
    # Use compgen for bash globbing that doesn't fail on no matches
    if compgen -G "$pattern" > /dev/null 2>&1; then
        count=$(ls -1 $pattern 2>/dev/null | wc -l)
    else
        count=0
    fi
    echo "$count"
}

# Safe directory count (handles empty)
cab_count_dirs() {
    local pattern="$1"
    local count
    if compgen -G "$pattern" > /dev/null 2>&1; then
        count=$(ls -1d $pattern 2>/dev/null | wc -l)
    else
        count=0
    fi
    echo "$count"
}

# ── Initialize ───────────────────────────────────────────────────────
__cab_ensure_dirs
