macro_rules! outln { () => {{ renderer::output(""); }}; ($($arg:tt)+) => {{ renderer::output(&format!($($arg)+)); }}; }

mod ansi;
mod canvas;
mod commands;
mod parser;
mod renderer;
mod tui;
mod vaf;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let argv0 = env::args_os().next().unwrap_or_default();
    let invoked_as_login_shell = Path::new(&argv0)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('-'));

    let mut interactive_requested = false;
    let mut command: Option<String> = None;
    let mut login_mode = invoked_as_login_shell;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => {
                outln!("vysh {VERSION}");
                return;
            }
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--login" | "-l" => login_mode = true,
            "--interactive" | "-i" => interactive_requested = true,
            "-c" => {
                let Some(value) = args.next() else {
                    eprintln!("vysh: -c requires a command string");
                    std::process::exit(2);
                };
                command = Some(value);
                break;
            }
            "--" => break,
            value if value.starts_with('-') => {
                eprintln!("vysh: unknown option: {value}");
                eprintln!("Try 'vysh --help' for usage.");
                std::process::exit(2);
            }
            value => {
                eprintln!("vysh: unexpected argument: {value}");
                eprintln!("Try 'vysh --help' for usage.");
                std::process::exit(2);
            }
        }
    }

    if login_mode {
        env::set_var("VYSH_LOGIN", "1");
    }

    if let Some(command) = command {
        run_line(&command);
        if interactive_requested {
            interactive();
        }
        return;
    }

    interactive();
}

fn print_help() {
    outln!(
        "VYSH {VERSION}\n\
         Usage: vysh [OPTIONS]\n\
         \n\
         -i, --interactive  Start an interactive session\n\
         -l, --login        Mark this as a login-shell session\n\
         -c COMMAND         Execute one command string\n\
         -h, --help         Show this help\n\
         -V, --version      Show version\n\
         \n\
         Login shells may also invoke VYSH with an argv0 beginning with '-'."
    );
}

fn interactive() {
    renderer::welcome(VERSION);
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        renderer::prompt(&mut stdout, &env::current_dir().unwrap_or_else(|_| PathBuf::from("?")));
        if stdout.flush().is_err() {
            break;
        }

        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => {
                renderer::goodbye();
                break;
            }
            Ok(_) => {}
            Err(error) => {
                renderer::error(&format!("input error: {error}"));
                continue;
            }
        }
        run_line(&line);
    }
}

fn run_line(line: &str) {
    let line = line.trim();
    if line.is_empty() {
        return;
    }

    commands::record_history(line);
    let parts = match parser::split_control(line) {
        Ok(parts) => parts,
        Err(message) => {
            env::set_var("VYSH_STATUS", "2");
            renderer::error(&message);
            return;
        }
    };

    for part in parts {
        let previous_status = env::var("VYSH_STATUS")
            .ok()
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0);
        let should_run = match part.gate {
            parser::Gate::Always => true,
            parser::Gate::OnSuccess => previous_status == 0,
            parser::Gate::OnFailure => previous_status != 0,
        };
        if should_run {
            run_simple_command(&part.source);
        }
    }
}

fn run_simple_command(source: &str) {
    let mut words = match parser::tokenize(source) {
        Ok(words) => words,
        Err(message) => {
            env::set_var("VYSH_STATUS", "2");
            renderer::error(&message);
            return;
        }
    };
    if words.is_empty() {
        return;
    }
    commands::expand_alias(&mut words);

    if commands::is_builtin(&words[0]) || is_builtin(&words[0]) {
        env::set_var("VYSH_STATUS", "0");
        let _ = run_builtin(&words);
    } else {
        run_external(&words);
    }
}

fn run_builtin(words: &[String]) -> bool {
    if commands::run(words) { return true; }
    match words[0].as_str() {
        "exit" | "quit" => {
            renderer::goodbye();
            std::process::exit(0);
        }
        "help" => renderer::help(),
        "version" => renderer::info(&format!("vysh {VERSION}")),
        "pwd" => match env::current_dir() {
            Ok(path) => outln!("{}", path.display()),
            Err(error) => renderer::error(&format!("cannot read current directory: {error}")),
        },
        "cd" => {
            if words.len() > 2 {
                renderer::error("usage: cd [DIRECTORY]");
            } else {
                let old = env::current_dir().ok();
                let destination = words.get(1).map(String::as_str)
                    .map(|value| if value == "-" { env::var("OLDPWD").unwrap_or_default() } else { value.to_owned() })
                    .or_else(|| env::var("HOME").ok());
                match destination {
                    Some(path) if !path.is_empty() => match env::set_current_dir(&path) {
                        Ok(()) => {
                            if let Some(old) = old { env::set_var("OLDPWD", old); }
                            if let Ok(now) = env::current_dir() { env::set_var("PWD", now); }
                            if words.get(1).is_some_and(|value| value == "-") {
                                outln!("{}", env::current_dir().unwrap_or_default().display());
                            }
                        }
                        Err(error) => renderer::error(&format!("cd: {path}: {error}")),
                    },
                    _ => renderer::error("cd: HOME or OLDPWD is not set"),
                }
            }
        }
        "echo" => outln!("{}", words[1..].join(" ")),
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
        "type" => describe_commands(&words[1..]),
        "set" => set_variable(&words[1..]),
        "unset" => unset_variable(&words[1..]),
        "env" => print_environment(),
        "source" | "." => source_file(words.get(1).map(String::as_str)),
        "read" => read_variable(&words[1..]),
        "update" => update_vysh(&words[1..]),
        "atlas" | "tui" => match tui::launch() {
            Ok(Some(command)) => run_line(&command),
            Ok(None) => {},
            Err(error) => renderer::error(&format!("atlas: {error}")),
        },
        _ => return false,
    }
    true
}

fn is_builtin(name: &str) -> bool {
    commands::is_builtin(name) || matches!(
        name,
        "exit"
            | "quit"
            | "help"
            | "version"
            | "pwd"
            | "cd"
            | "echo"
            | "clear"
            | "vysh"
            | "art"
            | "vaf"
            | "shells"
            | "default-shell"
            | "switch-shell"
            | "type"
            | "set"
            | "unset"
            | "env"
            | "source"
            | "."
            | "read"
            | "logout"
            | "update"
            | "tui"
            | "atlas"
    )
}


fn source_file(path: Option<&str>) {
    let Some(path) = path else { renderer::error("usage: source FILE"); return; };
    match fs::read_to_string(path) {
        Ok(source) => {
            for (index, line) in source.lines().enumerate() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') { continue; }
                run_line(line);
                if env::var("VYSH_STATUS").ok().as_deref() == Some("130") {
                    renderer::error(&format!("source: interrupted at line {}", index + 1));
                    break;
                }
            }
        }
        Err(error) => renderer::error(&format!("source: {path}: {error}")),
    }
}

fn read_variable(args: &[String]) {
    if args.len() != 1 || !valid_variable_name(&args[0]) {
        renderer::error("usage: read NAME");
        return;
    }
    let mut value = String::new();
    match io::stdin().read_line(&mut value) {
        Ok(_) => env::set_var(&args[0], value.trim_end_matches(['\r', '\n'])),
        Err(error) => renderer::error(&format!("read: {error}")),
    }
}

fn set_variable(args: &[String]) {
    if args.len() < 2 {
        renderer::error("usage: set NAME VALUE");
        return;
    }
    if !valid_variable_name(&args[0]) {
        renderer::error("set: invalid variable name");
        return;
    }
    env::set_var(&args[0], args[1..].join(" "));
}

fn unset_variable(args: &[String]) {
    if args.is_empty() {
        renderer::error("usage: unset NAME...");
        return;
    }
    for name in args {
        if valid_variable_name(name) {
            env::remove_var(name);
        } else {
            renderer::error(&format!("unset: invalid variable name: {name}"));
        }
    }
}

fn print_environment() {
    let mut entries: Vec<_> = env::vars().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, value) in entries {
        outln!("{name}={value}");
    }
}

fn valid_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

fn describe_commands(names: &[String]) {
    if names.is_empty() {
        renderer::error("usage: type COMMAND...");
        return;
    }

    for name in names {
        if is_builtin(name) {
            outln!("{name} is a VYSH built-in");
        } else if let Some(path) = resolve_executable(name) {
            outln!("{name} is {}", path.display());
        } else {
            outln!("{name}: not found");
        }
    }
}

fn list_shells() {
    outln!("Available login shells (/etc/shells):");
    match fs::read_to_string("/etc/shells") {
        Ok(contents) => {
            for line in contents.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
                outln!("  {line}");
            }
        }
        Err(error) => renderer::error(&format!("cannot read /etc/shells: {error}")),
    }
    outln!("\nUse: default-shell SHELL");
    outln!("Temporary session: switch-shell SHELL");
}

fn set_default_shell(requested: Option<&str>) {
    let Some(requested) = requested else {
        outln!("Current login shell: {}", env::var("SHELL").unwrap_or_else(|_| "(unknown)".into()));
        outln!("Usage: default-shell SHELL");
        outln!("Examples: default-shell vysh | default-shell bash | default-shell zsh");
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
        outln!("An administrator must register it first. For VYSH, run:");
        outln!("  sudo sh register-shell.sh");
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
    outln!("Starting {}. Type 'exit' to return to VYSH.", path.display());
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

fn configured_login_shell() -> Option<PathBuf> {
    let username = env::var("USER").or_else(|_| env::var("USERNAME")).ok()?;
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|line| {
        let mut fields = line.split(':');
        if fields.next()? != username {
            return None;
        }
        let shell = fields.nth(5)?;
        (!shell.is_empty()).then(|| PathBuf::from(shell))
    })
}

fn render_vaf(source: &str) {
    match vaf::Document::parse(source) {
        Ok(document) => println!("{}", document.render(ansi::enabled())),
        Err(error) => renderer::error(&error),
    }
}


fn update_vysh(args: &[String]) {
    let mut channel = "alpha";
    let mut check_only = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--channel" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    renderer::error("update: --channel requires alpha or stable");
                    return;
                };
                channel = value;
            }
            value => {
                renderer::error(&format!("update: unknown option: {value}"));
                outln!("Usage: update [--check] [--channel alpha|stable]");
                return;
            }
        }
        index += 1;
    }

    if channel != "alpha" {
        renderer::error("the Stable channel has not been published yet; use --channel alpha");
        return;
    }

    let executable = match env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            renderer::error(&format!("update: cannot locate current executable: {error}"));
            return;
        }
    };
    let Some(bin_dir) = executable.parent() else {
        renderer::error("update: cannot determine installation directory");
        return;
    };
    let Some(prefix) = bin_dir.parent() else {
        renderer::error("update: cannot determine installation prefix");
        return;
    };

    let login_shell = configured_login_shell();
    let updates_default_shell = login_shell.as_ref().is_some_and(|shell| {
        let shell_path = fs::canonicalize(shell).unwrap_or_else(|_| shell.clone());
        let executable_path = fs::canonicalize(&executable).unwrap_or_else(|_| executable.clone());
        shell_path == executable_path
    });

    if check_only {
        outln!("Installed VYSH version: {VERSION}");
        outln!("Update channel: Alpha (main)");
        outln!("Installation prefix: {}", prefix.display());
        outln!("The Alpha channel tracks GitHub main. Run 'update' to fetch and rebuild the latest source.");
        if updates_default_shell {
            outln!("VYSH is your configured login shell; updates will replace the same executable and preserve that setting.");
        }
        outln!("Version numbers may stay unchanged between development commits.");
        return;
    }

    let temp_dir = env::temp_dir().join(format!("vysh-update-{}", std::process::id()));
    if let Err(error) = fs::create_dir_all(&temp_dir) {
        renderer::error(&format!("update: cannot create temporary directory: {error}"));
        return;
    }
    let script = temp_dir.join("install-vysh.sh");
    let url = "https://raw.githubusercontent.com/Reaccionador2Jeje/VYRA/main/install.sh";

    let download = if resolve_executable("curl").is_some() {
        Command::new("curl").args(["-fsSL", url, "-o"]).arg(&script).status()
    } else if resolve_executable("wget").is_some() {
        Command::new("wget").args(["-q", url, "-O"]).arg(&script).status()
    } else {
        renderer::error("update: install curl or wget first");
        let _ = fs::remove_dir_all(&temp_dir);
        return;
    };

    match download {
        Ok(status) if status.success() => {}
        Ok(status) => {
            renderer::error(&format!("update: installer download failed ({status})"));
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
        Err(error) => {
            renderer::error(&format!("update: could not download installer: {error}"));
            let _ = fs::remove_dir_all(&temp_dir);
            return;
        }
    }

    outln!("Updating VYSH Alpha from GitHub...");
    let result = Command::new("sh").arg(&script).arg("--prefix").arg(prefix).status();
    let _ = fs::remove_dir_all(&temp_dir);
    match result {
        Ok(status) if status.success() => {
            renderer::info("Update installed. Start a new VYSH session to use the new binary.");
            if updates_default_shell {
                let still_registered = login_shell.as_ref().is_some_and(|shell| {
                    fs::read_to_string("/etc/shells")
                        .map(|contents| contents.lines().any(|line| line.trim() == shell.to_string_lossy().as_ref()))
                        .unwrap_or(false)
                });
                if executable.is_file() && still_registered {
                    renderer::info("Your default login shell remains VYSH; its path is unchanged. No chsh command is needed.");
                } else {
                    renderer::error("VYSH was your default login shell, but its registration could not be verified. Check /etc/passwd and /etc/shells before logging out.");
                }
            }
        },
        Ok(status) => renderer::error(&format!("update failed ({status})")),
        Err(error) => renderer::error(&format!("could not run installer: {error}")),
    }
}

fn run_external(words: &[String]) {
    let mut command = Command::new(&words[0]);
    command
        .args(&words[1..])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    match command.status() {
        Ok(status) => {
            let code = status.code().unwrap_or(128);
            env::set_var("VYSH_STATUS", code.to_string());
            if code != 0 { renderer::status(code); }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            env::set_var("VYSH_STATUS", "127");
            renderer::error(&format!("command not found: {}", words[0]));
        }
        Err(error) => {
            env::set_var("VYSH_STATUS", "126");
            renderer::error(&format!("could not execute {}: {error}", words[0]));
        }
    }
}
