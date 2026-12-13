use std::time::Duration;

use crate::kaleidoscope::pixel;

use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};

const RAMP: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

struct App {
    running: bool,
    time: f64,
    speed: f64,
    paused: bool,
    slices: f64,
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let dx = x as f64 - area.width as f64 / 2.0;
            let dy = y as f64 * 2.0 - area.height as f64;

            let (color, light) = pixel(dx, dy, app.time, app.slices);
            let index = (light * RAMP.len() as f64) as usize;
            let index = index.min(RAMP.len() - 1);
            buffer[(x, y)].set_char(RAMP[index]).set_fg(color);
        }
    }
}

pub fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App {
        running: true,
        time: 0.0,
        speed: 1.0,
        paused: false,
        slices: 8.0,
    };

    while app.running {
        terminal.draw(|frame| draw(frame, &app))?;
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.running = false,
                    KeyCode::Right => app.slices += 1.0,
                    KeyCode::Left => app.slices -= 1.0,
                    KeyCode::Up => app.speed += 0.25,
                    KeyCode::Down => app.speed = (app.speed - 0.25).max(0.0),
                    KeyCode::Char(' ') => app.paused = !app.paused,
                    _ => {}
                }
            }
        }
        if !app.paused {
            app.time += 0.05 * app.speed;
        }
    }
    Ok(())
}
