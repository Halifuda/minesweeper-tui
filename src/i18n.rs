use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

macro_rules! define_locale_strings {
    ( $( $field:ident ),* $(,)? ) => {
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct LocaleStrings {
            $( pub $field: String, )*
        }

        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[serde(default)]
        pub struct PartialLocaleStrings {
            $( pub $field: Option<String>, )*
        }

        impl LocaleStrings {
            pub fn with_fallback(&self, partial: PartialLocaleStrings) -> Self {
                Self {
                    $( $field: partial.$field.unwrap_or_else(|| self.$field.clone()), )*
                }
            }
        }
    };
}

define_locale_strings! {
    action_move_up,
    action_move_down,
    action_move_left,
    action_move_right,
    action_reveal,
    action_toggle_flag,
    action_chord,
    action_restart,
    action_toggle_no_guess,
    action_toggle_smart_assist,
    action_toggle_nerd_font,
    action_toggle_mouse,
    action_cycle_locale,
    action_cycle_theme,
    action_open_board_config,
    action_open_keymap,
    action_quit,
    unbound_key,

    state_on,
    state_off,
    icon_mode_standard,
    icon_mode_nerd,

    notice_no_guess_on,
    notice_no_guess_off,
    notice_smart_on,
    notice_smart_off,
    notice_nerd_on,
    notice_nerd_off,
    notice_mouse_on,
    notice_mouse_off,
    notice_locale_changed_fmt,
    notice_theme_changed_fmt,
    notice_high_density_fallback,

    keymap_title,
    keymap_col_action,
    keymap_col_keys,
    keymap_capturing,
    keymap_capturing_add,
    keymap_hint_default,
    keymap_bound_fmt,
    keymap_rebound_fmt,
    keymap_added_fmt,
    keymap_add_conflict_fmt,

    board_cfg_title,
    board_cfg_col_item,
    board_cfg_col_desc,
    cfg_locale_label,
    cfg_locale_desc_fmt,
    cfg_theme_label,
    cfg_theme_desc_fmt,
    cfg_no_guess_label,
    cfg_no_guess_desc_fmt,
    cfg_smart_label,
    cfg_smart_desc_fmt,
    cfg_nerd_label,
    cfg_nerd_desc_fmt,
    cfg_beginner_label,
    cfg_beginner_desc,
    cfg_intermediate_label,
    cfg_intermediate_desc,
    cfg_expert_label,
    cfg_expert_desc,
    cfg_cols_label,
    cfg_cols_desc_fmt,
    cfg_rows_label,
    cfg_rows_desc_fmt,
    cfg_mines_label,
    cfg_mines_desc_fmt,
    cfg_confirm_label,
    cfg_confirm_desc_fmt,
    cfg_help_label,
    cfg_help_desc,

    help_title,
    help_intro_fmt,
    help_line_reveal,
    help_line_flag,
    help_line_guard,
    help_line_bulk,
    help_line_chord,
    help_line_highlight,
    help_footer,

    small_window_title,
    small_window_fmt,
    footer_line1_fmt,
    footer_line2_fmt,
    fit_ok_fmt,
    fit_warn_fmt,
    current_board_fmt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleMeta {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalePack {
    pub meta: LocaleMeta,
    pub strings: LocaleStrings,
}

impl LocalePack {
    pub fn fmt(&self, template: &str, vars: &[(&str, &str)]) -> String {
        let mut out = template.to_string();
        for &(k, v) in vars {
            let needle = format!("{{{}}}", k);
            out = out.replace(&needle, v);
        }
        out
    }

    pub fn builtin_zh_cn() -> Self {
        Self {
            meta: LocaleMeta {
                code: "zh-CN".to_string(),
                name: "简体中文".to_string(),
            },
            strings: LocaleStrings {
                action_move_up: "光标上移".to_string(),
                action_move_down: "光标下移".to_string(),
                action_move_left: "光标左移".to_string(),
                action_move_right: "光标右移".to_string(),
                action_reveal: "翻开格子".to_string(),
                action_toggle_flag: "插旗 / 取消旗帜".to_string(),
                action_chord: "和弦快开 (周围已满旗)".to_string(),
                action_restart: "重新开始".to_string(),
                action_toggle_no_guess: "无猜布局开关".to_string(),
                action_toggle_smart_assist: "智能辅助开关".to_string(),
                action_toggle_nerd_font: "Nerd Font 图标开关".to_string(),
                action_toggle_mouse: "鼠标交互模式开关".to_string(),
                action_cycle_locale: "切换界面语言".to_string(),
                action_cycle_theme: "切换界面皮肤".to_string(),
                action_open_board_config: "地图尺寸 / 模式设置".to_string(),
                action_open_keymap: "快捷键设置".to_string(),
                action_quit: "退出游戏".to_string(),
                unbound_key: "未绑定".to_string(),

                state_on: "开".to_string(),
                state_off: "关".to_string(),
                icon_mode_standard: "标准".to_string(),
                icon_mode_nerd: "Nerd".to_string(),

                notice_no_guess_on: "已开启无猜布局（新局保证纯逻辑可解）".to_string(),
                notice_no_guess_off: "已关闭无猜布局（经典随机布雷）".to_string(),
                notice_smart_on: "已开启智能辅助（固定局面误操作自动修正）".to_string(),
                notice_smart_off: "已关闭智能辅助".to_string(),
                notice_nerd_on: "已切换为 Nerd Font 图标集（需终端启用 Nerd Font 字体）".to_string(),
                notice_nerd_off: "已切换为标准 ASCII/Unicode 字符集".to_string(),
                notice_mouse_on: "已开启鼠标交互（左键翻开 / 右键插旗 / 中键和弦 / 点击表情重开）"
                    .to_string(),
                notice_mouse_off: "已关闭鼠标交互（终端可恢复文本选择与复制）".to_string(),
                notice_locale_changed_fmt: "界面语言已切换为：{name} ({code})".to_string(),
                notice_theme_changed_fmt: "界面皮肤已切换为：{name}".to_string(),
                notice_high_density_fallback:
                    "提示：当前自定义雷密度极高，已生成最大可推导盘面".to_string(),

                keymap_title: " 快捷键设置 (↑/↓ 选择, Enter 改键, Esc 返回) ".to_string(),
                keymap_col_action: "游戏动作".to_string(),
                keymap_col_keys: "当前绑定按键".to_string(),
                keymap_capturing: "<请按键...（替换原有按键）>".to_string(),
                keymap_capturing_add: "<请按键...（追加一个按键）>".to_string(),
                keymap_hint_default:
                    "提示：Enter 替换改键，a 追加按键，Esc 返回，? 查看智能模式说明".to_string(),
                keymap_bound_fmt: "已将「{action}」绑定为 {key}".to_string(),
                keymap_rebound_fmt:
                    "已将「{action}」绑定为 {key}（原「{old_action}」已解除绑定）".to_string(),
                keymap_added_fmt: "已为「{action}」追加按键 {key}".to_string(),
                keymap_add_conflict_fmt: "{key} 已被「{action}」占用，未追加".to_string(),

                board_cfg_title:
                    " 地图尺寸与模式设置 (↑/↓ 选择, ←/→ 或数字键修改, Enter 确认, Esc 返回) "
                        .to_string(),
                board_cfg_col_item: "配置项".to_string(),
                board_cfg_col_desc: "参数与操作说明".to_string(),
                cfg_locale_label: "语言 · 界面语言 (Language)".to_string(),
                cfg_locale_desc_fmt:
                    "[ {name} ({code}) ]  (Enter 或 ←/→ 切换；已加载 {count} 种语言)".to_string(),
                cfg_theme_label: "外观 · 界面皮肤 (Theme)".to_string(),
                cfg_theme_desc_fmt:
                    "[ {name} ]  (Enter 或 ←/→ 切换；已加载 {count} 套皮肤)".to_string(),
                cfg_no_guess_label: "开关 · 无猜布局 (No-Guess)".to_string(),
                cfg_no_guess_desc_fmt:
                    "[ {state} ]  (Enter 或 ←/→ 切换；保证首击后纯逻辑可解)".to_string(),
                cfg_smart_label: "开关 · 智能辅助 (Smart Assist)".to_string(),
                cfg_smart_desc_fmt:
                    "[ {state} ]  (Enter 或 ←/→ 切换；自动修正误操作，对已翻开的数字按插旗键可批量处理周围格子)".to_string(),
                cfg_nerd_label: "开关 · Nerd Font 图标集".to_string(),
                cfg_nerd_desc_fmt:
                    "[ {state} ]  (Enter 或 ←/→ 切换；使用炸弹/旗帜矢量图标)".to_string(),
                cfg_beginner_label: "预设 · 初级 (Beginner)".to_string(),
                cfg_beginner_desc: "9 宽 × 9 高  (10 雷)  [按 Enter 立即开始]".to_string(),
                cfg_intermediate_label: "预设 · 中级 (Intermediate)".to_string(),
                cfg_intermediate_desc: "16 宽 × 16 高 (40 雷)  [按 Enter 立即开始]".to_string(),
                cfg_expert_label: "预设 · 高级 (Expert)".to_string(),
                cfg_expert_desc: "30 宽 × 16 高 (99 雷)  [按 Enter 立即开始]".to_string(),
                cfg_cols_label: "自定义 · 地图宽度 (Cols)".to_string(),
                cfg_cols_desc_fmt:
                    "< {val} >   (范围 {min}~{max}，支持 ←/→ 或直接输入数字)".to_string(),
                cfg_rows_label: "自定义 · 地图高度 (Rows)".to_string(),
                cfg_rows_desc_fmt:
                    "< {val} >   (范围 {min}~{max}，支持 ←/→ 或直接输入数字)".to_string(),
                cfg_mines_label: "自定义 · 地雷数量 (Mines)".to_string(),
                cfg_mines_desc_fmt:
                    "< {val} >  (范围 1~{max}，支持 ←/→ 或直接输入数字)".to_string(),
                cfg_confirm_label: "应用自定义尺寸并开始新局".to_string(),
                cfg_confirm_desc_fmt: "确认生成 {cols} × {rows} 雷区（共 {mines} 颗雷）".to_string(),
                cfg_help_label: "帮助 · 智能模式说明".to_string(),
                cfg_help_desc: "[按 Enter 查看]  智能辅助会替你完成哪些操作".to_string(),

                help_title: " 智能模式说明 ".to_string(),
                help_intro_fmt:
                    "智能辅助（按 [{key}] 开关）开启后，局面已能靠逻辑确定时会自动处理：".to_string(),
                help_line_reveal: "· 对已确定安全的格子按插旗 → 自动翻开".to_string(),
                help_line_flag: "· 对已确定是雷的格子按翻开 → 自动插旗".to_string(),
                help_line_guard: "· 对已正确插旗、且已确定为雷的格子再按插旗 → 保留旗帜".to_string(),
                help_line_bulk:
                    "· 对已翻开的数字按插旗 → 周围格子全部可确定时，一次性插旗 / 翻开".to_string(),
                help_line_chord:
                    "· 对已正确插旗的格子按翻开 → 周围一圈数字做满旗和弦（没标完的数字不生效）"
                        .to_string(),
                help_line_highlight:
                    "· 每次触发时，受影响的格子会闪一次高亮边框：翻开 / 插旗 / 保护各用一种颜色"
                        .to_string(),
                help_footer: "↑/↓ 滚动，Esc / Enter 返回".to_string(),

                small_window_title: " SSH 经典扫雷 ".to_string(),
                small_window_fmt: "\n当前窗口 ({cur_w}×{cur_h}) 小于 {cols}×{rows} 棋盘所需尺寸 ({req_w}×{req_h})\n请放大终端窗口，或按 [{key}] 调整地图大小".to_string(),
                footer_line1_fmt: "地图:{cols}×{rows}({mines}雷) | 无猜[{k_ng}]:{v_ng} 智能[{k_sa}]:{v_sa} 图标[{k_nf}]:{v_nf} 皮肤[{k_theme}]:{v_theme} 语言[{k_lang}]:{v_lang}".to_string(),
                footer_line2_fmt: "翻开:[{k_rev}] 插旗:[{k_flag}] 和弦:[{k_chord}] 重开:[{k_restart}] 设置:[{k_cfg}] 改键:[{k_km}] 退出:[{k_quit}]".to_string(),
                fit_ok_fmt: "当前终端窗口 ({cur_w}×{cur_h}) 可完整容纳所选 {cols}×{rows} 棋盘（需 {req_w}×{req_h}）".to_string(),
                fit_warn_fmt: "提示：所选 {cols}×{rows} 棋盘需要至少 {req_w}×{req_h} 窗口（当前终端为 {cur_w}×{cur_h}），进入前请适当放大窗口".to_string(),
                current_board_fmt: "当前正在进行：{cols} 宽 × {rows} 高，{mines} 颗雷 | 无猜：{v_ng} | 智能：{v_sa} | 图标：{v_nf}".to_string(),
            },
        }
    }

    pub fn builtin_en_us() -> Self {
        Self {
            meta: LocaleMeta {
                code: "en-US".to_string(),
                name: "English".to_string(),
            },
            strings: LocaleStrings {
                action_move_up: "Move Cursor Up".to_string(),
                action_move_down: "Move Cursor Down".to_string(),
                action_move_left: "Move Cursor Left".to_string(),
                action_move_right: "Move Cursor Right".to_string(),
                action_reveal: "Reveal Cell".to_string(),
                action_toggle_flag: "Toggle Flag".to_string(),
                action_chord: "Chord (Open Neighbors)".to_string(),
                action_restart: "Restart Game".to_string(),
                action_toggle_no_guess: "Toggle No-Guess Mode".to_string(),
                action_toggle_smart_assist: "Toggle Smart Assist".to_string(),
                action_toggle_nerd_font: "Toggle Nerd Font Icons".to_string(),
                action_toggle_mouse: "Toggle Mouse Mode".to_string(),
                action_cycle_locale: "Switch Language".to_string(),
                action_cycle_theme: "Switch Theme / Skin".to_string(),
                action_open_board_config: "Board & Mode Settings".to_string(),
                action_open_keymap: "Keymap Settings".to_string(),
                action_quit: "Quit Game".to_string(),
                unbound_key: "Unbound".to_string(),

                state_on: "ON".to_string(),
                state_off: "OFF".to_string(),
                icon_mode_standard: "Std".to_string(),
                icon_mode_nerd: "Nerd".to_string(),

                notice_no_guess_on: "No-Guess mode ON (new boards are logically solvable)"
                    .to_string(),
                notice_no_guess_off: "No-Guess mode OFF (classic random mine placement)"
                    .to_string(),
                notice_smart_on: "Smart Assist ON (auto-corrects determined moves)".to_string(),
                notice_smart_off: "Smart Assist OFF".to_string(),
                notice_nerd_on: "Switched to Nerd Font icons (requires Nerd Font in terminal)"
                    .to_string(),
                notice_nerd_off: "Switched to standard ASCII/Unicode symbols".to_string(),
                notice_mouse_on:
                    "Mouse mode ON (left: reveal / right: flag / middle: chord / click face to restart)"
                        .to_string(),
                notice_mouse_off:
                    "Mouse mode OFF (terminal text selection and copy are restored)".to_string(),
                notice_locale_changed_fmt: "Language switched to: {name} ({code})".to_string(),
                notice_theme_changed_fmt: "Theme switched to: {name}".to_string(),
                notice_high_density_fallback:
                    "Notice: extreme mine density; generated maximally solvable board".to_string(),

                keymap_title: " Keymap Settings (Up/Down: Select, Enter: Rebind, Esc: Back) "
                    .to_string(),
                keymap_col_action: "Action".to_string(),
                keymap_col_keys: "Bound Keys".to_string(),
                keymap_capturing: "<Press any key... (replace)>".to_string(),
                keymap_capturing_add: "<Press any key... (add)>".to_string(),
                keymap_hint_default:
                    "Tip: Enter replaces the binding, a adds an extra key, Esc goes back, ? opens the smart-mode help"
                        .to_string(),
                keymap_bound_fmt: "Bound \"{action}\" to {key}".to_string(),
                keymap_rebound_fmt: "Bound \"{action}\" to {key} (unbound \"{old_action}\")"
                    .to_string(),
                keymap_added_fmt: "Added {key} to \"{action}\"".to_string(),
                keymap_add_conflict_fmt:
                    "{key} is already used by \"{action}\", nothing added".to_string(),

                board_cfg_title:
                    " Board & Mode Settings (Up/Down: Select, Left/Right or Digits: Edit, Enter: Apply, Esc: Back) "
                        .to_string(),
                board_cfg_col_item: "Setting".to_string(),
                board_cfg_col_desc: "Value & Instructions".to_string(),
                cfg_locale_label: "Language / Locale".to_string(),
                cfg_locale_desc_fmt:
                    "[ {name} ({code}) ]  (Enter or Left/Right to cycle; {count} loaded)"
                        .to_string(),
                cfg_theme_label: "Appearance · Skin / Theme".to_string(),
                cfg_theme_desc_fmt:
                    "[ {name} ]  (Enter or Left/Right to cycle; {count} loaded)".to_string(),
                cfg_no_guess_label: "Mode · No-Guess Board".to_string(),
                cfg_no_guess_desc_fmt:
                    "[ {state} ]  (Enter or Left/Right to toggle; guarantees logical solvability)"
                        .to_string(),
                cfg_smart_label: "Mode · Smart Assist".to_string(),
                cfg_smart_desc_fmt:
                    "[ {state} ]  (Enter or Left/Right to toggle; fixes determined misclicks, flag a revealed number to bulk-resolve its neighbors)"
                        .to_string(),
                cfg_nerd_label: "Display · Nerd Font Icons".to_string(),
                cfg_nerd_desc_fmt:
                    "[ {state} ]  (Enter or Left/Right to toggle; uses vector bomb/flag glyphs)"
                        .to_string(),
                cfg_beginner_label: "Preset · Beginner".to_string(),
                cfg_beginner_desc: "9 W × 9 H  (10 Mines)  [Press Enter to start]".to_string(),
                cfg_intermediate_label: "Preset · Intermediate".to_string(),
                cfg_intermediate_desc: "16 W × 16 H (40 Mines)  [Press Enter to start]".to_string(),
                cfg_expert_label: "Preset · Expert".to_string(),
                cfg_expert_desc: "30 W × 16 H (99 Mines)  [Press Enter to start]".to_string(),
                cfg_cols_label: "Custom · Board Width (Cols)".to_string(),
                cfg_cols_desc_fmt:
                    "< {val} >   (Range {min}~{max}, use Left/Right or type digits)".to_string(),
                cfg_rows_label: "Custom · Board Height (Rows)".to_string(),
                cfg_rows_desc_fmt:
                    "< {val} >   (Range {min}~{max}, use Left/Right or type digits)".to_string(),
                cfg_mines_label: "Custom · Mine Count (Mines)".to_string(),
                cfg_mines_desc_fmt:
                    "< {val} >  (Range 1~{max}, use Left/Right or type digits)".to_string(),
                cfg_confirm_label: "Apply Custom Board & Start".to_string(),
                cfg_confirm_desc_fmt: "Start new {cols} × {rows} game with {mines} mines"
                    .to_string(),
                cfg_help_label: "Help · Smart Mode".to_string(),
                cfg_help_desc: "[Press Enter]  What Smart Assist does for you".to_string(),

                help_title: " Smart Mode Help ".to_string(),
                help_intro_fmt:
                    "With Smart Assist on (toggle with [{key}]), these are handled automatically once the board makes them certain:"
                        .to_string(),
                help_line_reveal: "- Flag on a cell deduced safe -> it is revealed".to_string(),
                help_line_flag: "- Reveal on a cell deduced to be a mine -> it gets flagged"
                    .to_string(),
                help_line_guard:
                    "- Flag again on a correct flag that is deduced to be a mine -> the flag is kept"
                        .to_string(),
                help_line_bulk:
                    "- Flag on a revealed number -> if every hidden neighbour is determined, they are all flagged / revealed at once"
                        .to_string(),
                help_line_chord:
                    "- Reveal on a correct flag -> every adjacent number is chorded (numbers not fully flagged stay untouched)"
                        .to_string(),
                help_line_highlight:
                    "- Each trigger flashes a border on the affected cells: reveal / flag / guard each have their own colour"
                        .to_string(),
                help_footer: "Up/Down scroll, Esc / Enter go back".to_string(),

                small_window_title: " SSH Minesweeper ".to_string(),
                small_window_fmt: "\nTerminal ({cur_w}×{cur_h}) is smaller than required ({req_w}×{req_h}) for {cols}×{rows} board.\nEnlarge your window or press [{key}] to resize the board.".to_string(),
                footer_line1_fmt: "Board:{cols}×{rows}({mines}) | NoGuess[{k_ng}]:{v_ng} Smart[{k_sa}]:{v_sa} Icons[{k_nf}]:{v_nf} Theme[{k_theme}]:{v_theme} Lang[{k_lang}]:{v_lang}".to_string(),
                footer_line2_fmt: "Reveal:[{k_rev}] Flag:[{k_flag}] Chord:[{k_chord}] Restart:[{k_restart}] Config:[{k_cfg}] Keys:[{k_km}] Quit:[{k_quit}]".to_string(),
                fit_ok_fmt: "Current terminal ({cur_w}×{cur_h}) fits the {cols}×{rows} board (needs {req_w}×{req_h})".to_string(),
                fit_warn_fmt: "Warning: {cols}×{rows} board requires at least {req_w}×{req_h} (current terminal: {cur_w}×{cur_h})".to_string(),
                current_board_fmt: "Active: {cols} W × {rows} H, {mines} Mines | NoGuess: {v_ng} | Smart: {v_sa} | Icons: {v_nf}".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct PartialLocaleMeta {
    code: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct PartialLocaleFile {
    #[serde(default)]
    meta: PartialLocaleMeta,
    #[serde(default)]
    strings: PartialLocaleStrings,
}

#[derive(Debug, Clone)]
pub struct LocalizationManager {
    locales: Vec<LocalePack>,
    pub default_idx: usize,
}

impl Default for LocalizationManager {
    fn default() -> Self {
        Self {
            locales: vec![LocalePack::builtin_zh_cn(), LocalePack::builtin_en_us()],
            default_idx: 0,
        }
    }
}

impl LocalizationManager {
    pub fn load_or_init(dir: &str, default_locale: &str, fallback_locale: &str) -> Result<Self> {
        let dir_path = Path::new(dir);
        if !dir_path.exists() {
            fs::create_dir_all(dir_path)
                .with_context(|| format!("创建语言包目录 {} 失败", dir))?;
        }

        let has_any_toml = fs::read_dir(dir_path)
            .with_context(|| format!("读取语言包目录 {} 失败", dir))?
            .flatten()
            .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"));

        if !has_any_toml {
            for builtin in [LocalePack::builtin_zh_cn(), LocalePack::builtin_en_us()] {
                let file_path = dir_path.join(format!("{}.toml", builtin.meta.code));
                let content = toml::to_string_pretty(&builtin)
                    .with_context(|| format!("序列化默认语言包 {} 失败", builtin.meta.code))?;
                fs::write(&file_path, content)
                    .with_context(|| format!("写入语言包 {} 失败", file_path.display()))?;
            }
        }

        let mut raw_entries: Vec<(String, PartialLocaleFile)> = Vec::new();
        for entry in fs::read_dir(dir_path)
            .with_context(|| format!("读取语言包目录 {} 失败", dir))?
            .flatten()
        {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("toml") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();
            let raw_text = fs::read_to_string(&path)
                .with_context(|| format!("读取语言文件 {} 失败", path.display()))?;
            let parsed: PartialLocaleFile = toml::from_str(&raw_text)
                .with_context(|| format!("解析语言文件 {} 失败", path.display()))?;
            raw_entries.push((stem, parsed));
        }

        if raw_entries.is_empty() {
            return Ok(Self::default());
        }

        let builtin_base = if fallback_locale.eq_ignore_ascii_case("zh-CN") {
            LocalePack::builtin_zh_cn().strings
        } else {
            LocalePack::builtin_en_us().strings
        };

        let resolved_fallback = raw_entries
            .iter()
            .find(|(stem, f)| {
                let code = f.meta.code.as_deref().unwrap_or(stem.as_str());
                code.eq_ignore_ascii_case(fallback_locale)
            })
            .map(|(_, f)| builtin_base.with_fallback(f.strings.clone()))
            .unwrap_or(builtin_base);

        let mut locales: Vec<LocalePack> = raw_entries
            .into_iter()
            .map(|(stem, f)| {
                let code = f.meta.code.unwrap_or_else(|| stem.clone());
                let name = f.meta.name.unwrap_or_else(|| code.clone());
                let base_for_code = if code.eq_ignore_ascii_case("zh-CN") {
                    LocalePack::builtin_zh_cn().strings
                } else {
                    resolved_fallback.clone()
                };
                let strings = base_for_code.with_fallback(f.strings);
                LocalePack {
                    meta: LocaleMeta { code, name },
                    strings,
                }
            })
            .collect();

        locales.sort_by(|a, b| a.meta.code.cmp(&b.meta.code));

        let default_idx = locales
            .iter()
            .position(|l| l.meta.code.eq_ignore_ascii_case(default_locale))
            .or_else(|| {
                locales
                    .iter()
                    .position(|l| l.meta.code.eq_ignore_ascii_case(fallback_locale))
            })
            .unwrap_or(0);

        Ok(Self {
            locales,
            default_idx,
        })
    }

    pub fn len(&self) -> usize {
        self.locales.len()
    }

    pub fn get(&self, idx: usize) -> &LocalePack {
        &self.locales[idx % self.locales.len()]
    }

    pub fn next_idx(&self, current: usize) -> usize {
        (current + 1) % self.locales.len()
    }

    pub fn prev_idx(&self, current: usize) -> usize {
        (current + self.locales.len() - 1) % self.locales.len()
    }
}
