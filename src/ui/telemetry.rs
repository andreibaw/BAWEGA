use super::{btop_block, pct_color, tail_iter, temp_color, theme};
use crate::app::App;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::symbols::bar;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Gauge, Paragraph, Sparkline};
use ratatui::Frame;

pub(super) fn draw_load_clocks_box(frame: &mut Frame, area: Rect, app: &App) {
    let s = &app.snapshot;
    let block = btop_block("GPU Load & Clocks", theme::ACCENT_CYAN, false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(2),
            Constraint::Length(4),
        ])
        .split(inner);

    let load = s.gpu_load_pct.clamp(0, 100);
    let gauge = Gauge::default()
        .gauge_style(
            Style::default()
                .fg(pct_color(load as i64))
                .bg(theme::SURFACE_TRACK),
        )
        .percent(load as u16)
        .label(Span::styled(
            format!("GPU Load: {}%", load),
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ));
    frame.render_widget(gauge, chunks[0]);

    let spark = Sparkline::default()
        .bar_set(bar::THREE_LEVELS)
        .data(tail_iter(&app.load_hist, chunks[1].width))
        .max(100)
        .style(Style::default().fg(theme::ACCENT_CYAN));
    frame.render_widget(spark, chunks[1]);

    let max_core = s.profile.gpu_pstates.last().map(|p| p.clock_mhz).unwrap_or(0);
    let max_mem = s.profile.mem_pstates.last().map(|p| p.clock_mhz).unwrap_or(0);

    let min_core = s
        .profile
        .gpu_pstates
        .iter()
        .find(|p| p.enabled)
        .map(|p| p.clock_mhz)
        .unwrap_or(0);
    let core_state_txt = if s.core_clock_mhz > 0.0 && (s.core_clock_mhz as i32) + 50 < min_core {
        format!(" (P{} Idle / max {} MHz)", s.active_core_pstate, max_core)
    } else {
        format!(" (P{} / max {} MHz)", s.active_core_pstate, max_core)
    };

    let mut volt_spans = vec![
        Span::styled("VDDC: ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled(
            format!("{} mV", s.vddc_mv),
            Style::default().fg(theme::ACCENT_AMBER),
        ),
    ];
    if let Some(mv) = s.mem_mv {
        volt_spans.push(Span::styled(
            format!("   MemV: {} mV", mv),
            Style::default().fg(theme::TEXT_SUB),
        ));
    }

    let info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Core: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                format!("{:.0} MHz", s.core_clock_mhz),
                Style::default()
                    .fg(theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(core_state_txt, Style::default().fg(theme::TEXT_SUB)),
        ]),
        Line::from(vec![
            Span::styled("HBM2: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                format!("{:.0} MHz", s.mem_clock_mhz),
                Style::default()
                    .fg(theme::ACCENT_BLUE)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" (P{} / max {} MHz)", s.active_mem_pstate, max_mem),
                Style::default().fg(theme::TEXT_SUB),
            ),
        ]),
        Line::from(volt_spans),
        Line::from(vec![
            Span::styled("PCIe: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                format!(
                    "x{} / x{} @ {} MT/s",
                    s.pcie_lanes, s.pcie_max_lanes, s.pcie_speed_mts
                ),
                Style::default().fg(theme::TEXT_SUB),
            ),
        ]),
    ]);
    frame.render_widget(info, chunks[2]);
}

pub(super) fn draw_thermals_power_box(frame: &mut Frame, area: Rect, app: &App) {
    let s = &app.snapshot;
    let block = btop_block("Thermals & Power", theme::ACCENT_AMBER, false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(4),
        ])
        .split(inner);

    let pwr_limit_str = s
        .profile
        .power_target_pct
        .map(|p| format!("{:+}%", p))
        .unwrap_or_else(|| "N/A".into());
    let max_temp_str = s
        .profile
        .max_operating_temp
        .map(|t| format!("{}°C", t))
        .unwrap_or_else(|| "N/A".into());
    let throttle_span = match s.throttled {
        Some(true) => Span::styled(
            "THROTTLED",
            Style::default()
                .fg(theme::CRIT_RED)
                .add_modifier(Modifier::BOLD),
        ),
        Some(false) => Span::styled("OK", Style::default().fg(theme::OK_GREEN)),
        None => Span::styled("N/A", Style::default().fg(theme::TEXT_MUTED)),
    };

    let mut top_spans = vec![
        Span::styled("Target: ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled(pwr_limit_str, Style::default().fg(theme::TEXT)),
        Span::styled(" │ MaxT: ", Style::default().fg(theme::TEXT_MUTED)),
        Span::styled(max_temp_str, Style::default().fg(theme::TEXT)),
        Span::styled(" │ ", Style::default().fg(theme::TEXT_MUTED)),
        throttle_span,
    ];
    if let (Some(tot), Some(chip)) = (s.power_total_w, s.power_chip_w) {
        if (tot - chip).abs() > 1.0 {
            top_spans.push(Span::styled(
                format!(" │ Chip: {:.1}W", chip),
                Style::default().fg(theme::TEXT_SUB),
            ));
        }
    }
    frame.render_widget(Paragraph::new(Line::from(top_spans)), chunks[0]);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Fill(1); 7])
        .split(chunks[2]);

    let pwr_val = s.power_total_w.or(s.power_chip_w);
    let pwr_scale =
        (220.0 * (1.0 + s.profile.power_target_pct.unwrap_or(0) as f64 / 100.0)).max(260.0);

    let items: [(&str, &str, Option<f64>, f64, bool); 7] = [
        ("Edge", "Edge", s.temp_edge_c, 100.0, false),
        ("Hotspot", "Hot", s.temp_hotspot_c, 100.0, false),
        ("HBM2", "HBM2", s.temp_hbm_c, 100.0, false),
        ("VRMCore", "VRMc", s.temp_vrm_core_c, 100.0, false),
        ("VRMMem", "VRMm", s.temp_vrm_mem_c, 100.0, false),
        ("VRSOC", "SOC", s.temp_vrsoc_c, 100.0, false),
        ("Power", "Pwr", pwr_val, pwr_scale, true),
    ];

    for (i, (long_name, short_name, val_opt, max_val, is_power)) in items.iter().enumerate() {
        draw_metric_bar_column(
            frame,
            cols[i],
            long_name,
            short_name,
            *val_opt,
            *max_val,
            *is_power,
        );
    }
}

fn draw_metric_bar_column(
    frame: &mut Frame,
    area: Rect,
    long_name: &str,
    short_name: &str,
    val_opt: Option<f64>,
    max_val: f64,
    is_power: bool,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    let bar_area = rows[0];
    let bh = bar_area.height as usize;
    let bar_w = (area.width.saturating_sub(2)).clamp(1, 3) as usize;
    let full_seg = "█".repeat(bar_w);
    let half_seg = "▄".repeat(bar_w);
    let empty_seg = " ".repeat(bar_w);

    let mut bar_lines = Vec::with_capacity(bh);
    if bh > 0 {
        let filled_half = match val_opt {
            Some(v) if v > 0.0 => {
                let frac = (v / max_val).clamp(0.0, 1.0);
                ((frac * (bh as f64 * 2.0)).ceil() as usize).max(1)
            }
            _ => 0,
        };

        for row_from_top in 0..bh {
            let row_from_bottom = (bh - 1) - row_from_top;
            let low = row_from_bottom * 2;
            let high = low + 1;

            let level_val = ((row_from_bottom + 1) as f64 / bh as f64) * max_val;
            let color = if is_power {
                let pct = ((level_val / max_val) * 100.0).round() as i64;
                pct_color(pct)
            } else {
                temp_color(level_val, false)
            };

            let line = if filled_half > high {
                Line::styled(full_seg.clone(), Style::default().fg(color))
            } else if filled_half == high {
                Line::styled(half_seg.clone(), Style::default().fg(color))
            } else {
                Line::raw(empty_seg.clone())
            };
            bar_lines.push(line);
        }
    }

    frame.render_widget(
        Paragraph::new(bar_lines).alignment(Alignment::Center),
        bar_area,
    );

    let w = area.width;
    let (val_text, val_color) = match val_opt {
        Some(v) if is_power => {
            let txt = if w >= 7 {
                format!("{:.1}W", v)
            } else {
                format!("{:.0}W", v)
            };
            let pct = ((v / max_val) * 100.0).round() as i64;
            (txt, pct_color(pct))
        }
        Some(v) => {
            let txt = if w >= 7 {
                format!("{:.1}°C", v)
            } else if w == 6 {
                format!("{:.1}°", v)
            } else {
                format!("{:.0}°", v)
            };
            (txt, temp_color(v, false))
        }
        None => ("N/A".to_string(), theme::TEXT_MUTED),
    };

    frame.render_widget(
        Paragraph::new(Span::styled(
            val_text,
            Style::default().fg(val_color).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        rows[1],
    );

    let label = if w >= long_name.len() as u16 {
        long_name
    } else {
        short_name
    };
    frame.render_widget(
        Paragraph::new(Span::styled(label, Style::default().fg(theme::TEXT_SUB)))
            .alignment(Alignment::Center),
        rows[2],
    );
}

pub(super) fn draw_vram_fan_box(frame: &mut Frame, area: Rect, app: &App) {
    let gpu = &app.session.gpus[app.gpu_idx];
    let s = &app.snapshot;
    let block = btop_block("HBM2 VRAM & Fan", theme::ACCENT_VIOLET, false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(2),
            Constraint::Length(2),
        ])
        .split(inner);

    let (vram_pct, vram_label) = match (s.vram_used_mb, gpu.vram_total_mb) {
        (Some(used), total) if total > 0 => {
            let pct = ((used * 100) / total).clamp(0, 100);
            (pct, format!("VRAM: {} / {} MB ({}%)", used, total, pct))
        }
        (Some(used), _) => (0, format!("VRAM Used: {} MB", used)),
        _ => (0, "VRAM: N/A".to_string()),
    };

    let gauge = Gauge::default()
        .gauge_style(
            Style::default()
                .fg(pct_color(vram_pct))
                .bg(theme::SURFACE_TRACK),
        )
        .percent(vram_pct as u16)
        .label(Span::styled(
            vram_label,
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ));
    frame.render_widget(gauge, chunks[0]);

    let spark = Sparkline::default()
        .bar_set(bar::THREE_LEVELS)
        .data(tail_iter(&app.vram_hist, chunks[1].width))
        .max(100)
        .style(Style::default().fg(theme::ACCENT_VIOLET));
    frame.render_widget(spark, chunks[1]);

    let fan_str = match (s.fan_rpm, s.fan_pct) {
        (Some(rpm), Some(pct)) => format!("{} RPM ({}%)", rpm, pct),
        (Some(rpm), None) => format!("{} RPM", rpm),
        (None, Some(pct)) => format!("{}%", pct),
        _ => "N/A".to_string(),
    };
    let zero_rpm_str = match s.profile.zero_rpm {
        Some(true) => "ON",
        Some(false) => "OFF",
        None => "N/A",
    };
    let acoustic_str = s
        .profile
        .acoustic_limit_mhz
        .map(|m| format!("{} MHz", m))
        .unwrap_or_else(|| "N/A".into());
    let min_fan_str = match s.profile.fan_min_limit {
        Some(f) if f > 100 => format!("{} RPM", f),
        Some(f) => format!("{}%", f),
        None => "N/A".to_string(),
    };

    let fan_info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Fan: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(
                fan_str,
                Style::default()
                    .fg(theme::ACCENT_TEAL)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("   Zero RPM: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(zero_rpm_str, Style::default().fg(theme::TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Min Fan: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(min_fan_str, Style::default().fg(theme::TEXT)),
            Span::styled("   Acoustic: ", Style::default().fg(theme::TEXT_MUTED)),
            Span::styled(acoustic_str, Style::default().fg(theme::TEXT)),
        ]),
    ]);
    frame.render_widget(fan_info, chunks[2]);
}