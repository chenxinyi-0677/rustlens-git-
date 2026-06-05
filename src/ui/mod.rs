mod app;
mod widgets;

pub use app::App;

use crate::metrics::HealthReport;
use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame, Terminal,
};
use std::{io, panic};
use widgets::{render_code_smells, render_overview, render_recommendations, render_rust_metrics};

pub fn run(report: HealthReport) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let panic_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        let _ = reset_terminal();
        panic_hook(panic);
    }));

    let res = run_app(&mut terminal, report);
    reset_terminal()?;
    res
}

fn reset_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(
        io::stdout(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, report: HealthReport) -> Result<()> {
    let mut app = App::new(report);

    loop {
        terminal.draw(|f| draw(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('h') => app.next_tab(),
                KeyCode::Char('l') => app.prev_tab(),
                _ => {}
            }
        }
    }
}

fn draw(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(f.size());

    let title = Paragraph::new("🔬 RustLens - Rust 项目健康分析工具")
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    let tabs = Tabs::new(vec!["📊 概览", "🦀 Rust指标", "⚠️ 代码异味", "💡 建议"])
        .block(Block::default().borders(Borders::ALL))
        .select(app.current_tab);
    f.render_widget(tabs, chunks[1]);

    match app.current_tab {
        0 => render_overview(f, chunks[1], &app.report),
        1 => render_rust_metrics(f, chunks[1], &app.report),
        2 => render_code_smells(f, chunks[1], &app.report),
        3 => render_recommendations(f, chunks[1], &app.report),
        _ => {}
    }
}