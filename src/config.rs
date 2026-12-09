use crate::i18n::LocalizationManager;
use crate::theme::ThemeManager;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub symbols: SymbolsConfig,
    pub keymap: KeymapConfig,

    #[serde(skip)]
    pub themes: ThemeManager,
    #[serde(skip)]
    pub i18n: LocalizationManager,
}

impl AppConfig {
    pub fn load_or_init(path: &str) -> Result<Self> {
        let p = Path::new(path);
        let mut cfg = if !p.exists() {
            let default_cfg = Self::default();
            let serialized =
                toml::to_string_pretty(&default_cfg).context("序列化默认 config.toml 失败")?;
            fs::write(p, serialized)
                .with_context(|| format!("写入默认配置文件 {} 失败", path))?;
            default_cfg
        } else {
            let raw = fs::read_to_string(p)
                .with_context(|| format!("读取配置文件 {} 失败", path))?;
            toml::from_str(&raw).with_context(|| format!("解析配置文件 {} 失败", path))?
        };

        cfg.themes =
            ThemeManager::load_or_init(&cfg.general.themes_dir, &cfg.general.default_theme)?;
        cfg.i18n = LocalizationManager::load_or_init(
            &cfg.general.locales_dir,
            &cfg.general.default_locale,
            &cfg.general.fallback_locale,
        )?;
        Ok(cfg)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub themes_dir: String,
    pub default_theme: String,
    pub locales_dir: String,
    pub default_locale: String,
    pub fallback_locale: String,
    pub default_cols: usize,
    pub default_rows: usize,
    pub default_mines: usize,
    pub default_no_guess: bool,
    pub default_smart_assist: bool,
    pub default_nerd_font: bool,
    pub enable_mouse: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            themes_dir: "themes".to_string(),
            default_theme: "dark-slate".to_string(),
            locales_dir: "locales".to_string(),
            default_locale: "zh-CN".to_string(),
            fallback_locale: "en-US".to_string(),
            default_cols: 16,
            default_rows: 16,
            default_mines: 40,
            default_no_guess: true,
            default_smart_assist: true,
            default_nerd_font: false,
            enable_mouse: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SymbolSet {
    pub hidden: String,
    pub flag: String,
    pub wrong_flag: String,
    pub mine: String,
    pub empty: String,

    pub face_ready: String,
    pub face_playing: String,
    pub face_won: String,
    pub face_lost: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SymbolsConfig {
    pub hidden: String,
    pub flag: String,
    pub wrong_flag: String,
    pub mine: String,
    pub empty: String,

    pub face_ready: String,
    pub face_playing: String,
    pub face_won: String,
    pub face_lost: String,

    pub nerd: SymbolSet,
}

impl Default for SymbolSet {
    fn default() -> Self {
        Self {
            hidden: "   ".to_string(),
            flag: " \u{f024} ".to_string(),
            wrong_flag: " \u{f00d} ".to_string(),
            mine: " \u{f1e2} ".to_string(),
            empty: "   ".to_string(),

            face_ready: "    \u{f118}    ".to_string(),
            face_playing: "    \u{f11a}    ".to_string(),
            face_won: "    \u{f091}    ".to_string(),
            face_lost: "    \u{f119}    ".to_string(),
        }
    }
}

impl Default for SymbolsConfig {
    fn default() -> Self {
        Self {
            hidden: "   ".to_string(),
            flag: " F ".to_string(),
            wrong_flag: " X ".to_string(),
            mine: " * ".to_string(),
            empty: "   ".to_string(),

            face_ready: " ( ^_^ ) ".to_string(),
            face_playing: " ( o_o ) ".to_string(),
            face_won: " ( B-) ) ".to_string(),
            face_lost: " ( x_x ) ".to_string(),

            nerd: SymbolSet::default(),
        }
    }
}

impl SymbolsConfig {
    pub fn as_standard_set(&self) -> SymbolSet {
        SymbolSet {
            hidden: self.hidden.clone(),
            flag: self.flag.clone(),
            wrong_flag: self.wrong_flag.clone(),
            mine: self.mine.clone(),
            empty: self.empty.clone(),
            face_ready: self.face_ready.clone(),
            face_playing: self.face_playing.clone(),
            face_won: self.face_won.clone(),
            face_lost: self.face_lost.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapConfig {
    pub move_up: Vec<String>,
    pub move_down: Vec<String>,
    pub move_left: Vec<String>,
    pub move_right: Vec<String>,
    pub reveal: Vec<String>,
    pub toggle_flag: Vec<String>,
    pub chord: Vec<String>,
    pub restart: Vec<String>,
    pub toggle_no_guess: Vec<String>,
    pub toggle_smart_assist: Vec<String>,
    pub toggle_nerd_font: Vec<String>,
    pub toggle_mouse: Vec<String>,
    pub cycle_locale: Vec<String>,
    pub cycle_theme: Vec<String>,
    pub open_board_config: Vec<String>,
    pub open_keymap: Vec<String>,
    pub quit: Vec<String>,
}

impl Default for KeymapConfig {
    fn default() -> Self {
        Self {
            move_up: vec!["Up".to_string(), "w".to_string()],
            move_down: vec!["Down".to_string(), "s".to_string()],
            move_left: vec!["Left".to_string(), "a".to_string()],
            move_right: vec!["Right".to_string(), "d".to_string()],
            reveal: vec!["Space".to_string(), "Enter".to_string()],
            toggle_flag: vec!["f".to_string(), "e".to_string()],
            chord: vec!["c".to_string()],
            restart: vec!["r".to_string()],
            toggle_no_guess: vec!["g".to_string()],
            toggle_smart_assist: vec!["h".to_string()],
            toggle_nerd_font: vec!["n".to_string()],
            toggle_mouse: vec!["x".to_string()],
            cycle_locale: vec!["l".to_string()],
            cycle_theme: vec!["t".to_string()],
            open_board_config: vec!["m".to_string()],
            open_keymap: vec!["?".to_string()],
            quit: vec!["q".to_string(), "Ctrl+c".to_string()],
        }
    }
}
