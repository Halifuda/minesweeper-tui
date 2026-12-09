use crate::config::AppConfig;
use crate::i18n::LocalePack;
use crate::keymap::{Action, KeyCode, KeyMap, KeyStroke, RebindMode};
use crossterm::event::MouseButton;
use crate::theme::ThemePack;
use rand::seq::SliceRandom;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 智能功能高亮边框的持续时间
const HIGHLIGHT_DURATION: Duration = Duration::from_millis(700);

pub const MIN_DIM: usize = 5;
pub const MAX_COLS: usize = 50;
pub const MAX_ROWS: usize = 35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    Hidden,
    Revealed,
    Flagged,
}

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub has_mine: bool,
    pub adj_mines: u8,
    pub state: CellState,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            has_mine: false,
            adj_mines: 0,
            state: CellState::Hidden,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayStatus {
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeducedKind {
    Safe,
    Mine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardConfigFocus {
    CycleLocale,
    CycleTheme,
    ToggleNoGuess,
    ToggleSmartAssist,
    ToggleNerdFont,
    PresetBeginner,
    PresetIntermediate,
    PresetExpert,
    CustomCols,
    CustomRows,
    CustomMines,
    Confirm,
    Help,
}

impl BoardConfigFocus {
    pub const ALL: [BoardConfigFocus; 13] = [
        BoardConfigFocus::CycleLocale,
        BoardConfigFocus::CycleTheme,
        BoardConfigFocus::ToggleNoGuess,
        BoardConfigFocus::ToggleSmartAssist,
        BoardConfigFocus::ToggleNerdFont,
        BoardConfigFocus::PresetBeginner,
        BoardConfigFocus::PresetIntermediate,
        BoardConfigFocus::PresetExpert,
        BoardConfigFocus::CustomCols,
        BoardConfigFocus::CustomRows,
        BoardConfigFocus::CustomMines,
        BoardConfigFocus::Confirm,
        BoardConfigFocus::Help,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }

    pub fn next(self) -> Self {
        let idx = (self.index() + 1) % Self::ALL.len();
        Self::ALL[idx]
    }

    pub fn prev(self) -> Self {
        let idx = (self.index() + Self::ALL.len() - 1) % Self::ALL.len();
        Self::ALL[idx]
    }
}

/// 智能功能触发的高亮类型，决定临时边框用哪种颜色
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightKind {
    /// 自动翻开（判定为安全）
    Reveal,
    /// 自动插旗（判定为雷）
    Flag,
    /// 智能保护（判定为雷，保持原有旗帜不变）
    Guard,
}

/// 一次性的临时高亮边框，到期后自动消失
#[derive(Debug, Clone, Copy)]
pub struct Highlight {
    pub r: usize,
    pub c: usize,
    pub kind: HighlightKind,
    pub expires_at: Instant,
}

/// 鼠标命中区域：棋盘格子、状态栏表情、设置表格行
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    Cell(usize, usize),
    Face,
    BoardConfigRow(usize),
    KeyConfigRow(usize),
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Board,
    BoardConfig {
        focus: BoardConfigFocus,
        cols: usize,
        rows: usize,
        mines: usize,
        fresh_digit_edit: bool,
    },
    KeyConfig {
        selected: usize,
        capturing: Option<RebindMode>,
        notice: Option<String>,
    },
    /// 帮助界面；origin 记录从哪个界面进来，返回时原样恢复
    Help {
        scroll: u16,
        origin: Box<Screen>,
    },
}

pub struct Game {
    pub config: Arc<AppConfig>,
    pub locale_idx: usize,
    pub theme_idx: usize,
    pub rows: usize,
    pub cols: usize,
    pub total_mines: usize,
    pub grid: Vec<Vec<Cell>>,
    pub cursor: (usize, usize),
    pub status: PlayStatus,
    pub exploded_at: Option<(usize, usize)>,
    pub screen: Screen,
    pub keymap: KeyMap,
    pub started_at: Option<Instant>,
    pub elapsed_secs: u64,
    pub should_quit: bool,
    pub no_guess: bool,
    pub smart_assist: bool,
    pub nerd_font: bool,
    pub mouse_enabled: bool,
    pub status_notice: Option<String>,
    pub highlights: Vec<Highlight>,
}

impl Game {
    pub fn new(config: Arc<AppConfig>) -> Self {
        let locale_idx = config.i18n.default_idx;
        let theme_idx = config.themes.default_idx;
        let cols = config.general.default_cols.clamp(MIN_DIM, MAX_COLS);
        let rows = config.general.default_rows.clamp(MIN_DIM, MAX_ROWS);
        let max_mines = (rows * cols).saturating_sub(9).max(1);
        let total_mines = config.general.default_mines.clamp(1, max_mines);
        let no_guess = config.general.default_no_guess;
        let smart_assist = config.general.default_smart_assist;
        let nerd_font = config.general.default_nerd_font;
        let mouse_enabled = config.general.enable_mouse;
        let keymap = KeyMap::from_config(&config.keymap);

        let mut game = Self {
            config,
            locale_idx,
            theme_idx,
            rows,
            cols,
            total_mines,
            grid: vec![vec![Cell::default(); cols]; rows],
            cursor: (rows / 2, cols / 2),
            status: PlayStatus::Ready,
            exploded_at: None,
            screen: Screen::Board,
            keymap,
            started_at: None,
            elapsed_secs: 0,
            should_quit: false,
            no_guess,
            smart_assist,
            nerd_font,
            mouse_enabled,
            status_notice: None,
            highlights: Vec::new(),
        };
        game.reset();
        game
    }

    pub fn locale(&self) -> &LocalePack {
        self.config.i18n.get(self.locale_idx)
    }

    pub fn theme(&self) -> &ThemePack {
        self.config.themes.get(self.theme_idx)
    }

    pub fn reset(&mut self) {
        self.grid = vec![vec![Cell::default(); self.cols]; self.rows];
        self.status = PlayStatus::Ready;
        self.exploded_at = None;
        self.started_at = None;
        self.elapsed_secs = 0;
        self.status_notice = None;
        self.highlights.clear();
    }

    pub fn apply_board_size(&mut self, rows: usize, cols: usize, mines: usize) {
        let clamped_cols = cols.clamp(MIN_DIM, MAX_COLS);
        let clamped_rows = rows.clamp(MIN_DIM, MAX_ROWS);
        let max_mines = (clamped_rows * clamped_cols).saturating_sub(9).max(1);
        let clamped_mines = mines.clamp(1, max_mines);

        self.cols = clamped_cols;
        self.rows = clamped_rows;
        self.total_mines = clamped_mines;
        self.cursor = (clamped_rows / 2, clamped_cols / 2);
        self.reset();
    }

    pub fn tick(&mut self) {
        if self.status == PlayStatus::Playing {
            if let Some(start) = self.started_at {
                self.elapsed_secs = start.elapsed().as_secs();
            }
        }
        let now = Instant::now();
        self.highlights.retain(|h| h.expires_at > now);
    }

    /// 当前仍在有效期的高亮边框
    pub fn active_highlights(&self) -> impl Iterator<Item = (usize, usize, HighlightKind)> + '_ {
        let now = Instant::now();
        self.highlights
            .iter()
            .filter(move |h| h.expires_at > now)
            .map(|h| (h.r, h.c, h.kind))
    }

    fn push_highlight(&mut self, r: usize, c: usize, kind: HighlightKind) {
        self.highlights.retain(|h| !(h.r == r && h.c == c));
        self.highlights.push(Highlight {
            r,
            c,
            kind,
            expires_at: Instant::now() + HIGHLIGHT_DURATION,
        });
    }

    fn snapshot_states(&self) -> Vec<Vec<CellState>> {
        self.grid
            .iter()
            .map(|row| row.iter().map(|cell| cell.state).collect())
            .collect()
    }

    /// 对比操作前后的局面，给所有状态发生变化的格子加高亮：
    /// 变成旗帜记为插旗类，变成已翻开记为翻开类
    fn highlight_changes(&mut self, before: &[Vec<CellState>]) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                let old = before[r][c];
                let new = self.grid[r][c].state;
                if old == new {
                    continue;
                }
                let kind = match new {
                    CellState::Flagged => HighlightKind::Flag,
                    CellState::Revealed => HighlightKind::Reveal,
                    CellState::Hidden => continue,
                };
                self.push_highlight(r, c, kind);
            }
        }
    }

    pub fn flags_placed(&self) -> usize {
        self.grid
            .iter()
            .flatten()
            .filter(|c| c.state == CellState::Flagged)
            .count()
    }

    pub fn handle_key(&mut self, key: KeyStroke) {
        let mut need_reset = false;
        let mut open_help = false;
        let mut close_help = false;
        let mut apply_params: Option<(usize, usize, usize)> = None;
        let loc = self.config.i18n.get(self.locale_idx);
        let msgs = &loc.strings;

        match &mut self.screen {
            Screen::KeyConfig {
                selected,
                capturing,
                notice,
            } => {
                if let Some(mode) = *capturing {
                    let target = Action::ALL[*selected];
                    *capturing = None;
                    let key_str = key.to_string();
                    let formatted = match mode {
                        RebindMode::Replace => {
                            let displaced = self.keymap.rebind(target, key);
                            match displaced {
                                Some(old) => loc.fmt(
                                    &msgs.keymap_rebound_fmt,
                                    &[
                                        ("action", target.label(msgs)),
                                        ("key", &key_str),
                                        ("old_action", old.label(msgs)),
                                    ],
                                ),
                                None => loc.fmt(
                                    &msgs.keymap_bound_fmt,
                                    &[("action", target.label(msgs)), ("key", &key_str)],
                                ),
                            }
                        }
                        RebindMode::Add => match self.keymap.add(target, key) {
                            Some(owner) => loc.fmt(
                                &msgs.keymap_add_conflict_fmt,
                                &[("key", &key_str), ("action", owner.label(msgs))],
                            ),
                            None => loc.fmt(
                                &msgs.keymap_added_fmt,
                                &[("action", target.label(msgs)), ("key", &key_str)],
                            ),
                        },
                    };
                    *notice = Some(formatted);
                    return;
                }

                match key.code {
                    KeyCode::Esc => {
                        self.screen = Screen::Board;
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        *selected = selected.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *selected + 1 < Action::ALL.len() {
                            *selected += 1;
                        }
                    }
                    KeyCode::Enter | KeyCode::Space => {
                        *capturing = Some(RebindMode::Replace);
                        *notice = Some(msgs.keymap_capturing.clone());
                    }
                    KeyCode::Char('a') => {
                        *capturing = Some(RebindMode::Add);
                        *notice = Some(msgs.keymap_capturing_add.clone());
                    }
                    KeyCode::Char('?') => {
                        open_help = true;
                    }
                    _ => {}
                }
            }
            Screen::Help { scroll, .. } => match key.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Space | KeyCode::Char('q') => {
                    close_help = true;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *scroll = scroll.saturating_add(1);
                }
                _ => {}
            },
            Screen::BoardConfig {
                focus,
                cols,
                rows,
                mines,
                fresh_digit_edit,
            } => match key.code {
                KeyCode::Esc => {
                    self.screen = Screen::Board;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *focus = focus.prev();
                    *fresh_digit_edit = true;
                }
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                    *focus = focus.next();
                    *fresh_digit_edit = true;
                }
                KeyCode::Left | KeyCode::Char('h') => {
                    match focus {
                        BoardConfigFocus::CycleLocale => {
                            self.locale_idx = self.config.i18n.prev_idx(self.locale_idx);
                        }
                        BoardConfigFocus::CycleTheme => {
                            self.theme_idx = self.config.themes.prev_idx(self.theme_idx);
                        }
                        BoardConfigFocus::ToggleNoGuess => {
                            self.no_guess = !self.no_guess;
                            need_reset = true;
                        }
                        BoardConfigFocus::ToggleSmartAssist => {
                            self.smart_assist = !self.smart_assist;
                        }
                        BoardConfigFocus::ToggleNerdFont => {
                            self.nerd_font = !self.nerd_font;
                        }
                        BoardConfigFocus::CustomCols => {
                            *cols = cols.saturating_sub(1).max(MIN_DIM);
                        }
                        BoardConfigFocus::CustomRows => {
                            *rows = rows.saturating_sub(1).max(MIN_DIM);
                        }
                        BoardConfigFocus::CustomMines => {
                            *mines = mines.saturating_sub(1).max(1);
                        }
                        _ => {}
                    }
                    let max_m = (*cols * *rows).saturating_sub(9).max(1);
                    if *mines > max_m {
                        *mines = max_m;
                    }
                    *fresh_digit_edit = true;
                }
                KeyCode::Right | KeyCode::Char('l') => {
                    match focus {
                        BoardConfigFocus::CycleLocale => {
                            self.locale_idx = self.config.i18n.next_idx(self.locale_idx);
                        }
                        BoardConfigFocus::CycleTheme => {
                            self.theme_idx = self.config.themes.next_idx(self.theme_idx);
                        }
                        BoardConfigFocus::ToggleNoGuess => {
                            self.no_guess = !self.no_guess;
                            need_reset = true;
                        }
                        BoardConfigFocus::ToggleSmartAssist => {
                            self.smart_assist = !self.smart_assist;
                        }
                        BoardConfigFocus::ToggleNerdFont => {
                            self.nerd_font = !self.nerd_font;
                        }
                        BoardConfigFocus::CustomCols => {
                            *cols = (*cols + 1).min(MAX_COLS);
                        }
                        BoardConfigFocus::CustomRows => {
                            *rows = (*rows + 1).min(MAX_ROWS);
                        }
                        BoardConfigFocus::CustomMines => {
                            let max_m = (*cols * *rows).saturating_sub(9).max(1);
                            *mines = (*mines + 1).min(max_m);
                        }
                        _ => {}
                    }
                    *fresh_digit_edit = true;
                }
                KeyCode::Char(d @ '0'..='9') => {
                    let digit = (d as u8 - b'0') as usize;
                    let target_val = match focus {
                        BoardConfigFocus::CustomCols => Some(cols),
                        BoardConfigFocus::CustomRows => Some(rows),
                        BoardConfigFocus::CustomMines => Some(mines),
                        _ => None,
                    };
                    if let Some(val) = target_val {
                        if *fresh_digit_edit {
                            *val = digit;
                            *fresh_digit_edit = false;
                        } else {
                            *val = val.saturating_mul(10).saturating_add(digit).min(999);
                        }
                    }
                }
                KeyCode::Backspace => {
                    let target_val = match focus {
                        BoardConfigFocus::CustomCols => Some(cols),
                        BoardConfigFocus::CustomRows => Some(rows),
                        BoardConfigFocus::CustomMines => Some(mines),
                        _ => None,
                    };
                    if let Some(val) = target_val {
                        *val /= 10;
                        *fresh_digit_edit = false;
                    }
                }
                KeyCode::Enter | KeyCode::Space => match *focus {
                    BoardConfigFocus::CycleLocale => {
                        self.locale_idx = self.config.i18n.next_idx(self.locale_idx);
                    }
                    BoardConfigFocus::CycleTheme => {
                        self.theme_idx = self.config.themes.next_idx(self.theme_idx);
                    }
                    BoardConfigFocus::ToggleNoGuess => {
                        self.no_guess = !self.no_guess;
                        need_reset = true;
                    }
                    BoardConfigFocus::ToggleSmartAssist => {
                        self.smart_assist = !self.smart_assist;
                    }
                    BoardConfigFocus::ToggleNerdFont => {
                        self.nerd_font = !self.nerd_font;
                    }
                    BoardConfigFocus::PresetBeginner => {
                        apply_params = Some((9, 9, 10));
                        self.screen = Screen::Board;
                    }
                    BoardConfigFocus::PresetIntermediate => {
                        apply_params = Some((16, 16, 40));
                        self.screen = Screen::Board;
                    }
                    BoardConfigFocus::PresetExpert => {
                        apply_params = Some((16, 30, 99));
                        self.screen = Screen::Board;
                    }
                    BoardConfigFocus::CustomCols
                    | BoardConfigFocus::CustomRows
                    | BoardConfigFocus::CustomMines
                    | BoardConfigFocus::Confirm => {
                        apply_params = Some((*rows, *cols, *mines));
                        self.screen = Screen::Board;
                    }
                    BoardConfigFocus::Help => {
                        open_help = true;
                    }
                },
                _ => {}
            },
            Screen::Board => {
                let Some(action) = self.keymap.resolve(key) else {
                    return;
                };
                self.dispatch_action(action);
            }
        }

        if open_help {
            self.open_help();
        } else if close_help {
            self.close_help();
        } else if let Some((new_rows, new_cols, new_mines)) = apply_params {
            self.apply_board_size(new_rows, new_cols, new_mines);
        } else if need_reset {
            self.reset();
        }
    }

    /// 进入帮助界面，并记住来源界面以便原样返回
    fn open_help(&mut self) {
        let origin = std::mem::replace(
            &mut self.screen,
            Screen::Help {
                scroll: 0,
                origin: Box::new(Screen::Board),
            },
        );
        if let Screen::Help { origin: slot, .. } = &mut self.screen {
            *slot = Box::new(origin);
        }
    }

    fn close_help(&mut self) {
        if let Screen::Help { origin, .. } = std::mem::replace(&mut self.screen, Screen::Board) {
            self.screen = *origin;
        }
    }

    /// 鼠标悬停：仅在棋盘界面把键盘光标跟随到指针所在格子
    pub fn handle_mouse_hover(&mut self, target: HitTarget) {
        if self.screen == Screen::Board {
            if let HitTarget::Cell(r, c) = target {
                self.cursor = (r, c);
            }
        }
    }

    /// 鼠标点击：左键翻开（已翻开则和弦）、右键插旗、中键和弦；点击表情重开；
    /// 设置界面点击行选中，再次点击已选中行等同回车
    pub fn handle_mouse_click(&mut self, target: HitTarget, button: MouseButton) {
        let mut pending_key: Option<KeyStroke> = None;

        // 帮助界面里任意点击都返回
        if matches!(self.screen, Screen::Help { .. }) {
            self.close_help();
            return;
        }

        match target {
            HitTarget::Cell(r, c) => {
                if self.screen == Screen::Board {
                    self.cursor = (r, c);
                    let action = match button {
                        MouseButton::Left => Action::Reveal,
                        MouseButton::Right => Action::ToggleFlag,
                        MouseButton::Middle => Action::Chord,
                    };
                    self.dispatch_action(action);
                }
            }
            HitTarget::Face => {
                if self.screen == Screen::Board && button == MouseButton::Left {
                    self.dispatch_action(Action::Restart);
                }
            }
            HitTarget::BoardConfigRow(idx) => {
                if let Screen::BoardConfig {
                    focus,
                    fresh_digit_edit,
                    ..
                } = &mut self.screen
                {
                    if idx < BoardConfigFocus::ALL.len() {
                        let already = focus.index() == idx;
                        *focus = BoardConfigFocus::ALL[idx];
                        *fresh_digit_edit = true;
                        if already && button == MouseButton::Left {
                            pending_key = Some(KeyStroke::plain(KeyCode::Enter));
                        }
                    }
                }
            }
            HitTarget::KeyConfigRow(idx) => {
                let replace_hint = self.locale().strings.keymap_capturing.clone();
                let add_hint = self.locale().strings.keymap_capturing_add.clone();
                if let Screen::KeyConfig {
                    selected,
                    capturing,
                    notice,
                } = &mut self.screen
                {
                    if capturing.is_none() && idx < Action::ALL.len() {
                        let already = *selected == idx;
                        *selected = idx;
                        // 左键重新点击已选中行 = 替换改键，右键 = 追加按键
                        if already {
                            match button {
                                MouseButton::Left => {
                                    *capturing = Some(RebindMode::Replace);
                                    *notice = Some(replace_hint);
                                }
                                MouseButton::Right => {
                                    *capturing = Some(RebindMode::Add);
                                    *notice = Some(add_hint);
                                }
                                MouseButton::Middle => {}
                            }
                        }
                    }
                }
            }
            HitTarget::None => {}
        }

        if let Some(key) = pending_key {
            self.handle_key(key);
        }
    }

    /// 滚轮：棋盘上移动光标，设置界面上下移动选中行，帮助界面滚动正文
    pub fn handle_mouse_scroll(&mut self, up: bool) {
        if let Screen::Help { scroll, .. } = &mut self.screen {
            *scroll = if up {
                scroll.saturating_sub(1)
            } else {
                scroll.saturating_add(1)
            };
            return;
        }
        if self.screen == Screen::Board {
            let action = if up { Action::MoveUp } else { Action::MoveDown };
            self.dispatch_action(action);
        } else {
            let code = if up { KeyCode::Up } else { KeyCode::Down };
            self.handle_key(KeyStroke::plain(code));
        }
    }

    fn dispatch_action(&mut self, action: Action) {
        let (r, c) = self.cursor;
        match action {
            Action::Quit => self.should_quit = true,
            Action::Restart => self.reset(),
            Action::ToggleNoGuess => {
                self.no_guess = !self.no_guess;
                self.reset();
                let msgs = &self.locale().strings;
                self.status_notice = Some(if self.no_guess {
                    msgs.notice_no_guess_on.clone()
                } else {
                    msgs.notice_no_guess_off.clone()
                });
            }
            Action::ToggleSmartAssist => {
                self.smart_assist = !self.smart_assist;
                let msgs = &self.locale().strings;
                self.status_notice = Some(if self.smart_assist {
                    msgs.notice_smart_on.clone()
                } else {
                    msgs.notice_smart_off.clone()
                });
            }
            Action::ToggleNerdFont => {
                self.nerd_font = !self.nerd_font;
                let msgs = &self.locale().strings;
                self.status_notice = Some(if self.nerd_font {
                    msgs.notice_nerd_on.clone()
                } else {
                    msgs.notice_nerd_off.clone()
                });
            }
            Action::ToggleMouse => {
                self.mouse_enabled = !self.mouse_enabled;
                let msgs = &self.locale().strings;
                self.status_notice = Some(if self.mouse_enabled {
                    msgs.notice_mouse_on.clone()
                } else {
                    msgs.notice_mouse_off.clone()
                });
            }
            Action::CycleLocale => {
                self.locale_idx = self.config.i18n.next_idx(self.locale_idx);
                let loc = self.locale();
                let notice = loc.fmt(
                    &loc.strings.notice_locale_changed_fmt,
                    &[("name", &loc.meta.name), ("code", &loc.meta.code)],
                );
                self.status_notice = Some(notice);
            }
            Action::CycleTheme => {
                self.theme_idx = self.config.themes.next_idx(self.theme_idx);
                let loc = self.locale();
                let thm = self.theme();
                let notice = loc.fmt(
                    &loc.strings.notice_theme_changed_fmt,
                    &[("name", &thm.meta.name), ("id", &thm.meta.id)],
                );
                self.status_notice = Some(notice);
            }
            Action::OpenBoardConfig => {
                self.screen = Screen::BoardConfig {
                    focus: BoardConfigFocus::CycleLocale,
                    cols: self.cols,
                    rows: self.rows,
                    mines: self.total_mines,
                    fresh_digit_edit: true,
                };
            }
            Action::OpenKeymap => {
                self.screen = Screen::KeyConfig {
                    selected: 0,
                    capturing: None,
                    notice: None,
                };
            }
            Action::MoveUp => {
                self.cursor.0 = r.saturating_sub(1);
                self.status_notice = None;
            }
            Action::MoveDown => {
                if r + 1 < self.rows {
                    self.cursor.0 += 1;
                }
                self.status_notice = None;
            }
            Action::MoveLeft => {
                self.cursor.1 = c.saturating_sub(1);
                self.status_notice = None;
            }
            Action::MoveRight => {
                if c + 1 < self.cols {
                    self.cursor.1 += 1;
                }
                self.status_notice = None;
            }
            Action::ToggleFlag => {
                if !matches!(self.status, PlayStatus::Ready | PlayStatus::Playing) {
                    return;
                }
                self.status_notice = None;

                if self.smart_assist && self.status == PlayStatus::Playing {
                    // 对已翻开的数字按插旗：周围 hidden 格若全部可确定，则一次性批量展开/插旗
                    if self.grid[r][c].state == CellState::Revealed {
                        if self.grid[r][c].adj_mines > 0 {
                            self.bulk_resolve_around(r, c);
                        }
                        return;
                    }
                    let deduced = if self.grid[r][c].state == CellState::Flagged {
                        self.deduce_flagged_cell(r, c)
                    } else {
                        self.deduce_local_cell(r, c)
                    };
                    if let Some(fixed) = deduced {
                        match (self.grid[r][c].state, fixed) {
                            (CellState::Hidden, DeducedKind::Safe) => {
                                let before = self.snapshot_states();
                                self.reveal_cell(r, c);
                                self.highlight_changes(&before);
                                return;
                            }
                            (CellState::Flagged, DeducedKind::Mine) => {
                                self.push_highlight(r, c, HighlightKind::Guard);
                                return;
                            }
                            _ => {}
                        }
                    }
                }

                let cell = &mut self.grid[r][c];
                cell.state = match cell.state {
                    CellState::Hidden => CellState::Flagged,
                    CellState::Flagged => CellState::Hidden,
                    CellState::Revealed => CellState::Revealed,
                };
            }
            Action::Reveal => {
                if self.status == PlayStatus::Ready {
                    self.generate_board(r, c);
                    self.status = PlayStatus::Playing;
                    self.started_at = Some(Instant::now());
                }
                if self.status != PlayStatus::Playing {
                    return;
                }
                self.status_notice = None;

                if self.grid[r][c].state == CellState::Revealed {
                    self.chord_cell(r, c);
                    return;
                }

                // 智能辅助：对已正确插旗的格子按翻开，等同于对它周围一圈数字格做和弦
                if self.grid[r][c].state == CellState::Flagged {
                    if self.smart_assist && self.grid[r][c].has_mine {
                        self.chord_around_flag(r, c);
                    }
                    return;
                }

                if self.smart_assist && self.grid[r][c].state == CellState::Hidden {
                    if let Some(DeducedKind::Mine) = self.deduce_local_cell(r, c) {
                        self.grid[r][c].state = CellState::Flagged;
                        self.push_highlight(r, c, HighlightKind::Flag);
                        return;
                    }
                }

                self.reveal_cell(r, c);
            }
            Action::Chord => {
                if self.status == PlayStatus::Playing {
                    self.status_notice = None;
                    self.chord_cell(r, c);
                }
            }
        }
    }

    /// 对已正确插旗的格子按翻开：对其周围一圈已翻开的数字格做「满旗和弦」。
    /// 只对已经正确标完旗的数字生效——周围还有未插旗的雷、或存在标错的旗时，
    /// 该数字保持原样不做任何事。不写状态提示。
    fn chord_around_flag(&mut self, r: usize, c: usize) {
        let before = self.snapshot_states();
        for (nr, nc) in self.neighbors(r, c) {
            if self.status != PlayStatus::Playing {
                break;
            }
            let cell = self.grid[nr][nc];
            if cell.state != CellState::Revealed || cell.adj_mines == 0 {
                continue;
            }

            // 该数字周围必须：所有雷都已插旗，且没有任何标错的旗
            let fully_flagged = self.neighbors(nr, nc).into_iter().all(|(ar, ac)| {
                let n = self.grid[ar][ac];
                if n.state == CellState::Flagged {
                    n.has_mine
                } else {
                    !n.has_mine
                }
            });
            if fully_flagged {
                self.chord_cell(nr, nc);
            }
        }
        self.highlight_changes(&before);
    }

    /// 数字格批量处理：只有当周围所有 hidden 格都能被局部推理确定时，
    /// 才一次性把确定为雷的插旗、确定为安全的翻开；否则不做任何改动。
    /// 不写状态提示，避免频繁触发时底栏不断变化
    fn bulk_resolve_around(&mut self, r: usize, c: usize) {
        let hidden: Vec<(usize, usize)> = self
            .neighbors(r, c)
            .into_iter()
            .filter(|&(nr, nc)| self.grid[nr][nc].state == CellState::Hidden)
            .collect();
        if hidden.is_empty() {
            return;
        }

        // 先在未改动的局面上完成全部推理，再统一落地
        let mut plan: Vec<((usize, usize), DeducedKind)> = Vec::with_capacity(hidden.len());
        for &(nr, nc) in &hidden {
            match self.deduce_local_cell(nr, nc) {
                Some(kind) => plan.push(((nr, nc), kind)),
                None => return,
            }
        }

        let before = self.snapshot_states();
        for ((nr, nc), kind) in plan {
            if self.grid[nr][nc].state != CellState::Hidden {
                continue;
            }
            match kind {
                DeducedKind::Mine => self.grid[nr][nc].state = CellState::Flagged,
                DeducedKind::Safe => {
                    self.reveal_cell(nr, nc);
                    if self.status != PlayStatus::Playing {
                        break;
                    }
                }
            }
        }
        self.highlight_changes(&before);
    }

    fn deduce_local_cell(&self, target_r: usize, target_c: usize) -> Option<DeducedKind> {
        self.deduce_in_grid(&self.grid, target_r, target_c)
    }

    /// 已插旗的格子不会作为「未知格」参与推理，这里临时把它当作 hidden 重新推理，
    /// 用来判断这面旗是否已被逻辑确定为雷（不直接读取真实雷位）
    fn deduce_flagged_cell(&self, target_r: usize, target_c: usize) -> Option<DeducedKind> {
        let mut grid = self.grid.clone();
        grid[target_r][target_c].state = CellState::Hidden;
        self.deduce_in_grid(&grid, target_r, target_c)
    }

    fn deduce_in_grid(
        &self,
        grid: &[Vec<Cell>],
        target_r: usize,
        target_c: usize,
    ) -> Option<DeducedKind> {
        let mut local_clues = Vec::new();
        for dr in -2isize..=2 {
            for dc in -2isize..=2 {
                let nr = target_r as isize + dr;
                let nc = target_c as isize + dc;
                if nr >= 0 && nr < self.rows as isize && nc >= 0 && nc < self.cols as isize {
                    let (ur, uc) = (nr as usize, nc as usize);
                    let cell = grid[ur][uc];
                    if cell.state == CellState::Revealed && cell.adj_mines > 0 {
                        local_clues.push((ur, uc));
                    }
                }
            }
        }
        if local_clues.is_empty() {
            return None;
        }

        let mut known: HashMap<(usize, usize), DeducedKind> = HashMap::new();

        loop {
            let mut progress = false;
            let mut constraints: Vec<(Vec<(usize, usize)>, i32)> = Vec::new();

            for &(cr, cc) in &local_clues {
                let mut rem_mines = grid[cr][cc].adj_mines as i32;
                let mut unknowns = Vec::new();

                for (nr, nc) in self.neighbors(cr, cc) {
                    match grid[nr][nc].state {
                        CellState::Revealed => {}
                        CellState::Flagged => rem_mines -= 1,
                        CellState::Hidden => match known.get(&(nr, nc)) {
                            Some(DeducedKind::Mine) => rem_mines -= 1,
                            Some(DeducedKind::Safe) => {}
                            None => unknowns.push((nr, nc)),
                        },
                    }
                }

                if rem_mines < 0 || rem_mines > unknowns.len() as i32 {
                    return None;
                }

                if unknowns.is_empty() {
                    continue;
                }

                if rem_mines == 0 {
                    for pos in unknowns {
                        if known.insert(pos, DeducedKind::Safe).is_none() {
                            progress = true;
                        }
                    }
                } else if rem_mines == unknowns.len() as i32 {
                    for pos in unknowns {
                        if known.insert(pos, DeducedKind::Mine).is_none() {
                            progress = true;
                        }
                    }
                } else {
                    unknowns.sort_unstable();
                    constraints.push((unknowns, rem_mines));
                }
            }

            if let Some(&res) = known.get(&(target_r, target_c)) {
                return Some(self.verify_deduced_with_truth(target_r, target_c, res)?);
            }

            for i in 0..constraints.len() {
                for j in (i + 1)..constraints.len() {
                    let (ref u1, m1) = constraints[i];
                    let (ref u2, m2) = constraints[j];

                    let d1: Vec<(usize, usize)> =
                        u1.iter().filter(|p| !u2.contains(p)).copied().collect();
                    let d2: Vec<(usize, usize)> =
                        u2.iter().filter(|p| !u1.contains(p)).copied().collect();

                    if d1.len() == u1.len() {
                        continue;
                    }

                    if m2 >= m1 && (m2 - m1) == d2.len() as i32 {
                        for pos in d2 {
                            if known.insert(pos, DeducedKind::Mine).is_none() {
                                progress = true;
                            }
                        }
                        for pos in d1 {
                            if known.insert(pos, DeducedKind::Safe).is_none() {
                                progress = true;
                            }
                        }
                    } else if m1 >= m2 && (m1 - m2) == d1.len() as i32 {
                        for pos in d1 {
                            if known.insert(pos, DeducedKind::Mine).is_none() {
                                progress = true;
                            }
                        }
                        for pos in d2 {
                            if known.insert(pos, DeducedKind::Safe).is_none() {
                                progress = true;
                            }
                        }
                    }
                }
            }

            if let Some(&res) = known.get(&(target_r, target_c)) {
                return Some(self.verify_deduced_with_truth(target_r, target_c, res)?);
            }

            if !progress {
                break;
            }
        }

        None
    }

    fn verify_deduced_with_truth(
        &self,
        r: usize,
        c: usize,
        deduced: DeducedKind,
    ) -> Option<DeducedKind> {
        let actual_mine = self.grid[r][c].has_mine;
        match (deduced, actual_mine) {
            (DeducedKind::Mine, true) => Some(DeducedKind::Mine),
            (DeducedKind::Safe, false) => Some(DeducedKind::Safe),
            _ => None,
        }
    }

    fn generate_board(&mut self, safe_r: usize, safe_c: usize) {
        let mut base_candidates = Vec::with_capacity(self.rows * self.cols);
        for r in 0..self.rows {
            for c in 0..self.cols {
                if r.abs_diff(safe_r) <= 1 && c.abs_diff(safe_c) <= 1 {
                    continue;
                }
                base_candidates.push((r, c));
            }
        }

        let total_cells = self.rows * self.cols;
        let safe_cells = total_cells.saturating_sub(self.total_mines);
        let density = self.total_mines as f64 / total_cells as f64;
        let ratio = if density <= 0.14 {
            0.25
        } else if density <= 0.18 {
            0.16
        } else if density <= 0.22 {
            0.10
        } else {
            0.05
        };
        let target_opened = ((safe_cells as f64 * ratio).round() as usize)
            .max(12)
            .min(safe_cells);

        let mut rng = rand::thread_rng();
        let max_samples = if self.no_guess { 160 } else { 48 };

        let mut best_grid: Option<Vec<Vec<Cell>>> = None;
        let mut best_score = (false, 0usize, 0usize);

        for _ in 0..max_samples {
            base_candidates.shuffle(&mut rng);
            let trial = self.build_trial_grid(&base_candidates);
            let opened = self.simulate_open_count(&trial, safe_r, safe_c);

            if !self.no_guess {
                let score = (false, opened, opened);
                if score > best_score {
                    best_score = score;
                    best_grid = Some(trial);
                }
                if opened >= target_opened {
                    break;
                }
            } else {
                let (solvable, solved_count) = self.evaluate_solvability(&trial, safe_r, safe_c);
                let score = (solvable, solved_count, opened);
                if score > best_score {
                    best_score = score;
                    best_grid = Some(trial);
                }
                if solvable && opened >= target_opened {
                    break;
                }
            }
        }

        if self.no_guess && !best_score.0 {
            if let Some(mut grid) = best_grid.take() {
                for _ in 0..90 {
                    let (solvable, cur_solved) = self.evaluate_solvability(&grid, safe_r, safe_c);
                    if solvable {
                        best_score.0 = true;
                        break;
                    }

                    let mut mine_cells = Vec::new();
                    let mut empty_cells = Vec::new();
                    for r in 0..self.rows {
                        for c in 0..self.cols {
                            if r.abs_diff(safe_r) <= 1 && c.abs_diff(safe_c) <= 1 {
                                continue;
                            }
                            if grid[r][c].has_mine {
                                mine_cells.push((r, c));
                            } else {
                                empty_cells.push((r, c));
                            }
                        }
                    }

                    if mine_cells.is_empty() || empty_cells.is_empty() {
                        break;
                    }

                    mine_cells.shuffle(&mut rng);
                    empty_cells.shuffle(&mut rng);
                    let (mr, mc) = mine_cells[0];
                    let (er, ec) = empty_cells[0];

                    grid[mr][mc].has_mine = false;
                    grid[er][ec].has_mine = true;
                    self.recompute_adj_mines(&mut grid);

                    let (new_solvable, new_solved) =
                        self.evaluate_solvability(&grid, safe_r, safe_c);
                    if new_solvable || new_solved >= cur_solved {
                        if new_solvable {
                            best_score.0 = true;
                            break;
                        }
                    } else {
                        grid[mr][mc].has_mine = true;
                        grid[er][ec].has_mine = false;
                        self.recompute_adj_mines(&mut grid);
                    }
                }
                best_grid = Some(grid);
            }
        }

        if let Some(chosen) = best_grid {
            for r in 0..self.rows {
                for c in 0..self.cols {
                    let prev_state = self.grid[r][c].state;
                    self.grid[r][c] = chosen[r][c];
                    if prev_state == CellState::Flagged {
                        self.grid[r][c].state = CellState::Flagged;
                    }
                }
            }
        }

        if self.no_guess && !best_score.0 {
            self.status_notice =
                Some(self.locale().strings.notice_high_density_fallback.clone());
        }
    }

    fn build_trial_grid(&self, candidates: &[(usize, usize)]) -> Vec<Vec<Cell>> {
        let mut trial = vec![vec![Cell::default(); self.cols]; self.rows];
        for &(r, c) in candidates.iter().take(self.total_mines) {
            trial[r][c].has_mine = true;
        }
        self.recompute_adj_mines(&mut trial);
        trial
    }

    fn recompute_adj_mines(&self, grid: &mut [Vec<Cell>]) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                if !grid[r][c].has_mine {
                    grid[r][c].adj_mines = self
                        .neighbors(r, c)
                        .into_iter()
                        .filter(|&(nr, nc)| grid[nr][nc].has_mine)
                        .count() as u8;
                } else {
                    grid[r][c].adj_mines = 0;
                }
            }
        }
    }

    fn evaluate_solvability(
        &self,
        grid: &[Vec<Cell>],
        start_r: usize,
        start_c: usize,
    ) -> (bool, usize) {
        let total_cells = self.rows * self.cols;
        let mut state = vec![0u8; total_cells];
        let mut queue = VecDeque::new();

        let idx_of = |r: usize, c: usize| r * self.cols + c;

        let start_idx = idx_of(start_r, start_c);
        state[start_idx] = 1;
        queue.push_back((start_r, start_c));

        let flood_reveal = |state: &mut Vec<u8>, queue: &mut VecDeque<(usize, usize)>| {
            while let Some((r, c)) = queue.pop_front() {
                if grid[r][c].adj_mines == 0 {
                    for (nr, nc) in self.neighbors(r, c) {
                        let ni = idx_of(nr, nc);
                        if state[ni] == 0 && !grid[nr][nc].has_mine {
                            state[ni] = 1;
                            queue.push_back((nr, nc));
                        }
                    }
                }
            }
        };

        flood_reveal(&mut state, &mut queue);

        loop {
            let mut progress = false;
            let mut active_constraints: Vec<(Vec<usize>, i32)> = Vec::new();

            for r in 0..self.rows {
                for c in 0..self.cols {
                    let i = idx_of(r, c);
                    if state[i] != 1 || grid[r][c].adj_mines == 0 {
                        continue;
                    }

                    let mut rem_mines = grid[r][c].adj_mines as i32;
                    let mut unknowns = Vec::new();

                    for (nr, nc) in self.neighbors(r, c) {
                        let ni = idx_of(nr, nc);
                        match state[ni] {
                            2 => rem_mines -= 1,
                            0 => unknowns.push(ni),
                            _ => {}
                        }
                    }

                    if unknowns.is_empty() {
                        continue;
                    }

                    if rem_mines == 0 {
                        for ni in unknowns {
                            if state[ni] == 0 {
                                state[ni] = 1;
                                queue.push_back((ni / self.cols, ni % self.cols));
                                progress = true;
                            }
                        }
                    } else if rem_mines == unknowns.len() as i32 {
                        for ni in unknowns {
                            if state[ni] == 0 {
                                state[ni] = 2;
                                progress = true;
                            }
                        }
                    } else {
                        unknowns.sort_unstable();
                        active_constraints.push((unknowns, rem_mines));
                    }
                }
            }

            if progress {
                flood_reveal(&mut state, &mut queue);
                continue;
            }

            for i in 0..active_constraints.len() {
                for j in (i + 1)..active_constraints.len() {
                    let (ref u1, m1) = active_constraints[i];
                    let (ref u2, m2) = active_constraints[j];

                    let d1: Vec<usize> = u1.iter().filter(|x| !u2.contains(x)).copied().collect();
                    if d1.len() == u1.len() {
                        continue;
                    }
                    let d2: Vec<usize> = u2.iter().filter(|x| !u1.contains(x)).copied().collect();

                    if m2 >= m1 && (m2 - m1) == d2.len() as i32 {
                        for ni in d2 {
                            if state[ni] == 0 {
                                state[ni] = 2;
                                progress = true;
                            }
                        }
                        for ni in d1 {
                            if state[ni] == 0 {
                                state[ni] = 1;
                                queue.push_back((ni / self.cols, ni % self.cols));
                                progress = true;
                            }
                        }
                    } else if m1 >= m2 && (m1 - m2) == d1.len() as i32 {
                        for ni in d1 {
                            if state[ni] == 0 {
                                state[ni] = 2;
                                progress = true;
                            }
                        }
                        for ni in d2 {
                            if state[ni] == 0 {
                                state[ni] = 1;
                                queue.push_back((ni / self.cols, ni % self.cols));
                                progress = true;
                            }
                        }
                    }
                }
            }

            if progress {
                flood_reveal(&mut state, &mut queue);
                continue;
            }

            let flagged_total = state.iter().filter(|&&s| s == 2).count();
            let rem_total_mines = self.total_mines.saturating_sub(flagged_total);
            let unknown_total = state.iter().filter(|&&s| s == 0).count();

            if unknown_total > 0 {
                if rem_total_mines == 0 {
                    for ni in 0..total_cells {
                        if state[ni] == 0 {
                            state[ni] = 1;
                        }
                    }
                    progress = true;
                } else if rem_total_mines == unknown_total {
                    for ni in 0..total_cells {
                        if state[ni] == 0 {
                            state[ni] = 2;
                        }
                    }
                    progress = true;
                }
            }

            if !progress {
                break;
            }
        }

        let solved_count = state.iter().filter(|&&s| s != 0).count();
        let all_safe_revealed = (0..total_cells).all(|i| {
            let r = i / self.cols;
            let c = i % self.cols;
            grid[r][c].has_mine || state[i] == 1
        });
        (all_safe_revealed, solved_count)
    }

    fn simulate_open_count(&self, grid: &[Vec<Cell>], start_r: usize, start_c: usize) -> usize {
        if grid[start_r][start_c].has_mine {
            return 0;
        }
        let mut visited = vec![vec![false; self.cols]; self.rows];
        let mut queue = VecDeque::new();
        visited[start_r][start_c] = true;
        queue.push_back((start_r, start_c));
        let mut count = 1;

        while let Some((r, c)) = queue.pop_front() {
            if grid[r][c].adj_mines == 0 {
                for (nr, nc) in self.neighbors(r, c) {
                    if !visited[nr][nc] && !grid[nr][nc].has_mine {
                        visited[nr][nc] = true;
                        count += 1;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
        count
    }

    fn reveal_cell(&mut self, start_r: usize, start_c: usize) {
        if self.grid[start_r][start_c].state != CellState::Hidden {
            return;
        }
        if self.grid[start_r][start_c].has_mine {
            self.exploded_at = Some((start_r, start_c));
            self.trigger_loss();
            return;
        }

        let mut queue = VecDeque::new();
        self.grid[start_r][start_c].state = CellState::Revealed;
        queue.push_back((start_r, start_c));

        while let Some((r, c)) = queue.pop_front() {
            if self.grid[r][c].adj_mines == 0 {
                for (nr, nc) in self.neighbors(r, c) {
                    let neighbor = &mut self.grid[nr][nc];
                    if neighbor.state == CellState::Hidden && !neighbor.has_mine {
                        neighbor.state = CellState::Revealed;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }

        self.check_win();
    }

    fn chord_cell(&mut self, r: usize, c: usize) {
        let cell = self.grid[r][c];
        if cell.state != CellState::Revealed || cell.adj_mines == 0 {
            return;
        }
        let neighbors = self.neighbors(r, c);
        let flag_count = neighbors
            .iter()
            .filter(|&&(nr, nc)| self.grid[nr][nc].state == CellState::Flagged)
            .count() as u8;

        if flag_count == cell.adj_mines {
            for (nr, nc) in neighbors {
                if self.grid[nr][nc].state == CellState::Hidden {
                    self.reveal_cell(nr, nc);
                    if self.status == PlayStatus::Lost {
                        return;
                    }
                }
            }
        }
    }

    fn trigger_loss(&mut self) {
        self.status = PlayStatus::Lost;
        for row in &mut self.grid {
            for cell in row {
                if cell.has_mine && cell.state != CellState::Flagged {
                    cell.state = CellState::Revealed;
                }
            }
        }
    }

    fn check_win(&mut self) {
        let unrevealed_safe = self
            .grid
            .iter()
            .flatten()
            .filter(|c| !c.has_mine && c.state != CellState::Revealed)
            .count();
        if unrevealed_safe == 0 {
            self.status = PlayStatus::Won;
        }
    }

    fn neighbors(&self, r: usize, c: usize) -> Vec<(usize, usize)> {
        let mut res = Vec::with_capacity(8);
        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < self.rows as isize && nc >= 0 && nc < self.cols as isize {
                    res.push((nr as usize, nc as usize));
                }
            }
        }
        res
    }
}
