#!/usr/bin/env sh
# VYSH universal installer: prebuilt Linux binaries, with source-build fallback.
set -eu

REPO="Reaccionador2Jeje/VYRA"
BRANCH="main"
PREFIX="${PREFIX:-$HOME/.local}"
SOURCE_MODE=0
ALLOW_RUST_INSTALL=1
TMP_DIR=""

usage() {
  cat <<'EOF'
VYSH installer

Usage:
  curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh
  install.sh [--prefix PATH] [--source] [--branch BRANCH] [--no-rust] [--help]

Options:
  --prefix PATH   Install into PATH (default: ~/.local; Termux: $PREFIX)
  --source        Build from source instead of downloading a prebuilt binary
  --no-rust       Do not install Rust automatically when Cargo is missing
  --branch NAME   Source branch to build (default: main)
  --help          Show this help

The prebuilt binary path requires no Rust or Cargo.
When a source build is needed, the installer can bootstrap Rust automatically.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --prefix) [ "$#" -ge 2 ] || { echo "Missing --prefix value" >&2; exit 2; }; PREFIX=$2; shift 2 ;;
    --branch) [ "$#" -ge 2 ] || { echo "Missing --branch value" >&2; exit 2; }; BRANCH=$2; shift 2 ;;
    --source) SOURCE_MODE=1; shift ;;
    --no-rust) ALLOW_RUST_INSTALL=0; shift ;;
    --help|-h) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
done

case "$PREFIX" in /*) ;; *) echo "Prefix must be an absolute path: $PREFIX" >&2; exit 2 ;; esac

for tool in uname tar mktemp mkdir rm install; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing required tool: $tool" >&2; exit 1; }
done
command -v curl >/dev/null 2>&1 || { echo "curl is required. Install curl and retry." >&2; exit 1; }

OS=$(uname -s)
[ "$OS" = "Linux" ] || { echo "VYSH prebuilt installer currently supports Linux. Termux/Android can use --source." >&2; exit 1; }
ARCH=$(uname -m)
case "$ARCH" in
  x86_64|amd64) ASSET_ARCH=x86_64 ;;
  aarch64|arm64) ASSET_ARCH=aarch64 ;;
  *) ASSET_ARCH=source-only; SOURCE_MODE=1 ;;
esac

if [ -n "${TERMUX_VERSION:-}" ]; then SOURCE_MODE=1; fi

DISTRO_ID=""
if [ -r /etc/os-release ]; then
  . /etc/os-release
  DISTRO_ID=${ID:-}
fi

# GNU-linked release binaries are not compatible with Alpine's musl libc.
case "$DISTRO_ID" in
  alpine|nixos|guix) SOURCE_MODE=1 ;;
esac
for musl_loader in /lib/ld-musl-*.so.1 /usr/lib/ld-musl-*.so.1; do
  if [ -e "$musl_loader" ]; then SOURCE_MODE=1; break; fi
done

TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vysh-install.XXXXXX")
cleanup() { [ -z "$TMP_DIR" ] || [ ! -d "$TMP_DIR" ] || rm -rf "$TMP_DIR"; }
trap cleanup EXIT HUP INT TERM

mkdir -p "$PREFIX/bin"
[ -w "$PREFIX/bin" ] || { echo "Install directory is not writable: $PREFIX/bin" >&2; exit 1; }

install_rust() {
  if [ "$ALLOW_RUST_INSTALL" -ne 1 ]; then
    echo "Rust/Cargo is required for this platform, but automatic installation was disabled (--no-rust)." >&2
    echo "Install Rust using your distribution, then rerun this installer." >&2
    exit 1
  fi

  echo "Cargo is missing; preparing the Rust stable toolchain..."
  if [ -n "${TERMUX_VERSION:-}" ]; then
    command -v pkg >/dev/null 2>&1 || { echo "Termux pkg command was not found." >&2; exit 1; }
    pkg install -y rust clang
    export PATH="$PREFIX/bin:$PATH"
  else
    if command -v rustup >/dev/null 2>&1; then
      rustup toolchain install stable --profile minimal
      rustup default stable
    else
      echo "Installing the official Rust toolchain with rustup (user-local; no sudo)..."
      curl -fL --retry 2 --connect-timeout 15 https://sh.rustup.rs -o "$TMP_DIR/rustup-init.sh"
      sh "$TMP_DIR/rustup-init.sh" -y --profile minimal --default-toolchain stable --no-modify-path
    fi
    export PATH="$HOME/.cargo/bin:$PATH"
  fi

  if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust installation finished, but Cargo is still unavailable in PATH." >&2
    echo "Open a new terminal or add the Rust toolchain directory to PATH, then retry." >&2
    exit 1
  fi
  echo "Rust toolchain ready: $(rustc --version)"
}

if [ "$SOURCE_MODE" -eq 1 ]; then
  echo "Installing VYSH from source..."
  if ! command -v cargo >/dev/null 2>&1; then
    install_rust
  fi
  command -v rustc >/dev/null 2>&1 || { echo "rustc is missing although Cargo is present." >&2; exit 1; }
  ARCHIVE="$TMP_DIR/source.tar.gz"
  curl -fL --retry 2 --connect-timeout 15 "https://codeload.github.com/$REPO/tar.gz/refs/heads/$BRANCH" -o "$ARCHIVE"
  mkdir "$TMP_DIR/source"
  tar -xzf "$ARCHIVE" -C "$TMP_DIR/source" --strip-components=1
  (cd "$TMP_DIR/source" && cargo build --release)
  BINARY="$TMP_DIR/source/target/release/vysh"
else
  ASSET="vysh-linux-$ASSET_ARCH.tar.gz"
  BASE_URL="https://github.com/$REPO/releases/latest/download"
  echo "Downloading prebuilt VYSH for Linux/$ASSET_ARCH..."
  if ! curl -fL --retry 2 --connect-timeout 15 "$BASE_URL/$ASSET" -o "$TMP_DIR/$ASSET"; then
    echo "No published VYSH binary release for Linux/$ASSET_ARCH was found."
    echo "Falling back to a source build; Rust will be installed automatically if needed."
    if ! command -v cargo >/dev/null 2>&1; then
      install_rust
    fi
    command -v rustc >/dev/null 2>&1 || { echo "rustc is missing although Cargo is present." >&2; exit 1; }
    ARCHIVE="$TMP_DIR/source.tar.gz"
    curl -fL --retry 2 --connect-timeout 15 "https://codeload.github.com/$REPO/tar.gz/refs/heads/$BRANCH" -o "$ARCHIVE"
    mkdir "$TMP_DIR/source"
    tar -xzf "$ARCHIVE" -C "$TMP_DIR/source" --strip-components=1
    (cd "$TMP_DIR/source" && cargo build --release)
    BINARY="$TMP_DIR/source/target/release/vysh"
    SOURCE_MODE=1
  fi
  if ! curl -fL --retry 2 --connect-timeout 15 "$BASE_URL/$ASSET.sha256" -o "$TMP_DIR/$ASSET.sha256"; then
    echo "The release checksum is missing; refusing to install an unverified binary." >&2
    exit 1
  fi

  if command -v sha256sum >/dev/null 2>&1; then
    (cd "$TMP_DIR" && sha256sum -c "$ASSET.sha256")
  elif command -v shasum >/dev/null 2>&1; then
    (cd "$TMP_DIR" && shasum -a 256 -c "$ASSET.sha256")
  else
    echo "A SHA-256 checker (sha256sum or shasum) is required to verify the download." >&2
    exit 1
  fi

  mkdir "$TMP_DIR/unpacked"
  tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR/unpacked"
  BINARY=""
  for candidate in "$TMP_DIR"/unpacked/*/bin/vysh; do
    if [ -x "$candidate" ]; then BINARY=$candidate; break; fi
  done
fi

[ -n "${BINARY:-}" ] && [ -x "$BINARY" ] || { echo "VYSH executable was not found after installation preparation." >&2; exit 1; }
install -m 755 "$BINARY" "$PREFIX/bin/vysh"

echo
echo "VYSH installed successfully: $PREFIX/bin/vysh"
case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *)
    echo "$PREFIX/bin is not currently in PATH."
    case "${SHELL##*/}" in
      zsh) echo "Add to ~/.zshrc: export PATH=\"$PREFIX/bin:\$PATH\"" ;;
      fish) echo "Add to ~/.config/fish/config.fish: fish_add_path $PREFIX/bin" ;;
      *) echo "Add to ~/.profile: export PATH=\"$PREFIX/bin:\$PATH\"" ;;
    esac ;;
esac
echo "Run: vysh"
echo "Uninstall: curl -fsSL https://raw.githubusercontent.com/$REPO/main/uninstall.sh | sh"
