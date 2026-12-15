#!/usr/bin/env sh
# Removes the VYSH executable from the selected prefix.
set -eu

if [ -n "${PREFIX:-}" ]; then
  DEFAULT_PREFIX=$PREFIX
elif [ -n "${TERMUX_VERSION:-}" ]; then
  DEFAULT_PREFIX="${PREFIX:-$HOME/.local}"
else
  DEFAULT_PREFIX="$HOME/.local"
fi
PREFIX=$DEFAULT_PREFIX

while [ "$#" -gt 0 ]; do
  case "$1" in
    --prefix)
      [ "$#" -ge 2 ] || { echo "Missing value for --prefix" >&2; exit 2; }
      PREFIX=$2; shift 2 ;;
    --help|-h)
      echo "Usage: sh uninstall.sh [--prefix PATH]"
      exit 0 ;;
    *)
      echo "Unknown option: $1" >&2
      exit 2 ;;
  esac
done

case "$PREFIX" in
  /*) ;;
  *) echo "Installation prefix must be an absolute path: $PREFIX" >&2; exit 2 ;;
esac

TARGET="$PREFIX/bin/vysh"
if [ -e "$TARGET" ]; then
  rm -f "$TARGET"
  echo "Removed $TARGET"
else
  echo "VYSH is not installed at $TARGET"
fi
