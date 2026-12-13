mod kaleido_ascii;
mod kaleidoscope;

use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{Block, List, ListState, Paragraph};

struct App {
    running: bool,
    list_state: ListState,
}

fn draw(frame: &mut Frame, app: &mut App) {
    let title_block = Block::bordered().bold().fg(Color::Black).bg(Color::Cyan);
    let title_text = Paragraph::new("T R A N C E.rs")
        .block(title_block)
        .centered();

    let items = ["1-Kaleidoscope", "2-Kaleidoscope Ascii"];
    let list = List::new(items)
        .block(Block::bordered().title("Trance Viz List"))
        .highlight_symbol("=> ")
        .highlight_style(Style::new().reversed());

    let footer_block = Block::bordered()
        .dim()
        .title("Enter: Select | q/Esc: Quit | ↑/k: Up | ↓/j: Down")
        .title_alignment(Alignment::Center);

    let [top, middle, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .areas(frame.area());

    frame.render_widget(title_text, top);
    frame.render_stateful_widget(list, middle, &mut app.list_state);
    frame.render_widget(footer_block, footer);
}

fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App {
        running: true,
        list_state: ListState::default().with_selected(Some(0)),
    };

    while app.running {
        terminal.draw(|frame| draw(frame, &mut app))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => app.list_state.select_previous(),
                KeyCode::Down | KeyCode::Char('j') => app.list_state.select_next(),
                KeyCode::Char('q') | KeyCode::Esc => app.running = false,
                KeyCode::Enter => match app.list_state.selected() {
                    Some(0) => kaleidoscope::run(terminal)?,
                    Some(1) => kaleido_ascii::run(terminal)?,
                    _ => {}
                },
                _ => {}
            }
        }
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}
