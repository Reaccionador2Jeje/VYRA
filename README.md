# VYRA

**VYSH — The Art of Command.**

VYSH (vysh) is an independent command shell project. It is not a theme or wrapper for Bash, Zsh, or Fish. Its goal is to combine a standalone command interpreter with a first-class terminal rendering system: colorful ASCII art, expressive prompts, panels, and eventually interactive terminal experiences.

## Current implementation

The first development milestone is a small, dependency-free Rust shell:

- Interactive read/evaluate loop.
- Built-in commands: help, pwd, cd, echo, clear, version, and exit.
- Execution of external programs through the operating system, with inherited standard input/output/error.
- Quoted arguments and escaped characters.
- Colorful ASCII welcome screen and a path-aware prompt.
- TrueColor ANSI styling, automatically disabled when NO_COLOR is set or TERM=dumb.
- Unit tests for the initial command tokenizer.

## Build

Requires a stable Rust toolchain.

    cargo fmt --all -- --check
    cargo test --all-targets
    cargo run

To create an optimized executable:

    cargo build --release
    ./target/release/vysh

## Current parser limitations

This is an early foundation, not a Bash-compatible shell yet. Variable expansion, pipes, redirections, globbing, command substitution, scripting, job control, completion, and plugins are not implemented in this milestone. The help output and roadmap should remain honest about these limitations.

## Architecture direction

- **VYSH Core:** shell lifecycle and command execution.
- **VYSH Parser:** command-line syntax and, later, a full syntax tree.
- **VYSH Renderer:** terminal output composition.
- **VYSH Colors:** ANSI and TrueColor support.
- **VYSH Canvas:** ASCII/Unicode layout and panels.
- **VYSH TUI:** full-screen interactive terminal interfaces.
- **VYSH Themes:** visual themes and prompt customization.
- **VYSH Compatibility:** external program execution and, later, carefully scoped compatibility features.

VYSH is terminal-first. A desktop environment is not part of the project scope.
