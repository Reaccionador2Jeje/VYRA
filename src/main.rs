mod ansi;
mod canvas;
mod parser;
mod renderer;
mod vaf;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("--version") || args.first().map(String::as_str) == Some("-V") {
        println!("vysh {VERSION}");
        return;
    }
    if args.first().map(String::as_str) == Some("--help") || args.first().map(String::as_str) == Some("-h") {
        println!("VYSH {VERSION}\nUsage: vysh [-i] [-c COMMAND]\n       vysh --version\n\n-c COMMAND  Execute one command\n-i          Start interactive mode");
        return;
    }
    if args.first().map(String::as_str) == Some("-c") {
        if args.len() < 2 {
            eprintln!("vysh: -c requires a command string");
            std::process::exit(2);
        }
        run_line(&args[1]);
        return;
    }

    interactive();
}

fn interactive() {
    renderer::welcome(VERSION);
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        renderer::prompt(&mut stdout, &env::current_dir().unwrap_or_else(|_| PathBuf::from("?")));
        if stdout.flush().is_err() { break; }

        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => { renderer::goodbye(); break; }
            Ok(_) => {}
            Err(error) => { renderer::error(&format!("input error: {error}")); continue; }
        }
        run_line(&line);
    }
}

fn run_line(line: &str) {
    let line = line.trim();
    if line.is_empty() { return; }

    let words = match parser::tokenize(line) {
        Ok(words) => words,
        Err(message) => { renderer::error(&message); return; }
    };
    if words.is_empty() { return; }

    if !run_builtin(&words) { run_external(&words); }
}

fn run_builtin(words: &[String]) -> bool {
    match words[0].as_str() {
        "exit" | "quit" => { renderer::goodbye(); std::process::exit(0); }
        "help" => renderer::help(),
        "version" => renderer::info(&format!("vysh {VERSION}")),
        "pwd" => match env::current_dir() {
            Ok(path) => println!("{}", path.display()),
            Err(error) => renderer::error(&format!("cannot read current directory: {error}")),
        },
        "cd" => {
            let destination = words.get(1).cloned().or_else(|| env::var("HOME").ok());
            match destination {
                Some(path) => {
                    if let Err(error) = env::set_current_dir(&path) {
                        renderer::error(&format!("cd: {path}: {error}"));
                    }
                }
                None => renderer::error("cd: HOME is not set"),
            }
        }
        "echo" => println!("{}", words[1..].join(" ")),
        "clear" => renderer::clear(),
        "vysh" => renderer::welcome(VERSION),
        "art" => render_vaf(include_str!("../examples/welcome.vaf")),
        "vaf" => {
            if let Some(path) = words.get(1) {
                match fs::read_to_string(path) {
                    Ok(source) => render_vaf(&source),
                    Err(error) => renderer::error(&format!("vaf: {path}: {error}")),
                }
            } else {
                renderer::error("usage: vaf FILE");
            }
        }
        "shells" => list_shells(),
        "default-shell" => set_default_shell(words.get(1).map(String::as_str)),
        "switch-shell" => switch_shell(words.get(1).map(String::as_str)),
        _ => return false,
    }
    true
}

fn list_shells() {
    println!("Available login shells (/etc/shells):");
    match fs::read_to_string("/etc/shells") {
        Ok(contents) => {
            for line in contents.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
                println!("  {line}");
            }
        }
        Err(error) => renderer::error(&format!("cannot read /etc/shells: {error}")),
    }
    println!("\nUse: default-shell SHELL");
    println!("Temporary session: switch-shell SHELL");
}

fn set_default_shell(requested: Option<&str>) {
    let Some(requested) = requested else {
        println!("Current login shell: {}", env::var("SHELL").unwrap_or_else(|_| "(unknown)".into()));
        println!("Usage: default-shell SHELL");
        println!("Examples: default-shell vysh | default-shell bash | default-shell zsh");
        return;
    };

    let Some(path) = resolve_executable(requested) else {
        renderer::error(&format!("shell not found: {requested}"));
        return;
    };
    let path_text = path.to_string_lossy().to_string();
    let allowed = fs::read_to_string("/etc/shells")
        .map(|contents| contents.lines().any(|line| line.trim() == path_text))
        .unwrap_or(false);

    if !allowed {
        renderer::error(&format!("{path_text} is not registered in /etc/shells"));
        println!("An administrator must register it first. For VYSH, run:");
        println!("  sudo sh register-shell.sh");
        return;
    }

    match Command::new("chsh").arg("-s").arg(&path_text).status() {
        Ok(status) if status.success() => renderer::info(&format!("Login shell changed to {path_text}. Log out and back in to apply.")),
        Ok(status) => renderer::error(&format!("chsh exited with status {status}")),
        Err(error) => renderer::error(&format!("could not run chsh: {error}")),
    }
}

fn switch_shell(requested: Option<&str>) {
    let Some(requested) = requested else {
        renderer::error("usage: switch-shell SHELL");
        return;
    };
    let Some(path) = resolve_executable(requested) else {
        renderer::error(&format!("shell not found: {requested}"));
        return;
    };
    println!("Starting {}. Type 'exit' to return to VYSH.", path.display());
    match Command::new(&path).stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::inherit()).status() {
        Ok(status) if status.success() => {}
        Ok(status) => renderer::status(status.code().unwrap_or(1)),
        Err(error) => renderer::error(&format!("could not start shell: {error}")),
    }
}

fn resolve_executable(name: &str) -> Option<PathBuf> {
    if name == "vysh" {
        if let Ok(current) = env::current_exe() {
            return Some(current);
        }
    }
    let candidate = Path::new(name);
    if candidate.components().count() > 1 {
        return candidate.is_file().then(|| candidate.to_path_buf());
    }
    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        let candidate = directory.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn render_vaf(source: &str) {
    match vaf::Document::parse(source) {
        Ok(document) => println!("{}", document.render(ansi::enabled())),
        Err(error) => renderer::error(&error),
    }
}

fn run_external(words: &[String]) {
    let mut command = Command::new(&words[0]);
    command.args(&words[1..])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    match command.status() {
        Ok(status) => {
            if let Some(code) = status.code() {
                if code != 0 { renderer::status(code); }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            renderer::error(&format!("command not found: {}", words[0]));
        }
        Err(error) => renderer::error(&format!("could not execute {}: {error}", words[0])),
    }
}
