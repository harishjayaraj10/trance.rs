use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::style::Color;

struct App {
    running: bool,
    tick: u64,
}

fn pixel(x: f64, y: f64, tick: u64) -> Color {
    let wave = ((x + y) * 0.1 + tick as f64 * 0.1).sin();
    let value = (wave + 1.0) / 2.0;
    Color::Rgb((value * 255.0) as u8, 0, 80)
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let top = pixel(x as f64, y as f64 * 2.0, app.tick);
            let bottom = pixel(x as f64, y as f64 * 2.0 + 1.0, app.tick);
            buffer[(x, y)].set_char('▀').set_fg(top).set_bg(bottom);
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
