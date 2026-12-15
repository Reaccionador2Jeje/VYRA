# VYRA

**VYSH — The Art of Command.**

VYSH (the `vysh` executable) is an independent command shell, not a theme or wrapper for Bash, Zsh, or Fish. Its terminal renderer is a first-class part of the shell: colorful ASCII/Unicode compositions, expressive prompts, framed command output, terminal graphs, and a keyboard-driven command atlas. VYSH is a shell, not a desktop environment or a painting application.

## Terminal visual language

VYSH is a command shell first. Built-in informational output is rendered with a consistent ASCII/Unicode glyph vocabulary and TrueColor accents. Commands that intentionally emit file contents or transformed text (`cat`, `head`, `tail`, `grep`, `sort`, `uniq`, `cut`, `printf`, and `seq`) keep their data output intact for scripts and future pipelines. The optional `tui` command opens the keyboard-driven Command Atlas; there is no painting workspace or desktop UI.

## Implemented

- Rust interactive read/evaluate loop.
- Core built-ins: `help`, `pwd`, `cd`, `echo`, `clear`, `version`, `art`, `vaf`, `tui`, `exit`, `quit`, `type`, `set`, `unset`, `env`, `export`, `read`, `source`, `.`, `logout`, and `update`.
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
- **Full-screen TUI:** keyboard-driven Command Atlas for browsing commands and their descriptions; it remains a shell utility, not a graphical editor.
- Unit tests for parser, canvas clipping/drawing, and VAF validation.

## Install VYSH Alpha

VYSH can be installed from the GitHub source archive on Zorin OS 18 and other supported Linux distributions, as well as Termux. The installer detects the Linux distribution and CPU architecture, checks required tools and the writable install directory, builds locally with Cargo, and installs to `~/.local/bin` by default on Linux. It does not require root privileges.

### Linux distributions

The source installer targets Linux distributions broadly rather than a fixed distro list. It detects the distribution through `/etc/os-release` for prerequisite hints, detects the CPU architecture at runtime, and builds natively with the Rust toolchain already installed. It is intended to work on mainstream glibc and musl-based Linux distributions when their Rust toolchain and native build dependencies are available. It does not require root privileges to build or install VYSH.

Install the build tools with your distribution's package manager. Examples:

**Debian, Ubuntu, Zorin OS, Linux Mint, Pop!_OS, elementary OS**

    sudo apt update
    sudo apt install build-essential curl ca-certificates tar rustc cargo

**Fedora**

    sudo dnf install gcc gcc-c++ make curl ca-certificates tar rust cargo

**RHEL, CentOS Stream, Rocky Linux, AlmaLinux**

    sudo dnf groupinstall "Development Tools"
    sudo dnf install curl ca-certificates tar rust cargo

**Arch Linux, Manjaro, EndeavourOS**

    sudo pacman -S --needed base-devel curl ca-certificates tar rust

**openSUSE / SUSE**

    sudo zypper install -t pattern devel_basis
    sudo zypper install curl ca-certificates tar rust cargo

**Alpine Linux**

    sudo apk add build-base curl ca-certificates tar rust cargo

**Void Linux**

    sudo xbps-install -S base-devel curl ca-certificates tar rust cargo

**Gentoo**

    sudo emerge --ask sys-devel/gcc net-misc/curl app-arch/tar dev-lang/rust

**Termux**

    pkg install rust clang curl tar

If your distribution does not package a recent enough Rust version, install the stable toolchain with [rustup](https://rustup.rs). On NixOS, use a development shell with `rustc`, `cargo`, a C compiler, `curl`, and `tar`; on Guix, use an equivalent `guix shell`.

Then download and run the installer:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh -o install-vysh.sh
    sh install-vysh.sh

The installer reports the detected platform, distribution, architecture, toolchain versions, and missing prerequisites. It never installs packages automatically or invokes sudo. You can inspect the script before executing it.\n\nDownload first so you can inspect the script before running it:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh -o install-vysh.sh
    less install-vysh.sh
    sh install-vysh.sh

Quick install (runs the published Alpha installer directly):

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh

Custom prefix:

    sh install-vysh.sh --prefix "$HOME/.local"

Termux requires Rust and the native build tools first:

    pkg install rust git clang

The installer supports Linux, including Zorin OS 18, and Termux. It requires `curl` or `wget`, `tar`, `mktemp`, standard file utilities, `rustc`, and `cargo`. On Linux it detects the distribution from `/etc/os-release`. It does not install system dependencies automatically. The uninstall script also detects the Termux prefix automatically.

Uninstall:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh | sh

Or inspect the script first:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh -o uninstall-vysh.sh
    sh uninstall-vysh.sh

## Update VYSH

Inside VYSH, update the installed Alpha build directly:

    update
    update --check
    update --channel alpha

`update` downloads the current installer from the official VYRA repository and rebuilds VYSH with Cargo, preserving the directory in which the current executable is installed. On Linux this normally means `~/.local/bin`; on Termux it uses `$PREFIX/bin`. Install Rust/Cargo and `curl` or `wget` beforehand. Start a new VYSH session after updating. The `--check` option reports the installed version and tracking channel; because development commits can share the same Cargo version, it does not claim to detect every source-code commit. The Stable channel is not available yet.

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
- TUI: resize-aware layouts, richer widgets, text input and mouse support.
- Drawing: rectangle, ellipse, fill, layers, undo/redo, and multiple export targets.
- Canvas: Unicode width handling, fills, lines, and layout helpers.
- Renderer: terminal capability detection and graceful resize handling.
- TUI: full-screen interactive terminal applications.
- Shell language: expressions, pipelines, redirects, scripting, job control, command substitution, and completion. These are not yet implemented. Basic environment variable expansion and a broad native command set are implemented.

VYSH is terminal-first. A desktop environment is outside the project scope.
