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
