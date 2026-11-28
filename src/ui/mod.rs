mod editor;
mod telemetry;

use crate::app::{App, TextPrompt};
use crate::profiles::diff_summary;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::Frame;
use std::collections::VecDeque;

#[allow(dead_code)]
pub(super) mod theme {
    use ratatui::style::Color;

    pub const DARK_TEXT: Color = Color::Rgb(13, 17, 23);
    pub const TEXT: Color = Color::Rgb(226, 232, 240);
    pub const TEXT_SUB: Color = Color::Rgb(148, 163, 184);
    pub const TEXT_MUTED: Color = Color::Rgb(88, 100, 122);

    pub const BORDER_DIM: Color = Color::Rgb(54, 62, 82);
    pub const SURFACE_TRACK: Color = Color::Rgb(30, 36, 50);
    pub const SURFACE_PILL: Color = Color::Rgb(28, 35, 48);
    pub const CROSSHAIR: Color = Color::Rgb(42, 82, 104);

    pub const ACCENT_CYAN: Color = Color::Rgb(56, 189, 248);
    pub const ACCENT_BLUE: Color = Color::Rgb(129, 140, 248);
    pub const ACCENT_VIOLET: Color = Color::Rgb(192, 132, 252);
    pub const ACCENT_TEAL: Color = Color::Rgb(45, 212, 191);
    pub const ACCENT_AMBER: Color = Color::Rgb(251, 191, 36);

    pub const OK_GREEN: Color = Color::Rgb(74, 222, 128);
    pub const WARN_YELLOW: Color = Color::Rgb(250, 204, 21);
    pub const CRIT_RED: Color = Color::Rgb(248, 113, 113);
}

pub fn draw_ui(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),      // Header
            Constraint::Percentage(36), // Live telemetry
            Constraint::Length(3),      // Profile Dropdown Bar
            Constraint::Min(12),        // OverdriveN editor
            Constraint::Length(3),      // Footer / actions / status
        ])
        .split(area);

    draw_header(frame, root[0], app);

    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(root[1]);

    telemetry::draw_load_clocks_box(frame, top_cols[0], app);
    telemetry::draw_thermals_power_box(frame, top_cols[1], app);
    telemetry::draw_vram_fan_box(frame, top_cols[2], app);

    draw_profile_bar(frame, root[2], app);

    let bot_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(root[3]);

    editor::draw_gpu_editor_panel(frame, bot_cols[0], app);
    editor::draw_mem_power_editor_panel(frame, bot_cols[1], app);
    editor::draw_fan_editor_panel(frame, bot_cols[2], app);

    draw_footer(frame, root[4], app);

    if app.dropdown_open {
        draw_profile_dropdown_overlay(frame, root[1], app);
    }

    if let Some(ref prompt) = app.text_prompt {
        draw_text_prompt_modal(frame, area, prompt);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let gpu = &app.session.gpus[app.gpu_idx];

    let status_badge = if app.paused {
        Span::styled(
            " PAUSED ",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " LIVE ",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::OK_GREEN)
                .add_modifier(Modifier::BOLD),
        )
    };

    let dirty_badge = if app.is_dirty() {
        Span::styled(
            " * UNSAVED * ",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("")
    };

    let sep = || Span::styled("  │  ", Style::default().fg(theme::BORDER_DIM));

    let header_line = Line::from(vec![
        Span::styled(
            " BAWEGA ",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        status_badge,
        Span::raw(" "),
        dirty_badge,
        Span::styled(
            format!(" GPU {}: {}", app.gpu_idx, gpu.name),
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ),
        sep(),
        Span::styled(
            format!("PCI {:02x}:{:02x}.{}", gpu.bdf.0, gpu.bdf.1, gpu.bdf.2),
            Style::default().fg(theme::TEXT_SUB),
        ),
        sep(),
        Span::styled(
            format!("OD v{}", gpu.od_version),
            Style::default().fg(theme::TEXT_SUB),
        ),
        sep(),
        Span::styled(
            format!("{} {} MB", gpu.memory_type, gpu.vram_total_mb),
            Style::default().fg(theme::ACCENT_BLUE),
        ),
        sep(),
        Span::styled(
            format!("{}ms", app.interval_ms()),
            Style::default().fg(theme::ACCENT_TEAL),
        ),
    ]);

    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::ACCENT_CYAN)),
    );
    frame.render_widget(header, area);
}

fn draw_profile_bar(frame: &mut Frame, area: Rect, app: &App) {
    let active_label = app.active_profile_name.as_deref().unwrap_or("(unsaved / custom)");
    let dropdown_btn = if app.dropdown_open {
        Span::styled(
            format!(" ▲ {} ", active_label),
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            format!(" ▼ {} ", active_label),
            Style::default()
                .fg(theme::ACCENT_CYAN)
                .bg(theme::SURFACE_PILL)
                .add_modifier(Modifier::BOLD),
        )
    };

    let right_hint = if let Some(preview) = app.preview_profile() {
        let diffs = diff_summary(&app.snapshot.profile, preview);
        let name = app
            .store
            .profiles
            .get(app.dropdown_idx)
            .map(|p| p.name.as_str())
            .unwrap_or("");
        if diffs.is_empty() {
            Span::styled(
                format!("  Preview '{}': matches current GPU settings", name),
                Style::default().fg(theme::OK_GREEN),
            )
        } else {
            Span::styled(
                format!(
                    "  Preview '{}': {} difference(s) highlighted below",
                    name,
                    diffs.len()
                ),
                Style::default()
                    .fg(theme::ACCENT_AMBER)
                    .add_modifier(Modifier::BOLD),
            )
        }
    } else {
        Span::styled(
            format!(
                "   [S] Save   [N] New   │   {} saved in profiles.json",
                app.store.profiles.len()
            ),
            Style::default().fg(theme::TEXT_SUB),
        )
    };

    let line = Line::from(vec![
        Span::styled(" [F] Profiles: ", Style::default().fg(theme::TEXT)),
        dropdown_btn,
        right_hint,
    ]);

    let border_col = if app.dropdown_open {
        theme::ACCENT_CYAN
    } else {
        theme::BORDER_DIM
    };
    let bar = Paragraph::new(line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_col)),
    );
    frame.render_widget(bar, area);
}

fn draw_profile_dropdown_overlay(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Clear, area);

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::ACCENT_CYAN))
        .title(Line::from(vec![
            Span::styled("┤ ", Style::default().fg(theme::ACCENT_CYAN)),
            Span::styled(
                "Profiles Dropdown (Live Diff Preview)",
                Style::default()
                    .fg(theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ├", Style::default().fg(theme::ACCENT_CYAN)),
        ]));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(inner);

    let h_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(36), Constraint::Percentage(64)])
        .split(v_chunks[0]);

    if app.store.profiles.is_empty() {
        let empty = Paragraph::new(
            "No profiles saved yet.\nPress [N] to save current settings.",
        )
        .style(Style::default().fg(theme::TEXT_SUB))
        .block(
            Block::default()
                .borders(Borders::RIGHT)
                .border_style(Style::default().fg(theme::BORDER_DIM)),
        );
        frame.render_widget(empty, h_chunks[0]);
    } else {
        let items: Vec<ListItem> = app
            .store
            .profiles
            .iter()
            .map(|p| {
                let is_live = p.settings == app.snapshot.profile;
                let tag = if is_live { " (active)" } else { "" };
                ListItem::new(format!(" {}{}", p.name, tag))
            })
            .collect();

        let list = List::new(items)
            .style(Style::default().fg(theme::TEXT))
            .block(
                Block::default()
                    .borders(Borders::RIGHT)
                    .border_style(Style::default().fg(theme::BORDER_DIM)),
            )
            .highlight_style(
                Style::default()
                    .fg(theme::DARK_TEXT)
                    .bg(theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("►");

        let mut state = ListState::default();
        state.select(Some(app.dropdown_idx));
        frame.render_stateful_widget(list, h_chunks[0], &mut state);
    }

    if let Some(sel) = app.store.profiles.get(app.dropdown_idx) {
        let diffs = diff_summary(&app.snapshot.profile, &sel.settings);
        let mut lines = Vec::new();
        if diffs.is_empty() {
            lines.push(Line::styled(
                format!(" '{}' matches your current live GPU settings.", sel.name),
                Style::default().fg(theme::OK_GREEN),
            ));
        } else {
            lines.push(Line::styled(
                format!(
                    " Changes '{}' would apply ({} difference(s)):",
                    sel.name,
                    diffs.len()
                ),
                Style::default()
                    .fg(theme::ACCENT_AMBER)
                    .add_modifier(Modifier::BOLD),
            ));
            for d in diffs {
                lines.push(Line::from(vec![
                    Span::styled("  • ", Style::default().fg(theme::ACCENT_AMBER)),
                    Span::styled(d, Style::default().fg(theme::TEXT)),
                ]));
            }
        }
        let diff_para = Paragraph::new(lines).wrap(Wrap { trim: false });
        frame.render_widget(diff_para, h_chunks[1]);
    }

    let hint = if app.confirm_delete_profile {
        let name = app
            .store
            .profiles
            .get(app.dropdown_idx)
            .map(|p| p.name.as_str())
            .unwrap_or("");
        Line::styled(
            format!(
                " DELETE PROFILE '{}'? Press [Y] to confirm or [N]/[Esc] to cancel",
                name
            ),
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::CRIT_RED)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Line::styled(
            " [↑↓] Preview Diff  [Enter] Load  [A] Apply Now  [S] Save  [N] New  [R] Rename  [D] Delete  [Esc] Close",
            Style::default().fg(theme::TEXT_SUB),
        )
    };
    frame.render_widget(Paragraph::new(hint), v_chunks[1]);
}

fn draw_text_prompt_modal(frame: &mut Frame, area: Rect, prompt: &TextPrompt) {
    let w = area.width.min(64).max(30);
    let h = 6;
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    let modal_area = Rect::new(x, y, w, h);

    frame.render_widget(Clear, modal_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::ACCENT_AMBER))
        .title(Span::styled(
            " Profile Input ",
            Style::default()
                .fg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD),
        ));

    let text = vec![
        Line::styled(&prompt.title, Style::default().fg(theme::TEXT)),
        Line::raw(""),
        Line::from(vec![
            Span::styled(" > ", Style::default().fg(theme::ACCENT_CYAN)),
            Span::styled(
                format!("{}_", prompt.input),
                Style::default()
                    .fg(theme::ACCENT_AMBER)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::styled(
            " [Enter] Confirm   [Esc] Cancel",
            Style::default().fg(theme::TEXT_MUTED),
        ),
    ];

    frame.render_widget(Paragraph::new(text).block(block), modal_area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let apply_style = if app.is_dirty() {
        Style::default()
            .fg(theme::DARK_TEXT)
            .bg(theme::OK_GREEN)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::OK_GREEN)
    };

    let info_line = if app.confirm_reset {
        Line::from(vec![Span::styled(
            " CONFIRM RESET TO DEFAULTS?  Press [Y] to Reset or [N] / [Esc] to Cancel",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::CRIT_RED)
                .add_modifier(Modifier::BOLD),
        )])
    } else if let Some((ref msg, is_err)) = app.status_msg {
        Line::from(vec![
            Span::styled(
                if is_err { " ERROR: " } else { " OK: " },
                Style::default()
                    .fg(if is_err {
                        theme::CRIT_RED
                    } else {
                        theme::OK_GREEN
                    })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(msg.as_str(), Style::default().fg(theme::TEXT)),
        ])
    } else if let Some(target) = app.current_focus() {
        let (label, bounds, fine, big, is_num) = app.target_info(target);
        if app.typing_buf.is_some() {
            Line::from(vec![Span::styled(
                format!(
                    " Typing {} (Range {}..{})  │  [Enter] Confirm  [Esc] Cancel",
                    label, bounds.min, bounds.max
                ),
                Style::default().fg(theme::ACCENT_AMBER),
            )])
        } else if is_num {
            Line::from(vec![
                Span::styled(" Selected: ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(label, Style::default().fg(theme::ACCENT_CYAN)),
                Span::styled(
                    format!(
                        "  (Range: {}..{}, Default: {})  │  [+/-] ±{}  [PgUp/Dn] ±{}  [Enter] Type",
                        bounds.min, bounds.max, bounds.default, fine, big
                    ),
                    Style::default().fg(theme::TEXT_SUB),
                ),
            ])
        } else {
            Line::from(vec![
                Span::styled(" Selected: ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(label, Style::default().fg(theme::ACCENT_CYAN)),
                Span::styled(
                    "  │  [Space] / [+/-] Toggle or Cycle",
                    Style::default().fg(theme::TEXT_SUB),
                ),
            ])
        }
    } else {
        Line::raw("")
    };

    let actions_line = Line::from(vec![
        Span::raw(" "),
        Span::styled(" [A] Apply ", apply_style),
        Span::raw("  "),
        Span::styled(" [U] Undo ", Style::default().fg(theme::ACCENT_AMBER)),
        Span::raw("  "),
        Span::styled(" [X] Reset ", Style::default().fg(theme::CRIT_RED)),
        Span::styled(
            "   │   [F] Profiles   [↑↓←→] Navigate   [1/2/3/Tab] Panel   [P] Pause   [,/.] Speed   [q] Quit",
            Style::default().fg(theme::TEXT_MUTED),
        ),
    ]);

    let footer = Paragraph::new(vec![actions_line, info_line]).block(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(theme::BORDER_DIM)),
    );
    frame.render_widget(footer, area);
}

pub(super) fn tail_iter(hist: &VecDeque<u64>, width: u16) -> impl Iterator<Item = u64> + '_ {
    let skip = hist.len().saturating_sub(width as usize);
    hist.iter().skip(skip).copied()
}

pub(super) fn pct_color(pct: i64) -> Color {
    if pct >= 85 {
        theme::CRIT_RED
    } else if pct >= 55 {
        theme::WARN_YELLOW
    } else {
        theme::OK_GREEN
    }
}

pub(super) fn temp_color(temp: f64, hotspot: bool) -> Color {
    let (warn, crit) = if hotspot { (75.0, 95.0) } else { (60.0, 80.0) };
    if temp > crit {
        theme::CRIT_RED
    } else if temp > warn {
        theme::WARN_YELLOW
    } else {
        theme::OK_GREEN
    }
}

pub(super) fn btop_block<'a>(title: &'a str, accent: Color, active_panel: bool) -> Block<'a> {
    let border_col = if active_panel {
        accent
    } else {
        theme::BORDER_DIM
    };
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_col))
        .title(Line::from(vec![
            Span::styled("┤ ", Style::default().fg(border_col)),
            Span::styled(
                title,
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ├", Style::default().fg(border_col)),
        ]))
}

pub(super) fn cell_style(
    focused: bool,
    typing: bool,
    modified: bool,
    previewing: bool,
    locked: bool,
    normal: Style,
) -> Style {
    if focused {
        if typing {
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD)
        }
    } else if locked {
        Style::default().fg(theme::TEXT_MUTED)
    } else if modified {
        if previewing {
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(theme::ACCENT_AMBER)
                .add_modifier(Modifier::BOLD)
        }
    } else {
        normal
    }
}

pub(super) fn fmt_cell(
    val: String,
    focused: bool,
    typing_buf: &Option<String>,
    modified: bool,
) -> String {
    if focused {
        if let Some(buf) = typing_buf {
            return format!("{}_", buf);
        }
    }
    if modified {
        format!("{}*", val)
    } else {
        val
    }
}