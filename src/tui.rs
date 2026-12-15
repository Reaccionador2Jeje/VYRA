use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, stdout, Write};
use std::time::Duration;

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

const COMMANDS: &[(&str, &str, &str, &str)] = &[
    ("help", "Reference", "Show the complete VYSH command reference.", "help"),
    ("pwd", "Navigation", "Print the current working directory.", "pwd"),
    ("cd", "Navigation", "Change the current directory.", "cd"),
    ("ls", "Files", "List directory entries with VYSH styling.", "ls -la"),
    ("tree", "Files", "Display a directory as an ASCII tree.", "tree"),
    ("find", "Files", "Search directory trees by name or type.", "find ."),
    ("grep", "Text", "Search README.md for TODO markers.", "grep TODO README.md"),
    ("history", "Session", "Browse the saved command history.", "history"),
    ("alias", "Session", "Create and inspect command shortcuts.", "alias"),
    ("ps", "System", "Inspect processes on supported systems.", "ps"),
    ("free", "System", "Display memory information.", "free"),
    ("uptime", "System", "Display system uptime.", "uptime"),
    ("art", "Visual", "Render the built-in VYSH ASCII composition.", "art"),
    ("vaf FILE", "Visual", "Render the bundled VYSH Art Format example.", "vaf examples/welcome.vaf"),
    ("update", "System", "Update the VYSH installation.", "update"),
    ("version", "Reference", "Show the installed VYSH version.", "version"),
    ("clear", "Visual", "Clear the terminal display.", "clear"),
    ("whoami", "System", "Show the current account name.", "whoami"),
];

pub fn launch() -> io::Result<Option<String>> {
    let _screen = Screen::enter()?;
    let mut out = stdout();
    let mut selected = 0usize;
    let mut category = 0usize;
    let mut selected_command = None;
    let categories = ["All", "Navigation", "Files", "Text", "Session", "System", "Visual"];

    loop {
        let (width, height) = terminal::size()?;
        queue!(out, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        write_at(&mut out, 2, 1, "VYSH  /  COMMAND ATLAS", Color::Rgb { r: 100, g: 210, b: 255 })?;
        write_at(&mut out, 2, 2, "THE ART OF COMMAND  ·  terminal-native shell", Color::Rgb { r: 185, g: 145, b: 255 })?;
        write_at(&mut out, 2, 4, "← → category    ↑ ↓ select    Enter run command    Q return", Color::Rgb { r: 145, g: 160, b: 185 })?;

        let category_name = categories[category];
        let visible: Vec<_> = COMMANDS.iter().filter(|item| category_name == "All" || item.1 == category_name).collect();
        if selected >= visible.len() { selected = visible.len().saturating_sub(1); }
        let mut x = 2u16;
        for (index, name) in categories.iter().enumerate() {
            let color = if index == category { Color::Rgb { r: 255, g: 115, b: 195 } } else { Color::Rgb { r: 135, g: 150, b: 175 } };
            write_at(&mut out, x, 6, &format!("[ {name} ]"), color)?;
            x = x.saturating_add(name.len() as u16 + 5);
        }

        let list_height = height.saturating_sub(11) as usize;
        let start = selected.saturating_sub(list_height.saturating_sub(1));
        for (row, item) in visible.iter().enumerate().skip(start).take(list_height) {
            let y = 8 + (row - start) as u16;
            let active = row == selected;
            let marker = if active { "▶" } else { "│" };
            let color = if active { Color::Rgb { r: 255, g: 115, b: 195 } } else { Color::Rgb { r: 115, g: 205, b: 245 } };
            write_at(&mut out, 4, y, &format!("{marker}  {:<18} {}", item.0, item.1), color)?;
        }

        let selected_item = visible.get(selected).copied();
        if let Some(item) = selected_item {
            let panel_y = height.saturating_sub(4);
            write_at(&mut out, 2, panel_y, "╭─ COMMAND", Color::Rgb { r: 170, g: 130, b: 255 })?;
            write_at(&mut out, 4, panel_y.saturating_add(1), &format!("{}  ·  {}  →  {}", item.0, item.2, item.3), Color::Rgb { r: 210, g: 220, b: 235 })?;
        }
        write_at(&mut out, 2, height.saturating_sub(1), &format!("{width}x{height}  ·  VYSH COMMAND ATLAS"), Color::Rgb { r: 90, g: 110, b: 135 })?;
        out.flush()?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Up => selected = selected.saturating_sub(1),
                    KeyCode::Down => selected = (selected + 1).min(visible.len().saturating_sub(1)),
                    KeyCode::Left => { category = category.saturating_sub(1); selected = 0; }
                    KeyCode::Right => { category = (category + 1).min(categories.len() - 1); selected = 0; }
                    KeyCode::Enter => {
                        if let Some(item) = visible.get(selected) {
                            selected_command = Some(item.3.to_owned());
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(selected_command)
}

fn write_at(out: &mut impl Write, x: u16, y: u16, text: &str, color: Color) -> io::Result<()> {
    queue!(out, cursor::MoveTo(x, y), SetForegroundColor(color), Print(text), ResetColor)
}
