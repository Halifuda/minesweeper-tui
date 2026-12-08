mod config;
mod game;
mod i18n;
mod keymap;
mod theme;
mod ui;

use anyhow::Result;
use config::AppConfig;
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use game::Game;
use keymap::KeyStroke;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io::{self, Stdout},
    sync::Arc,
    time::{Duration, Instant},
};

/// 确保无论正常退出还是中途报错，都会恢复终端原始模式与主屏幕缓冲区
struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn new() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err.into());
        }
        let backend = CrosstermBackend::new(stdout);
        match Terminal::new(backend) {
            Ok(terminal) => Ok(Self { terminal }),
            Err(err) => {
                let _ = disable_raw_mode();
                let mut out = io::stdout();
                let _ = execute!(out, LeaveAlternateScreen);
                Err(err.into())
            }
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}

fn main() -> Result<()> {
    let app_config = Arc::new(AppConfig::load_or_init("config.toml")?);
    let mut guard = TerminalGuard::new()?;
    let mut game = Game::new(app_config);

    let tick_rate = Duration::from_millis(250);
    let mut last_tick = Instant::now();

    loop {
        guard.terminal.draw(|f| ui::render(f, &game))?;

        if game.should_quit {
            break;
        }

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key_event) => {
                    if matches!(key_event.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                        if let Some(stroke) = KeyStroke::from_crossterm(key_event) {
                            game.handle_key(stroke);
                        }
                    }
                }
                Event::Resize(_, _) => {
                    // ratatui 会在下一帧 draw 时自动同步 SSH 窗口的新行列数
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            game.tick();
            last_tick = Instant::now();
        }
    }

    Ok(())
}
