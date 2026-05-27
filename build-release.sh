#!/usr/bin/env bash
# Build CAB release tarball
set -euo pipefail

VERSION="${1:-$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)}"
ARCH=$(uname -m)
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
RELEASE_DIR="cab-${VERSION}"

echo "🚕 Building CAB v${VERSION} for ${ARCH}-${OS}..."

# Build
cargo build --release

# Create release directory
mkdir -p "${RELEASE_DIR}"

# Copy files
cp target/release/cab "${RELEASE_DIR}/"
cp cab-daemon.service "${RELEASE_DIR}/"
cp install.sh "${RELEASE_DIR}/"
cp README.md "${RELEASE_DIR}/"
cp LICENSE "${RELEASE_DIR}/"

# Create tarball
tar czf "cab-${ARCH}-${OS}.tar.gz" "${RELEASE_DIR}/"

# Cleanup
rm -rf "${RELEASE_DIR}"

echo "✅ Release: cab-${ARCH}-${OS}.tar.gz"
echo "   Binary size: $(du -sh target/release/cab | cut -f1)"
echo "   Archive size: $(du -sh cab-${ARCH}-${OS}.tar.gz | cut -f1)"