use std::env;

pub fn enabled() -> bool {
    env::var_os("NO_COLOR").is_none()
        && env::var("TERM").map(|term| term != "dumb").unwrap_or(true)
}

pub fn rgb(text: &str, red: u8, green: u8, blue: u8) -> String {
    if enabled() {
        format!("\x1b[38;2;{red};{green};{blue}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

pub fn bold(text: &str) -> String {
    if enabled() { format!("\x1b[1m{text}\x1b[0m") } else { text.to_owned() }
}

pub fn dim(text: &str) -> String {
    if enabled() { format!("\x1b[2m{text}\x1b[0m") } else { text.to_owned() }
}

pub fn clear_screen() {
    if enabled() {
        print!("\x1b[2J\x1b[H");
    } else {
        println!("\n\n\n");
    }
}
