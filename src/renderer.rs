use crate::ansi;
use std::io::Write;
use std::path::Path;

pub fn welcome(version: &str) {
    let art = [
        "██╗   ██╗██╗   ██╗███████╗██╗  ██╗",
        "██║   ██║╚██╗ ██╔╝██╔════╝██║  ██║",
        "██║   ██║ ╚████╔╝ ███████╗███████║",
        "╚██╗ ██╔╝  ╚╔╝  ╚════██║██╔══██║",
        " ╚████╔╝   ██║   ███████║██║  ██║",
        "  ╚═══╝    ╚═╝   ╚══════╝╚═╝  ╚═╝",
    ];

    println!();
    for (index, line) in art.iter().enumerate() {
        let color = match index % 3 {
            0 => (80, 210, 255),
            1 => (150, 120, 255),
            _ => (255, 105, 190),
        };
        println!("  {}", ansi::rgb(line, color.0, color.1, color.2));
    }
    println!();
    println!("  {}", ansi::bold(&ansi::rgb("THE ART OF COMMAND", 235, 220, 255)));
    println!("  {}", ansi::dim(&format!("VYSH {version}  •  independent shell by AtDev")));
    println!("  {}", ansi::dim("Type 'help' to explore. Type 'exit' to leave."));
    println!();
}

pub fn prompt<W: Write>(out: &mut W, cwd: &Path) {
    let path = cwd.to_string_lossy();
    let home = std::env::var("HOME").unwrap_or_default();
    let shown = if !home.is_empty() && path.starts_with(&home) {
        format!("~{}", &path[home.len()..])
    } else {
        path.into_owned()
    };
    let _ = write!(
        out,
        "{} {} ",
        ansi::rgb("◆", 255, 105, 190),
        ansi::rgb(&shown, 100, 210, 255)
    );
}


/// Render one line of shell-owned output using VYSH's terminal visual language.
/// Data-producing commands deliberately bypass this helper to preserve their bytes.
pub fn output(message: &str) {
    for (index, line) in message.lines().enumerate() {
        let marker = if index == 0 { "╭─" } else { "│ " };
        println!("  {} {}", ansi::rgb(marker, 100, 210, 255), ansi::rgb(line, 220, 225, 240));
    }
    if message.is_empty() {
        println!("  {}", ansi::rgb("◇", 100, 210, 255));
    }
}

pub fn section(title: &str) {
    println!("{} {}", ansi::rgb("╭─", 170, 130, 255), ansi::bold(&ansi::rgb(title, 150, 210, 255)));
}

pub fn help() {
    println!("{}", ansi::bold("VYSH — command reference"));
    println!("  {}  show this help", ansi::rgb("help", 120, 210, 255));
    println!("  {}  print working directory", ansi::rgb("pwd", 120, 210, 255));
    println!("  {}  change directory", ansi::rgb("cd [path]", 120, 210, 255));
    println!("  {}  print text", ansi::rgb("echo [text...]", 120, 210, 255));
    println!("  {}  clear the terminal", ansi::rgb("clear", 120, 210, 255));
    println!("  {}  show version", ansi::rgb("version", 120, 210, 255));
    println!("  {}  update VYSH from GitHub Alpha", ansi::rgb("update [--check] [--channel alpha]", 120, 210, 255));
    println!("  {}  render the built-in VAF artwork", ansi::rgb("art", 120, 210, 255));
    println!("  {}  render a VAF document", ansi::rgb("vaf FILE", 120, 210, 255));
    println!("  {}  open the full-screen command atlas and run a selection", ansi::rgb("atlas / tui", 120, 210, 255));
    println!("  {}  identify a built-in or external command", ansi::rgb("type COMMAND...", 120, 210, 255));
    println!("  {}  set a persistent environment variable", ansi::rgb("set NAME VALUE", 120, 210, 255));
    println!("  {}  remove environment variables", ansi::rgb("unset NAME...", 120, 210, 255));
    println!("  {}  list environment variables", ansi::rgb("env / printenv / export", 120, 210, 255));
    println!("  {}  execute a VYSH script file", ansi::rgb("source FILE  |  . FILE", 120, 210, 255));
    println!("  {}  read a line into a variable", ansi::rgb("read NAME", 120, 210, 255));
    println!("  {}  list files (-a, -l)", ansi::rgb("ls [-al] [PATH]", 120, 210, 255));
    println!("  {}  read files / reverse lines", ansi::rgb("cat|tac FILE...", 120, 210, 255));
    println!("  {}  show first/last lines", ansi::rgb("head|tail [-n N] [FILE]", 120, 210, 255));
    println!("  {}  count lines, words and bytes", ansi::rgb("wc [FILE]", 120, 210, 255));
    println!("  {}  create, copy, move and remove files", ansi::rgb("mkdir touch cp mv rm rmdir", 120, 210, 255));
    println!("  {}  inspect paths and directories", ansi::rgb("tree find stat file realpath basename dirname", 120, 210, 255));
    println!("  {}  links and disk usage", ansi::rgb("ln du", 120, 210, 255));
    println!("  {}  live system diagnostics", ansi::rgb("ps free uptime", 120, 210, 255));
    println!("  {}  search and transform text", ansi::rgb("grep sort uniq cut", 120, 210, 255));
    println!("  {}  system and identity information", ansi::rgb("whoami hostname uname id", 120, 210, 255));
    println!("  {}  command lookup and environment", ansi::rgb("which printenv export", 120, 210, 255));
    println!("  {}  history, aliases and directory stack", ansi::rgb("history alias unalias pushd popd dirs", 120, 210, 255));
    println!("  {}  small utilities", ansi::rgb("printf seq sleep test mktemp", 120, 210, 255));
    println!("  {}  leave VYSH", ansi::rgb("exit", 120, 210, 255));
    println!("  {}  list registered login shells", ansi::rgb("shells", 120, 210, 255));
    println!("  {}  change the default login shell", ansi::rgb("default-shell SHELL", 120, 210, 255));
    println!("  {}  temporarily start another shell", ansi::rgb("switch-shell SHELL", 120, 210, 255));
    println!();
    println!("{}", ansi::dim("Other commands are searched through the system PATH and executed as external programs."));
    println!("{}", ansi::dim("Pipelines, redirects, scripting, completions and plugins are planned for later milestones."));
}

pub fn error(message: &str) {
    eprintln!("{} {}", ansi::rgb("✖", 255, 90, 120), message);
}

pub fn info(message: &str) {
    println!("{} {}", ansi::rgb("◆", 100, 210, 255), message);
}

pub fn status(code: i32) {
    eprintln!("{} {}", ansi::dim("process exited with status"), ansi::rgb(&code.to_string(), 255, 180, 90));
}

pub fn goodbye() {
    println!("{}", ansi::rgb("✦  Until next time. Keep creating.", 190, 150, 255));
}

pub fn clear() {
    ansi::clear_screen();
}
