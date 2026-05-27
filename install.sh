#!/usr/bin/env bash
# CIL install script
# Usage: curl -sL https://raw.githubusercontent.com/ronellcl/cil/main/install.sh | bash

set -euo pipefail

REPO="ronellcl/cil"
BINARY="cil"
VERSION="${1:-latest}"

if [ "$VERSION" = "latest" ]; then
    VERSION=$(curl -sL "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name"' | cut -d'"' -f4)
fi

ARCH=$(uname -m)
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
DOWNLOAD_URL="https://github.com/$REPO/releases/download/$VERSION/cil-${ARCH}-${OS}.tar.gz"

echo "🦀 Installing CIL v$VERSION..."
echo "   Downloading from: $DOWNLOAD_URL"

TMP_DIR=$(mktemp -d)
cd "$TMP_DIR"

if command -v curl &>/dev/null; then
    curl -sL "$DOWNLOAD_URL" -o cil.tar.gz
elif command -v wget &>/dev/null; then
    wget -q "$DOWNLOAD_URL" -O cil.tar.gz
else
    echo "❌ curl or wget required"
    exit 1
fi

tar xzf cil.tar.gz

install -m 755 cil /usr/local/bin/cil
install -m 644 cil-daemon.service /etc/systemd/system/cil-daemon.service

echo "✅ CIL installed to /usr/local/bin/cil"
echo "   Run 'cil daemon &' to start, or:"
echo "   systemctl enable --now cil-daemon  (requires sudo)"
echo ""
echo "   Quick start:"
echo "     cil declare --agent demo --action hello --target world --payload-schema '{}' --reasoning 'first trace!'"
echo "     cil inquire --agent demo --all --with-feedback"
echo "     cil bus-health --stats"