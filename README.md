# VYRA

**VYSH — The Art of Command.**

VYSH (the `vysh` executable) is an independent command shell, not a theme or wrapper for Bash, Zsh, or Fish. Its terminal renderer is a first-class part of the shell: colorful ASCII/Unicode compositions, expressive prompts, panels, and interactive terminal experiences.

## Implemented

- Rust interactive read/evaluate loop.
- Built-ins: `help`, `pwd`, `cd`, `echo`, `clear`, `version`, `art`, `vaf`, and `exit`.
- External program execution through the operating system.
- Quoted arguments and escaped characters.
- TrueColor ANSI output with `NO_COLOR` and dumb-terminal fallback.
- **VYSH Canvas:** bounded character grid, text placement, box drawing, clipping, and RGB foreground colors.
- **VAF 0.1:** line-oriented visual document format with canvas, text, and box elements.
- Unit tests for parser, canvas clipping/drawing, and VAF validation.

## Install VYSH Alpha

VYSH can be installed from the GitHub source archive. The installer builds the executable locally with Cargo and installs it to `~/.local/bin` by default. It does not require root privileges.

Download first so you can inspect the script before running it:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh -o install-vysh.sh
    less install-vysh.sh
    sh install-vysh.sh

Quick install (runs the published Alpha installer directly):

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh | sh

Custom prefix:

    sh install-vysh.sh --prefix "$HOME/.local"

Termux requires Rust and the native build tools first:

    pkg install rust git clang

The installer supports Linux, including Termux. It requires `curl` or `wget`, `tar`, `rustc`, and `cargo`. It does not install system dependencies automatically.

Uninstall:

    curl -fsSL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh | sh

Or inspect the script first:

    curl -fL https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/uninstall.sh -o uninstall-vysh.sh
    sh uninstall-vysh.sh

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

## Roadmap

- VAF: backgrounds, alignment, layers, reusable components, and validation.
- Canvas: Unicode width handling, fills, lines, and layout helpers.
- Renderer: terminal capability detection and graceful resize handling.
- TUI: full-screen interactive terminal applications.
- Shell language: variables, expressions, pipelines, redirects, scripting, job control, and completion.

VYSH is terminal-first. A desktop environment is outside the project scope.
