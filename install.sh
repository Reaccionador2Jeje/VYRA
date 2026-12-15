#!/usr/bin/env sh
# VYSH Alpha installer — downloads source from GitHub and builds locally.
set -eu

BRANCH="main"
if [ -n "${PREFIX:-}" ]; then
  DEFAULT_PREFIX=$PREFIX
elif [ -n "${TERMUX_VERSION:-}" ]; then
  DEFAULT_PREFIX=$PREFIX
else
  DEFAULT_PREFIX="$HOME/.local"
fi
PREFIX="$DEFAULT_PREFIX"
TMP_DIR=""

usage() {
  cat <<'EOF'
VYSH Alpha installer

Usage:
  install.sh [--prefix PATH] [--branch BRANCH] [--help]

Environment:
  PREFIX   Installation prefix (default: $PREFIX on Termux, ~/.local on Linux)

Examples:
  sh install.sh
  sh install.sh --prefix "$HOME/.local"
  PREFIX="$HOME/.local" sh install.sh
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --prefix)
      [ "$#" -ge 2 ] || { echo "Missing value for --prefix" >&2; exit 2; }
      PREFIX=$2; shift 2 ;;
    --branch)
      [ "$#" -ge 2 ] || { echo "Missing value for --branch" >&2; exit 2; }
      BRANCH=$2; shift 2 ;;
    --help|-h) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
done

case "$(uname -s 2>/dev/null || echo unknown)" in
  Linux) ;;
  *)
    echo "VYSH Alpha currently supports Linux and Termux (Android)." >&2
    exit 1 ;;
esac

if [ -n "${TERMUX_VERSION:-}" ]; then
  echo "Platform: Termux"
elif [ "$(uname -s)" = "Linux" ]; then
  echo "Platform: Linux"
fi

for tool in tar; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "Missing required tool: $tool" >&2
    exit 1
  }
done

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  cat >&2 <<'EOF'
Rust/Cargo was not found.
Install Rust first, then rerun this installer.

Debian/Ubuntu: install rustc, cargo, and build-essential using your package manager.
Arch Linux: install rust and base-devel.
Termux: pkg install rust git clang
EOF
  exit 1
fi

if command -v curl >/dev/null 2>&1; then
  DOWNLOAD="curl"
elif command -v wget >/dev/null 2>&1; then
  DOWNLOAD="wget"
else
  echo "Install curl or wget, then retry." >&2
  exit 1
fi

TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vysh-install.XXXXXX")
cleanup() {
  if [ -n "$TMP_DIR" ] && [ -d "$TMP_DIR" ]; then
    rm -rf "$TMP_DIR"
  fi
}
trap cleanup EXIT HUP INT TERM

ARCHIVE_URL="https://codeload.github.com/Reaccionador2Jeje/VYRA/tar.gz/refs/heads/$BRANCH"
ARCHIVE="$TMP_DIR/vyra.tar.gz"

echo "Downloading VYSH source ($BRANCH)..."
if [ "$DOWNLOAD" = "curl" ]; then
  curl -fL --retry 2 --connect-timeout 15 "$ARCHIVE_URL" -o "$ARCHIVE"
else
  wget -O "$ARCHIVE" "$ARCHIVE_URL"
fi

mkdir "$TMP_DIR/source"
tar -xzf "$ARCHIVE" -C "$TMP_DIR/source" --strip-components=1

[ -f "$TMP_DIR/source/Cargo.toml" ] || {
  echo "Downloaded archive does not contain Cargo.toml." >&2
  exit 1
}

echo "Building VYSH in release mode..."
(
  cd "$TMP_DIR/source"
  cargo build --release
)

BINARY="$TMP_DIR/source/target/release/vysh"
[ -x "$BINARY" ] || {
  echo "Build finished but the vysh executable was not found." >&2
  exit 1
}

BIN_DIR="$PREFIX/bin"
mkdir -p "$BIN_DIR"
install -m 755 "$BINARY" "$BIN_DIR/vysh"

echo
echo "VYSH Alpha installed at: $BIN_DIR/vysh"
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo "Add this directory to your PATH:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac
echo "Run: vysh"
echo "To register as a Linux login shell (optional):"
echo "  curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/register-shell.sh -o register-vysh.sh"
echo "  sudo sh register-vysh.sh \"$BIN_DIR/vysh\""
echo "  chsh -s \"$BIN_DIR/vysh\""
echo "Uninstall: curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh | sh"
