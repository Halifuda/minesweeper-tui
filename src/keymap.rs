use crate::config::KeymapConfig;
use crate::i18n::LocaleStrings;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Char(char),
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Backspace,
    Tab,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub code: KeyCode,
    pub ctrl: bool,
}

impl KeyStroke {
    pub const fn plain(code: KeyCode) -> Self {
        Self { code, ctrl: false }
    }

    pub const fn char(c: char) -> Self {
        if c == ' ' {
            Self::plain(KeyCode::Space)
        } else {
            Self::plain(KeyCode::Char(c))
        }
    }

    pub const fn ctrl(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            ctrl: true,
        }
    }

    pub fn parse(spec: &str) -> Option<Self> {
        let s = spec.trim();
        if s.is_empty() {
            return None;
        }
        if let Some(rest) = s
            .strip_prefix("Ctrl+")
            .or_else(|| s.strip_prefix("ctrl+"))
            .or_else(|| s.strip_prefix("CTRL+"))
        {
            let mut chars = rest.chars();
            let ch = chars.next()?;
            if chars.next().is_none() {
                return Some(Self::ctrl(ch.to_ascii_lowercase()));
            }
            return None;
        }

        match s.to_ascii_lowercase().as_str() {
            "up" | "↑" => Some(Self::plain(KeyCode::Up)),
            "down" | "↓" => Some(Self::plain(KeyCode::Down)),
            "left" | "←" => Some(Self::plain(KeyCode::Left)),
            "right" | "→" => Some(Self::plain(KeyCode::Right)),
            "enter" | "return" => Some(Self::plain(KeyCode::Enter)),
            "esc" | "escape" => Some(Self::plain(KeyCode::Esc)),
            "backspace" => Some(Self::plain(KeyCode::Backspace)),
            "tab" => Some(Self::plain(KeyCode::Tab)),
            "space" => Some(Self::plain(KeyCode::Space)),
            _ => {
                let mut chars = s.chars();
                let ch = chars.next()?;
                if chars.next().is_none() {
                    Some(Self::char(ch))
                } else {
                    None
                }
            }
        }
    }

    pub fn from_crossterm(event: crossterm::event::KeyEvent) -> Option<Self> {
        use crossterm::event::{KeyCode as CtCode, KeyModifiers};

        let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
        let code = match event.code {
            CtCode::Char(' ') => KeyCode::Space,
            CtCode::Char(c) => {
                if ctrl {
                    KeyCode::Char(c.to_ascii_lowercase())
                } else {
                    KeyCode::Char(c)
                }
            }
            CtCode::Up => KeyCode::Up,
            CtCode::Down => KeyCode::Down,
            CtCode::Left => KeyCode::Left,
            CtCode::Right => KeyCode::Right,
            CtCode::Enter => KeyCode::Enter,
            CtCode::Esc => KeyCode::Esc,
            CtCode::Backspace => KeyCode::Backspace,
            CtCode::Tab => KeyCode::Tab,
            _ => return None,
        };
        Some(Self { code, ctrl })
    }
}

impl fmt::Display for KeyStroke {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ctrl {
            write!(f, "Ctrl+")?;
        }
        match self.code {
            KeyCode::Char(c) => write!(f, "{}", c),
            KeyCode::Up => write!(f, "↑"),
            KeyCode::Down => write!(f, "↓"),
            KeyCode::Left => write!(f, "←"),
            KeyCode::Right => write!(f, "→"),
            KeyCode::Enter => write!(f, "Enter"),
            KeyCode::Esc => write!(f, "Esc"),
            KeyCode::Backspace => write!(f, "Backspace"),
            KeyCode::Tab => write!(f, "Tab"),
            KeyCode::Space => write!(f, "Space"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Reveal,
    ToggleFlag,
    Chord,
    Restart,
    ToggleNoGuess,
    ToggleSmartAssist,
    ToggleNerdFont,
    ToggleMouse,
    CycleLocale,
    CycleTheme,
    OpenBoardConfig,
    OpenKeymap,
    Quit,
}

impl Action {
    pub const ALL: [Action; 17] = [
        Action::MoveUp,
        Action::MoveDown,
        Action::MoveLeft,
        Action::MoveRight,
        Action::Reveal,
        Action::ToggleFlag,
        Action::Chord,
        Action::Restart,
        Action::ToggleNoGuess,
        Action::ToggleSmartAssist,
        Action::ToggleNerdFont,
        Action::ToggleMouse,
        Action::CycleLocale,
        Action::CycleTheme,
        Action::OpenBoardConfig,
        Action::OpenKeymap,
        Action::Quit,
    ];

    pub fn label<'a>(self, msgs: &'a LocaleStrings) -> &'a str {
        match self {
            Action::MoveUp => &msgs.action_move_up,
            Action::MoveDown => &msgs.action_move_down,
            Action::MoveLeft => &msgs.action_move_left,
            Action::MoveRight => &msgs.action_move_right,
            Action::Reveal => &msgs.action_reveal,
            Action::ToggleFlag => &msgs.action_toggle_flag,
            Action::Chord => &msgs.action_chord,
            Action::Restart => &msgs.action_restart,
            Action::ToggleNoGuess => &msgs.action_toggle_no_guess,
            Action::ToggleSmartAssist => &msgs.action_toggle_smart_assist,
            Action::ToggleNerdFont => &msgs.action_toggle_nerd_font,
            Action::ToggleMouse => &msgs.action_toggle_mouse,
            Action::CycleLocale => &msgs.action_cycle_locale,
            Action::CycleTheme => &msgs.action_cycle_theme,
            Action::OpenBoardConfig => &msgs.action_open_board_config,
            Action::OpenKeymap => &msgs.action_open_keymap,
            Action::Quit => &msgs.action_quit,
        }
    }
}

/// 改键界面里的两种录入方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebindMode {
    /// 替换：清空该动作原有按键，只保留新按键
    Replace,
    /// 添加：在该动作原有按键基础上追加一个按键
    Add,
}

pub struct KeyMap {
    key_to_action: HashMap<KeyStroke, Action>,
    action_to_keys: HashMap<Action, Vec<KeyStroke>>,
}

impl KeyMap {
    pub fn from_config(cfg: &KeymapConfig) -> Self {
        let mut km = Self {
            key_to_action: HashMap::new(),
            action_to_keys: HashMap::new(),
        };

        let bindings: [(Action, &[String]); 17] = [
            (Action::MoveUp, &cfg.move_up),
            (Action::MoveDown, &cfg.move_down),
            (Action::MoveLeft, &cfg.move_left),
            (Action::MoveRight, &cfg.move_right),
            (Action::Reveal, &cfg.reveal),
            (Action::ToggleFlag, &cfg.toggle_flag),
            (Action::Chord, &cfg.chord),
            (Action::Restart, &cfg.restart),
            (Action::ToggleNoGuess, &cfg.toggle_no_guess),
            (Action::ToggleSmartAssist, &cfg.toggle_smart_assist),
            (Action::ToggleNerdFont, &cfg.toggle_nerd_font),
            (Action::ToggleMouse, &cfg.toggle_mouse),
            (Action::CycleLocale, &cfg.cycle_locale),
            (Action::CycleTheme, &cfg.cycle_theme),
            (Action::OpenBoardConfig, &cfg.open_board_config),
            (Action::OpenKeymap, &cfg.open_keymap),
            (Action::Quit, &cfg.quit),
        ];

        for (action, keys) in bindings {
            for spec in keys {
                if let Some(stroke) = KeyStroke::parse(spec) {
                    km.bind_initial(action, stroke);
                }
            }
        }
        km
    }

    fn bind_initial(&mut self, action: Action, key: KeyStroke) {
        self.key_to_action.insert(key, action);
        self.action_to_keys.entry(action).or_default().push(key);
    }

    pub fn resolve(&self, key: KeyStroke) -> Option<Action> {
        self.key_to_action.get(&key).copied()
    }

    pub fn keys_for(&self, action: Action, unbound_text: &str) -> String {
        match self.action_to_keys.get(&action) {
            Some(keys) if !keys.is_empty() => keys
                .iter()
                .map(|k| k.to_string())
                .collect::<Vec<_>>()
                .join("/"),
            _ => unbound_text.to_string(),
        }
    }

    /// 追加绑定：保留原有按键，只新增一个。
    /// 若该按键已被其他动作占用则不做任何改动，并返回占用它的动作
    pub fn add(&mut self, target: Action, new_key: KeyStroke) -> Option<Action> {
        match self.key_to_action.get(&new_key) {
            Some(&owner) if owner != target => return Some(owner),
            Some(_) => return None,
            None => {}
        }
        self.key_to_action.insert(new_key, target);
        self.action_to_keys.entry(target).or_default().push(new_key);
        None
    }

    pub fn rebind(&mut self, target: Action, new_key: KeyStroke) -> Option<Action> {
        let displaced = self.key_to_action.remove(&new_key);
        if let Some(old_action) = displaced {
            if let Some(list) = self.action_to_keys.get_mut(&old_action) {
                list.retain(|&k| k != new_key);
            }
        }

        if let Some(old_keys) = self.action_to_keys.remove(&target) {
            for k in old_keys {
                self.key_to_action.remove(&k);
            }
        }

        self.key_to_action.insert(new_key, target);
        self.action_to_keys.insert(target, vec![new_key]);

        displaced.filter(|&a| a != target)
    }
}
