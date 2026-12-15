#!/usr/bin/env sh
# Removes the VYSH executable from the selected prefix.
set -eu

PREFIX="${PREFIX:-$HOME/.local}"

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

TARGET="$PREFIX/bin/vysh"
if [ -e "$TARGET" ]; then
  rm -f "$TARGET"
  echo "Removed $TARGET"
else
  echo "VYSH is not installed at $TARGET"
fi
