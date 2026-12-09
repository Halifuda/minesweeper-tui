use crate::game::{
    BoardConfigFocus, CellState, Game, HighlightKind, HitTarget, PlayStatus, Screen, MAX_COLS,
    MAX_ROWS, MIN_DIM,
};
use std::collections::HashMap;
use crate::keymap::{Action, RebindMode};
use crate::theme::ResolvedTheme;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Row, Table, Wrap},
    Frame,
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EdgeTier {
    RevealedInner,
    HiddenInner,
    Frontier,
    HighlightGuard,
    HighlightFlag,
    HighlightReveal,
    Exploded,
    Cursor,
}

impl EdgeTier {
    fn style(self, theme: &ResolvedTheme) -> Style {
        match self {
            EdgeTier::RevealedInner => Style::default()
                .fg(theme.fg_border_revealed)
                .bg(theme.bg_board),
            EdgeTier::HiddenInner => Style::default()
                .fg(theme.fg_border_hidden)
                .bg(theme.bg_board),
            EdgeTier::Frontier => Style::default()
                .fg(theme.fg_border_frontier)
                .bg(theme.bg_board),
            EdgeTier::HighlightGuard => Style::default()
                .fg(theme.fg_highlight_guard)
                .bg(theme.bg_board)
                .add_modifier(Modifier::BOLD),
            EdgeTier::HighlightFlag => Style::default()
                .fg(theme.fg_highlight_flag)
                .bg(theme.bg_board)
                .add_modifier(Modifier::BOLD),
            EdgeTier::HighlightReveal => Style::default()
                .fg(theme.fg_highlight_reveal)
                .bg(theme.bg_board)
                .add_modifier(Modifier::BOLD),
            EdgeTier::Exploded => Style::default()
                .fg(theme.fg_exploded)
                .bg(theme.bg_board)
                .add_modifier(Modifier::BOLD),
            EdgeTier::Cursor => Style::default()
                .fg(theme.fg_cursor)
                .bg(theme.bg_board)
                .add_modifier(Modifier::BOLD),
        }
    }

    fn is_heavy(self) -> bool {
        matches!(
            self,
            EdgeTier::Cursor
                | EdgeTier::Exploded
                | EdgeTier::HighlightGuard
                | EdgeTier::HighlightFlag
                | EdgeTier::HighlightReveal
        )
    }
}

fn fit_centered(text: &str, target_cols: usize) -> String {
    let mut clipped = String::new();
    let mut used_w = 0;
    for ch in text.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used_w + w > target_cols {
            break;
        }
        clipped.push(ch);
        used_w += w;
    }
    let total_pad = target_cols.saturating_sub(used_w);
    let left_pad = total_pad / 2;
    let right_pad = total_pad - left_pad;
    format!(
        "{}{}{}",
        " ".repeat(left_pad),
        clipped,
        " ".repeat(right_pad)
    )
}

fn wrapped_line_count(text: &str, max_width: u16) -> u16 {
    let max_w = max_width.max(1) as usize;
    let mut lines = 1u16;
    let mut cur_w = 0usize;
    for word in text.split(' ') {
        let w = UnicodeWidthStr::width(word);
        if cur_w == 0 {
            cur_w = w;
        } else if cur_w + 1 + w <= max_w {
            cur_w += 1 + w;
        } else {
            lines += 1;
            cur_w = w;
        }
    }
    lines
}

pub fn render(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let theme = &game.theme().colors;
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.bg_canvas).fg(theme.fg_text)),
        area,
    );

    match &game.screen {
        Screen::Board => render_board(frame, game),
        Screen::BoardConfig {
            focus,
            cols,
            rows,
            mines,
            ..
        } => render_board_config(frame, game, *focus, *cols, *rows, *mines),
        Screen::KeyConfig {
            selected,
            capturing,
            notice,
        } => render_keymap_config(frame, game, *selected, *capturing, notice.as_deref()),
        Screen::Help { scroll, .. } => render_help(frame, game, *scroll),
    }
}

/// 帮助界面：逐条说明智能辅助会替玩家做什么
fn render_help(frame: &mut Frame, game: &Game, scroll: u16) {
    let full_area = frame.area();
    let theme = &game.theme().colors;
    let loc = game.locale();
    let msgs = &loc.strings;

    let smart_key = game
        .keymap
        .keys_for(Action::ToggleSmartAssist, &msgs.unbound_key);
    let intro = loc.fmt(&msgs.help_intro_fmt, &[("key", &smart_key)]);

    let body = vec![
        Line::from(Span::styled(
            intro,
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(""),
        Line::from(Span::styled(
            msgs.help_line_reveal.as_str(),
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(Span::styled(
            msgs.help_line_flag.as_str(),
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(Span::styled(
            msgs.help_line_guard.as_str(),
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(Span::styled(
            msgs.help_line_bulk.as_str(),
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(Span::styled(
            msgs.help_line_chord.as_str(),
            Style::default().fg(theme.fg_text).bg(theme.bg_panel),
        )),
        Line::from(""),
        Line::from(Span::styled(
            msgs.help_line_highlight.as_str(),
            Style::default().fg(theme.fg_muted).bg(theme.bg_panel),
        )),
    ];

    let desired_w = 84u16.min(full_area.width.saturating_sub(2)).max(40);
    let desired_h = 16u16.min(full_area.height.saturating_sub(2)).max(8);
    let area = centered_rect(desired_w, desired_h, full_area);

    let para = Paragraph::new(body)
        .scroll((scroll, 0))
        .wrap(Wrap { trim: true })
        .style(Style::default().fg(theme.fg_text).bg(theme.bg_panel))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(theme.fg_panel_border)
                        .bg(theme.bg_panel),
                )
                .style(Style::default().bg(theme.bg_panel))
                .title(msgs.help_title.as_str())
                .title_bottom(Line::from(msgs.help_footer.as_str()).centered()),
        );
    frame.render_widget(para, area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect::new(x, y, w, h)
}

fn board_pixel_dims(cols: usize, rows: usize, footer_h: u16) -> (u16, u16) {
    let grid_w = (cols as u16) * 4 + 1;
    let total_h = 3 + ((rows as u16) * 2 + 1) + footer_h;
    (grid_w, total_h)
}

/// 棋盘界面的三段式布局，渲染与鼠标命中检测共用同一份几何计算
struct BoardGeometry {
    header: Rect,
    grid: Rect,
    footer: Rect,
}

fn footer_dims(game: &Game, area: Rect) -> (u16, u16) {
    let (line1, line2, _) = build_footer_texts(game);
    let footer_w = area.width.saturating_sub(2).max(1);
    let footer_h = wrapped_line_count(&line1, footer_w) + wrapped_line_count(&line2, footer_w);
    (footer_w, footer_h)
}

fn board_geometry(game: &Game, area: Rect) -> Option<BoardGeometry> {
    let (footer_w, footer_h) = footer_dims(game, area);
    let (grid_w, min_h) = board_pixel_dims(game.cols, game.rows, footer_h);
    if area.width < grid_w || area.height < min_h {
        return None;
    }

    let container = centered_rect(area.width, min_h, area);
    let grid_h = (game.rows as u16) * 2 + 1;
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(grid_h),
            Constraint::Length(footer_h),
        ])
        .split(container);

    let board_x = container.x + (container.width.saturating_sub(grid_w)) / 2;
    let footer_x = container.x + (container.width.saturating_sub(footer_w)) / 2;

    Some(BoardGeometry {
        header: Rect::new(board_x, v_chunks[0].y, grid_w, 3),
        grid: Rect::new(board_x, v_chunks[1].y, grid_w, grid_h),
        footer: Rect::new(footer_x, v_chunks[2].y, footer_w, footer_h),
    })
}

/// 状态栏中间表情按钮的横向范围（与 render_board 中的拼接方式保持一致）
fn face_span_x(header: Rect) -> (u16, u16) {
    let grid_w = header.width;
    let inner_w = (grid_w as usize).saturating_sub(2);
    let face_cols = 9u16;
    let total_pad = inner_w.saturating_sub(5 + face_cols as usize + 5);
    let left_pad = (total_pad / 2) as u16;
    let start = header.x + 1 + 5 + left_pad;
    (start, start + face_cols)
}

/// 设置界面的表格区与底部信息区，渲染与鼠标命中检测共用
fn board_config_areas(full_area: Rect) -> (Rect, Rect) {
    let table_h = (BoardConfigFocus::ALL.len() as u16) + 5;
    let info_h = 4u16;
    let desired_w = 96u16.min(full_area.width.saturating_sub(2)).max(64);
    let area = centered_rect(desired_w, table_h + info_h, full_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(table_h.min(area.height.saturating_sub(info_h))),
            Constraint::Length(info_h),
        ])
        .split(area);
    (chunks[0], chunks[1])
}

fn keymap_areas(full_area: Rect) -> (Rect, Rect) {
    let table_h = (Action::ALL.len() as u16) + 5;
    let status_h = 3u16;
    let desired_w = 82u16.min(full_area.width.saturating_sub(2)).max(60);
    let area = centered_rect(desired_w, table_h + status_h, full_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(table_h.min(area.height.saturating_sub(status_h))),
            Constraint::Length(status_h),
        ])
        .split(area);
    (chunks[0], chunks[1])
}

/// 表格行命中：边框占 1 行、表头占 1 行，之后每行高度为 1
fn table_row_at(table_area: Rect, row_count: usize, x: u16, y: u16) -> Option<usize> {
    if x < table_area.x || x >= table_area.x + table_area.width {
        return None;
    }
    let rows_top = table_area.y + 2;
    if y < rows_top || y >= table_area.y + table_area.height {
        return None;
    }
    let idx = (y - rows_top) as usize;
    (idx < row_count).then_some(idx)
}

/// 把终端坐标翻译成可交互区域
pub fn hit_test(game: &Game, area: Rect, x: u16, y: u16) -> HitTarget {
    match &game.screen {
        Screen::Board => {
            let Some(geom) = board_geometry(game, area) else {
                return HitTarget::None;
            };

            let (face_x, face_end) = face_span_x(geom.header);
            if y == geom.header.y + 1 && x >= face_x && x < face_end {
                return HitTarget::Face;
            }

            if x < geom.grid.x || y < geom.grid.y {
                return HitTarget::None;
            }
            let dx = x - geom.grid.x;
            let dy = y - geom.grid.y;
            if dx >= geom.grid.width || dy >= geom.grid.height {
                return HitTarget::None;
            }
            // 每格占 4 列 × 2 行（左侧竖线 + 3 列内容，上方横线 + 1 行内容），
            // 落在右/下边框上的点击归到最后一格
            let c = ((dx / 4) as usize).min(game.cols - 1);
            let r = ((dy / 2) as usize).min(game.rows - 1);
            HitTarget::Cell(r, c)
        }
        Screen::BoardConfig { .. } => {
            let (table_area, _) = board_config_areas(area);
            match table_row_at(table_area, BoardConfigFocus::ALL.len(), x, y) {
                Some(idx) => HitTarget::BoardConfigRow(idx),
                None => HitTarget::None,
            }
        }
        Screen::KeyConfig { .. } => {
            let (table_area, _) = keymap_areas(area);
            match table_row_at(table_area, Action::ALL.len(), x, y) {
                Some(idx) => HitTarget::KeyConfigRow(idx),
                None => HitTarget::None,
            }
        }
        Screen::Help { .. } => HitTarget::None,
    }
}

fn build_footer_texts(game: &Game) -> (String, String, bool) {
    let loc = game.locale();
    let thm = game.theme();
    let msgs = &loc.strings;
    let no_guess_badge = if game.no_guess {
        &msgs.state_on
    } else {
        &msgs.state_off
    };
    let smart_badge = if game.smart_assist {
        &msgs.state_on
    } else {
        &msgs.state_off
    };
    let nerd_badge = if game.nerd_font {
        &msgs.icon_mode_nerd
    } else {
        &msgs.icon_mode_standard
    };

    let cols_s = game.cols.to_string();
    let rows_s = game.rows.to_string();
    let mines_s = game.total_mines.to_string();
    let k_ng = game.keymap.keys_for(Action::ToggleNoGuess, &msgs.unbound_key);
    let k_sa = game
        .keymap
        .keys_for(Action::ToggleSmartAssist, &msgs.unbound_key);
    let k_nf = game
        .keymap
        .keys_for(Action::ToggleNerdFont, &msgs.unbound_key);
    let k_theme = game.keymap.keys_for(Action::CycleTheme, &msgs.unbound_key);
    let k_lang = game.keymap.keys_for(Action::CycleLocale, &msgs.unbound_key);
    let short_theme_name = thm
        .meta
        .name
        .split('/')
        .next()
        .unwrap_or(&thm.meta.name)
        .trim();

    let line1 = loc.fmt(
        &msgs.footer_line1_fmt,
        &[
            ("cols", &cols_s),
            ("rows", &rows_s),
            ("mines", &mines_s),
            ("k_ng", &k_ng),
            ("v_ng", no_guess_badge),
            ("k_sa", &k_sa),
            ("v_sa", smart_badge),
            ("k_nf", &k_nf),
            ("v_nf", nerd_badge),
            ("k_theme", &k_theme),
            ("v_theme", short_theme_name),
            ("k_lang", &k_lang),
            ("v_lang", &loc.meta.name),
        ],
    );

    if let Some(ref notice) = game.status_notice {
        (line1, notice.clone(), true)
    } else {
        let k_rev = game.keymap.keys_for(Action::Reveal, &msgs.unbound_key);
        let k_flag = game.keymap.keys_for(Action::ToggleFlag, &msgs.unbound_key);
        let k_chord = game.keymap.keys_for(Action::Chord, &msgs.unbound_key);
        let k_restart = game.keymap.keys_for(Action::Restart, &msgs.unbound_key);
        let k_cfg = game
            .keymap
            .keys_for(Action::OpenBoardConfig, &msgs.unbound_key);
        let k_km = game.keymap.keys_for(Action::OpenKeymap, &msgs.unbound_key);
        let k_quit = game.keymap.keys_for(Action::Quit, &msgs.unbound_key);

        let line2 = loc.fmt(
            &msgs.footer_line2_fmt,
            &[
                ("k_rev", &k_rev),
                ("k_flag", &k_flag),
                ("k_chord", &k_chord),
                ("k_restart", &k_restart),
                ("k_cfg", &k_cfg),
                ("k_km", &k_km),
                ("k_quit", &k_quit),
            ],
        );
        (line1, line2, false)
    }
}

fn render_board(frame: &mut Frame, game: &Game) {
    let area = frame.area();
    let theme = &game.theme().colors;
    let loc = game.locale();
    let msgs = &loc.strings;
    let active_syms = if game.nerd_font {
        game.config.symbols.nerd.clone()
    } else {
        game.config.symbols.as_standard_set()
    };

    let (footer_line1, footer_line2_text, is_notice) = build_footer_texts(game);
    let (_, footer_h) = footer_dims(game, area);
    let (grid_w, min_h) = board_pixel_dims(game.cols, game.rows, footer_h);

    let Some(geom) = board_geometry(game, area) else {
        let box_area = centered_rect(64, 6, area);
        let msg_text = loc.fmt(
            &msgs.small_window_fmt,
            &[
                ("cur_w", &area.width.to_string()),
                ("cur_h", &area.height.to_string()),
                ("cols", &game.cols.to_string()),
                ("rows", &game.rows.to_string()),
                ("req_w", &grid_w.to_string()),
                ("req_h", &min_h.to_string()),
                (
                    "key",
                    &game
                        .keymap
                        .keys_for(Action::OpenBoardConfig, &msgs.unbound_key),
                ),
            ],
        );

        let msg = Paragraph::new(msg_text)
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.fg_text).bg(theme.bg_panel))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(
                        Style::default()
                            .fg(theme.fg_panel_border)
                            .bg(theme.bg_panel),
                    )
                    .style(Style::default().bg(theme.bg_panel))
                    .title(msgs.small_window_title.as_str()),
            );
        frame.render_widget(msg, box_area);
        return;
    };

    let header_area = geom.header;
    let grid_area = geom.grid;
    let footer_area = geom.footer;

    // 1. 顶部经典扫雷状态栏
    let remaining_mines = (game.total_mines as isize - game.flags_placed() as isize).clamp(-99, 999);
    let left_counter = format!(" {:03} ", remaining_mines);
    let right_timer = format!(" {:03} ", game.elapsed_secs.min(999));
    let (raw_face, face_color) = match game.status {
        PlayStatus::Ready => (active_syms.face_ready.as_str(), theme.face_ready_fg),
        PlayStatus::Playing => (active_syms.face_playing.as_str(), theme.face_playing_fg),
        PlayStatus::Won => (active_syms.face_won.as_str(), theme.face_won_fg),
        PlayStatus::Lost => (active_syms.face_lost.as_str(), theme.face_lost_fg),
    };
    let face = fit_centered(raw_face, 9);

    let inner_w = (grid_w as usize).saturating_sub(2);
    let face_cols = UnicodeWidthStr::width(face.as_str());
    let total_pad = inner_w.saturating_sub(5 + face_cols + 5);
    let left_pad = total_pad / 2;
    let right_pad = total_pad - left_pad;

    let panel_border = Style::default()
        .fg(theme.fg_panel_border)
        .bg(theme.bg_panel);
    let panel_fill = Style::default().bg(theme.bg_panel);
    let led_style = Style::default()
        .fg(theme.led_fg)
        .bg(theme.led_bg)
        .add_modifier(Modifier::BOLD);

    let header_lines = vec![
        Line::from(Span::styled(
            format!("┌{}┐", "─".repeat(inner_w)),
            panel_border,
        )),
        Line::from(vec![
            Span::styled("│", panel_border),
            Span::styled(left_counter, led_style),
            Span::styled(" ".repeat(left_pad), panel_fill),
            Span::styled(
                face,
                Style::default()
                    .fg(face_color)
                    .bg(theme.bg_panel)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ".repeat(right_pad), panel_fill),
            Span::styled(right_timer, led_style),
            Span::styled("│", panel_border),
        ]),
        Line::from(Span::styled(
            format!("└{}┘", "─".repeat(inner_w)),
            panel_border,
        )),
    ];
    frame.render_widget(Paragraph::new(header_lines), header_area);

    // 2. 统一底色 4×2 网格棋盘
    let cell_hidden = fit_centered(&active_syms.hidden, 3);
    let cell_flag = fit_centered(&active_syms.flag, 3);
    let cell_wrong_flag = fit_centered(&active_syms.wrong_flag, 3);
    let cell_mine = fit_centered(&active_syms.mine, 3);
    let cell_empty = fit_centered(&active_syms.empty, 3);

    let mut grid_lines = Vec::with_capacity(grid_area.height as usize);
    let (cr, cc) = game.cursor;
    let highlights: HighlightMap = game
        .active_highlights()
        .map(|(r, c, kind)| ((r, c), kind))
        .collect();

    for hr in 0..=game.rows {
        let mut h_spans = Vec::with_capacity(game.cols * 2 + 1);
        for hc in 0..=game.cols {
            let (ch, style) = vertex_glyph(hr, hc, game, theme, &highlights);
            h_spans.push(Span::styled(ch, style));

            if hc < game.cols {
                let (seg, seg_style) = horiz_edge_glyph(hr, hc, game, theme, &highlights);
                h_spans.push(Span::styled(seg, seg_style));
            }
        }
        grid_lines.push(Line::from(h_spans));

        if hr < game.rows {
            let r = hr;
            let mut row_spans = Vec::with_capacity(game.cols * 2 + 1);

            for c in 0..game.cols {
                let (v_ch, v_style) = vert_edge_glyph(r, c, game, theme, &highlights);
                row_spans.push(Span::styled(v_ch, v_style));

                let cell = game.grid[r][c];
                let is_cursor = (r, c) == (cr, cc);
                let is_exploded = game.exploded_at == Some((r, c));

                let (label, style) = match cell.state {
                    CellState::Hidden => (
                        cell_hidden.clone(),
                        Style::default()
                            .fg(if is_cursor {
                                theme.fg_cursor
                            } else {
                                theme.fg_tile_dot
                            })
                            .bg(theme.bg_board)
                            .add_modifier(if is_cursor {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    ),
                    CellState::Flagged => {
                        if game.status == PlayStatus::Lost && !cell.has_mine {
                            (
                                cell_wrong_flag.clone(),
                                Style::default()
                                    .fg(theme.wrong_flag_fg)
                                    .bg(theme.bg_board)
                                    .add_modifier(Modifier::BOLD),
                            )
                        } else {
                            (
                                cell_flag.clone(),
                                Style::default()
                                    .fg(theme.flag_fg)
                                    .bg(theme.bg_board)
                                    .add_modifier(Modifier::BOLD),
                            )
                        }
                    }
                    CellState::Revealed if cell.has_mine => (
                        cell_mine.clone(),
                        Style::default()
                            .fg(if is_exploded {
                                theme.fg_exploded
                            } else {
                                theme.mine_fg
                            })
                            .bg(theme.bg_board)
                            .add_modifier(Modifier::BOLD),
                    ),
                    CellState::Revealed if cell.adj_mines == 0 => {
                        (cell_empty.clone(), Style::default().bg(theme.bg_board))
                    }
                    CellState::Revealed => {
                        let (text, fg_color) = number_cell_appearance(cell.adj_mines, theme);
                        (
                            text.to_string(),
                            Style::default()
                                .fg(fg_color)
                                .bg(theme.bg_board)
                                .add_modifier(Modifier::BOLD),
                        )
                    }
                };

                row_spans.push(Span::styled(label, style));
            }

            let (right_v, right_style) = vert_edge_glyph(r, game.cols, game, theme, &highlights);
            row_spans.push(Span::styled(right_v, right_style));
            grid_lines.push(Line::from(row_spans));
        }
    }

    frame.render_widget(Paragraph::new(grid_lines), grid_area);

    // 3. 底部操作栏与实时状态提示
    let line2_style = if is_notice {
        Style::default()
            .fg(theme.fg_cursor)
            .bg(theme.bg_canvas)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.fg_muted).bg(theme.bg_canvas)
    };

    let footer = Paragraph::new(vec![
        Line::from(Span::styled(
            footer_line1,
            Style::default().fg(theme.fg_muted).bg(theme.bg_canvas),
        )),
        Line::from(Span::styled(footer_line2_text, line2_style)),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true });
    frame.render_widget(footer, footer_area);
}

type HighlightMap = HashMap<(usize, usize), HighlightKind>;

fn highlight_tier(kind: HighlightKind) -> EdgeTier {
    match kind {
        HighlightKind::Reveal => EdgeTier::HighlightReveal,
        HighlightKind::Flag => EdgeTier::HighlightFlag,
        HighlightKind::Guard => EdgeTier::HighlightGuard,
    }
}

fn horiz_edge_tier(hr: usize, c: usize, game: &Game, hl: &HighlightMap) -> EdgeTier {
    let (cr, cc) = game.cursor;
    if (hr == cr || hr == cr + 1) && c == cc {
        return EdgeTier::Cursor;
    }
    if let Some((er, ec)) = game.exploded_at {
        if (hr == er || hr == er + 1) && c == ec {
            return EdgeTier::Exploded;
        }
    }
    // 该横线两侧的格子：上方 (hr-1, c) 与下方 (hr, c)
    let touched = hl
        .get(&(hr, c))
        .or_else(|| hr.checked_sub(1).and_then(|r| hl.get(&(r, c))));
    if let Some(&kind) = touched {
        return highlight_tier(kind);
    }

    let top_rev = (hr > 0).then(|| game.grid[hr - 1][c].state == CellState::Revealed);
    let bot_rev = (hr < game.rows).then(|| game.grid[hr][c].state == CellState::Revealed);

    match (top_rev, bot_rev) {
        (Some(true), Some(false)) | (Some(false), Some(true)) => EdgeTier::Frontier,
        (Some(true), _) | (_, Some(true)) => EdgeTier::RevealedInner,
        _ => EdgeTier::HiddenInner,
    }
}

fn vert_edge_tier(r: usize, vc: usize, game: &Game, hl: &HighlightMap) -> EdgeTier {
    let (cr, cc) = game.cursor;
    if r == cr && (vc == cc || vc == cc + 1) {
        return EdgeTier::Cursor;
    }
    if let Some((er, ec)) = game.exploded_at {
        if r == er && (vc == ec || vc == ec + 1) {
            return EdgeTier::Exploded;
        }
    }
    // 该竖线两侧的格子：左侧 (r, vc-1) 与右侧 (r, vc)
    let touched = hl
        .get(&(r, vc))
        .or_else(|| vc.checked_sub(1).and_then(|c| hl.get(&(r, c))));
    if let Some(&kind) = touched {
        return highlight_tier(kind);
    }

    let left_rev = (vc > 0).then(|| game.grid[r][vc - 1].state == CellState::Revealed);
    let right_rev = (vc < game.cols).then(|| game.grid[r][vc].state == CellState::Revealed);

    match (left_rev, right_rev) {
        (Some(true), Some(false)) | (Some(false), Some(true)) => EdgeTier::Frontier,
        (Some(true), _) | (_, Some(true)) => EdgeTier::RevealedInner,
        _ => EdgeTier::HiddenInner,
    }
}

fn vertex_glyph(
    hr: usize,
    hc: usize,
    game: &Game,
    theme: &ResolvedTheme,
    hl: &HighlightMap,
) -> (&'static str, Style) {
    let up = (hr > 0).then(|| vert_edge_tier(hr - 1, hc, game, hl));
    let down = (hr < game.rows).then(|| vert_edge_tier(hr, hc, game, hl));
    let left = (hc > 0).then(|| horiz_edge_tier(hr, hc - 1, game, hl));
    let right = (hc < game.cols).then(|| horiz_edge_tier(hr, hc, game, hl));

    let max_tier = [up, down, left, right]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or(EdgeTier::HiddenInner);

    let u = up == Some(max_tier);
    let d = down == Some(max_tier);
    let l = left == Some(max_tier);
    let r = right == Some(max_tier);

    let ch = if max_tier.is_heavy() {
        match (u, d, l, r) {
            (false, true, false, true) => "┏",
            (false, true, true, false) => "┓",
            (true, false, false, true) => "┗",
            (true, false, true, false) => "┛",
            (true, true, false, true) => "┣",
            (true, true, true, false) => "┫",
            (false, true, true, true) => "┳",
            (true, false, true, true) => "┻",
            (true, true, false, false) => "┃",
            (false, false, true, true) => "━",
            _ => "╋",
        }
    } else {
        match (u, d, l, r) {
            (false, true, false, true) => "┌",
            (false, true, true, false) => "┐",
            (true, false, false, true) => "└",
            (true, false, true, false) => "┘",
            (true, true, false, true) => "├",
            (true, true, true, false) => "┤",
            (false, true, true, true) => "┬",
            (true, false, true, true) => "┴",
            (true, true, false, false) => "│",
            (false, false, true, true) => "─",
            (true, false, false, false) => "╵",
            (false, true, false, false) => "╷",
            (false, false, true, false) => "╴",
            (false, false, false, true) => "╶",
            _ => "┼",
        }
    };

    (ch, max_tier.style(theme))
}

fn horiz_edge_glyph(
    hr: usize,
    c: usize,
    game: &Game,
    theme: &ResolvedTheme,
    hl: &HighlightMap,
) -> (&'static str, Style) {
    let tier = horiz_edge_tier(hr, c, game, hl);
    let seg = if tier.is_heavy() { "━━━" } else { "───" };
    (seg, tier.style(theme))
}

fn vert_edge_glyph(
    r: usize,
    vc: usize,
    game: &Game,
    theme: &ResolvedTheme,
    hl: &HighlightMap,
) -> (&'static str, Style) {
    let tier = vert_edge_tier(r, vc, game, hl);
    let seg = if tier.is_heavy() { "┃" } else { "│" };
    (seg, tier.style(theme))
}

fn number_cell_appearance(n: u8, theme: &ResolvedTheme) -> (&'static str, Color) {
    match n {
        1 => (" 1 ", theme.numbers[0]),
        2 => (" 2 ", theme.numbers[1]),
        3 => (" 3 ", theme.numbers[2]),
        4 => (" 4 ", theme.numbers[3]),
        5 => (" 5 ", theme.numbers[4]),
        6 => (" 6 ", theme.numbers[5]),
        7 => (" 7 ", theme.numbers[6]),
        8 => (" 8 ", theme.numbers[7]),
        _ => (" ? ", theme.fg_text),
    }
}

fn render_board_config(
    frame: &mut Frame,
    game: &Game,
    focus: BoardConfigFocus,
    cols: usize,
    rows: usize,
    mines: usize,
) {
    let full_area = frame.area();
    let theme = &game.theme().colors;
    let thm_pack = game.theme();
    let loc = game.locale();
    let msgs = &loc.strings;

    let max_m = (cols.max(MIN_DIM) * rows.max(MIN_DIM))
        .saturating_sub(9)
        .max(1);
    let items: [(BoardConfigFocus, &str, String); 13] = [
        (
            BoardConfigFocus::CycleLocale,
            msgs.cfg_locale_label.as_str(),
            loc.fmt(
                &msgs.cfg_locale_desc_fmt,
                &[
                    ("name", &loc.meta.name),
                    ("code", &loc.meta.code),
                    ("count", &game.config.i18n.len().to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::CycleTheme,
            msgs.cfg_theme_label.as_str(),
            loc.fmt(
                &msgs.cfg_theme_desc_fmt,
                &[
                    ("name", &thm_pack.meta.name),
                    ("id", &thm_pack.meta.id),
                    ("count", &game.config.themes.len().to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::ToggleNoGuess,
            msgs.cfg_no_guess_label.as_str(),
            loc.fmt(
                &msgs.cfg_no_guess_desc_fmt,
                &[(
                    "state",
                    if game.no_guess {
                        &msgs.state_on
                    } else {
                        &msgs.state_off
                    },
                )],
            ),
        ),
        (
            BoardConfigFocus::ToggleSmartAssist,
            msgs.cfg_smart_label.as_str(),
            loc.fmt(
                &msgs.cfg_smart_desc_fmt,
                &[(
                    "state",
                    if game.smart_assist {
                        &msgs.state_on
                    } else {
                        &msgs.state_off
                    },
                )],
            ),
        ),
        (
            BoardConfigFocus::ToggleNerdFont,
            msgs.cfg_nerd_label.as_str(),
            loc.fmt(
                &msgs.cfg_nerd_desc_fmt,
                &[(
                    "state",
                    if game.nerd_font {
                        &msgs.state_on
                    } else {
                        &msgs.state_off
                    },
                )],
            ),
        ),
        (
            BoardConfigFocus::PresetBeginner,
            msgs.cfg_beginner_label.as_str(),
            msgs.cfg_beginner_desc.clone(),
        ),
        (
            BoardConfigFocus::PresetIntermediate,
            msgs.cfg_intermediate_label.as_str(),
            msgs.cfg_intermediate_desc.clone(),
        ),
        (
            BoardConfigFocus::PresetExpert,
            msgs.cfg_expert_label.as_str(),
            msgs.cfg_expert_desc.clone(),
        ),
        (
            BoardConfigFocus::CustomCols,
            msgs.cfg_cols_label.as_str(),
            loc.fmt(
                &msgs.cfg_cols_desc_fmt,
                &[
                    ("val", &format!("{:02}", cols)),
                    ("min", &MIN_DIM.to_string()),
                    ("max", &MAX_COLS.to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::CustomRows,
            msgs.cfg_rows_label.as_str(),
            loc.fmt(
                &msgs.cfg_rows_desc_fmt,
                &[
                    ("val", &format!("{:02}", rows)),
                    ("min", &MIN_DIM.to_string()),
                    ("max", &MAX_ROWS.to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::CustomMines,
            msgs.cfg_mines_label.as_str(),
            loc.fmt(
                &msgs.cfg_mines_desc_fmt,
                &[
                    ("val", &format!("{:03}", mines)),
                    ("max", &max_m.to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::Confirm,
            msgs.cfg_confirm_label.as_str(),
            loc.fmt(
                &msgs.cfg_confirm_desc_fmt,
                &[
                    ("cols", &cols.clamp(MIN_DIM, MAX_COLS).to_string()),
                    ("rows", &rows.clamp(MIN_DIM, MAX_ROWS).to_string()),
                    ("mines", &mines.clamp(1, max_m).to_string()),
                ],
            ),
        ),
        (
            BoardConfigFocus::Help,
            msgs.cfg_help_label.as_str(),
            msgs.cfg_help_desc.clone(),
        ),
    ];

    let (table_area, info_area) = board_config_areas(full_area);

    let table_rows: Vec<Row> = items
        .iter()
        .map(|(item_focus, label, val)| {
            let is_sel = *item_focus == focus;
            let style = if is_sel {
                Style::default()
                    .fg(theme.fg_cursor_text)
                    .bg(theme.fg_cursor)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.fg_text).bg(theme.bg_panel)
            };
            Row::new(vec![(*label).to_string(), val.clone()]).style(style)
        })
        .collect();

    let table = Table::new(table_rows, [Constraint::Length(31), Constraint::Min(46)])
        .column_spacing(2)
        .header(
            Row::new(vec![
                msgs.board_cfg_col_item.as_str(),
                msgs.board_cfg_col_desc.as_str(),
            ])
            .style(
                Style::default()
                    .fg(theme.fg_cursor)
                    .bg(theme.bg_header_row)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .style(Style::default().bg(theme.bg_panel))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(theme.fg_panel_border)
                        .bg(theme.bg_panel),
                )
                .style(Style::default().bg(theme.bg_panel))
                .title(msgs.board_cfg_title.as_str()),
        );
    frame.render_widget(table, table_area);

    let (req_w, req_h) = board_pixel_dims(
        cols.clamp(MIN_DIM, MAX_COLS),
        rows.clamp(MIN_DIM, MAX_ROWS),
        3,
    );
    let fit_tpl = if full_area.width >= req_w && full_area.height >= req_h {
        &msgs.fit_ok_fmt
    } else {
        &msgs.fit_warn_fmt
    };
    let fit_hint = loc.fmt(
        fit_tpl,
        &[
            ("cur_w", &full_area.width.to_string()),
            ("cur_h", &full_area.height.to_string()),
            ("cols", &cols.to_string()),
            ("rows", &rows.to_string()),
            ("req_w", &req_w.to_string()),
            ("req_h", &req_h.to_string()),
        ],
    );

    let current_info = loc.fmt(
        &msgs.current_board_fmt,
        &[
            ("cols", &game.cols.to_string()),
            ("rows", &game.rows.to_string()),
            ("mines", &game.total_mines.to_string()),
            (
                "v_ng",
                if game.no_guess {
                    &msgs.state_on
                } else {
                    &msgs.state_off
                },
            ),
            (
                "v_sa",
                if game.smart_assist {
                    &msgs.state_on
                } else {
                    &msgs.state_off
                },
            ),
            (
                "v_nf",
                if game.nerd_font {
                    &msgs.icon_mode_nerd
                } else {
                    &msgs.icon_mode_standard
                },
            ),
        ],
    );

    let info_box = Paragraph::new(vec![Line::from(fit_hint), Line::from(current_info)])
        .style(Style::default().fg(theme.fg_text).bg(theme.bg_panel))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(theme.fg_panel_border)
                        .bg(theme.bg_panel),
                )
                .style(Style::default().bg(theme.bg_panel)),
        );
    frame.render_widget(info_box, info_area);
}

fn render_keymap_config(
    frame: &mut Frame,
    game: &Game,
    selected: usize,
    capturing: Option<RebindMode>,
    notice: Option<&str>,
) {
    let full_area = frame.area();
    let theme = &game.theme().colors;
    let msgs = &game.locale().strings;

    let (table_area, status_area) = keymap_areas(full_area);

    let rows: Vec<Row> = Action::ALL
        .iter()
        .enumerate()
        .map(|(idx, &action)| {
            let is_sel = idx == selected;
            let key_text = if is_sel && capturing.is_some() {
                match capturing {
                    Some(RebindMode::Add) => msgs.keymap_capturing_add.clone(),
                    _ => msgs.keymap_capturing.clone(),
                }
            } else {
                game.keymap.keys_for(action, &msgs.unbound_key)
            };
            let style = if is_sel {
                Style::default()
                    .fg(theme.fg_cursor_text)
                    .bg(theme.fg_cursor)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.fg_text).bg(theme.bg_panel)
            };
            Row::new(vec![action.label(msgs).to_string(), key_text]).style(style)
        })
        .collect();

    let table = Table::new(rows, [Constraint::Length(30), Constraint::Min(24)])
        .column_spacing(2)
        .header(
            Row::new(vec![
                msgs.keymap_col_action.as_str(),
                msgs.keymap_col_keys.as_str(),
            ])
            .style(
                Style::default()
                    .fg(theme.fg_cursor)
                    .bg(theme.bg_header_row)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .style(Style::default().bg(theme.bg_panel))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(theme.fg_panel_border)
                        .bg(theme.bg_panel),
                )
                .style(Style::default().bg(theme.bg_panel))
                .title(msgs.keymap_title.as_str()),
        );
    frame.render_widget(table, table_area);

    let hint = notice.unwrap_or(msgs.keymap_hint_default.as_str());
    let status_bar = Paragraph::new(hint)
        .style(Style::default().fg(theme.fg_text).bg(theme.bg_panel))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(theme.fg_panel_border)
                        .bg(theme.bg_panel),
                )
                .style(Style::default().bg(theme.bg_panel)),
        );
    frame.render_widget(status_bar, status_area);
}
