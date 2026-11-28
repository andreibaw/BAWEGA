use super::{btop_block, cell_style, fmt_cell, pct_color, theme};
use crate::app::{App, FocusTarget};
use crate::models::FanPoint;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};
use ratatui::Frame;

pub(super) fn draw_gpu_editor_panel(frame: &mut Frame, area: Rect, app: &App) {
    let previewing = app.preview_profile().is_some();
    let prof = app.displayed_profile();
    let focus = if previewing { None } else { app.current_focus() };
    let typing = !previewing && app.typing_buf.is_some();

    let rows: Vec<Row> = prof
        .gpu_pstates
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let live_p = app.snapshot.profile.gpu_pstates.get(i);
            let active = p.level as i32 == app.snapshot.active_core_pstate;
            let marker = if active { "►" } else { " " };
            let locked = !p.controllable;

            let clk_mod = live_p.map(|lp| lp.clock_mhz != p.clock_mhz).unwrap_or(false);
            let mv_mod = live_p.map(|lp| lp.mv != p.mv).unwrap_or(false);
            let en_mod = live_p.map(|lp| lp.enabled != p.enabled).unwrap_or(false);

            let f_clk = focus == Some(FocusTarget::GpuClock(i));
            let f_mv = focus == Some(FocusTarget::GpuVolt(i));
            let f_en = focus == Some(FocusTarget::GpuEnable(i));

            let base_style = if active {
                Style::default()
                    .fg(theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD)
            } else if !p.enabled {
                Style::default().fg(theme::TEXT_MUTED)
            } else {
                Style::default().fg(theme::TEXT_SUB)
            };

            Row::new([
                Cell::from(format!("{} P{}", marker, p.level)).style(base_style),
                Cell::from(fmt_cell(
                    format!("{} MHz", p.clock_mhz),
                    f_clk,
                    &app.typing_buf,
                    clk_mod,
                ))
                .style(cell_style(
                    f_clk,
                    typing,
                    clk_mod,
                    previewing,
                    locked,
                    base_style,
                )),
                Cell::from(fmt_cell(
                    format!("{} mV", p.mv),
                    f_mv,
                    &app.typing_buf,
                    mv_mod,
                ))
                .style(cell_style(
                    f_mv,
                    typing,
                    mv_mod,
                    previewing,
                    locked,
                    base_style,
                )),
                Cell::from(fmt_cell(
                    if p.enabled { "ON".into() } else { "OFF".into() },
                    f_en,
                    &None,
                    en_mod,
                ))
                .style(cell_style(
                    f_en,
                    false,
                    en_mod,
                    previewing,
                    locked,
                    base_style,
                )),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(11),
            Constraint::Length(10),
            Constraint::Length(5),
        ],
    )
    .header(
        Row::new(["State", "Core", "Voltage", "En"]).style(
            Style::default()
                .fg(theme::ACCENT_VIOLET)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(btop_block(
        "[1] GPU P-States (Edit)",
        theme::ACCENT_VIOLET,
        !previewing && app.panel == 0,
    ))
    .column_spacing(1);
    frame.render_widget(table, area);
}

pub(super) fn draw_mem_power_editor_panel(frame: &mut Frame, area: Rect, app: &App) {
    let previewing = app.preview_profile().is_some();
    let prof = app.displayed_profile();
    let focus = if previewing { None } else { app.current_focus() };
    let typing = !previewing && app.typing_buf.is_some();

    let block = btop_block(
        "[2] Memory & Power (Edit)",
        theme::ACCENT_BLUE,
        !previewing && app.panel == 1,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(5)])
        .split(inner);

    let mem_rows: Vec<Row> = prof
        .mem_pstates
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let live_p = app.snapshot.profile.mem_pstates.get(i);
            let active = p.level as i32 == app.snapshot.active_mem_pstate;
            let marker = if active { "►" } else { " " };
            let locked = !p.controllable;

            let clk_mod = live_p.map(|lp| lp.clock_mhz != p.clock_mhz).unwrap_or(false);
            let mv_mod = live_p.map(|lp| lp.mv != p.mv).unwrap_or(false);
            let en_mod = live_p.map(|lp| lp.enabled != p.enabled).unwrap_or(false);

            let f_clk = focus == Some(FocusTarget::MemClock(i));
            let f_mv = focus == Some(FocusTarget::MemVolt(i));
            let f_en = focus == Some(FocusTarget::MemEnable(i));

            let base_style = if active {
                Style::default()
                    .fg(theme::ACCENT_BLUE)
                    .add_modifier(Modifier::BOLD)
            } else if locked || !p.enabled {
                Style::default().fg(theme::TEXT_MUTED)
            } else {
                Style::default().fg(theme::TEXT_SUB)
            };

            let state_label = if locked {
                format!("{} P{}*", marker, p.level)
            } else {
                format!("{} P{}", marker, p.level)
            };

            Row::new([
                Cell::from(state_label).style(base_style),
                Cell::from(fmt_cell(
                    format!("{} MHz", p.clock_mhz),
                    f_clk,
                    &app.typing_buf,
                    clk_mod,
                ))
                .style(cell_style(
                    f_clk,
                    typing,
                    clk_mod,
                    previewing,
                    locked,
                    base_style,
                )),
                Cell::from(fmt_cell(
                    format!("{} mV", p.mv),
                    f_mv,
                    &app.typing_buf,
                    mv_mod,
                ))
                .style(cell_style(
                    f_mv,
                    typing,
                    mv_mod,
                    previewing,
                    locked,
                    base_style,
                )),
                Cell::from(fmt_cell(
                    if locked {
                        "LOCK".into()
                    } else if p.enabled {
                        "ON".into()
                    } else {
                        "OFF".into()
                    },
                    f_en,
                    &None,
                    en_mod,
                ))
                .style(cell_style(
                    f_en,
                    false,
                    en_mod,
                    previewing,
                    locked,
                    base_style,
                )),
            ])
        })
        .collect();

    let mem_table = Table::new(
        mem_rows,
        [
            Constraint::Length(6),
            Constraint::Length(11),
            Constraint::Length(10),
            Constraint::Length(6),
        ],
    )
    .header(
        Row::new(["State", "HBM2", "Voltage", "En"]).style(
            Style::default()
                .fg(theme::ACCENT_BLUE)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .column_spacing(1);
    frame.render_widget(mem_table, chunks[0]);

    let mut lines = Vec::new();
    if let Some(cur) = prof.timing_level {
        let modified = app.snapshot.profile.timing_level != Some(cur);
        let focused = focus == Some(FocusTarget::TimingLevel);
        let label = if cur == 0 {
            "0 - Auto".to_string()
        } else {
            format!("Level {}", cur)
        };
        lines.push(Line::from(vec![
            Span::styled(" Timing Level: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(format!("< {} >", label), focused, &None, modified),
                cell_style(
                    focused,
                    false,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    if let Some(pwr) = prof.power_target_pct {
        let modified = app.snapshot.profile.power_target_pct != Some(pwr);
        let focused = focus == Some(FocusTarget::PowerTarget);
        lines.push(Line::from(vec![
            Span::styled(" Power Target: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(format!("{:+}%", pwr), focused, &app.typing_buf, modified),
                cell_style(
                    focused,
                    typing,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    if let Some(mt) = prof.max_operating_temp {
        let modified = app.snapshot.profile.max_operating_temp != Some(mt);
        let focused = focus == Some(FocusTarget::MaxTemp);
        lines.push(Line::from(vec![
            Span::styled(" Max Temp:     ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(format!("{} °C", mt), focused, &app.typing_buf, modified),
                cell_style(
                    focused,
                    typing,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), chunks[1]);
}

pub(super) fn draw_fan_editor_panel(frame: &mut Frame, area: Rect, app: &App) {
    let previewing = app.preview_profile().is_some();
    let prof = app.displayed_profile();
    let focus = if previewing { None } else { app.current_focus() };
    let typing = !previewing && app.typing_buf.is_some();

    let block = btop_block(
        "[3] Fan Curve & Limits (Edit)",
        theme::ACCENT_TEAL,
        !previewing && app.panel == 2,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let show_map = inner.width >= 42 && inner.height >= 9;

    let (left_area, map_area) = if show_map {
        let h_split = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(23), Constraint::Min(19)])
            .split(inner);
        (h_split[0], Some(h_split[1]))
    } else {
        (inner, None)
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(5)])
        .split(left_area);

    let fan_rows: Vec<Row> = prof
        .fan_curve
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let live_f = app.snapshot.profile.fan_curve.get(i);
            let t_mod = live_f.map(|lf| lf.temp_c != f.temp_c).unwrap_or(false);
            let s_mod = live_f.map(|lf| lf.speed_pct != f.speed_pct).unwrap_or(false);

            let f_t = focus == Some(FocusTarget::FanTemp(i));
            let f_s = focus == Some(FocusTarget::FanSpeed(i));

            let bar_len = ((f.speed_pct.clamp(0, 100) as usize) + 19) / 20;
            let bar_str: String = "█".repeat(bar_len);

            Row::new([
                Cell::from(format!("P{}", f.level)).style(Style::default().fg(theme::TEXT_SUB)),
                Cell::from(fmt_cell(
                    format!("{:>2}°C", f.temp_c),
                    f_t,
                    &app.typing_buf,
                    t_mod,
                ))
                .style(cell_style(
                    f_t,
                    typing,
                    t_mod,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                )),
                Cell::from(fmt_cell(
                    format!("{:>3}%", f.speed_pct),
                    f_s,
                    &app.typing_buf,
                    s_mod,
                ))
                .style(cell_style(
                    f_s,
                    typing,
                    s_mod,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                )),
                Cell::from(Span::styled(
                    bar_str,
                    Style::default().fg(pct_color(f.speed_pct as i64)),
                )),
            ])
        })
        .collect();

    let fan_table = Table::new(
        fan_rows,
        [
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Min(5),
        ],
    )
    .header(
        Row::new(["Pt", "Temp", "Fan", "Lvl"]).style(
            Style::default()
                .fg(theme::ACCENT_TEAL)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .column_spacing(1);
    frame.render_widget(fan_table, chunks[0]);

    let mut lines = Vec::new();
    if let Some(z) = prof.zero_rpm {
        let modified = app.snapshot.profile.zero_rpm != Some(z);
        let focused = focus == Some(FocusTarget::ZeroRpm);
        lines.push(Line::from(vec![
            Span::styled("ZeroRPM:  ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(
                    if z { "[ON]".into() } else { "[OFF]".into() },
                    focused,
                    &None,
                    modified,
                ),
                cell_style(
                    focused,
                    false,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    if let Some(ac) = prof.acoustic_limit_mhz {
        let modified = app.snapshot.profile.acoustic_limit_mhz != Some(ac);
        let focused = focus == Some(FocusTarget::AcousticLimit);
        lines.push(Line::from(vec![
            Span::styled("Acoustic: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(format!("{} MHz", ac), focused, &app.typing_buf, modified),
                cell_style(
                    focused,
                    typing,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    if let Some(tt) = prof.fan_target_temp {
        let modified = app.snapshot.profile.fan_target_temp != Some(tt);
        let focused = focus == Some(FocusTarget::TargetTemp);
        lines.push(Line::from(vec![
            Span::styled("TargetT:  ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(format!("{} °C", tt), focused, &app.typing_buf, modified),
                cell_style(
                    focused,
                    typing,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    if let Some(mf) = prof.fan_min_limit {
        let modified = app.snapshot.profile.fan_min_limit != Some(mf);
        let focused = focus == Some(FocusTarget::MinFan);
        let unit = if mf > 100 { "RPM" } else { "%" };
        lines.push(Line::from(vec![
            Span::styled("MinFan:   ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fmt_cell(
                    format!("{} {}", mf, unit),
                    focused,
                    &app.typing_buf,
                    modified,
                ),
                cell_style(
                    focused,
                    typing,
                    modified,
                    previewing,
                    false,
                    Style::default().fg(theme::TEXT),
                ),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), chunks[1]);

    if let Some(m_area) = map_area {
        draw_fan_live_map(frame, m_area, app);
    }
}

fn interpolate_fan_curve(curve: &[FanPoint], zero_rpm: Option<bool>, temp: f64) -> Option<f64> {
    if curve.is_empty() {
        return None;
    }
    let first = &curve[0];
    let last = &curve[curve.len() - 1];
    if temp < first.temp_c as f64 {
        if zero_rpm == Some(true) {
            return Some(0.0);
        }
        return Some(first.speed_pct as f64);
    }
    if temp >= last.temp_c as f64 {
        return Some(last.speed_pct as f64);
    }
    for win in curve.windows(2) {
        let (a, b) = (&win[0], &win[1]);
        if temp >= a.temp_c as f64 && temp <= b.temp_c as f64 {
            let dt = (b.temp_c - a.temp_c) as f64;
            if dt <= 0.0 {
                return Some(b.speed_pct as f64);
            }
            let frac = (temp - a.temp_c as f64) / dt;
            return Some(a.speed_pct as f64 + frac * (b.speed_pct - a.speed_pct) as f64);
        }
    }
    Some(last.speed_pct as f64)
}

fn draw_fan_live_map(frame: &mut Frame, area: Rect, app: &App) {
    let s = &app.snapshot;
    let prof = app.displayed_profile();

    let block = Block::default()
        .borders(Borders::LEFT)
        .border_style(Style::default().fg(theme::BORDER_DIM));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 20 || inner.height < 8 {
        return;
    }

    let y_axis_w = 5u16;
    let avail_w = inner.width.saturating_sub(y_axis_w);
    let nx = ((avail_w.saturating_sub(2)) / 2).clamp(8, 38) as usize;
    let temp_min = 20.0_f64;
    let temp_max = 90.0_f64;
    let temp_step = (temp_max - temp_min) / (nx - 1).max(1) as f64;

    let ny: usize = if inner.height >= 14 { 11 } else { 6 };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(ny as u16),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

    let live_temp = s.temp_edge_c.or(s.temp_hotspot_c);
    let live_fan_pct: Option<f64> = s.fan_pct.map(|p| p as f64).or_else(|| {
        s.fan_rpm.map(|rpm| {
            if rpm <= 0 {
                0.0
            } else {
                ((rpm as f64 / 4000.0) * 100.0).clamp(0.0, 100.0)
            }
        })
    });

    let temp_str = live_temp
        .map(|t| format!("{:.0}°C", t))
        .unwrap_or_else(|| "N/A".into());
    let fan_str = match (s.fan_pct, s.fan_rpm) {
        (Some(p), Some(r)) => format!("{}% ({} rpm)", p, r),
        (Some(p), None) => format!("{}%", p),
        (None, Some(r)) => format!("~{:.0}% ({} rpm)", live_fan_pct.unwrap_or(0.0), r),
        _ => "N/A".into(),
    };
    let header = Paragraph::new(Line::from(vec![
        Span::styled(" Live: ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled(
            temp_str,
            Style::default()
                .fg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" │ ", Style::default().fg(theme::BORDER_DIM)),
        Span::styled(
            fan_str,
            Style::default()
                .fg(theme::ACCENT_TEAL)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    frame.render_widget(header, chunks[0]);

    let temp_to_col = |t: f64| -> usize {
        (((t - temp_min) / (temp_max - temp_min)) * (nx - 1) as f64)
            .round()
            .clamp(0.0, (nx - 1) as f64) as usize
    };
    let pct_to_row = |p: f64| -> usize {
        ((1.0 - p.clamp(0.0, 100.0) / 100.0) * (ny - 1) as f64)
            .round()
            .clamp(0.0, (ny - 1) as f64) as usize
    };

    let live_col = live_temp.map(temp_to_col);
    let live_row = live_fan_pct.map(pct_to_row);

    let mut anchor_cols = vec![false; nx];
    for pt in &prof.fan_curve {
        anchor_cols[temp_to_col(pt.temp_c as f64)] = true;
    }

    let mut curve_rows: Vec<Option<(usize, f64)>> = Vec::with_capacity(nx);
    for c in 0..nx {
        let ct = temp_min + (c as f64) * temp_step;
        if let Some(fp) = interpolate_fan_curve(&prof.fan_curve, prof.zero_rpm, ct) {
            curve_rows.push(Some((pct_to_row(fp), fp)));
        } else {
            curve_rows.push(None);
        }
    }

    let crosshair_style = Style::default().fg(theme::CROSSHAIR);
    let mut grid_lines = Vec::with_capacity(ny);

    for r in 0..ny {
        let row_pct = ((1.0 - r as f64 / (ny - 1) as f64) * 100.0).round() as i32;
        let is_live_row = live_row == Some(r);
        let show_y_label = ny == 6 || row_pct % 20 == 0;

        let y_label = if show_y_label {
            format!("{:>3}%│", row_pct)
        } else {
            "    │".to_string()
        };
        let y_style = if is_live_row {
            Style::default()
                .fg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme::TEXT_MUTED)
        };
        let mut spans = vec![Span::styled(y_label, y_style)];

        for c in 0..nx {
            let is_live_col = live_col == Some(c);
            let is_live_cell = is_live_row && is_live_col;
            let curve_match = curve_rows[c].filter(|(cr, _)| *cr == r);

            if is_live_cell {
                spans.push(Span::styled(
                    " ♦",
                    Style::default()
                        .fg(theme::DARK_TEXT)
                        .bg(theme::ACCENT_CYAN)
                        .add_modifier(Modifier::BOLD),
                ));
            } else if let Some((_, fp)) = curve_match {
                let sym = if anchor_cols[c] { " ■" } else { " •" };
                spans.push(Span::styled(
                    sym,
                    Style::default()
                        .fg(pct_color(fp.round() as i64))
                        .add_modifier(Modifier::BOLD),
                ));
            } else if is_live_row {
                spans.push(Span::styled("──", crosshair_style));
            } else if is_live_col {
                spans.push(Span::styled(" │", crosshair_style));
            } else {
                spans.push(Span::raw("  "));
            }
        }
        grid_lines.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(grid_lines), chunks[1]);

    let mut x_buf = vec![' '; avail_w as usize];
    let mut next_free = 0usize;
    for t in (20..=90).step_by(10) {
        let c = temp_to_col(t as f64);
        let label = if t == 90 {
            format!("{}°C", t)
        } else {
            format!("{}", t)
        };
        let pos = c * 2;
        if pos >= next_free && pos + label.chars().count() <= x_buf.len() {
            for (k, ch) in label.chars().enumerate() {
                x_buf[pos + k] = ch;
            }
            next_free = pos + label.chars().count() + 1;
        }
    }
    let x_axis = format!("    └{}", x_buf.into_iter().collect::<String>().trim_end());
    frame.render_widget(
        Paragraph::new(Line::styled(x_axis, Style::default().fg(theme::TEXT_MUTED))),
        chunks[2],
    );

    let legend = Paragraph::new(Line::from(vec![
        Span::styled(" ■", Style::default().fg(theme::OK_GREEN)),
        Span::styled("Pt  ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled("•", Style::default().fg(theme::WARN_YELLOW)),
        Span::styled("Curve  ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled(
            "♦",
            Style::default()
                .fg(theme::DARK_TEXT)
                .bg(theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Live", Style::default().fg(theme::ACCENT_CYAN)),
    ]));
    frame.render_widget(legend, chunks[3]);
}