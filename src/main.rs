use crossterm::{
    Command,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use serde::de::Visitor;
use std::time::Duration;
use std::{io, thread::spawn};

mod app;
mod desktop_entry;
mod fuzzy;
mod history;
mod launcher;
mod styles;
mod ui;

use app::App;
use ui::render_ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    //create app
    let mut app = App::new()?;

    //main loop
    let result = run_app(&mut terminal, &mut app);

    //cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|f| render_ui(f, app))?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if handle_key_event(app, key)? {
                    break;
                }
            }
        }

        if app.should_exit {
            break;
        }

        if let Some(command) = app.command_to_launch.take() {
            launch_command(&command)?;
            break;
        }
    }
    Ok(())
}

fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
    match (key.code, key.modifiers) {
        (KeyCode::Esc, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
            app.should_exit = true;
            return Ok(true);
        }
        (KeyCode::Down, _) | (KeyCode::Char('j'), KeyModifiers::CONTROL) => app.select_next(),
        (KeyCode::Up, _) | (KeyCode::Char('k'), KeyModifiers::CONTROL) => app.select_previous(),
        (KeyCode::Home, _) => app.select_first(),
        (KeyCode::End, _) => app.select_last(),

        (KeyCode::Enter, _) => app.launch_selected(),

        (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
            app.input_char(c);
        }
        (KeyCode::Backspace, _) => app.delete_char(),
        (KeyCode::Delete, _) => {
            app.input_query.clear();
            app.update_search();
        }
        _ => {}
    }
    Ok(false)
}

fn launch_command(command: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;

    let clean_command = command
        .replace("%u", "")
        .replace("%U", "")
        .replace("%f", "")
        .replace("%F", "")
        .replace("%i", "")
        .replace("%c", "")
        .replace("%k", "")
        .trim()
        .to_string();

    // Use setsid for proper detachment from terminal session
    let escaped = clean_command.replace("'", "'\\''");
    Command::new("setsid")
        .arg("sh")
        .arg("-c")
        .arg(format!("{} >/dev/null 2>&1 &", escaped))
        .spawn()?;

    std::thread::sleep(std::time::Duration::from_millis(100));
    Ok(())
}
