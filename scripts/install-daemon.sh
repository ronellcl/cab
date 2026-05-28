#!/usr/bin/env bash
# install-daemon.sh — Install CAB daemon as a systemd service
set -euo pipefail

SERVICE_NAME="cab-daemon"
SERVICE_FILE="$HOME/.openclaw/workspace/skills/cab/cab-daemon.service"
SYSTEMD_DIR="$HOME/.config/systemd/user"

echo "═══ CAB Daemon — Systemd Installation ═══"
echo ""

# 1. Ensure user systemd directory exists
mkdir -p "$SYSTEMD_DIR"

# 2. Copy service file
cp "$SERVICE_FILE" "$SYSTEMD_DIR/$SERVICE_NAME.service"
echo "✅ Service file installed: $SYSTEMD_DIR/$SERVICE_NAME.service"

# 3. Ensure binary exists
if ! command -v cab &>/dev/null; then
    echo "❌ 'cab' binary not found in PATH. Run: ln -sf target/release/cab ~/.local/bin/cab"
    exit 1
fi
echo "✅ Binary found: $(which cab)"

# 4. Ensure bus directory exists
mkdir -p "$HOME/cab/bus"/{traces,feedback,patterns,snapshots}
if [[ ! -f "$HOME/cab/bus/index.json" ]]; then
    echo '{"traces":[],"feedback":[],"patterns":[],"version":"1.0.0","created":"'"$(date -u +%Y-%m-%dT%H:%M:%SZ)"'","updated":null}' > "$HOME/cab/bus/index.json"
fi
echo "✅ Bus directory: $HOME/cab/bus/"

# 5. Reload systemd user daemon
systemctl --user daemon-reload
echo "✅ systemd user daemon reloaded"

# 6. Enable and start the service
systemctl --user enable "$SERVICE_NAME"
systemctl --user start "$SERVICE_NAME"
sleep 1

# 7. Verify
if systemctl --user is-active --quiet "$SERVICE_NAME"; then
    echo ""
    echo "╔══════════════════════════════════════════╗"
    echo "║  ✅ CAB Daemon running!                 ║"
    echo "╚══════════════════════════════════════════╝"
    echo ""
    echo "Status:  systemctl --user status $SERVICE_NAME"
    echo "Logs:    journalctl --user -u $SERVICE_NAME -f"
    echo "Socket:  /run/cab.sock"
    echo ""
    echo "Auto-starts on boot. Crash recovery: max 3 restarts in 30s."
else
    echo "❌ Service failed to start. Check: systemctl --user status $SERVICE_NAME"
    journalctl --user -u "$SERVICE_NAME" --no-pager -n 20
    exit 1
fi
