#!/usr/bin/env bash
# CAB install script
# Usage: curl -sL https://raw.githubusercontent.com/ronellcl/cab/main/install.sh | bash

set -euo pipefail

REPO="ronellcl/cab"
BINARY="cab"
VERSION="${1:-latest}"

if [ "$VERSION" = "latest" ]; then
    VERSION=$(curl -sL "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name"' | cut -d'"' -f4)
fi

ARCH=$(uname -m)
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
DOWNLOAD_URL="https://github.com/$REPO/releases/download/$VERSION/cab-${ARCH}-${OS}.tar.gz"

echo "🚕 Installing CAB v$VERSION..."
echo "   Downloading from: $DOWNLOAD_URL"

TMP_DIR=$(mktemp -d)
cd "$TMP_DIR"

if command -v curl &>/dev/null; then
    curl -sL "$DOWNLOAD_URL" -o cab.tar.gz
elif command -v wget &>/dev/null; then
    wget -q "$DOWNLOAD_URL" -O cab.tar.gz
else
    echo "❌ curl or wget required"
    exit 1
fi

tar xzf cab.tar.gz

install -m 755 cab /usr/local/bin/cab
install -m 644 cab-daemon.service /etc/systemd/system/cab-daemon.service

echo "✅ CAB installed to /usr/local/bin/cab"
echo "   Run 'cab daemon &' to start, or:"
echo "   systemctl enable --now cab-daemon  (requires sudo)"
echo ""
echo "   Quick start:"
echo "     cab declare --agent demo --action hello --target world --payload-schema '{}' --reasoning 'first trace!'"
echo "     cab inquire --agent demo --all --with-feedback"
echo "     cab bus-stats"