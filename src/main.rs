//! Interactive demo for the Codex Micro widget.
//!
//! Keys: arrows / hjkl move the selection · Enter/Space activate (cycle agent
//! LED, dial level, joystick; flash command keys) · 1-6 jump to an agent key
//! and cycle it · q / Esc quit. Pass `--ascii` for the ASCII icon set.

use std::time::{Duration, Instant};

use codex_micro::{CodexMicro, CodexMicroWidget, NavDir, DEVICE_HEIGHT, DEVICE_WIDTH};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::{DefaultTerminal, Frame};

const FLASH: Duration = Duration::from_millis(150);
const TICK: Duration = Duration::from_millis(250);

struct App {
    device: CodexMicro,
    /// Deadline for clearing a momentary-press flash (the model itself holds
    /// no timing state).
    flash_until: Option<Instant>,
    ascii: bool,
    quit: bool,
}

fn main() -> std::io::Result<()> {
    let ascii = std::env::args().any(|a| a == "--ascii");
    let mut terminal = ratatui::init();
    let res = run(&mut terminal, ascii);
    ratatui::restore();
    res
}

fn run(terminal: &mut DefaultTerminal, ascii: bool) -> std::io::Result<()> {
    let mut app = App {
        device: CodexMicro::default(),
        flash_until: None,
        ascii,
        quit: false,
    };
    while !app.quit {
        terminal.draw(|frame| draw(frame, &mut app))?;
        let timeout = app
            .flash_until
            .map(|t| t.saturating_duration_since(Instant::now()))
            .unwrap_or(TICK)
            .min(TICK);
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut app, key);
                }
            }
        }
        if app.flash_until.is_some_and(|t| Instant::now() >= t) {
            app.device.clear_pressed();
            app.flash_until = None;
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => app.quit = true,
        KeyCode::Up | KeyCode::Char('k') => app.device.select_move(NavDir::Up),
        KeyCode::Down | KeyCode::Char('j') => app.device.select_move(NavDir::Down),
        KeyCode::Left | KeyCode::Char('h') => app.device.select_move(NavDir::Left),
        KeyCode::Right | KeyCode::Char('l') => app.device.select_move(NavDir::Right),
        KeyCode::Enter | KeyCode::Char(' ') => {
            if app.device.activate_selected() {
                app.flash_until = Some(Instant::now() + FLASH);
            }
        }
        KeyCode::Char(c @ '1'..='6') => {
            let idx = c as usize - '1' as usize;
            app.device.select_agent(idx);
            app.device.cycle_agent(idx);
        }
        _ => {}
    }
}

fn draw(frame: &mut Frame, app: &mut App) {
    let [device_row, status_row] =
        Layout::vertical([Constraint::Length(DEVICE_HEIGHT), Constraint::Length(1)])
            .flex(Flex::Center)
            .areas(frame.area());
    let [device_area] = Layout::horizontal([Constraint::Length(DEVICE_WIDTH)])
        .flex(Flex::Center)
        .areas(device_row);

    frame.render_stateful_widget(
        CodexMicroWidget::new().ascii(app.ascii),
        device_area,
        &mut app.device,
    );

    let status = format!(
        "{}   ·   arrows/hjkl move · Enter act · 1-6 agents · q quit",
        app.device.status_line()
    );
    frame.render_widget(
        Paragraph::new(status)
            .centered()
            .style(Style::new().fg(Color::Rgb(120, 120, 130))),
        status_row,
    );
}
