#!/usr/bin/env bash
# rollback.sh — Rollback the CAB bus to a previous snapshot.
#
# Every CAB mutation (DECLARE, FEEDBACK) creates a snapshot first.
# This script restores the entire bus to any previous snapshot.
#
# Usage:
#   rollback.sh --list                   List all snapshots
#   rollback.sh --to <snapshot_name>     Rollback to specific snapshot
#   rollback.sh --to latest              Rollback to most recent snapshot
#   rollback.sh --summary <snapshot>     Show what changed in a snapshot
#   rollback.sh --help
#
# Safety:
#   - Creates a new snapshot BEFORE rolling back (you can undo the rollback)
#   - Never deletes snapshots (only prunes to keep last 20)
#   - Requires explicit confirmation (--confirm)
#
# Examples:
#   rollback.sh --list
#   rollback.sh --to 20260526T120000Z_declare_iac_audit_sql --confirm
#   rollback.sh --to latest --confirm

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# ── Help ─────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    echo "CAB Rollback — Restore the CAB bus to a previous snapshot."
    echo ""
    echo "Usage:"
    echo "  rollback.sh --list                     List all snapshots"
    echo "  rollback.sh --to <name> --confirm      Rollback to snapshot"
    echo "  rollback.sh --to latest --confirm      Rollback to most recent"
    echo "  rollback.sh --summary <name>           Show snapshot contents"
    echo ""
    echo "Safety:"
    echo "  - Creates a safety snapshot before rolling back"
    echo "  - Requires --confirm for actual rollback"
    echo "  - You can undo the rollback by rolling back to the safety snapshot"
    exit 0
fi

# ── Parse arguments ──────────────────────────────────────────────────
ACTION=""
SNAP_NAME=""
CONFIRM="false"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --list)    ACTION="list"; shift ;;
        --to)      ACTION="rollback"; SNAP_NAME="$2"; shift 2 ;;
        --summary) ACTION="summary"; SNAP_NAME="$2"; shift 2 ;;
        --confirm) CONFIRM="true"; shift ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

# ── List snapshots ───────────────────────────────────────────────────
if [[ "$ACTION" == "list" ]]; then
    echo "CAB Snapshots (newest first):"

    if [[ ! -d "$SNAPSHOTS_DIR" ]] || ! ls -1d "$SNAPSHOTS_DIR"/*/ &>/dev/null; then
        echo "  (no snapshots)"
        exit 0
    fi

    ls -1dt "$SNAPSHOTS_DIR"/*/ 2>/dev/null | while read -r snap_dir; do
        name=$(basename "$snap_dir")
        size=$(du -sh "$snap_dir" 2>/dev/null | cut -f1)
        traces=$(ls -1 "$snap_dir/traces/" 2>/dev/null | wc -l || echo 0)
        feedback=$(ls -1 "$snap_dir/feedback/" 2>/dev/null | wc -l || echo 0)
        echo "  $name  ($size, $traces traces, $feedback feedback)"
    done
    exit 0
fi

# ── Summary ──────────────────────────────────────────────────────────
if [[ "$ACTION" == "summary" ]]; then
    SNAP_DIR="$SNAPSHOTS_DIR/$SNAP_NAME"
    if [[ ! -d "$SNAP_DIR" ]]; then
        echo "ERROR: Snapshot '$SNAP_NAME' not found. Use --list to see available snapshots." >&2
        exit 1
    fi

    echo "Snapshot: $SNAP_NAME"
    echo "Size: $(du -sh "$SNAP_DIR" | cut -f1)"
    echo ""

    if [[ -d "$SNAP_DIR/traces" ]] && ls "$SNAP_DIR/traces/"*.json &>/dev/null; then
        echo "Traces:"
        jq -r '[.trace_id, .agent, .action, .target, .timestamp] | @tsv' "$SNAP_DIR/traces/"*.json 2>/dev/null | \
            column -t -s $'\t' | sed 's/^/  /'
    else
        echo "  (no traces)"
    fi

    echo ""
    if [[ -d "$SNAP_DIR/feedback" ]] && ls "$SNAP_DIR/feedback/"*.json &>/dev/null; then
        echo "Feedback:"
        jq -r '[.feedback_id, .agent, .rating, .timestamp] | @tsv' "$SNAP_DIR/feedback/"*.json 2>/dev/null | \
            column -t -s $'\t' | sed 's/^/  /'
    else
        echo "  (no feedback)"
    fi
    exit 0
fi

# ── Rollback ─────────────────────────────────────────────────────────
if [[ "$ACTION" == "rollback" ]]; then
    # Resolve "latest"
    if [[ "$SNAP_NAME" == "latest" ]]; then
        SNAP_NAME=$(ls -1dt "$SNAPSHOTS_DIR"/*/ 2>/dev/null | head -1 | xargs basename)
        if [[ -z "$SNAP_NAME" ]]; then
            echo "ERROR: No snapshots available." >&2
            exit 1
        fi
        echo "Latest snapshot: $SNAP_NAME"
    fi

    SNAP_DIR="$SNAPSHOTS_DIR/$SNAP_NAME"
    if [[ ! -d "$SNAP_DIR" ]]; then
        echo "ERROR: Snapshot '$SNAP_NAME' not found." >&2
        echo "Use --list to see available snapshots." >&2
        exit 1
    fi

    # Show what will be rolled back
    echo "About to rollback CAB bus to: $SNAP_NAME"
    echo ""
    echo "Current state:"
    echo "  Traces:  $(ls -1 "$TRACES_DIR"/*.json 2>/dev/null | wc -l)"
    echo "  Feedback: $(ls -1 "$FEEDBACK_DIR"/*.json 2>/dev/null | wc -l)"
    echo ""
    echo "Target state:"
    echo "  Traces:  $(ls -1 "$SNAP_DIR/traces/"*.json 2>/dev/null | wc -l)"
    echo "  Feedback: $(ls -1 "$SNAP_DIR/feedback/"*.json 2>/dev/null | wc -l)"
    echo ""

    if [[ "$CONFIRM" != "true" ]]; then
        echo "Add --confirm to execute the rollback."
        echo "A safety snapshot will be created before rollback so you can undo."
        exit 1
    fi

    # Create safety snapshot before rollback
    SAFETY_SNAP=$(cab_snapshot "PRE_ROLLBACK_safety")
    echo "Safety snapshot created: $SAFETY_SNAP"
    echo "To undo this rollback, run: rollback.sh --to $SAFETY_SNAP --confirm"
    echo ""

    # Execute rollback
    cab_rollback "$SNAP_NAME"
    echo "Rollback complete."
    exit 0
fi

# ── No action specified ──────────────────────────────────────────────
echo "No action specified. Use --help for usage." >&2
exit 1
