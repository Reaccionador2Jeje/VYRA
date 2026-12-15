use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, stdout, Write};
use std::time::{Duration, Instant};

struct Screen;
impl Screen {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        if let Err(error) = execute!(stdout(), EnterAlternateScreen, cursor::Hide) {
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(stdout(), ResetColor, cursor::Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub fn launch<F>(mut execute_command: F) -> io::Result<()>
where
    F: FnMut(&str),
{
    let mut input: Vec<char> = Vec::new();
    let mut cursor_pos = 0usize;
    let mut history: Vec<String> = Vec::new();
    let mut history_index = 0usize;
    let mut history_draft = String::new();

    loop {
        {
            let _screen = Screen::enter()?;
            let mut out = stdout();
            loop {
                let (width, height) = terminal::size()?;
                queue!(out, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
                write_at(&mut out, 2, 1, "VYSH  /  ATLAS", Color::Rgb { r: 100, g: 210, b: 255 })?;
                write_at(&mut out, 2, 2, "THE ART OF COMMAND  ·  full-screen shell prompt", Color::Rgb { r: 185, g: 145, b: 255 })?;
                write_at(&mut out, 2, 4, "Enter run  ·  ←→ edit  ·  Home/End jump  ·  ↑↓ history  ·  Esc return", Color::Rgb { r: 145, g: 160, b: 185 })?;
                write_at(&mut out, 2, 6, "Ctrl+A/E: line start/end  ·  Ctrl+U: clear line  ·  Ctrl+W: erase word", Color::Rgb { r: 115, g: 205, b: 175 })?;

                let prompt_y = height.saturating_sub(3);
                write_at(&mut out, 2, prompt_y, "╭─ VYSH", Color::Rgb { r: 170, g: 130, b: 255 })?;

                let max_input = width.saturating_sub(12) as usize;
                let start_at = cursor_pos.saturating_sub(max_input.saturating_sub(1));
                let end_at = (start_at + max_input).min(input.len());
                let shown: String = input.iter().skip(start_at).take(end_at.saturating_sub(start_at)).collect();
                write_at(&mut out, 10, prompt_y, &shown, Color::Rgb { r: 235, g: 225, b: 250 })?;
                write_at(&mut out, 2, height.saturating_sub(1), &format!("{width}x{height}  ·  ATLAS PROMPT"), Color::Rgb { r: 90, g: 110, b: 135 })?;

                let visible_cursor = cursor_pos.saturating_sub(start_at).min(max_input);
                let cursor_x = 10u16.saturating_add(visible_cursor as u16).min(width.saturating_sub(1));
                queue!(out, cursor::MoveTo(cursor_x, prompt_y), cursor::Show)?;
                out.flush()?;

                if !event::poll(Duration::from_millis(200))? { continue; }
                let Event::Key(key) = event::read()? else { continue; };
                let control = key.modifiers.contains(KeyModifiers::CONTROL);
                match key.code {
                    KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c') if control => return Ok(()),
                    KeyCode::Enter => break,
                    KeyCode::Left => cursor_pos = cursor_pos.saturating_sub(1),
                    KeyCode::Right => cursor_pos = (cursor_pos + 1).min(input.len()),
                    KeyCode::Home => cursor_pos = 0,
                    KeyCode::End => cursor_pos = input.len(),
                    KeyCode::Backspace if cursor_pos > 0 => {
                        cursor_pos -= 1;
                        input.remove(cursor_pos);
                    }
                    KeyCode::Delete if cursor_pos < input.len() => {
                        input.remove(cursor_pos);
                    }
                    KeyCode::Char('a') if control => cursor_pos = 0,
                    KeyCode::Char('e') if control => cursor_pos = input.len(),
                    KeyCode::Char('u') if control => {
                        input.clear();
                        cursor_pos = 0;
                    }
                    KeyCode::Char('w') if control => {
                        while cursor_pos > 0 && input[cursor_pos - 1].is_whitespace() {
                            cursor_pos -= 1;
                            input.remove(cursor_pos);
                        }
                        while cursor_pos > 0 && !input[cursor_pos - 1].is_whitespace() {
                            cursor_pos -= 1;
                            input.remove(cursor_pos);
                        }
                    }
                    KeyCode::Char(ch) if !control && !key.modifiers.contains(KeyModifiers::ALT) => {
                        input.insert(cursor_pos, ch);
                        cursor_pos += 1;
                    }
                    KeyCode::Up if !history.is_empty() => {
                        if history_index == history.len() {
                            history_draft = input.iter().collect();
                        }
                        history_index = history_index.saturating_sub(1);
                        input = history[history_index].chars().collect();
                        cursor_pos = input.len();
                    }
                    KeyCode::Down if history_index < history.len() => {
                        history_index += 1;
                        let value = if history_index == history.len() {
                            history_draft.clone()
                        } else {
                            history[history_index].clone()
                        };
                        input = value.chars().collect();
                        cursor_pos = input.len();
                    }
                    _ => {}
                }
            }
        }

        let command: String = input.iter().collect::<String>().trim().to_owned();
        input.clear();
        cursor_pos = 0;
        history_index = history.len();
        history_draft.clear();
        if command.is_empty() { continue; }
        if command == "exit" || command == "quit" { return Ok(()); }
        if history.last() != Some(&command) {
            history.push(command.clone());
        }
        history_index = history.len();

        println!("\n  {} {}", crate::ansi::rgb("╭─ RUN", 100, 210, 255), crate::ansi::rgb(&command, 235, 220, 255));
        let started = Instant::now();
        execute_command(&command);
        let elapsed = started.elapsed();
        let status = std::env::var("VYSH_STATUS")
            .ok()
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0);
        let (symbol, label, color) = if status == 0 {
            ("✓", "completed", (115, 205, 175))
        } else {
            ("!", "exit status", (255, 165, 115))
        };
        println!(
            "  {} {} · {} · {:.2?}",
            crate::ansi::rgb("╰─", 100, 210, 255),
            crate::ansi::rgb(&format!("{symbol} {label}"), color.0, color.1, color.2),
            crate::ansi::rgb(&status.to_string(), 235, 220, 255),
            elapsed
        );
        println!();
    }
}

fn write_at(out: &mut impl Write, x: u16, y: u16, text: &str, color: Color) -> io::Result<()> {
    queue!(out, cursor::MoveTo(x, y), SetForegroundColor(color), Print(text), ResetColor)
}
