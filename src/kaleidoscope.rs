use std::f64::consts::TAU;
use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::style::Color;

struct App {
    running: bool,
    time: f64,
    speed: f64,
    paused: bool,
    slices: f64,
}

pub fn pixel(dx: f64, dy: f64, time: f64, slices: f64) -> (Color, f64) {
    let radius = (dx * dx + dy * dy).sqrt();

    let angle = dy.atan2(dx) + time * 0.1;
    let slice = TAU / slices;
    let folded = (angle.rem_euclid(slice) - slice / 2.0).abs();

    let x = radius * folded.cos();
    let y = radius * folded.sin();

    let u = x * 0.16 + time * 0.31;
    let v = y * 0.16 + (time * 0.23).sin() * 2.0;

    let u2 = u + (v * 1.7 + time * 0.4).sin() * 1.2;
    let v2 = v + (u * 1.3 - time * 0.3).sin() * 1.2;

    let beads = (u2 * 2.6).sin() * (v2 * 2.6).sin();
    let shade = 0.5 + 0.5 * ((u2 - v2) * 1.9).sin();
    let light = (beads.abs() * 3.0).min(1.0) * (0.45 + 0.55 * shade);

    let hue = (u2.sin() + (v2 * 1.3).sin() + ((u2 + v2) * 0.7).sin()) * 0.2 + radius * 0.008
        - time * 0.02;

    let red = (0.5 + 0.5 * (TAU * hue).cos()) * light;
    let green = (0.5 + 0.5 * (TAU * (hue + 0.33)).cos()) * light;
    let blue = (0.5 + 0.5 * (TAU * (hue + 0.67)).cos()) * light;

    let color = Color::Rgb(
        (red * 255.0) as u8,
        (green * 255.0) as u8,
        (blue * 255.0) as u8,
    );

    (color, light)
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let dx = x as f64 - area.width as f64 / 2.0;
            let dy = y as f64 * 2.0 - area.height as f64;

            let (top, _) = pixel(dx, dy, app.time, app.slices);
            let (bottom, _) = pixel(dx, dy + 1.0, app.time, app.slices);
            buffer[(x, y)].set_char('▀').set_fg(top).set_bg(bottom);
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
