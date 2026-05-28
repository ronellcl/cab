#!/usr/bin/env bash
<<<<<<< HEAD
# install.sh — Cabal install script for CAB (Collective AI Bridge)
#
# One-shot setup:
#   curl -fsSL https://raw.githubusercontent.com/ronellcl/cab/main/install.sh | bash
#
# Or locally:
#   bash install.sh
=======
# CAB install script
# Usage: curl -sL https://raw.githubusercontent.com/ronellcl/cab/main/install.sh | bash
>>>>>>> 68b2c8f3eddbeff3d68f0446f482b8866aab22c3

set -euo pipefail

REPO="ronellcl/cab"
<<<<<<< HEAD
BRANCH="main"
CAB_DIR="$HOME/.openclaw/workspace/skills/cab"
BIN_DIR="$HOME/.local/bin"
BUS_DIR="$HOME/cab/bus"
HOOKS_FILE="$HOME/.openclaw/workspace/.cab-hooks.sh"
SERVICE_FILE="$HOME/.config/systemd/user/cab-daemon.service"

echo ""
echo "🧠 CAB — Collective AI Bridge Installer"
echo "═══════════════════════════════════════"
echo ""

# ── 1. Check prerequisites ──────────────────────────────────────────

echo "📋 Checking prerequisites..."

if ! command -v rustc &>/dev/null; then
    echo "  ⚠️  Rust no está instalado. Intentando rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

if ! command -v jq &>/dev/null; then
    echo "  ⚠️  jq no está instalado. Instalando..."
    if command -v apt &>/dev/null; then
        sudo apt install -y jq
    elif command -v brew &>/dev/null; then
        brew install jq
    else
        echo "  ❌ No se pudo instalar jq. Instálalo manualmente."
        exit 1
    fi
fi

echo "  ✅ Rust: $(rustc --version)"
echo "  ✅ jq:   $(jq --version 2>/dev/null || echo 'N/A')"
echo ""

# ── 2. Clone / Copy source ──────────────────────────────────────────

echo "📦 Instalando CAB..."

if [ ! -d "$CAB_DIR" ]; then
    mkdir -p "$CAB_DIR"
    if command -v git &>/dev/null; then
        echo "  Clonando desde GitHub..."
        git clone --depth 1 "https://github.com/$REPO.git" "$CAB_DIR"
    else
        echo "  ❌ git no está instalado. Usa: apt install git"
        exit 1
    fi
else
    echo "  ℹ️  CAB ya existe en $CAB_DIR. Actualizando..."
    if [ -d "$CAB_DIR/.git" ]; then
        git -C "$CAB_DIR" pull origin "$BRANCH" 2>/dev/null || true
    fi
fi

# ── 3. Build ─────────────────────────────────────────────────────────

echo "🔨 Compilando CAB..."
cd "$CAB_DIR"
cargo build --release 2>&1 | tail -1
echo "  ✅ Compilado"

# ── 4. Install binary ────────────────────────────────────────────────

echo "🔗 Instalando binario..."
mkdir -p "$BIN_DIR"
cp "target/release/cab" "$BIN_DIR/cab"
echo "  ✅ $BIN_DIR/cab"

# ── 5. Create bus directory ──────────────────────────────────────────

echo "📂 Creando bus..."
mkdir -p "$BUS_DIR"/{traces,feedback,patterns,snapshots,journal}
echo "  ✅ $BUS_DIR"

# ── 6. Install systemd service ───────────────────────────────────────

echo "⚙️  Instalando servicio systemd..."
mkdir -p "$HOME/.config/systemd/user"

cp "$CAB_DIR/cab-daemon.service" "$SERVICE_FILE"

systemctl --user daemon-reload 2>/dev/null || true
systemctl --user enable cab-daemon.service 2>/dev/null || true
systemctl --user start cab-daemon.service 2>/dev/null || true

sleep 1
if systemctl --user is-active --quiet cab-daemon.service 2>/dev/null; then
    echo "  ✅ Servicio activo"
else
    echo "  ⚠️  Servicio no arrancó. Revisa: systemctl --user status cab-daemon.service"
    echo "     (Puede necesitar: loginctl enable-linger $USER)"
fi

# ── 7. Install hooks ────────────────────────────────────────────────

echo "🔌 Instalando hooks CAB..."
if [ ! -f "$HOOKS_FILE" ]; then
    echo "  ℹ️  .cab-hooks.sh no encontrado. Puedes descargarlo del repositorio."
    echo "     curl -fsSL https://raw.githubusercontent.com/$REPO/$BRANCH/.cab-hooks.sh -o $HOOKS_FILE"
fi

# ── 8. Verify ────────────────────────────────────────────────────────

echo ""
echo "═══════════════════════════════════════"
echo "✅ CAB instalado correctamente"
echo "═══════════════════════════════════════"
echo ""
echo "  Resumen:"
echo "  • Binario:    $BIN_DIR/cab"
echo "  • Bus:        $BUS_DIR"
echo "  • Servicio:   $SERVICE_FILE (systemd --user)"
echo "  • Socket:     /tmp/cab.sock"
echo "  • Source:     $CAB_DIR"
echo ""
echo "  Comandos útiles:"
echo "  • cab daemon --socket /tmp/cab.sock     # Arrancar manualmente"
echo "  • cab daemon --tcp 127.0.0.1:9090       # Con TCP (cross-container)"
echo "  • cab daemon --foreground                # Debug mode"
echo "  • systemctl --user status cab-daemon     # Estado del servicio"
echo "  • source .cab-hooks.sh && cab_auto ...   # Auto-hooks"
echo ""
echo "  Para que los hooks se carguen automáticamente, agrega esto a tu AGENTS.md:"
echo "    source .cab-hooks.sh"
echo ""
=======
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
>>>>>>> 68b2c8f3eddbeff3d68f0446f482b8866aab22c3
