mod config;
mod game;
mod i18n;
mod keymap;
mod theme;
mod ui;

use anyhow::Result;
use config::AppConfig;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use game::Game;
use keymap::KeyStroke;
use ratatui::{backend::CrosstermBackend, layout::Rect, Terminal};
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
        let _ = execute!(
            self.terminal.backend_mut(),
            DisableMouseCapture,
            LeaveAlternateScreen
        );
        let _ = self.terminal.show_cursor();
    }
}

/// 让终端的鼠标捕获状态与游戏内的鼠标模式保持一致
fn sync_mouse_capture(terminal: &mut Terminal<CrosstermBackend<Stdout>>, captured: &mut bool, want: bool) {
    if *captured == want {
        return;
    }
    let result = if want {
        execute!(terminal.backend_mut(), EnableMouseCapture)
    } else {
        execute!(terminal.backend_mut(), DisableMouseCapture)
    };
    if result.is_ok() {
        *captured = want;
    }
}

fn main() -> Result<()> {
    let app_config = Arc::new(AppConfig::load_or_init("config.toml")?);
    let mut guard = TerminalGuard::new()?;
    let mut game = Game::new(app_config);

    let tick_rate = Duration::from_millis(250);
    let mut last_tick = Instant::now();
    let mut mouse_captured = false;

    loop {
        guard.terminal.draw(|f| ui::render(f, &game))?;
        sync_mouse_capture(&mut guard.terminal, &mut mouse_captured, game.mouse_enabled);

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
                Event::Mouse(mouse) => {
                    if game.mouse_enabled {
                        let size = guard.terminal.size()?;
                        let area = Rect::new(0, 0, size.width, size.height);
                        let target = ui::hit_test(&game, area, mouse.column, mouse.row);
                        match mouse.kind {
                            MouseEventKind::Down(button) => {
                                game.handle_mouse_click(target, button);
                            }
                            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                                game.handle_mouse_hover(target);
                            }
                            MouseEventKind::ScrollUp => game.handle_mouse_scroll(true),
                            MouseEventKind::ScrollDown => game.handle_mouse_scroll(false),
                            _ => {}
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
