use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{Block, Paragraph};

struct App {
    running: bool,
}

fn draw(frame: &mut Frame, app: &App) {}

pub fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App { running: true };

    while app.running {
        terminal.draw(|frame| draw(frame, &app))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => app.running = false,
                _ => {}
            }
        }
    }
    Ok(())
}
