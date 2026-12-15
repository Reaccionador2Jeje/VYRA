# VYRA

**VYSH — The Art of Command.**

VYSH (the `vysh` executable) is an independent command shell, not a theme or wrapper for Bash, Zsh, or Fish. Its terminal renderer is a first-class part of the shell: colorful ASCII/Unicode compositions, expressive prompts, framed command output, terminal graphs, and Atlas, a full-screen freeform command prompt. VYSH is a shell, not a desktop environment or a painting application.

## Terminal visual language

VYSH is a command shell first. Built-in informational output is rendered with a consistent ASCII/Unicode glyph vocabulary and TrueColor accents. Commands that intentionally emit file contents or transformed text (`cat`, `head`, `tail`, `grep`, `sort`, `uniq`, `cut`, `printf`, and `seq`) keep their data output intact for scripts and future pipelines. The `atlas` command (also available as `tui`) opens a full-screen keyboard-driven prompt. Type any command supported by the VYSH command engine and press Enter; use the arrow keys for history and Esc or Ctrl+C to return to the regular prompt. Atlas is not a command catalogue: it is an alternative full-screen way to interact with the shell. External programs keep their own output intact, while Atlas adds a styled execution header, exit status, and duration.

## Implemented

- Rust interactive read/evaluate loop.
- Core built-ins: `help`, `pwd`, `cd`, `echo`, `clear`, `version`, `art`, `vaf`, `atlas` / `tui`, `exit`, `quit`, `type`, `set`, `unset`, `env`, `export`, `read`, `source`, `.`, `logout`, and `update`.
- File and directory commands: `ls`, `cat`, `tac`, `head`, `tail`, `wc`, `mkdir`, `touch`, `cp`, `mv`, `rm`, `rmdir`, `tree`, `find`, `ln`, `du`, `file`, `ps`, `free`, `uptime`, `stat`, `basename`, `dirname`, `realpath`, and `readlink`.
- Text tools: `grep`, `sort`, `uniq`, `cut`, and `printf`.
- Environment and session tools: `which`, `whereis`, `printenv`, `history`, `alias`, `unalias`, `pushd`, `popd`, and `dirs`.
- System and utility commands: `whoami`, `hostname`, `uname`, `id`, `seq`, `sleep`, `true`, `false`, `test`, `[`, and `mktemp`.
- External program execution through the operating system.
- Shell startup flags: `-i`, `-l` / `--login`, `-c`, `--help`, and `--version`.
- `type COMMAND...` and `which COMMAND...` to identify built-ins and executables found through `PATH`.
- Environment expansion: `$NAME`, `${NAME}`, and `$?` outside single quotes, plus `~` at the beginning of a word. The last command status is tracked for built-ins `true`, `false`, `test`, and external programs.
- Environment built-ins: `set NAME VALUE`, `export NAME=VALUE`, `unset NAME...`, `env`, `printenv`, and script loading with `source FILE` / `. FILE`.
- Quoted arguments and escaped characters; single quotes suppress variable expansion.
- TrueColor ANSI output with `NO_COLOR` and dumb-terminal fallback.
- **VYSH Canvas:** bounded character grid, text placement, box drawing, clipping, and RGB foreground colors.
- **VAF 0.1:** line-oriented visual document format with canvas, text, and box elements.
- **Atlas:** full-screen freeform TUI prompt. Type and execute any command through the VYSH engine, navigate command history with ↑/↓, and return with Esc or Ctrl+C. Each execution receives a styled status and duration footer.
- Unit tests for parser, canvas clipping/drawing, and VAF validation.

## Install VYSH Alpha

VYSH uses a universal `curl` installer on Linux. On supported glibc systems, it downloads a prebuilt executable from the latest GitHub Release, verifies its SHA-256 checksum, and installs it to `~/.local/bin` by default. Rust and Cargo are not needed for this installation path.

Quick install:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh

The installer downloads prebuilt binaries for x86_64 and aarch64 glibc-based Linux distributions when a matching GitHub Release asset is available. It automatically switches to a source build on Alpine/musl, NixOS, Guix, Termux, and other CPU architectures.

When a source build is needed and Cargo is missing, the installer can prepare Rust automatically:

- On regular Linux distributions, it bootstraps the official stable Rust toolchain with rustup in the user's home directory. It does not require sudo.
- On Termux, it uses `pkg install -y rust clang`.
- If Rust is already installed, it reuses the existing toolchain.

The installer still needs a working network connection and the platform's required native build tools. Rust bootstrap is not attempted when installing a compatible prebuilt binary.

Quick source-build install (Rust installation is automatic if needed):

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh -s -- --source

Options:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh -s -- --prefix "$HOME/.local"
    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh -s -- --source
    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh -s -- --source --no-rust

Use `--no-rust` to prevent automatic Rust installation. In that mode, the source build stops with instructions if Cargo is unavailable.

The installer does not invoke `sudo`, does not change the login shell, and verifies downloaded release archives before installing them. If the repository has not published a matching release asset yet, the prebuilt installation cannot complete until the first binary release is published.

To uninstall:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh | sh

## Update VYSH

Inside VYSH, update the installed Alpha build directly:

    update
    update --check
    update --channel alpha

`update` downloads the current installer from the official VYRA repository and rebuilds VYSH with Cargo, preserving the directory in which the current executable is installed. On Linux this normally means `~/.local/bin`; on Termux it uses `$PREFIX/bin`. If VYSH is also your configured login shell, the updater replaces that same executable path and verifies that the login-shell registration remains intact; it does not reset your shell to Bash or require running `chsh` again. Install Rust/Cargo and `curl` or `wget` beforehand. Start a new VYSH session after updating. The `--check` option reports the installed version and tracking channel; because development commits can share the same Cargo version, it does not claim to detect every source-code commit. The Stable channel is not available yet.

You can also run the installer manually from either Linux or Termux:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh

## Use VYSH as your login shell (experimental)

VYSH is experimental. Keep Bash, Zsh, or another working shell installed so you can switch back at any time.

On Linux, login shells must be listed in `/etc/shells`. After installing VYSH to the default prefix, download and run the small registration helper with administrator privileges:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/register-shell.sh -o register-vysh.sh
    sudo sh register-vysh.sh "$HOME/.local/bin/vysh"

Then, as your normal user, set VYSH as the login shell:

    chsh -s "$HOME/.local/bin/vysh"

Log out and log back in for the change to apply. Alternatively, inside VYSH run:

    default-shell vysh

Switch back to Bash or Zsh at any time:

    chsh -s /bin/bash
    chsh -s /bin/zsh

Use the actual path printed by `command -v bash` or `command -v zsh` if it differs on your distribution. You can also inspect registered shells with `vysh`'s `shells` command.

For a temporary shell switch without changing your login setting:

    switch-shell bash
    switch-shell zsh

Type `exit` in the temporary shell to return to VYSH. From a desktop or recovery terminal, you can always start another installed shell directly (for example, `bash`) and reset the login shell with `chsh`.

**Termux note:** Android/Termux does not provide the standard Linux login-shell and `chsh` workflow, so VYSH can be launched from Termux but cannot be registered as the Android account's system login shell.

VYSH supports `vysh -c "COMMAND"` for programs that invoke a shell to run a single command. It recognizes `-i` / `--interactive` and `-l` / `--login`; login-style invocation with an executable name beginning in `-` is also detected. The login flag currently marks the session with `VYSH_LOGIN=1`; profile loading is not implemented yet. Full POSIX shell compatibility is not implemented yet.

## Build and run

Requires stable Rust.

    cargo fmt --all
    cargo test --all-targets
    cargo run

Optimized build:

    cargo build --release
    ./target/release/vysh

Inside VYSH:

    art
    vaf examples/welcome.vaf
    help
    atlas

## VAF 0.1 format

VAF files describe terminal compositions. Coordinates start at zero. RGB channels range from 0 to 255. Canvas dimensions are limited to 240 columns by 100 rows to keep rendering bounded.

    # A comment
    canvas 56 14
    box 0 0 56 14 150 120 255
    text 3 2 80 210 255 "VYSH / THE ART OF COMMAND"

Supported elements:

- `canvas WIDTH HEIGHT` — required, one per document.
- `text X Y R G B TEXT` — draw a line of text.
- `box X Y WIDTH HEIGHT R G B` — draw an ASCII outline.

Run a VAF file with `vaf path/to/file.vaf`; run the built-in showcase with `art`.

## Binary packages

Version tags matching the Cargo package version (for example, `v0.1.0`) trigger the multi-architecture package workflow. It builds Linux packages for x86_64 and aarch64 and attaches Debian `.deb`, RPM `.rpm`, portable `.tar.gz` archives, and SHA-256 checksums to the GitHub Release.

The generated packages can be installed locally:

**Debian / Ubuntu / Zorin / Mint**

    sudo apt install ./vysh_VERSION_amd64.deb

**Fedora / RHEL family / openSUSE / Mageia**

    sudo dnf install ./vysh-VERSION-1.x86_64.rpm
    # or use zypper / urpmi with the same RPM file

**Arch Linux**

The community packaging recipe is in `packaging/arch/PKGBUILD`. It can be built with `makepkg -si` after checking out a matching version tag. AUR publication is a separate maintainer submission.

The package artifacts are not yet hosted in signed official APT, RPM, Alpine, Void, Gentoo, Nix, Guix, or Termux repositories. See [packaging/README.md](packaging/README.md) for the integration status and submission requirements.

## Roadmap

- VAF: backgrounds, alignment, layers, reusable components, and validation.
- Atlas: command-line editing, search through history, and optional mouse support.
- Drawing: rectangle, ellipse, fill, layers, undo/redo, and multiple export targets.
- Canvas: Unicode width handling, fills, lines, and layout helpers.
- Renderer: terminal capability detection and graceful resize handling.
- TUI toolkit: reusable full-screen interactive terminal components.
- Shell language: expressions, pipelines, redirects, scripting, job control, command substitution, and completion. These are not yet implemented. Basic environment variable expansion and a broad native command set are implemented.

VYSH is terminal-first. A desktop environment is outside the project scope.
