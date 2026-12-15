mod ansi;
mod canvas;
mod parser;
mod renderer;
mod vaf;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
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

        let line = line.trim();
        if line.is_empty() { continue; }

        let words = match parser::tokenize(line) {
            Ok(words) => words,
            Err(message) => { renderer::error(&message); continue; }
        };
        if words.is_empty() { continue; }

        if !run_builtin(&words) { run_external(&words); }
    }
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
        _ => return false,
    }
    true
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
