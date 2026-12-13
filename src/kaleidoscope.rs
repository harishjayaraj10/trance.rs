use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::style::Color;

struct App {
    running: bool,
    tick: u64,
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let wave = (x as f64 * 0.1 + app.tick as f64 * 0.1).sin();
            let value = (wave + 1.0) / 2.0;
            let color = Color::Rgb((value * 255.0) as u8, 0, 80);
            buffer[(x, y)].set_char(' ').set_bg(color);
        }
    }
}

pub fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App {
        running: true,
        tick: 0,
    };

    while app.running {
        terminal.draw(|frame| draw(frame, &app))?;
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.running = false,
                    _ => {}
                }
            }
        }
        app.tick += 1;
    }
    Ok(())
}
