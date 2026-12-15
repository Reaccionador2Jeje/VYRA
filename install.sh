#!/usr/bin/env sh
# VYSH Alpha installer — downloads source from GitHub and builds locally.
set -eu

BRANCH="main"
if [ -n "${PREFIX:-}" ]; then
  DEFAULT_PREFIX=$PREFIX
elif [ -n "${TERMUX_VERSION:-}" ]; then
  DEFAULT_PREFIX="${PREFIX:-$HOME/.local}"
else
  DEFAULT_PREFIX="$HOME/.local"
fi
PREFIX=$DEFAULT_PREFIX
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
  PLATFORM="Termux"
else
  PLATFORM="Linux"
fi
ARCH=$(uname -m 2>/dev/null || echo unknown)
DISTRO="Linux"
if [ -r /etc/os-release ]; then
  . /etc/os-release
  DISTRO="${PRETTY_NAME:-${NAME:-Linux}}"
fi

case "$PREFIX" in
  /*) ;;
  *)
    echo "Installation prefix must be an absolute path: $PREFIX" >&2
    echo "Example: --prefix \"$HOME/.local\"" >&2
    exit 2 ;;
esac

echo "Platform: $PLATFORM"
[ "$PLATFORM" = "Termux" ] || echo "Distribution: $DISTRO"
echo "Architecture: $ARCH"
echo "Install prefix: $PREFIX"

for tool in tar mktemp mkdir rm install uname; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "Missing required system tool: $tool" >&2
    exit 1
  }
done

if command -v curl >/dev/null 2>&1; then
  DOWNLOAD="curl"
elif command -v wget >/dev/null 2>&1; then
  DOWNLOAD="wget"
else
  echo "Install curl or wget, then retry." >&2
  exit 1
fi

show_toolchain_help() {
  echo "Rust/Cargo is required to build VYSH. Install Rust and a C toolchain using your distribution's package manager:" >&2
  if [ -n "${TERMUX_VERSION:-}" ]; then
    echo "  pkg install rust clang curl tar" >&2
    echo "  (Termux package repositories provide the build tools.)" >&2
    return
  fi
  case "$ID" in
    zorin|ubuntu|debian|linuxmint|pop|elementary)
      echo "  sudo apt update && sudo apt install build-essential curl ca-certificates tar rustc cargo" >&2 ;;
    fedora)
      echo "  sudo dnf install gcc gcc-c++ make curl ca-certificates tar rust cargo" >&2 ;;
    rhel|centos|rocky|almalinux|ol)
      echo "  sudo dnf groupinstall \"Development Tools\" && sudo dnf install curl ca-certificates tar rust cargo" >&2 ;;
    arch|manjaro|endeavouros|garuda)
      echo "  sudo pacman -S --needed base-devel curl ca-certificates tar rust" >&2 ;;
    opensuse*|sles)
      echo "  sudo zypper install -t pattern devel_basis && sudo zypper install curl ca-certificates tar rust cargo" >&2 ;;
    alpine)
      echo "  sudo apk add build-base curl ca-certificates tar rust cargo" >&2 ;;
    void)
      echo "  sudo xbps-install -S base-devel curl ca-certificates tar rust cargo" >&2 ;;
    gentoo)
      echo "  sudo emerge --ask sys-devel/gcc net-misc/curl app-arch/tar dev-lang/rust" >&2 ;;
    mageia)
      echo "  sudo urpmi gcc make curl ca-certificates tar rust cargo" >&2 ;;
    *)
      if command -v nix-shell >/dev/null 2>&1; then
        echo "  nix-shell -p rustc cargo gcc curl gnutar" >&2
      elif command -v guix >/dev/null 2>&1; then
        echo "  guix shell rust cargo gcc-toolchain curl tar" >&2
      elif command -v zypper >/dev/null 2>&1; then
        echo "  sudo zypper install gcc make curl ca-certificates tar rust cargo" >&2
      elif command -v dnf >/dev/null 2>&1; then
        echo "  sudo dnf install gcc make curl ca-certificates tar rust cargo" >&2
      elif command -v pacman >/dev/null 2>&1; then
        echo "  sudo pacman -S --needed base-devel curl ca-certificates tar rust" >&2
      elif command -v apk >/dev/null 2>&1; then
        echo "  sudo apk add build-base curl ca-certificates tar rust cargo" >&2
      elif command -v xbps-install >/dev/null 2>&1; then
        echo "  sudo xbps-install -S base-devel curl ca-certificates tar rust cargo" >&2
      else
        echo "  Install a C compiler/linker, curl or wget, tar, rustc and cargo." >&2
      fi ;;
  esac
  echo "If your distro's Rust package is outdated, use the official rustup toolchain: https://rustup.rs" >&2
}

ID=""
ID_LIKE=""
if [ -r /etc/os-release ]; then
  ID=""
  ID_LIKE=""
  . /etc/os-release
fi

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  show_toolchain_help
  exit 1
fi
  cat >&2 <<'EOF'
Rust/Cargo was not found.
Install a Rust toolchain, then rerun this installer.

Zorin OS / Ubuntu / Debian:
  sudo apt update
  sudo apt install build-essential curl ca-certificates rustc cargo

For a newer Rust toolchain, install rustup from https://rustup.rs.
Termux:
  pkg install rust git clang
EOF
  exit 1
fi

RUST_VERSION=$(rustc --version 2>/dev/null || true)
CARGO_VERSION=$(cargo --version 2>/dev/null || true)
[ -n "$RUST_VERSION" ] || { echo "rustc is not working correctly." >&2; exit 1; }
[ -n "$CARGO_VERSION" ] || { echo "cargo is not working correctly." >&2; exit 1; }
echo "Toolchain: $RUST_VERSION / $CARGO_VERSION"

mkdir -p "$PREFIX/bin"
if [ ! -w "$PREFIX/bin" ]; then
  echo "Installation directory is not writable: $PREFIX/bin" >&2
  echo "Choose a user-owned prefix; VYSH does not need sudo to install." >&2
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

install -m 755 "$BINARY" "$PREFIX/bin/vysh"

echo
echo "VYSH Alpha installed at: $PREFIX/bin/vysh"
case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *)
    echo "The install directory is not currently in PATH."
    case "${SHELL##*/}" in
      zsh) echo "Add to ~/.zshrc:  export PATH=\"$PREFIX/bin:\$PATH\"" ;;
      fish) echo "Add to ~/.config/fish/config.fish:  fish_add_path $PREFIX/bin" ;;
      *) echo "Add to ~/.profile:  export PATH=\"$PREFIX/bin:\$PATH\"" ;;
    esac
    ;;
esac
echo "Run: vysh"
echo "Optional login-shell registration (Linux only):"
echo "  sudo sh register-shell.sh \"$PREFIX/bin/vysh\""
echo "Uninstall: sh uninstall.sh --prefix \"$PREFIX\""
