#!/usr/bin/env sh
# Register an already-installed VYSH binary as an allowed login shell.
set -eu

if [ "$(uname -s)" != "Linux" ]; then
  echo "System login-shell registration is supported on Linux only." >&2
  exit 1
fi
if [ "$(id -u)" -ne 0 ]; then
  echo "Run this script with administrator privileges:" >&2
  echo "  sudo sh register-shell.sh /absolute/path/to/vysh" >&2
  exit 1
fi
if [ "$#" -ne 1 ]; then
  echo "Usage: sudo sh register-shell.sh /absolute/path/to/vysh" >&2
  exit 2
fi

SHELL_PATH=$1
case "$SHELL_PATH" in
  /*) ;;
  *) echo "The VYSH path must be absolute." >&2; exit 2 ;;
esac
if [ ! -x "$SHELL_PATH" ]; then
  echo "Not an executable file: $SHELL_PATH" >&2
  exit 1
fi

touch /etc/shells
if grep -Fqx "$SHELL_PATH" /etc/shells; then
  echo "Already registered: $SHELL_PATH"
else
  printf '%s\n' "$SHELL_PATH" >> /etc/shells
  echo "Registered: $SHELL_PATH"
fi
echo "Now run as your normal user: chsh -s \"$SHELL_PATH\""
