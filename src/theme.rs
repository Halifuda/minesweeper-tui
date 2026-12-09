use anyhow::{Context, Result};
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeMeta {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeColors {
    pub bg_canvas: String,
    pub bg_board: String,
    pub bg_panel: String,
    pub bg_header_row: String,

    pub fg_border_revealed: String,
    pub fg_border_hidden: String,
    pub fg_border_frontier: String,
    pub fg_panel_border: String,

    pub fg_tile_dot: String,
    pub fg_text: String,
    pub fg_muted: String,
    pub fg_cursor: String,
    /// 设置列表选中高亮行时的文字前景色（适配深色与浅色皮肤）
    pub fg_cursor_text: String,
    pub fg_exploded: String,

    /// 智能功能触发时的临时高亮边框：自动翻开 / 自动插旗 / 智能保护（保持不变）
    pub fg_highlight_reveal: String,
    pub fg_highlight_flag: String,
    pub fg_highlight_guard: String,

    pub led_fg: String,
    pub led_bg: String,
    pub flag_fg: String,
    pub wrong_flag_fg: String,
    pub mine_fg: String,

    pub face_ready_fg: String,
    pub face_playing_fg: String,
    pub face_won_fg: String,
    pub face_lost_fg: String,

    /// 数字 1..=8 的前景色
    pub numbers: [String; 8],
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            bg_canvas: "indexed:232".to_string(),
            bg_board: "indexed:234".to_string(),
            bg_panel: "indexed:236".to_string(),
            bg_header_row: "indexed:237".to_string(),

            fg_border_revealed: "indexed:237".to_string(),
            fg_border_hidden: "indexed:243".to_string(),
            fg_border_frontier: "indexed:252".to_string(),
            fg_panel_border: "indexed:241".to_string(),

            fg_tile_dot: "indexed:246".to_string(),
            fg_text: "indexed:252".to_string(),
            fg_muted: "indexed:245".to_string(),
            fg_cursor: "indexed:87".to_string(),
            fg_cursor_text: "indexed:16".to_string(),
            fg_exploded: "indexed:210".to_string(),

            fg_highlight_reveal: "indexed:84".to_string(),
            fg_highlight_flag: "indexed:203".to_string(),
            fg_highlight_guard: "indexed:214".to_string(),

            led_fg: "indexed:210".to_string(),
            led_bg: "indexed:16".to_string(),
            flag_fg: "indexed:203".to_string(),
            wrong_flag_fg: "indexed:214".to_string(),
            mine_fg: "indexed:231".to_string(),

            face_ready_fg: "indexed:226".to_string(),
            face_playing_fg: "indexed:75".to_string(),
            face_won_fg: "indexed:84".to_string(),
            face_lost_fg: "indexed:203".to_string(),

            numbers: [
                "indexed:75".to_string(),
                "indexed:83".to_string(),
                "indexed:203".to_string(),
                "indexed:171".to_string(),
                "indexed:214".to_string(),
                "indexed:44".to_string(),
                "indexed:231".to_string(),
                "indexed:246".to_string(),
            ],
        }
    }
}

impl ThemeColors {
    pub fn resolve(&self) -> ResolvedTheme {
        ResolvedTheme {
            bg_canvas: parse_color(&self.bg_canvas),
            bg_board: parse_color(&self.bg_board),
            bg_panel: parse_color(&self.bg_panel),
            bg_header_row: parse_color(&self.bg_header_row),

            fg_border_revealed: parse_color(&self.fg_border_revealed),
            fg_border_hidden: parse_color(&self.fg_border_hidden),
            fg_border_frontier: parse_color(&self.fg_border_frontier),
            fg_panel_border: parse_color(&self.fg_panel_border),

            fg_tile_dot: parse_color(&self.fg_tile_dot),
            fg_text: parse_color(&self.fg_text),
            fg_muted: parse_color(&self.fg_muted),
            fg_cursor: parse_color(&self.fg_cursor),
            fg_cursor_text: parse_color(&self.fg_cursor_text),
            fg_exploded: parse_color(&self.fg_exploded),

            fg_highlight_reveal: parse_color(&self.fg_highlight_reveal),
            fg_highlight_flag: parse_color(&self.fg_highlight_flag),
            fg_highlight_guard: parse_color(&self.fg_highlight_guard),

            led_fg: parse_color(&self.led_fg),
            led_bg: parse_color(&self.led_bg),
            flag_fg: parse_color(&self.flag_fg),
            wrong_flag_fg: parse_color(&self.wrong_flag_fg),
            mine_fg: parse_color(&self.mine_fg),

            face_ready_fg: parse_color(&self.face_ready_fg),
            face_playing_fg: parse_color(&self.face_playing_fg),
            face_won_fg: parse_color(&self.face_won_fg),
            face_lost_fg: parse_color(&self.face_lost_fg),

            numbers: std::array::from_fn(|i| parse_color(&self.numbers[i])),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedTheme {
    pub bg_canvas: Color,
    pub bg_board: Color,
    pub bg_panel: Color,
    pub bg_header_row: Color,

    pub fg_border_revealed: Color,
    pub fg_border_hidden: Color,
    pub fg_border_frontier: Color,
    pub fg_panel_border: Color,

    pub fg_tile_dot: Color,
    pub fg_text: Color,
    pub fg_muted: Color,
    pub fg_cursor: Color,
    pub fg_cursor_text: Color,
    pub fg_exploded: Color,

    pub fg_highlight_reveal: Color,
    pub fg_highlight_flag: Color,
    pub fg_highlight_guard: Color,

    pub led_fg: Color,
    pub led_bg: Color,
    pub flag_fg: Color,
    pub wrong_flag_fg: Color,
    pub mine_fg: Color,

    pub face_ready_fg: Color,
    pub face_playing_fg: Color,
    pub face_won_fg: Color,
    pub face_lost_fg: Color,

    pub numbers: [Color; 8],
}

impl Default for ResolvedTheme {
    fn default() -> Self {
        ThemeColors::default().resolve()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFile {
    pub meta: ThemeMeta,
    #[serde(default)]
    pub colors: ThemeColors,
}

#[derive(Debug, Clone)]
pub struct ThemePack {
    pub meta: ThemeMeta,
    pub colors: ResolvedTheme,
}

impl ThemePack {
    fn from_file(file: ThemeFile) -> Self {
        let colors = file.colors.resolve();
        Self {
            meta: file.meta,
            colors,
        }
    }

    pub fn preset_dark_slate() -> ThemeFile {
        ThemeFile {
            meta: ThemeMeta {
                id: "dark-slate".to_string(),
                name: "暗夜石板 / Dark Slate".to_string(),
            },
            colors: ThemeColors::default(),
        }
    }

    pub fn preset_classic_95() -> ThemeFile {
        ThemeFile {
            meta: ThemeMeta {
                id: "classic-95".to_string(),
                name: "经典灰白 / Classic 95".to_string(),
            },
            colors: ThemeColors {
                bg_canvas: "indexed:251".to_string(),
                bg_board: "indexed:255".to_string(),
                bg_panel: "indexed:254".to_string(),
                bg_header_row: "indexed:252".to_string(),

                fg_border_revealed: "indexed:253".to_string(),
                fg_border_hidden: "indexed:246".to_string(),
                fg_border_frontier: "indexed:238".to_string(),
                fg_panel_border: "indexed:240".to_string(),

                fg_tile_dot: "indexed:243".to_string(),
                fg_text: "indexed:233".to_string(),
                fg_muted: "indexed:239".to_string(),
                fg_cursor: "indexed:27".to_string(),
                fg_cursor_text: "indexed:255".to_string(),
                fg_exploded: "indexed:88".to_string(),

                fg_highlight_reveal: "indexed:22".to_string(),
                fg_highlight_flag: "indexed:160".to_string(),
                fg_highlight_guard: "indexed:94".to_string(),

                led_fg: "indexed:196".to_string(),
                led_bg: "indexed:16".to_string(),
                flag_fg: "indexed:124".to_string(),
                wrong_flag_fg: "indexed:94".to_string(),
                mine_fg: "indexed:233".to_string(),

                face_ready_fg: "indexed:88".to_string(),
                face_playing_fg: "indexed:25".to_string(),
                face_won_fg: "indexed:22".to_string(),
                face_lost_fg: "indexed:124".to_string(),

                numbers: [
                    "indexed:20".to_string(),
                    "indexed:22".to_string(),
                    "indexed:160".to_string(),
                    "indexed:55".to_string(),
                    "indexed:52".to_string(),
                    "indexed:24".to_string(),
                    "indexed:16".to_string(),
                    "indexed:240".to_string(),
                ],
            },
        }
    }

    pub fn preset_nord() -> ThemeFile {
        ThemeFile {
            meta: ThemeMeta {
                id: "nord".to_string(),
                name: "北欧极光 / Nord Frost".to_string(),
            },
            colors: ThemeColors {
                bg_canvas: "indexed:234".to_string(),
                bg_board: "indexed:235".to_string(),
                bg_panel: "indexed:237".to_string(),
                bg_header_row: "indexed:238".to_string(),

                fg_border_revealed: "indexed:238".to_string(),
                fg_border_hidden: "indexed:243".to_string(),
                fg_border_frontier: "indexed:152".to_string(),
                fg_panel_border: "indexed:60".to_string(),

                fg_tile_dot: "indexed:103".to_string(),
                fg_text: "indexed:253".to_string(),
                fg_muted: "indexed:109".to_string(),
                fg_cursor: "indexed:218".to_string(),
                fg_cursor_text: "indexed:233".to_string(),
                fg_exploded: "indexed:210".to_string(),

                fg_highlight_reveal: "indexed:120".to_string(),
                fg_highlight_flag: "indexed:204".to_string(),
                fg_highlight_guard: "indexed:179".to_string(),

                led_fg: "indexed:116".to_string(),
                led_bg: "indexed:233".to_string(),
                flag_fg: "indexed:204".to_string(),
                wrong_flag_fg: "indexed:179".to_string(),
                mine_fg: "indexed:231".to_string(),

                face_ready_fg: "indexed:116".to_string(),
                face_playing_fg: "indexed:180".to_string(),
                face_won_fg: "indexed:120".to_string(),
                face_lost_fg: "indexed:210".to_string(),

                numbers: [
                    "indexed:117".to_string(),
                    "indexed:120".to_string(),
                    "indexed:210".to_string(),
                    "indexed:171".to_string(),
                    "indexed:214".to_string(),
                    "indexed:44".to_string(),
                    "indexed:231".to_string(),
                    "indexed:247".to_string(),
                ],
            },
        }
    }

    pub fn preset_matrix() -> ThemeFile {
        ThemeFile {
            meta: ThemeMeta {
                id: "matrix".to_string(),
                name: "黑客终端 / Matrix CRT".to_string(),
            },
            colors: ThemeColors {
                bg_canvas: "indexed:16".to_string(),
                bg_board: "indexed:232".to_string(),
                bg_panel: "indexed:233".to_string(),
                bg_header_row: "indexed:22".to_string(),

                fg_border_revealed: "indexed:234".to_string(),
                fg_border_hidden: "indexed:28".to_string(),
                fg_border_frontier: "indexed:46".to_string(),
                fg_panel_border: "indexed:28".to_string(),

                fg_tile_dot: "indexed:34".to_string(),
                fg_text: "indexed:83".to_string(),
                fg_muted: "indexed:34".to_string(),
                fg_cursor: "indexed:121".to_string(),
                fg_cursor_text: "indexed:16".to_string(),
                fg_exploded: "indexed:196".to_string(),

                fg_highlight_reveal: "indexed:154".to_string(),
                fg_highlight_flag: "indexed:203".to_string(),
                fg_highlight_guard: "indexed:226".to_string(),

                led_fg: "indexed:46".to_string(),
                led_bg: "indexed:16".to_string(),
                flag_fg: "indexed:226".to_string(),
                wrong_flag_fg: "indexed:203".to_string(),
                mine_fg: "indexed:231".to_string(),

                face_ready_fg: "indexed:46".to_string(),
                face_playing_fg: "indexed:51".to_string(),
                face_won_fg: "indexed:120".to_string(),
                face_lost_fg: "indexed:196".to_string(),

                numbers: [
                    "indexed:50".to_string(),
                    "indexed:78".to_string(),
                    "indexed:34".to_string(),
                    "indexed:154".to_string(),
                    "indexed:178".to_string(),
                    "indexed:39".to_string(),
                    "indexed:253".to_string(),
                    "indexed:244".to_string(),
                ],
            },
        }
    }

    pub fn preset_sakura() -> ThemeFile {
        ThemeFile {
            meta: ThemeMeta {
                id: "sakura".to_string(),
                name: "樱夜绯红 / Sakura Night".to_string(),
            },
            colors: ThemeColors {
                bg_canvas: "indexed:233".to_string(),
                bg_board: "indexed:235".to_string(),
                bg_panel: "indexed:237".to_string(),
                bg_header_row: "indexed:52".to_string(),

                fg_border_revealed: "indexed:238".to_string(),
                fg_border_hidden: "indexed:95".to_string(),
                fg_border_frontier: "indexed:218".to_string(),
                fg_panel_border: "indexed:132".to_string(),

                fg_tile_dot: "indexed:139".to_string(),
                fg_text: "indexed:254".to_string(),
                fg_muted: "indexed:175".to_string(),
                fg_cursor: "indexed:213".to_string(),
                fg_cursor_text: "indexed:16".to_string(),
                fg_exploded: "indexed:204".to_string(),

                fg_highlight_reveal: "indexed:121".to_string(),
                fg_highlight_flag: "indexed:210".to_string(),
                fg_highlight_guard: "indexed:222".to_string(),

                led_fg: "indexed:212".to_string(),
                led_bg: "indexed:16".to_string(),
                flag_fg: "indexed:204".to_string(),
                wrong_flag_fg: "indexed:215".to_string(),
                mine_fg: "indexed:231".to_string(),

                face_ready_fg: "indexed:218".to_string(),
                face_playing_fg: "indexed:117".to_string(),
                face_won_fg: "indexed:121".to_string(),
                face_lost_fg: "indexed:210".to_string(),

                numbers: [
                    "indexed:117".to_string(),
                    "indexed:83".to_string(),
                    "indexed:210".to_string(),
                    "indexed:171".to_string(),
                    "indexed:222".to_string(),
                    "indexed:44".to_string(),
                    "indexed:231".to_string(),
                    "indexed:246".to_string(),
                ],
            },
        }
    }

    pub fn all_builtins() -> [ThemeFile; 5] {
        [
            Self::preset_dark_slate(),
            Self::preset_classic_95(),
            Self::preset_nord(),
            Self::preset_matrix(),
            Self::preset_sakura(),
        ]
    }
}

#[derive(Debug, Clone)]
pub struct ThemeManager {
    themes: Vec<ThemePack>,
    pub default_idx: usize,
}

impl Default for ThemeManager {
    fn default() -> Self {
        let themes = ThemePack::all_builtins()
            .into_iter()
            .map(ThemePack::from_file)
            .collect();
        Self {
            themes,
            default_idx: 0,
        }
    }
}

impl ThemeManager {
    pub fn load_or_init(dir: &str, default_theme: &str) -> Result<Self> {
        let dir_path = Path::new(dir);
        if !dir_path.exists() {
            fs::create_dir_all(dir_path)
                .with_context(|| format!("创建皮肤目录 {} 失败", dir))?;
        }

        let has_any_toml = fs::read_dir(dir_path)
            .with_context(|| format!("读取皮肤目录 {} 失败", dir))?
            .flatten()
            .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"));

        if !has_any_toml {
            for preset in ThemePack::all_builtins() {
                let file_path = dir_path.join(format!("{}.toml", preset.meta.id));
                let content = toml::to_string_pretty(&preset)
                    .with_context(|| format!("序列化默认皮肤 {} 失败", preset.meta.id))?;
                fs::write(&file_path, content)
                    .with_context(|| format!("写入皮肤文件 {} 失败", file_path.display()))?;
            }
        }

        let mut loaded: Vec<ThemePack> = Vec::new();
        for entry in fs::read_dir(dir_path)
            .with_context(|| format!("读取皮肤目录 {} 失败", dir))?
            .flatten()
        {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("toml") {
                continue;
            }
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("读取皮肤文件 {} 失败", path.display()))?;
            let parsed: ThemeFile = toml::from_str(&raw)
                .with_context(|| format!("解析皮肤文件 {} 失败", path.display()))?;
            loaded.push(ThemePack::from_file(parsed));
        }

        if loaded.is_empty() {
            return Ok(Self::default());
        }

        // 保持常用内置皮肤排序靠前，其余自定义皮肤按 ID 字母序排列
        let priority = ["dark-slate", "classic-95", "nord", "matrix", "sakura"];
        loaded.sort_by(|a, b| {
            let pa = priority.iter().position(|&p| p == a.meta.id).unwrap_or(usize::MAX);
            let pb = priority.iter().position(|&p| p == b.meta.id).unwrap_or(usize::MAX);
            pa.cmp(&pb).then_with(|| a.meta.id.cmp(&b.meta.id))
        });

        let default_idx = loaded
            .iter()
            .position(|t| t.meta.id.eq_ignore_ascii_case(default_theme))
            .unwrap_or(0);

        Ok(Self {
            themes: loaded,
            default_idx,
        })
    }

    pub fn len(&self) -> usize {
        self.themes.len()
    }

    pub fn get(&self, idx: usize) -> &ThemePack {
        &self.themes[idx % self.themes.len()]
    }

    pub fn next_idx(&self, current: usize) -> usize {
        (current + 1) % self.themes.len()
    }

    pub fn prev_idx(&self, current: usize) -> usize {
        (current + self.themes.len() - 1) % self.themes.len()
    }
}

pub fn parse_color(spec: &str) -> Color {
    let s = spec.trim();
    if let Some(idx_str) = s.strip_prefix("indexed:") {
        if let Ok(idx) = idx_str.trim().parse::<u8>() {
            return Color::Indexed(idx);
        }
    }
    if let Ok(idx) = s.parse::<u8>() {
        return Color::Indexed(idx);
    }
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            ) {
                return Color::Rgb(r, g, b);
            }
        }
    }
    match s.to_ascii_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "gray" | "grey" => Color::Gray,
        "darkgray" | "darkgrey" => Color::DarkGray,
        "lightred" => Color::LightRed,
        "lightgreen" => Color::LightGreen,
        "lightyellow" => Color::LightYellow,
        "lightblue" => Color::LightBlue,
        "lightmagenta" => Color::LightMagenta,
        "lightcyan" => Color::LightCyan,
        _ => Color::Reset,
    }
}
