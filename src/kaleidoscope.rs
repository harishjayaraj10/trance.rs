use std::f64::consts::TAU;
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
    let time = tick as f64 * 0.05;
    let radius = (x * x + y * y).sqrt();

    let hue = radius * 0.2 - time * 0.1;

    let red = 0.5 + 0.5 * (TAU * hue).cos();
    let green = 0.5 + 0.5 * (TAU * (hue + 0.33)).cos();
    let blue = 0.5 + 0.5 * (TAU * (hue + 0.67)).cos();

    Color::Rgb(
        (red * 255.0) as u8,
        (green * 255.0) as u8,
        (blue * 255.0) as u8,
    )
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let dx = x as f64 - area.width as f64 / 2.0;
            let dy = y as f64 * 2.0 - area.height as f64;

            let top = pixel(dx, dy, app.tick);
            let bottom = pixel(dx, dy + 1.0, app.tick);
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
