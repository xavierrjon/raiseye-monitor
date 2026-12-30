use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Cell, Clear, Paragraph, Row, Sparkline, Table, Wrap},
};

use crate::app::{App, Screen};
use crate::metrics::{
    CpuMetrics, HealthStatus, MemoryMetrics, format_bytes, format_frequency_mhz, usage_percent,
};
use crate::storage::{FilesystemMetrics, StorageMetrics};

const BACKGROUND: Color = Color::Rgb(16, 24, 32);
const PANEL: Color = Color::Rgb(22, 34, 44);
const TITLE_BAR: Color = Color::Rgb(27, 40, 51);
const EMPTY_BAR: Color = Color::Rgb(38, 57, 70);
const DIVIDER: Color = Color::Rgb(47, 67, 82);
const MINT: Color = Color::Rgb(120, 214, 165);
const SKY: Color = Color::Rgb(121, 189, 232);
const AMBER: Color = Color::Rgb(232, 189, 112);
const CORAL: Color = Color::Rgb(232, 121, 121);
const TEXT: Color = Color::Rgb(230, 238, 243);
const MUTED: Color = Color::Rgb(143, 163, 176);

const MIN_WIDTH: u16 = 60;
const MIN_CONTENT_HEIGHT: u16 = 16;
const MIN_TERMINAL_HEIGHT: u16 = MIN_CONTENT_HEIGHT + 8;
const TWO_COLUMN_MIN_WIDTH: u16 = 90;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND)),
        area,
    );

    if area.width < MIN_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        let message = format!(
            "Resize terminal\n\nTerminal too small ({}x{}).\nRaiseye needs at least {} columns and {} rows.",
            area.width, area.height, MIN_WIDTH, MIN_TERMINAL_HEIGHT
        );
        frame.render_widget(
            Paragraph::new(message)
                .style(Style::default().fg(MUTED).bg(BACKGROUND))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            area,
        );
        if app.show_help {
            render_help_overlay(frame, area);
        }
        return;
    }

    let roomy = area.height >= 30;
    let mut y = area.y;
    if roomy {
        y += 1; // top breathing room
    }

    let header_rect = Rect {
        x: area.x,
        y,
        width: area.width,
        height: 1,
    };
    y += 1;

    if area.height >= 26 {
        y += 1; // small gap between header and navigation
    }

    let nav_rect = Rect {
        x: area.x,
        y,
        width: area.width,
        height: 1,
    };
    y += 1;

    if roomy {
        y += 1; // gap between navigation and grid
    }

    let footer_y = area.y + area.height.saturating_sub(1);
    let content_h = footer_y.saturating_sub(y);

    render_header(frame, header_rect, app);
    render_navigation(frame, nav_rect, app);
    render_content(
        frame,
        Rect {
            x: area.x,
            y,
            width: area.width,
            height: content_h,
        },
        app,
    );
    render_footer(
        frame,
        Rect {
            x: area.x,
            y: footer_y,
            width: area.width,
            height: 1,
        },
        app,
    );

    if app.show_help {
        render_help_overlay(frame, area);
    }
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let status = header_status(app);
    let right_width = (status.width() as u16)
        .saturating_add(1)
        .min(area.width.saturating_sub(20).max(1));
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(right_width.min(area.width)),
        ])
        .split(area);

    let left = Paragraph::new(Line::from(vec![
        Span::raw(" "),
        Span::styled(
            "<◉>",
            Style::default().fg(MINT).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            "raiseye",
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled("SYSTEM MONITOR", Style::default().fg(MUTED)),
    ]))
    .style(Style::default().bg(BACKGROUND));
    frame.render_widget(left, chunks[0]);

    let right = Paragraph::new(Line::from(vec![status, Span::raw(" ")]))
        .alignment(Alignment::Right)
        .style(Style::default().bg(BACKGROUND));
    frame.render_widget(right, chunks[1]);
}

fn header_status(app: &App) -> Span<'static> {
    if let Some(error) = app.collector_error() {
        let msg = truncate_to_width(error, 32);
        return Span::styled(
            format!("✖ Metrics unavailable: {msg}"),
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        );
    }

    let storage_usage = overall_storage_usage(app.metrics.storage.as_ref());
    let candidates = [
        (
            "CPU",
            app.metrics.cpu.as_ref().and_then(|cpu| cpu.overall_usage),
        ),
        (
            "RAM",
            app.metrics
                .memory
                .and_then(|memory| usage_percent(memory.used_ram, memory.total_ram)),
        ),
        (
            "Swap",
            app.metrics
                .memory
                .and_then(|memory| usage_percent(memory.used_swap, memory.total_swap)),
        ),
        ("Storage", storage_usage),
    ];

    let mut worst: Option<(&str, f32, HealthStatus)> = None;
    for (name, percent) in candidates {
        if let Some(percent) = percent {
            let status = HealthStatus::from_percent(percent);
            let replace = match worst {
                None => true,
                Some((_, best_percent, best_status)) => {
                    status_rank(status) > status_rank(best_status)
                        || (status_rank(status) == status_rank(best_status)
                            && percent > best_percent)
                }
            };
            if replace {
                worst = Some((name, percent, status));
            }
        }
    }

    let Some((name, percent, status)) = worst else {
        return Span::styled(
            "● System normal",
            Style::default().fg(MINT).add_modifier(Modifier::BOLD),
        );
    };
    let text = if status == HealthStatus::Normal {
        "● System normal".to_string()
    } else {
        format!(
            "{} {}: {} {}%",
            status.symbol(),
            status.label(),
            name,
            percent.round() as u64
        )
    };

    Span::styled(
        text,
        Style::default()
            .fg(status_color(status))
            .add_modifier(Modifier::BOLD),
    )
}

fn overall_storage_usage(storage: Option<&StorageMetrics>) -> Option<f32> {
    storage.and_then(|storage| {
        storage
            .filesystems
            .iter()
            .filter(|filesystem| !filesystem.is_alias)
            .filter_map(FilesystemMetrics::usage_percent)
            .reduce(f32::max)
    })
}

fn render_navigation(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::default().style(Style::default().bg(PANEL)), area);

    let mut spans: Vec<Span<'static>> = Vec::new();
    spans.push(Span::styled(" ", Style::default().bg(PANEL)));
    for (index, screen) in Screen::ALL.iter().enumerate() {
        let selected = *screen == app.current_screen;
        let number = screen.number().to_string();
        let title = screen.title();
        if selected {
            spans.push(Span::styled(
                format!(" {} {} ", number, title),
                Style::default()
                    .fg(BACKGROUND)
                    .bg(SKY)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::styled(number, Style::default().fg(SKY).bg(PANEL)));
            spans.push(Span::styled(
                format!(" {}", title),
                Style::default().fg(MUTED).bg(PANEL),
            ));
        }
        if index + 1 < Screen::ALL.len() {
            spans.push(Span::styled("  ", Style::default().bg(PANEL)));
        }
    }
    let line = Line::from(spans);
    frame.render_widget(Paragraph::new(line).style(Style::default().bg(PANEL)), area);
}

fn render_content(frame: &mut Frame, area: Rect, app: &App) {
    let padded = inset_horizontal(area, 1);

    match app.current_screen {
        Screen::Overview => render_overview(frame, padded, app),
        Screen::Processes => render_placeholder(
            frame,
            padded,
            "Processes",
            "Process monitoring is not implemented yet.",
        ),
        Screen::Memory => render_memory_screen(frame, padded, app),
        Screen::Storage => render_storage_screen(frame, padded, app),
        Screen::Network => render_placeholder(
            frame,
            padded,
            "Network",
            "Network monitoring is not implemented yet.",
        ),
    }
}

fn render_overview(frame: &mut Frame, area: Rect, app: &App) {
    if area.width < TWO_COLUMN_MIN_WIDTH || area.height < 18 {
        render_overview_stacked(frame, area, app);
        return;
    }

    // Two columns with a 1.5:1 width ratio and a 2-column Midnight gutter.
    let gutter_x = 2u16;
    let avail_w = area.width.saturating_sub(gutter_x);
    let left_w = avail_w * 60 / 100;
    let right_w = avail_w.saturating_sub(left_w);

    let left_col = Rect {
        x: area.x,
        y: area.y,
        width: left_w,
        height: area.height,
    };
    let right_col = Rect {
        x: area.x + left_w + gutter_x,
        y: area.y,
        width: right_w,
        height: area.height,
    };

    // First row receives more height than the second, with a 1-row gap.
    let gutter_y = if area.height >= 20 { 1u16 } else { 0u16 };
    let avail_h = area.height.saturating_sub(gutter_y);
    let row1_h = (avail_h * 58 / 100).max(8).min(avail_h);
    let row2_h = avail_h.saturating_sub(row1_h);

    render_cpu_panel(
        frame,
        Rect {
            x: left_col.x,
            y: left_col.y,
            width: left_col.width,
            height: row1_h,
        },
        app,
    );
    render_storage_panel(
        frame,
        Rect {
            x: left_col.x,
            y: left_col.y + row1_h + gutter_y,
            width: left_col.width,
            height: row2_h,
        },
        app.metrics.storage.as_ref(),
    );
    render_memory_panel(
        frame,
        Rect {
            x: right_col.x,
            y: right_col.y,
            width: right_col.width,
            height: row1_h,
        },
        app.metrics.memory.as_ref(),
    );
    render_network_panel(
        frame,
        Rect {
            x: right_col.x,
            y: right_col.y + row1_h + gutter_y,
            width: right_col.width,
            height: row2_h,
        },
    );
}

fn render_overview_stacked(frame: &mut Frame, area: Rect, app: &App) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let core_count = app
        .metrics
        .cpu
        .as_ref()
        .map(|cpu| cpu.cores.len())
        .unwrap_or(0);
    let volume_count = app
        .metrics
        .storage
        .as_ref()
        .map(|storage| storage.filesystems.iter().filter(|fs| !fs.is_alias).count())
        .unwrap_or(0);

    let heights = stacked_panel_heights(area.height as usize, core_count, volume_count);
    let gutter = if area.height >= 12 { 1u16 } else { 0u16 };

    let mut y = area.y;
    for (index, height) in heights.iter().enumerate() {
        if y >= area.y + area.height {
            break;
        }
        let max_h = (area.y + area.height).saturating_sub(y);
        let rect = Rect {
            x: area.x,
            y,
            width: area.width,
            height: (*height).min(max_h as usize) as u16,
        };
        match index {
            0 => render_cpu_panel(frame, rect, app),
            1 => render_memory_panel(frame, rect, app.metrics.memory.as_ref()),
            2 => render_storage_panel(frame, rect, app.metrics.storage.as_ref()),
            _ => render_network_panel(frame, rect),
        }
        y = y.saturating_add(rect.height).saturating_add(gutter);
    }
}

fn stacked_panel_heights(h: usize, core_count: usize, volume_count: usize) -> [usize; 4] {
    let gutter_rows = if h >= 12 { 3 } else { 0 };
    let avail = h.saturating_sub(gutter_rows);
    if avail < 18 {
        if avail < 4 {
            return [avail, 0, 0, 0];
        }
        let base = avail / 4;
        let rem = avail % 4;
        return [
            base + usize::from(rem > 0),
            base + usize::from(rem > 1),
            base + usize::from(rem > 2),
            base,
        ];
    }

    // Minimum legible budgets: CPU summary + cores, RAM + Swap bars,
    // one 2-line volume (+more), and Network status.
    let mut cpu_h = 6usize;
    let mut mem_h = 5usize;
    let mut sto_h = 4usize;
    let net_h = 3usize;

    let sto_cap = (2 + 2 * volume_count).clamp(4, 8);
    let mem_cap = 8usize;
    let cpu_cap = (2 + core_count).clamp(6, 26);

    let mut extra = avail - (cpu_h + mem_h + sto_h + net_h);
    while extra > 0 {
        let mut progressed = false;
        if sto_h < sto_cap {
            sto_h += 1;
            extra -= 1;
            progressed = true;
        }
        if extra > 0 && mem_h < mem_cap {
            mem_h += 1;
            extra -= 1;
            progressed = true;
        }
        if extra > 0 && cpu_h < cpu_cap {
            cpu_h += 1;
            extra -= 1;
            progressed = true;
        }
        if !progressed {
            cpu_h += extra;
            break;
        }
    }

    [cpu_h, mem_h, sto_h, net_h]
}

fn render_panel_shell(frame: &mut Frame, area: Rect, title: &str, right: Option<String>) -> Rect {
    frame.render_widget(Block::default().style(Style::default().bg(PANEL)), area);

    // Small internal breathing room: when there is enough height, keep the title
    // off the top edge and add a gap before panel content.
    let top_pad = if area.height >= 7 { 1u16 } else { 0u16 };
    let gap_after_title = if area.height >= 10 { 1u16 } else { 0u16 };
    let title_y = area.y.saturating_add(top_pad);

    let title_area = Rect {
        x: area.x.saturating_add(1),
        y: title_y,
        width: area.width.saturating_sub(2),
        height: if title_y < area.y + area.height { 1 } else { 0 },
    };
    if title_area.height > 0 && title_area.width > 0 {
        let left = Line::from(vec![
            Span::styled("▍ ", Style::default().fg(SKY).add_modifier(Modifier::BOLD)),
            Span::styled(title, Style::default().fg(SKY).add_modifier(Modifier::BOLD)),
        ]);
        frame.render_widget(
            Paragraph::new(left).style(Style::default().bg(PANEL)),
            title_area,
        );
        if let Some(right_text) = right {
            let left_width = Span::raw(format!("▍ {title}")).width() as u16;
            let max_right = title_area.width.saturating_sub(left_width + 2);
            if max_right >= 4 {
                let right_text = truncate_to_width(&right_text, max_right as usize);
                let right_line = Line::from(Span::styled(right_text, Style::default().fg(MUTED)));
                frame.render_widget(
                    Paragraph::new(right_line)
                        .alignment(Alignment::Right)
                        .style(Style::default().bg(PANEL)),
                    title_area,
                );
            }
        }
    }

    let inner_y = title_y
        .saturating_add(1)
        .saturating_add(gap_after_title)
        .min(area.y + area.height);
    Rect {
        x: area.x.saturating_add(2),
        y: inner_y,
        width: area.width.saturating_sub(4),
        height: (area.y + area.height).saturating_sub(inner_y),
    }
}

fn render_cpu_panel(frame: &mut Frame, area: Rect, app: &App) {
    let cpu = app.metrics.cpu.as_ref();
    let right = cpu.and_then(|cpu| {
        // Budget for right-hand context after "▍ CPU" and panel margins.
        let budget = area.width.saturating_sub(9) as usize;
        let freq_text = cpu.frequency_mhz.map(format_frequency_mhz);
        let freq_width = freq_text
            .as_deref()
            .map(|text| Span::raw(text).width() + 3)
            .unwrap_or(0);

        let mut parts = Vec::new();
        if let Some(brand) = &cpu.brand {
            let clean_brand = brand.split('@').next().unwrap_or(brand).trim();
            let brand_budget = budget.saturating_sub(freq_width);
            if !clean_brand.is_empty() && brand_budget >= 8 {
                parts.push(truncate_to_width(clean_brand, brand_budget.min(40)));
            }
        }
        if let Some(freq_text) = freq_text {
            parts.push(freq_text);
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    });

    let inner = render_panel_shell(frame, area, "CPU", right);
    let Some(cpu) = cpu else {
        render_unavailable(frame, inner, "CPU metrics are not available.");
        return;
    };

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    // Top line: overall usage + health on the left, real history on the right.
    // Remaining lines: per-core usage.
    let top_height = 1u16;
    let top_area = Rect {
        height: top_height.min(inner.height),
        ..inner
    };
    let cores_area = Rect {
        y: inner
            .y
            .saturating_add(top_height)
            .min(inner.y + inner.height),
        height: inner.height.saturating_sub(top_height),
        ..inner
    };
    render_cpu_top(frame, top_area, cpu, app.cpu_history());
    if cores_area.height > 0 {
        render_cpu_cores(frame, cores_area, cpu);
    }
}

fn render_cpu_top(frame: &mut Frame, area: Rect, cpu: &CpuMetrics, history: &[u64]) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let (usage_text, status_text, status_style) = match cpu.overall_usage {
        Some(usage) => {
            let status = HealthStatus::from_percent(usage);
            (
                format!("{:.0}%", usage),
                format!("{} {}", status.symbol(), status.label()),
                Style::default()
                    .fg(status_color(status))
                    .add_modifier(Modifier::BOLD),
            )
        }
        None => (
            "--%".to_string(),
            "● Collecting...".to_string(),
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
        ),
    };

    let summary_width = ((Span::raw(&usage_text).width() + 2 + Span::raw(&status_text).width() + 2)
        as u16)
        .min(area.width);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                usage_text,
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(status_text, status_style),
        ]))
        .style(Style::default().bg(PANEL)),
        area,
    );

    let hist_x = area
        .x
        .saturating_add(summary_width)
        .min(area.x + area.width);
    let hist_area = Rect {
        x: hist_x,
        width: (area.x + area.width).saturating_sub(hist_x),
        ..area
    };
    if hist_area.width == 0 || hist_area.height == 0 {
        return;
    }
    if history.is_empty() {
        if hist_area.width >= 14 {
            frame.render_widget(
                Paragraph::new("Collecting history...")
                    .style(Style::default().fg(MUTED).bg(PANEL))
                    .alignment(Alignment::Right),
                hist_area,
            );
        }
        return;
    }

    let max_width = (hist_area.width as usize).min(32);
    let start = history.len().saturating_sub(max_width);
    let data: Vec<u64> = history[start..].to_vec();
    // Anchor the real history to the right edge so it grows leftwards and the
    // newest sample sits flush with the panel's right padding.
    let chart_w = (data.len() as u16).min(hist_area.width);
    let chart_area = Rect {
        x: (hist_area.x + hist_area.width).saturating_sub(chart_w),
        y: hist_area.y,
        width: chart_w,
        height: 1,
    };
    // Scale against the real peak (with a modest floor so low real usage stays
    // visible without inventing activity).
    let peak = data.iter().copied().max().unwrap_or(0).clamp(20, 100);
    let spark = Sparkline::default()
        .data(&data)
        .max(peak)
        .style(Style::default().fg(SKY).bg(PANEL));
    frame.render_widget(spark, chart_area);
}

fn render_cpu_cores(frame: &mut Frame, area: Rect, cpu: &CpuMetrics) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    if cpu.cores.is_empty() {
        render_unavailable(frame, area, "No CPU cores reported.");
        return;
    }

    let max_rows = area.height as usize;
    // Preferred layout: one core per line.
    if cpu.cores.len() <= max_rows {
        for (index, core) in cpu.cores.iter().enumerate() {
            let row = Rect {
                x: area.x,
                y: area.y + index as u16,
                width: area.width,
                height: 1,
            };
            render_core_row(frame, row, &core.name, core.usage);
        }
        return;
    }

    // Adaptation for limited vertical space: two columns when wide enough to
    // show every core without hiding any or overlapping text.
    if area.width >= 40 && cpu.cores.len().div_ceil(2) <= max_rows {
        let col_w = (area.width - 2) / 2;
        let columns = [
            Rect {
                x: area.x,
                width: col_w,
                height: 1,
                y: area.y,
            },
            Rect {
                x: area.x + col_w + 2,
                width: area.width - col_w - 2,
                height: 1,
                y: area.y,
            },
        ];
        for (index, core) in cpu.cores.iter().enumerate() {
            let col = index % 2;
            let row_index = index / 2;
            let rect = Rect {
                y: area.y + row_index as u16,
                ..columns[col]
            };
            render_core_row(frame, rect, &core.name, core.usage);
        }
        return;
    }

    if max_rows == 1 {
        // Not enough room for individual rows: summarize without overlap.
        frame.render_widget(
            Paragraph::new(truncate_to_width(
                &format!("{} cores (expand terminal)", cpu.cores.len()),
                area.width as usize,
            ))
            .style(Style::default().fg(MUTED).bg(PANEL)),
            area,
        );
        return;
    }

    let show_count = max_rows - 1;
    for (index, core) in cpu.cores.iter().take(show_count).enumerate() {
        let row = Rect {
            x: area.x,
            y: area.y + index as u16,
            width: area.width,
            height: 1,
        };
        render_core_row(frame, row, &core.name, core.usage);
    }

    let hidden = cpu.cores.len() - show_count;
    let row = Rect {
        x: area.x,
        y: area.y + show_count as u16,
        width: area.width,
        height: 1,
    };
    frame.render_widget(
        Paragraph::new(format!("+{hidden} more cores"))
            .style(Style::default().fg(MUTED).bg(PANEL))
            .alignment(Alignment::Right),
        row,
    );
}

fn render_core_row(frame: &mut Frame, area: Rect, name: &str, usage: Option<f32>) {
    if area.width < 14 || area.height == 0 {
        return;
    }
    let name_w = 6u16.min(area.width.saturating_sub(10));
    let pct_w = 5u16;
    let bar_w = area.width.saturating_sub(name_w + pct_w + 2);

    frame.render_widget(
        Paragraph::new(truncate_to_width(name, name_w as usize))
            .style(Style::default().fg(MUTED).bg(PANEL)),
        Rect {
            width: name_w,
            ..area
        },
    );

    let (ratio, pct_text, pct_style) = match usage {
        Some(value) => {
            let value = value.clamp(0.0, 100.0);
            (
                value / 100.0,
                format!("{:>3.0}%", value),
                Style::default().fg(TEXT).bg(PANEL),
            )
        }
        None => (
            0.0,
            " --%".to_string(),
            Style::default().fg(MUTED).bg(PANEL),
        ),
    };

    let bar_x = area.x + name_w + 1;
    let bar = segmented_bar(bar_w as usize, ratio, MINT, EMPTY_BAR);
    frame.render_widget(
        Paragraph::new(Line::from(bar)).style(Style::default().bg(PANEL)),
        Rect {
            x: bar_x,
            width: bar_w,
            ..area
        },
    );

    frame.render_widget(
        Paragraph::new(pct_text)
            .style(pct_style)
            .alignment(Alignment::Right),
        Rect {
            x: bar_x + bar_w + 1,
            width: pct_w,
            ..area
        },
    );
}

fn segmented_bar(
    width: usize,
    ratio: f32,
    filled_color: Color,
    empty_color: Color,
) -> Vec<Span<'static>> {
    if width == 0 {
        return Vec::new();
    }
    let filled = ((ratio.clamp(0.0, 1.0) * width as f32).round() as usize).min(width);
    let empty = width - filled;
    let mut spans = Vec::new();
    if filled > 0 {
        spans.push(Span::styled(
            "▮".repeat(filled),
            Style::default().fg(filled_color),
        ));
    }
    if empty > 0 {
        spans.push(Span::styled(
            "▯".repeat(empty),
            Style::default().fg(empty_color),
        ));
    }
    spans
}

fn render_memory_panel(frame: &mut Frame, area: Rect, memory: Option<&MemoryMetrics>) {
    let right = memory.map(|m| format_bytes(m.total_ram));
    let inner = render_panel_shell(frame, area, "Memory", right);
    let Some(memory) = memory else {
        render_unavailable(frame, inner, "Memory metrics are not available.");
        return;
    };
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let row = |index: u16| Rect {
        x: inner.x,
        y: inner.y + index,
        width: inner.width,
        height: 1,
    };

    if inner.height >= 7 {
        // Full layout: RAM summary, bar, details, divider, Swap summary, bar, details.
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_metric_bar(frame, row(1), memory.used_ram, memory.total_ram, MINT);
        render_ram_details(frame, row(2), memory);
        render_divider(frame, row(3));
        render_memory_summary_line(frame, row(4), "Swap", memory.used_swap, memory.total_swap);
        render_swap_bar_or_status(frame, row(5), memory);
        render_swap_details(frame, row(6), memory);
        return;
    }

    if inner.height == 6 {
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_metric_bar(frame, row(1), memory.used_ram, memory.total_ram, MINT);
        render_ram_details(frame, row(2), memory);
        render_divider(frame, row(3));
        render_memory_summary_line(frame, row(4), "Swap", memory.used_swap, memory.total_swap);
        render_swap_bar_or_status(frame, row(5), memory);
        return;
    }

    // Compact layouts: always surface both RAM and Swap without overlapping.
    if inner.height == 5 {
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_metric_bar(frame, row(1), memory.used_ram, memory.total_ram, MINT);
        render_divider(frame, row(2));
        render_memory_summary_line(frame, row(3), "Swap", memory.used_swap, memory.total_swap);
        render_swap_bar_or_status(frame, row(4), memory);
    } else if inner.height == 4 {
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_metric_bar(frame, row(1), memory.used_ram, memory.total_ram, MINT);
        render_memory_summary_line(frame, row(2), "Swap", memory.used_swap, memory.total_swap);
        render_swap_bar_or_status(frame, row(3), memory);
    } else if inner.height == 3 {
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_metric_bar(frame, row(1), memory.used_ram, memory.total_ram, MINT);
        render_memory_summary_line(frame, row(2), "Swap", memory.used_swap, memory.total_swap);
    } else if inner.height == 2 {
        render_memory_summary_line(frame, row(0), "RAM", memory.used_ram, memory.total_ram);
        render_memory_summary_line(frame, row(1), "Swap", memory.used_swap, memory.total_swap);
    } else {
        // Single line: RAM percentage and Swap percentage.
        let ram_pct = usage_percent(memory.used_ram, memory.total_ram)
            .map(|p| format!("{p:.0}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let swap_pct = usage_percent(memory.used_swap, memory.total_swap)
            .map(|p| format!("{p:.0}%"))
            .unwrap_or_else(|| "N/A".to_string());
        frame.render_widget(
            Paragraph::new(truncate_to_width(
                &format!("RAM {ram_pct}  Swap {swap_pct}"),
                area.width as usize,
            ))
            .style(Style::default().fg(TEXT).bg(PANEL)),
            row(0),
        );
    }
}

fn render_memory_summary_line(frame: &mut Frame, area: Rect, label: &str, used: u64, total: u64) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let (percent_text, status) = match usage_percent(used, total) {
        Some(percent) => (
            format!("{:.0}%", percent),
            Some(HealthStatus::from_percent(percent)),
        ),
        None => ("N/A".to_string(), None),
    };
    let (status_text, status_style) = match status {
        Some(status) => (
            format!("{} {}", status.symbol(), status.label()),
            Style::default()
                .fg(status_color(status))
                .bg(PANEL)
                .add_modifier(Modifier::BOLD),
        ),
        None => (
            "● No data".to_string(),
            Style::default()
                .fg(MUTED)
                .bg(PANEL)
                .add_modifier(Modifier::BOLD),
        ),
    };

    let right_w = Span::raw(&status_text).width() as u16;
    let left_min = (Span::raw(&percent_text).width() + 1 + Span::raw(label).width() + 2) as u16;
    if left_min + right_w > area.width {
        frame.render_widget(
            Paragraph::new(format!("{percent_text} {label}  {status_text}"))
                .style(Style::default().fg(TEXT).bg(PANEL)),
            area,
        );
        return;
    }

    let left_area = Rect {
        width: area.width - right_w,
        ..area
    };
    let right_area = Rect {
        x: area.x + (area.width - right_w),
        width: right_w,
        ..area
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                percent_text,
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(label.to_string(), Style::default().fg(MUTED)),
        ]))
        .style(Style::default().bg(PANEL)),
        left_area,
    );
    frame.render_widget(
        Paragraph::new(status_text)
            .style(status_style)
            .alignment(Alignment::Right),
        right_area,
    );
}

fn render_metric_bar(frame: &mut Frame, area: Rect, used: u64, total: u64, color: Color) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let ratio = usage_percent(used, total).unwrap_or(0.0) / 100.0;
    let spans = segmented_bar(area.width as usize, ratio, color, EMPTY_BAR);
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(PANEL)),
        area,
    );
}

fn render_ram_details(frame: &mut Frame, area: Rect, memory: &MemoryMetrics) {
    let left = format!("Used {}", format_bytes(memory.used_ram));
    let right = format!("Available {}", format_bytes(memory.available_ram));
    render_two_sides(frame, area, &left, &right);
}

fn render_swap_bar_or_status(frame: &mut Frame, area: Rect, memory: &MemoryMetrics) {
    if memory.total_swap == 0 {
        frame.render_widget(
            Paragraph::new("Swap is not configured.").style(Style::default().fg(MUTED).bg(PANEL)),
            area,
        );
        return;
    }
    render_metric_bar(frame, area, memory.used_swap, memory.total_swap, SKY);
}

fn render_swap_details(frame: &mut Frame, area: Rect, memory: &MemoryMetrics) {
    if memory.total_swap == 0 {
        return;
    }
    let left = format!("Used {}", format_bytes(memory.used_swap));
    let right = format!("Free {}", format_bytes(memory.free_swap));
    render_two_sides(frame, area, &left, &right);
}

fn render_two_sides(frame: &mut Frame, area: Rect, left: &str, right: &str) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let left_w = Span::raw(left).width() as u16;
    let right_w = Span::raw(right).width() as u16;
    if left_w + right_w + 1 > area.width {
        // stack or truncate
        let text = format!("{left}  {right}");
        frame.render_widget(
            Paragraph::new(truncate_to_width(&text, area.width as usize))
                .style(Style::default().fg(MUTED).bg(PANEL)),
            area,
        );
        return;
    }
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(1), Constraint::Length(right_w)])
        .split(area);
    frame.render_widget(
        Paragraph::new(left).style(Style::default().fg(MUTED).bg(PANEL)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(right)
            .style(Style::default().fg(MUTED).bg(PANEL))
            .alignment(Alignment::Right),
        chunks[1],
    );
}

fn render_divider(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let line = "─".repeat(area.width as usize);
    frame.render_widget(
        Paragraph::new(line).style(Style::default().fg(DIVIDER).bg(PANEL)),
        area,
    );
}

fn render_storage_panel(frame: &mut Frame, area: Rect, storage: Option<&StorageMetrics>) {
    let filesystems: Vec<&FilesystemMetrics> = storage
        .map(|s| s.filesystems.iter().filter(|fs| !fs.is_alias).collect())
        .unwrap_or_default();
    let total_count = filesystems.len();
    let right = if storage.is_some() {
        let label = if total_count == 1 {
            "1 volume".to_string()
        } else {
            format!("{total_count} volumes")
        };
        Some(label)
    } else {
        None
    };
    let inner = render_panel_shell(frame, area, "Storage", right);

    let Some(_storage) = storage else {
        render_unavailable(frame, inner, "Storage metrics are not available.");
        return;
    };
    if filesystems.is_empty() {
        // If there are only aliases/no visible volumes, show appropriate message
        render_unavailable(frame, inner, "No local filesystems detected.");
        return;
    }
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    // Each volume takes 2 lines. If not enough space, show compact.
    let available_rows = inner.height as usize;
    let mut show_count = (available_rows / 2).min(filesystems.len());
    if show_count == 0 {
        // very small: show one line summary
        render_storage_compact_refs(frame, inner, &filesystems);
        return;
    }
    let has_more = filesystems.len() > show_count;
    if has_more && available_rows >= 3 {
        // reserve 1 line for "+N more"
        let max_with_more = (available_rows.saturating_sub(1)) / 2;
        show_count = max_with_more.max(1).min(filesystems.len());
    }
    let has_more = filesystems.len() > show_count;
    let used_rows = show_count * 2;
    let more_row = has_more && used_rows < available_rows;

    for (i, fs) in filesystems.iter().take(show_count).enumerate() {
        let y = inner.y + (i as u16 * 2);
        let row1 = Rect {
            x: inner.x,
            y,
            width: inner.width,
            height: 1,
        };
        let row2 = Rect {
            x: inner.x,
            y: y + 1,
            width: inner.width,
            height: 1,
        };
        render_storage_volume(frame, row1, row2, fs);
    }

    if more_row {
        let hidden = filesystems.len() - show_count;
        let row = Rect {
            x: inner.x,
            y: inner.y + (show_count as u16 * 2),
            width: inner.width,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(format!("+{hidden} more filesystems"))
                .style(Style::default().fg(MUTED).bg(PANEL)),
            row,
        );
    }
}

fn render_storage_volume(frame: &mut Frame, row1: Rect, row2: Rect, fs: &FilesystemMetrics) {
    let percent = fs.usage_percent();
    let (status_text, status_style) = match percent {
        Some(p) => {
            let status = HealthStatus::from_percent(p);
            (
                format!("{} {}", status.symbol(), status.label()),
                Style::default()
                    .fg(status_color(status))
                    .add_modifier(Modifier::BOLD),
            )
        }
        None => (
            "● N/A".to_string(),
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
        ),
    };

    // Row 1: mount point left, used/total + health right.
    let usage_text = match percent {
        Some(_) => format!(
            "{} / {}",
            format_bytes(fs.used_bytes),
            format_bytes(fs.total_bytes)
        ),
        None => "N/A".to_string(),
    };

    let right_width = (Span::raw(&usage_text).width() + 3 + Span::raw(&status_text).width()) as u16;
    let right_w = right_width.min(row1.width);
    let mount_width = row1.width.saturating_sub(right_w + 2);
    let mount_name = storage_mount_label(fs, mount_width as usize);

    let mount_area = Rect {
        width: row1.width.saturating_sub(right_w),
        ..row1
    };
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            mount_name,
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        )))
        .style(Style::default().bg(PANEL)),
        mount_area,
    );

    let mut right_spans = vec![Span::styled(usage_text, Style::default().fg(TEXT))];
    right_spans.push(Span::raw("   "));
    right_spans.push(Span::styled(status_text, status_style));
    frame.render_widget(
        Paragraph::new(Line::from(right_spans))
            .alignment(Alignment::Right)
            .style(Style::default().bg(PANEL)),
        Rect {
            x: (row1.x + row1.width).saturating_sub(right_w),
            width: right_w,
            ..row1
        },
    );

    // Row 2: bar + percent
    if row2.width == 0 || row2.height == 0 {
        return;
    }
    let (pct_text, pct_style) = percent
        .map(|p| (format!("{:>3.0}%", p), Style::default().fg(TEXT).bg(PANEL)))
        .unwrap_or_else(|| ("N/A".to_string(), Style::default().fg(MUTED).bg(PANEL)));
    let pct_w = (Span::raw(&pct_text).width() as u16 + 1).min(row2.width);
    let bar_w = row2.width.saturating_sub(pct_w) as usize;
    let ratio = percent.unwrap_or(0.0) / 100.0;
    let bar = segmented_bar(bar_w, ratio, MINT, EMPTY_BAR);
    frame.render_widget(
        Paragraph::new(Line::from(bar)).style(Style::default().bg(PANEL)),
        Rect {
            width: bar_w as u16,
            ..row2
        },
    );
    frame.render_widget(
        Paragraph::new(pct_text)
            .style(pct_style)
            .alignment(Alignment::Right),
        Rect {
            x: row2.x + (row2.width - pct_w),
            width: pct_w,
            ..row2
        },
    );
}

fn storage_mount_label(fs: &FilesystemMetrics, width: usize) -> String {
    if !fs.is_alias {
        return truncate_to_width(&fs.mount_point, width);
    }
    let suffix = " (alias)";
    let suffix_w = Span::raw(suffix).width();
    if width <= suffix_w {
        return truncate_to_width("(alias)", width);
    }
    let path = truncate_to_width(&fs.mount_point, width.saturating_sub(suffix_w));
    format!("{path}{suffix}")
}

fn render_storage_compact_refs(frame: &mut Frame, area: Rect, filesystems: &[&FilesystemMetrics]) {
    let max_rows = area.height as usize;
    let show_count = max_rows
        .saturating_sub(1)
        .min(filesystems.len())
        .max(1.min(filesystems.len()));
    for (i, fs) in filesystems.iter().take(show_count).enumerate() {
        let row = Rect {
            x: area.x,
            y: area.y + i as u16,
            width: area.width,
            height: 1,
        };
        let pct = fs
            .usage_percent()
            .map(|p| format!("{p:.0}%"))
            .unwrap_or_else(|| "N/A".to_string());
        let text = format!(
            "{} {}",
            storage_mount_label(fs, (area.width / 2) as usize),
            pct
        );
        frame.render_widget(
            Paragraph::new(text).style(Style::default().fg(TEXT).bg(PANEL)),
            row,
        );
    }
    if filesystems.len() > show_count {
        let hidden = filesystems.len() - show_count;
        let row = Rect {
            x: area.x,
            y: area.y + show_count as u16,
            width: area.width,
            height: 1,
        };
        if row.y < area.y + area.height {
            frame.render_widget(
                Paragraph::new(format!("+{hidden} more filesystems"))
                    .style(Style::default().fg(MUTED).bg(PANEL)),
                row,
            );
        }
    }
}

fn render_network_panel(frame: &mut Frame, area: Rect) {
    let inner = render_panel_shell(frame, area, "Network", None);
    if inner.height == 0 || inner.width == 0 {
        return;
    }
    frame.render_widget(
        Paragraph::new("Network metrics unavailable")
            .style(Style::default().fg(MUTED).bg(PANEL))
            .wrap(Wrap { trim: true }),
        inner,
    );
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::default().style(Style::default().bg(PANEL)), area);
    if area.width == 0 || area.height == 0 {
        return;
    }

    let screen_name = app.current_screen.title().to_uppercase();
    let refresh = format!("refresh {}s", app.refresh_interval_secs());

    let left = Line::from(vec![
        Span::raw(" "),
        Span::styled(
            format!(" {} ", screen_name),
            Style::default()
                .fg(BACKGROUND)
                .bg(MINT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(refresh, Style::default().fg(MUTED).bg(PANEL)),
    ]);

    let key_style = Style::default()
        .fg(SKY)
        .bg(PANEL)
        .add_modifier(Modifier::BOLD);
    let label_style = Style::default().fg(MUTED).bg(PANEL);
    let full = Line::from(vec![
        Span::styled("←→", key_style),
        Span::styled(" navigate  ", label_style),
        Span::styled("1-5", key_style),
        Span::styled(" jump  ", label_style),
        Span::styled("?", key_style),
        Span::styled(" help  ", label_style),
        Span::styled("q", key_style),
        Span::styled(" quit ", label_style),
    ]);
    let medium = Line::from(vec![
        Span::styled("←→", key_style),
        Span::styled(" navigate  ", label_style),
        Span::styled("?", key_style),
        Span::styled(" help  ", label_style),
        Span::styled("q", key_style),
        Span::styled(" quit ", label_style),
    ]);
    let short = Line::from(vec![
        Span::styled("?", key_style),
        Span::styled(" help  ", label_style),
        Span::styled("q", key_style),
        Span::styled(" quit ", label_style),
    ]);

    let left_width = left.width() as u16;
    let right = [full, medium, short]
        .into_iter()
        .find(|candidate| left_width + candidate.width() as u16 + 2 <= area.width)
        .unwrap_or_default();
    let right_width = right.width() as u16;

    frame.render_widget(Paragraph::new(left).style(Style::default().bg(PANEL)), area);
    if right_width > 0 {
        frame.render_widget(
            Paragraph::new(right)
                .alignment(Alignment::Right)
                .style(Style::default().bg(PANEL)),
            Rect {
                x: (area.x + area.width).saturating_sub(right_width),
                width: right_width,
                ..area
            },
        );
    }
}

fn render_help_overlay(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let width = area.width.saturating_sub(4).clamp(24, 56).min(area.width);
    let height = area.height.saturating_sub(4).clamp(10, 13).min(area.height);
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    let popup = Rect {
        x,
        y,
        width,
        height,
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(Block::default().style(Style::default().bg(PANEL)), popup);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled("▍ ", Style::default().fg(SKY).add_modifier(Modifier::BOLD)),
            Span::styled(
                "Help",
                Style::default().fg(SKY).add_modifier(Modifier::BOLD),
            ),
        ]))
        .style(Style::default().fg(SKY).bg(TITLE_BAR)),
        Rect { height: 1, ..popup },
    );

    let inner = Rect {
        x: popup.x.saturating_add(2),
        y: popup.y.saturating_add(2),
        width: popup.width.saturating_sub(4),
        height: popup.height.saturating_sub(3),
    };
    let key_style = Style::default().fg(TEXT).add_modifier(Modifier::BOLD);
    let lines = vec![
        Line::from(vec![
            Span::styled("← →", key_style),
            Span::styled("  Navigate screens", Style::default().fg(MUTED)),
        ]),
        Line::from(vec![
            Span::styled("1-5", key_style),
            Span::styled("  Jump to screen", Style::default().fg(MUTED)),
        ]),
        Line::from(vec![
            Span::styled("?", key_style),
            Span::styled("    Toggle help", Style::default().fg(MUTED)),
        ]),
        Line::from(vec![
            Span::styled("q", key_style),
            Span::styled("    Quit", Style::default().fg(MUTED)),
        ]),
        Line::from(vec![
            Span::styled("Esc", key_style),
            Span::styled("  Close help / quit", Style::default().fg(MUTED)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Press ? or Esc to close",
            Style::default().fg(MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines).style(Style::default().bg(PANEL)),
        inner,
    );
}

fn render_placeholder(frame: &mut Frame, area: Rect, title: &str, message: &str) {
    let inner = render_panel_shell(frame, area, title, None);
    frame.render_widget(
        Paragraph::new(message)
            .style(Style::default().fg(MUTED).bg(PANEL))
            .wrap(Wrap { trim: true }),
        inner,
    );
}

fn render_unavailable(frame: &mut Frame, area: Rect, message: &str) {
    frame.render_widget(
        Paragraph::new(message)
            .style(Style::default().fg(MUTED).bg(PANEL))
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn render_memory_screen(frame: &mut Frame, area: Rect, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Min(0)])
        .split(area);
    render_memory_panel(frame, layout[0], app.metrics.memory.as_ref());

    if layout[1].height > 0 {
        let inner = render_panel_shell(frame, layout[1], "Info", None);
        frame.render_widget(
            Paragraph::new("Use the Overview screen for CPU, Storage, and Network summaries.")
                .style(Style::default().fg(MUTED).bg(PANEL)),
            inner,
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StorageTableLayout {
    Full,
    Medium,
    Compact,
}

impl StorageTableLayout {
    fn for_width(width: u16) -> Self {
        if width >= 87 {
            Self::Full
        } else if width >= 70 {
            Self::Medium
        } else {
            Self::Compact
        }
    }
}

fn render_storage_screen(frame: &mut Frame, area: Rect, app: &App) {
    let inner = render_panel_shell(
        frame,
        area,
        "Storage",
        app.metrics.storage.as_ref().map(|s| {
            let n = s.filesystems.len();
            if n == 1 {
                "1 volume".to_string()
            } else {
                format!("{n} volumes")
            }
        }),
    );

    let Some(storage) = app.metrics.storage.as_ref() else {
        render_unavailable(frame, inner, "Storage metrics are not available.");
        return;
    };
    if storage.filesystems.is_empty() {
        render_unavailable(frame, inner, "No local filesystems detected.");
        return;
    }
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let max_rows = inner.height.saturating_sub(1) as usize;
    let needs_more = storage.filesystems.len() > max_rows;
    let (visible_rows, show_footer) = if needs_more && max_rows >= 2 {
        (max_rows - 1, true)
    } else if needs_more {
        (max_rows.max(1), false)
    } else {
        (storage.filesystems.len(), false)
    };
    let visible_rows = visible_rows.min(storage.filesystems.len());

    let footer_height = u16::from(show_footer);
    let table_area = Rect {
        height: inner.height.saturating_sub(footer_height),
        ..inner
    };
    let layout = StorageTableLayout::for_width(inner.width);
    render_storage_table(
        frame,
        table_area,
        &storage.filesystems[..visible_rows],
        layout,
    );

    if show_footer {
        let hidden = storage.filesystems.len() - visible_rows;
        let footer_area = Rect::new(
            inner.x,
            table_area.y.saturating_add(table_area.height),
            inner.width,
            1,
        );
        frame.render_widget(
            Paragraph::new(format!("+{hidden} more filesystems"))
                .style(Style::default().fg(MUTED).bg(PANEL))
                .alignment(Alignment::Right),
            footer_area,
        );
    }
}

fn render_storage_table(
    frame: &mut Frame,
    area: Rect,
    filesystems: &[FilesystemMetrics],
    layout: StorageTableLayout,
) {
    let (widths, header_cells): (Vec<Constraint>, Vec<&str>) = match layout {
        StorageTableLayout::Full => (
            vec![
                Constraint::Min(8),
                Constraint::Min(12),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(21),
            ],
            vec![
                "Device",
                "Mount",
                "Filesystem",
                "Total",
                "Used",
                "Available",
                "Usage",
            ],
        ),
        StorageTableLayout::Medium => (
            vec![
                Constraint::Min(12),
                Constraint::Min(14),
                Constraint::Length(7),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(8),
            ],
            vec![
                "Device",
                "Mount",
                "FS",
                "Total",
                "Used",
                "Available",
                "Usage",
            ],
        ),
        StorageTableLayout::Compact => (
            vec![
                Constraint::Min(16),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(8),
            ],
            vec!["Mount", "Total", "Used", "Available", "Usage"],
        ),
    };

    let header =
        Row::new(header_cells).style(Style::default().fg(MUTED).add_modifier(Modifier::BOLD));
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(widths.clone())
        .spacing(1)
        .split(area);
    let mount_column = match layout {
        StorageTableLayout::Full | StorageTableLayout::Medium => 1,
        StorageTableLayout::Compact => 0,
    };
    let mount_width = usize::from(columns[mount_column].width);
    let rows = filesystems
        .iter()
        .map(|filesystem| storage_row(filesystem, layout, mount_width));
    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .style(Style::default().fg(TEXT).bg(PANEL));

    frame.render_widget(table, area);
}

fn storage_row(
    filesystem: &FilesystemMetrics,
    layout: StorageTableLayout,
    mount_width: usize,
) -> Row<'static> {
    let device = Cell::from(
        filesystem
            .device
            .clone()
            .unwrap_or_else(|| "N/A".to_string()),
    )
    .style(Style::default().fg(MUTED));

    let mount = storage_mount_cell(filesystem, mount_width);

    let file_system = Cell::from(
        filesystem
            .file_system
            .clone()
            .unwrap_or_else(|| "N/A".to_string()),
    )
    .style(Style::default().fg(MUTED));

    let total = storage_numeric_cell(storage_capacity_text(
        filesystem.total_bytes,
        filesystem.total_bytes,
    ));
    let used = storage_numeric_cell(storage_capacity_text(
        filesystem.used_bytes,
        filesystem.total_bytes,
    ));
    let available = storage_numeric_cell(storage_capacity_text(
        filesystem.available_bytes,
        filesystem.total_bytes,
    ));

    match layout {
        StorageTableLayout::Full => Row::new([
            device,
            mount,
            file_system,
            total,
            used,
            available,
            Cell::from(storage_usage_line(
                filesystem.usage_percent(),
                Some(5),
                true,
            )),
        ]),
        StorageTableLayout::Medium => Row::new([
            device,
            mount,
            file_system,
            total,
            used,
            available,
            Cell::from(storage_usage_line(filesystem.usage_percent(), None, false)),
        ]),
        StorageTableLayout::Compact => Row::new([
            mount,
            total,
            used,
            available,
            Cell::from(storage_usage_line(filesystem.usage_percent(), None, false)),
        ]),
    }
}

const ALIAS_SUFFIX: &str = " (alias)";

fn storage_mount_cell(filesystem: &FilesystemMetrics, width: usize) -> Cell<'static> {
    let path_style = Style::default().fg(TEXT);
    let alias_style = Style::default().fg(MUTED);
    if !filesystem.is_alias {
        return Cell::from(Line::from(Span::styled(
            filesystem.mount_point.clone(),
            path_style,
        )));
    }

    let suffix_width = Span::raw(ALIAS_SUFFIX).width();
    if width <= suffix_width {
        return Cell::from(Line::from(Span::styled(
            ALIAS_SUFFIX.trim_start().to_string(),
            alias_style,
        )));
    }

    let path_budget = width - suffix_width;
    let path = truncate_to_width(&filesystem.mount_point, path_budget);
    Cell::from(Line::from(vec![
        Span::styled(path, path_style),
        Span::styled(ALIAS_SUFFIX, alias_style),
    ]))
}

fn truncate_to_width(text: &str, max_width: usize) -> String {
    if Span::raw(text).width() <= max_width {
        return text.to_string();
    }
    if max_width == 0 {
        return String::new();
    }
    if max_width == 1 {
        return "…".to_string();
    }

    let mut result = String::new();
    let mut width = 0;
    for character in text.chars() {
        let character_width = Span::raw(character.to_string()).width();
        if width + character_width + 1 > max_width {
            break;
        }
        result.push(character);
        width += character_width;
    }
    result.push('…');
    result
}

fn storage_capacity_text(bytes: u64, total_bytes: u64) -> String {
    if total_bytes == 0 {
        "N/A".to_string()
    } else {
        format_bytes(bytes)
    }
}

fn storage_numeric_cell(text: String) -> Cell<'static> {
    Cell::from(Line::from(text).right_aligned()).style(Style::default().fg(TEXT))
}

fn storage_usage_line(
    percent: Option<f32>,
    bar_width: Option<usize>,
    show_status_label: bool,
) -> Line<'static> {
    let Some(percent) = percent else {
        return Line::from(Span::styled("N/A", Style::default().fg(MUTED)));
    };

    let status = HealthStatus::from_percent(percent);
    let color = status_color(status);
    let mut spans = Vec::new();

    if let Some(width) = bar_width {
        let clamped = percent.clamp(0.0, 100.0);
        let filled = ((clamped / 100.0) * width as f32).round() as usize;
        let filled = filled.min(width);
        spans.push(Span::styled("█".repeat(filled), Style::default().fg(color)));
        spans.push(Span::styled(
            "░".repeat(width - filled),
            Style::default().fg(EMPTY_BAR),
        ));
        spans.push(Span::raw(" "));
    }

    let label = if show_status_label {
        format!("{} {} {:.0}%", status.symbol(), status.label(), percent)
    } else {
        format!("{} {:.0}%", status.symbol(), percent)
    };
    spans.push(Span::styled(
        label,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    ));

    Line::from(spans)
}

fn inset_horizontal(area: Rect, margin: u16) -> Rect {
    if area.width <= margin * 2 {
        return area;
    }
    Rect {
        x: area.x + margin,
        y: area.y,
        width: area.width - margin * 2,
        height: area.height,
    }
}

fn status_color(status: HealthStatus) -> Color {
    match status {
        HealthStatus::Normal => MINT,
        HealthStatus::Attention => AMBER,
        HealthStatus::Critical => CORAL,
    }
}

fn status_rank(status: HealthStatus) -> u8 {
    match status {
        HealthStatus::Normal => 0,
        HealthStatus::Attention => 1,
        HealthStatus::Critical => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::{CpuCoreMetrics, CpuMetrics, MetricsSnapshot};
    use crate::storage::{FilesystemId, MountObservation};
    use ratatui::{Terminal, backend::TestBackend};

    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;

    fn filesystem(
        device: Option<&str>,
        mount_point: &str,
        file_system: Option<&str>,
        used_bytes: u64,
        total_bytes: u64,
    ) -> FilesystemMetrics {
        FilesystemMetrics {
            device: device.map(ToOwned::to_owned),
            mount_point: mount_point.to_string(),
            file_system: file_system.map(ToOwned::to_owned),
            total_bytes,
            used_bytes,
            available_bytes: total_bytes.saturating_sub(used_bytes),
            is_removable: false,
            is_alias: false,
        }
    }

    fn sample_storage() -> StorageMetrics {
        StorageMetrics {
            filesystems: vec![
                filesystem(
                    Some("/dev/nvme0n1p3"),
                    "/",
                    Some("btrfs"),
                    250 * GIB,
                    500 * GIB,
                ),
                filesystem(
                    Some("/dev/nvme0n1p4"),
                    "/home",
                    Some("ext4"),
                    780 * GIB,
                    1000 * GIB,
                ),
                filesystem(
                    Some("/dev/nvme0n1p2"),
                    "/boot",
                    Some("ext4"),
                    512 * MIB,
                    1024 * MIB,
                ),
                filesystem(
                    Some("/dev/sdb1"),
                    "/mnt/backup",
                    Some("xfs"),
                    190 * GIB,
                    200 * GIB,
                ),
            ],
        }
    }

    fn sample_app() -> App {
        App::with_metrics(MetricsSnapshot {
            cpu: Some(CpuMetrics {
                overall_usage: Some(92.0),
                cores: vec![CpuCoreMetrics {
                    name: "cpu0".to_string(),
                    usage: Some(80.0),
                }],
                brand: Some("Test CPU".to_string()),
                frequency_mhz: Some(2400),
            }),
            memory: Some(MemoryMetrics {
                total_ram: 8 * GIB,
                used_ram: 7 * GIB,
                available_ram: GIB,
                total_swap: 0,
                used_swap: 0,
                free_swap: 0,
            }),
            storage: Some(sample_storage()),
        })
    }

    fn app_on(screen: Screen, storage: Option<StorageMetrics>) -> App {
        let mut app = sample_app();
        app.current_screen = screen;
        app.metrics.storage = storage;
        app
    }

    fn rendered_text(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height))
            .expect("test terminal should initialize");
        terminal
            .draw(|frame| render(frame, app))
            .expect("render should succeed");
        let buffer = terminal.backend().buffer();
        (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn overview_renders_cpu_memory_and_storage_metrics() {
        let app = sample_app();
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("CPU"));
        assert!(text.contains("92%"));
        assert!(text.contains("Critical"));
        assert!(text.contains("Test CPU"));
        assert!(text.contains("2.40 GHz"));
        assert!(text.contains("cpu0"));
        assert!(text.contains("Memory"));
        assert!(text.contains("RAM"));
        assert!(text.contains("88%"));
        assert!(text.contains("Swap is not configured."));
        assert!(text.contains("Storage"));
        assert!(text.contains("/boot"));
        assert!(text.contains("250.0 GiB"));
        assert!(text.contains("500.0 GiB"));
        assert!(text.contains("/home"));
    }

    #[test]
    fn header_status_includes_storage_health() {
        let mut app = sample_app();
        app.metrics.cpu = Some(CpuMetrics {
            overall_usage: Some(10.0),
            cores: Vec::new(),
            brand: None,
            frequency_mhz: None,
        });
        app.metrics.memory = Some(MemoryMetrics {
            total_ram: 100,
            used_ram: 10,
            available_ram: 90,
            total_swap: 0,
            used_swap: 0,
            free_swap: 0,
        });
        app.metrics.storage = Some(StorageMetrics {
            filesystems: vec![filesystem(
                Some("/dev/sdb1"),
                "/data",
                Some("ext4"),
                80,
                100,
            )],
        });
        let attention = rendered_text(&app, 120, 32);
        assert!(attention.contains("▲ Attention: Storage 80%"));

        app.metrics.storage = Some(StorageMetrics {
            filesystems: vec![filesystem(
                Some("/dev/sdb1"),
                "/data",
                Some("ext4"),
                95,
                100,
            )],
        });
        let critical = rendered_text(&app, 120, 32);
        assert!(critical.contains("✖ Critical: Storage 95%"));
    }

    #[test]
    fn overview_storage_summary_omits_duplicate_mount_points() {
        let storage = StorageMetrics::from_mounts([
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 500 * GIB,
                available_bytes: 250 * GIB,
                filesystem_id: Some(FilesystemId::Device(38)),
                is_removable: false,
            },
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/home".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 500 * GIB,
                available_bytes: 250 * GIB,
                filesystem_id: Some(FilesystemId::Device(38)),
                is_removable: false,
            },
            MountObservation {
                device: "/dev/nvme0n1p2".to_string(),
                mount_point: "/boot".to_string(),
                file_system: "ext4".to_string(),
                total_bytes: GIB,
                available_bytes: 700 * MIB,
                filesystem_id: Some(FilesystemId::Device(37)),
                is_removable: false,
            },
        ]);
        let app = app_on(Screen::Overview, Some(storage));
        let text = rendered_text(&app, 120, 32);
        assert!(!text.contains("/home"));
        assert!(text.contains("/boot"));
        assert!(text.contains("50%"));
        assert!(text.contains("32%"));
    }

    #[test]
    fn storage_screen_renders_full_table() {
        let app = app_on(Screen::Storage, Some(sample_storage()));
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("Device"));
        assert!(text.contains("Mount"));
        assert!(text.contains("Filesystem"));
        assert!(text.contains("Total"));
        assert!(text.contains("Used"));
        assert!(text.contains("Available"));
        assert!(text.contains("Usage"));
        assert!(text.contains("/dev/nvme0n1p3"));
        assert!(text.contains("/mnt/backup"));
        assert!(text.contains("btrfs"));
        assert!(text.contains("xfs"));
        assert!(text.contains("500.0 GiB"));
        assert!(text.contains("● Normal 50%"));
        assert!(text.contains("▲ Attention 78%"));
        assert!(text.contains("✖ Critical 95%"));
    }

    #[test]
    fn storage_screen_handles_empty_and_unavailable_storage() {
        let empty = app_on(Screen::Storage, Some(StorageMetrics::default()));
        let text = rendered_text(&empty, 120, 24);
        assert!(text.contains("No local filesystems detected."));
        assert!(!text.contains("0%"));
        let unavailable = app_on(Screen::Storage, None);
        let text = rendered_text(&unavailable, 120, 24);
        assert!(text.contains("Storage metrics are not available."));
        assert!(!text.contains("N/A"));
    }

    #[test]
    fn storage_screen_adapts_to_narrow_terminal() {
        let app = app_on(Screen::Storage, Some(sample_storage()));
        let text = rendered_text(&app, 60, 24);
        assert!(text.contains("Mount"));
        assert!(text.contains("Total"));
        assert!(text.contains("Used"));
        assert!(text.contains("Available"));
        assert!(text.contains("Usage"));
        assert!(!text.contains("Device"));
        assert!(!text.contains("Filesystem"));
        assert!(text.contains("/mnt/backup"));
        assert!(text.contains("50%"));
        assert!(text.contains("95%"));
    }

    #[test]
    fn storage_screen_uses_medium_layout_when_full_columns_do_not_fit() {
        let app = app_on(Screen::Storage, Some(sample_storage()));
        let text = rendered_text(&app, 80, 24);
        assert!(text.contains("Device"));
        assert!(text.contains("FS"));
        assert!(text.contains("Available"));
        assert!(text.contains("Usage"));
        assert!(text.contains("/mnt/backup"));
        assert!(text.contains("95%"));
    }

    #[test]
    fn storage_screen_clips_long_paths_without_breaking_layout() {
        let long_mount = "/very/long/mount/point/that/exceeds/the/available/column/width";
        let long_device = "/dev/mapper/very-long-device-name-that-should-be-clipped";
        let storage = StorageMetrics {
            filesystems: vec![filesystem(
                Some(long_device),
                long_mount,
                Some("ext4"),
                50 * GIB,
                100 * GIB,
            )],
        };
        let app = app_on(Screen::Storage, Some(storage));
        let text = rendered_text(&app, 60, 24);
        assert!(text.contains("Mount"));
        assert!(text.contains("Usage"));
        assert!(text.contains("50%"));
        assert!(!text.contains(long_mount));
    }

    #[test]
    fn storage_screen_reports_hidden_filesystems() {
        let filesystems = (0..30)
            .map(|index| {
                filesystem(
                    Some("/dev/sda1"),
                    &format!("/data/{index}"),
                    Some("ext4"),
                    50 * GIB,
                    100 * GIB,
                )
            })
            .collect();
        let app = app_on(Screen::Storage, Some(StorageMetrics { filesystems }));
        let text = rendered_text(&app, 120, 24);
        assert!(text.contains("more filesystems"));
        let shown = text.matches("/data/").count();
        let expected = format!("+{} more filesystems", 30 - shown);
        assert!(
            text.contains(&expected),
            "expected {expected}, got:\n{text}"
        );
    }

    #[test]
    fn storage_screen_marks_alias_mount_points() {
        let storage = StorageMetrics::from_mounts([
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 500 * GIB,
                available_bytes: 250 * GIB,
                filesystem_id: Some(FilesystemId::Device(38)),
                is_removable: false,
            },
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/home".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 500 * GIB,
                available_bytes: 250 * GIB,
                filesystem_id: Some(FilesystemId::Device(38)),
                is_removable: false,
            },
        ]);
        let app = app_on(Screen::Storage, Some(storage));
        let text = rendered_text(&app, 120, 24);
        assert!(text.contains("/home (alias)"));
    }

    #[test]
    fn storage_screen_keeps_alias_visible_for_long_mount_paths_in_compact_layout() {
        let long_mount = "/very/long/mount/point/that/exceeds/the/available/column/width";
        let mut filesystem = filesystem(
            Some("/dev/sdb1"),
            long_mount,
            Some("ext4"),
            50 * GIB,
            100 * GIB,
        );
        filesystem.is_alias = true;
        let storage = StorageMetrics {
            filesystems: vec![filesystem],
        };
        let app = app_on(Screen::Storage, Some(storage));
        let text = rendered_text(&app, 60, 24);
        assert!(text.contains("(alias)"));
        assert!(text.contains("/very"));
        assert!(!text.contains(long_mount));
        assert!(text.contains("50%"));
    }

    #[test]
    fn storage_screen_displays_unavailable_values_without_fabricating_zeroes() {
        let storage = StorageMetrics {
            filesystems: vec![filesystem(None, "/mnt/unknown", None, 0, 0)],
        };
        let app = app_on(Screen::Storage, Some(storage));
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("N/A"));
        assert!(text.contains("/mnt/unknown"));
        assert!(!text.contains("0 B"));
        assert!(!text.contains("0%"));
    }

    #[test]
    fn overview_renders_minimum_size_message_below_threshold() {
        let app = sample_app();
        let text = rendered_text(&app, 60, 18);
        assert!(text.contains("Resize terminal"));
        assert!(text.contains("Terminal too small"));
        assert!(text.contains("at least 60 columns and 24 rows"));
    }

    #[test]
    fn overview_renders_stacked_panels_at_minimum_size() {
        let app = sample_app();
        let text = rendered_text(&app, 60, 24);
        assert!(text.contains("CPU"));
        assert!(text.contains("92%"));
        assert!(text.contains("Memory"));
        assert!(text.contains("RAM"));
        assert!(text.contains("88%"));
        assert!(text.contains("Storage"));
        assert!(text.contains("Network"));
        assert!(text.contains("Network metrics unavailable"));
    }

    #[test]
    fn overview_renders_unavailable_state_without_fabricating_values() {
        let mut app = sample_app();
        app.metrics = MetricsSnapshot::default();
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("CPU metrics are not available."));
        assert!(text.contains("Memory metrics are not available."));
        assert!(text.contains("Storage metrics are not available."));
        assert!(!text.contains("0%"));
    }

    #[test]
    fn overview_shows_network_unavailable_without_fake_metrics() {
        let app = sample_app();
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("Network"));
        assert!(text.contains("Network metrics unavailable"));
        assert!(!text.contains("KB/s"));
        assert!(!text.contains("MB/s"));
    }

    #[test]
    fn footer_shows_screen_badge_refresh_and_shortcuts() {
        let app = sample_app();
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("OVERVIEW"));
        assert!(text.contains("refresh 1s"));
        assert!(text.contains("navigate"));
        assert!(text.contains("1-5"));
        assert!(text.contains("jump"));
        assert!(text.contains("help"));
        assert!(text.contains("quit"));
    }

    #[test]
    fn navigation_shows_numbered_tabs() {
        let app = sample_app();
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("1"));
        assert!(text.contains("Overview"));
        assert!(text.contains("2"));
        assert!(text.contains("Processes"));
        assert!(text.contains("3"));
        assert!(text.contains("Memory"));
        assert!(text.contains("4"));
        assert!(text.contains("Storage"));
        assert!(text.contains("5"));
        assert!(text.contains("Network"));
    }

    #[test]
    fn help_overlay_renders_when_enabled() {
        let mut app = sample_app();
        app.show_help = true;
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("Help"));
        assert!(text.contains("Navigate screens"));
        assert!(text.contains("Jump to screen"));
        assert!(text.contains("Toggle help"));
        assert!(text.contains("Close help / quit"));
    }

    #[test]
    fn overview_renders_at_common_terminal_sizes() {
        let app = sample_app();
        for (width, height) in [(120, 32), (100, 30), (80, 24), (60, 24), (60, 18)] {
            let text = rendered_text(&app, width, height);
            if width < 60 || height < 24 {
                assert!(text.contains("Terminal too small"), "{width}x{height}");
            } else {
                assert!(text.contains("CPU"), "{width}x{height}");
                assert!(text.contains("Memory"), "{width}x{height}");
                assert!(text.contains("Storage"), "{width}x{height}");
                assert!(text.contains("Network"), "{width}x{height}");
            }
        }
    }

    #[test]
    fn overview_uses_stacked_layout_on_narrow_terminal() {
        let app = sample_app();
        let text = rendered_text(&app, 80, 24);
        assert!(text.contains("CPU"));
        assert!(text.contains("Memory"));
        assert!(text.contains("Storage"));
        assert!(text.contains("Network"));
        assert!(text.contains("Network metrics unavailable"));
    }

    fn rendered_buffer(app: &App, width: u16, height: u16) -> ratatui::buffer::Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        terminal.draw(|frame| render(frame, app)).expect("draw");
        terminal.backend().buffer().clone()
    }

    fn find_symbol(buffer: &ratatui::buffer::Buffer, symbol: &str) -> (u16, u16) {
        for y in 0..buffer.area.height {
            let mut line = String::new();
            for x in 0..buffer.area.width {
                line.push_str(buffer[(x, y)].symbol());
            }
            if let Some(byte_pos) = line.find(symbol) {
                let x = line[..byte_pos].chars().count() as u16;
                return (x, y);
            }
        }
        panic!("symbol {symbol:?} not found");
    }

    #[test]
    fn official_palette_is_applied_to_panels_tabs_and_footer() {
        let app = sample_app();
        let buffer = rendered_buffer(&app, 120, 32);

        // Active tab: Sky background, Midnight text, bold.
        let (tx, ty) = find_symbol(&buffer, "Overview");
        let cell = &buffer[(tx, ty)];
        assert_eq!(cell.bg, SKY);
        assert_eq!(cell.fg, BACKGROUND);
        assert!(cell.modifier.contains(Modifier::BOLD));

        // Panel title in Sky on Panel background, no borders.
        let (px, py) = find_symbol(&buffer, "▍ Memory");
        assert_eq!(buffer[(px, py)].fg, SKY);
        assert_eq!(buffer[(px, py)].bg, PANEL);
        assert_eq!(buffer[(px + 1, py + 1)].bg, PANEL);
        assert_eq!(buffer[(0, py)].bg, BACKGROUND);

        // Footer badge: Mint background, Midnight text.
        let (bx, by) = find_symbol(&buffer, "OVERVIEW");
        assert_eq!(buffer[(bx, by)].bg, MINT);
        assert_eq!(buffer[(bx, by)].fg, BACKGROUND);
    }

    #[test]
    fn segmented_bars_use_expected_colors() {
        let mut app = sample_app();
        let mut memory = app.metrics.memory.expect("memory present");
        memory.total_swap = 8 * GIB;
        memory.used_swap = GIB;
        memory.free_swap = 7 * GIB;
        app.metrics.memory = Some(memory);

        let buffer = rendered_buffer(&app, 120, 32);

        // Core bars stay Mint even at 80% (Attention), with #263946 track.
        let (cx, cy) = find_symbol(&buffer, "cpu0");
        let row_symbols: Vec<&str> = (cx..buffer.area.width)
            .map(|x| buffer[(x, cy)].symbol())
            .collect();
        let filled_offset = row_symbols
            .iter()
            .position(|s| *s == "▮")
            .expect("filled bar segment") as u16;
        let bar_x = cx + filled_offset;
        assert_eq!(buffer[(bar_x, cy)].fg, MINT);
        let empty_offset = row_symbols
            .iter()
            .position(|s| *s == "▯")
            .expect("empty bar segment") as u16;
        assert_eq!(buffer[(cx + empty_offset, cy)].fg, EMPTY_BAR);

        // RAM bar is Mint; Swap bar is Sky.
        let (ram_x, ram_y) = find_symbol(&buffer, "▍ Memory");
        let ram_bar_row = ram_y + 3; // title + gap + summary line => bar row
        assert_eq!(buffer[(ram_x + 1, ram_bar_row)].fg, MINT);
        assert_eq!(buffer[(ram_x + 1, ram_bar_row)].symbol(), "▮");

        // Locate the Swap summary line ("Swap" label) and check bar below it.
        let (_, swap_title_y) = find_symbol(&buffer, "Swap");
        let swap_bar_y = swap_title_y + 1;
        assert_eq!(buffer[(ram_x + 1, swap_bar_y)].symbol(), "▮");
        assert_eq!(buffer[(ram_x + 1, swap_bar_y)].fg, SKY);
    }

    #[test]
    fn storage_overview_truncates_long_mount_but_keeps_alias() {
        let long_mount = "/mnt/very/long/filesystem/path/that/will/not/fit/in/storage/panel";
        let mut fs = filesystem(Some("/dev/sdb1"), long_mount, Some("ext4"), 50, 100);
        fs.is_alias = false;
        let storage = StorageMetrics {
            filesystems: vec![fs.clone()],
        };
        let app = app_on(Screen::Overview, Some(storage));
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains('…'));
        assert!(!text.contains(long_mount));

        // Direct label helper with alias flag preserves "(alias)" when truncated.
        let mut alias_fs = fs;
        alias_fs.is_alias = true;
        let label = storage_mount_label(&alias_fs, 24);
        assert!(label.ends_with(" (alias)"));
        assert!(label.contains('…'));
    }

    #[test]
    fn overview_storage_preserves_unavailable_volume_and_counts_non_aliases() {
        let mut alias_fs = filesystem(Some("/dev/sda1"), "/alias", Some("ext4"), 50, 100);
        alias_fs.is_alias = true;
        let storage = StorageMetrics {
            filesystems: vec![filesystem(None, "/mnt/missing", None, 0, 0), alias_fs],
        };
        let app = app_on(Screen::Overview, Some(storage));
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("1 volume"));
        assert!(text.contains("/mnt/missing"));
        assert!(text.contains("N/A"));
        assert!(!text.contains("/alias"));
        let lines: Vec<&str> = text.lines().collect();
        let mount_row = lines
            .iter()
            .position(|line| line.contains("/mnt/missing"))
            .expect("mount row present");
        assert!(lines[mount_row].contains("N/A"));
        assert!(!lines[mount_row].contains('%'));
        assert!(lines[mount_row + 1].contains("N/A"));
        assert!(!lines[mount_row + 1].contains('%'));
    }

    #[test]
    fn header_status_uses_cpu_ram_swap_and_ignores_storage_aliases() {
        let mut app = sample_app();
        app.metrics.cpu = Some(CpuMetrics {
            overall_usage: Some(20.0),
            cores: Vec::new(),
            brand: None,
            frequency_mhz: None,
        });
        app.metrics.memory = Some(MemoryMetrics {
            total_ram: 100,
            used_ram: 10,
            available_ram: 90,
            total_swap: 100,
            used_swap: 80,
            free_swap: 20,
        });
        let mut alias_fs = filesystem(Some("/dev/sda1"), "/alias", Some("ext4"), 95, 100);
        alias_fs.is_alias = true;
        app.metrics.storage = Some(StorageMetrics {
            filesystems: vec![
                filesystem(Some("/dev/sda1"), "/", Some("ext4"), 10, 100),
                alias_fs,
            ],
        });
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("▲ Attention: Swap 80%"), "{text}");

        app.metrics.memory.as_mut().expect("memory").used_swap = 95;
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("✖ Critical: Swap 95%"), "{text}");

        app.metrics.memory.as_mut().expect("memory").used_swap = 10;
        let text = rendered_text(&app, 120, 32);
        assert!(text.contains("● System normal"), "{text}");
    }

    #[test]
    fn stacked_overview_separates_panels_and_adapts_core_layout() {
        let mut app = sample_app();
        app.metrics.cpu.as_mut().expect("cpu").cores = (0..8)
            .map(|i| CpuCoreMetrics {
                name: format!("cpu{i}"),
                usage: Some(20.0),
            })
            .collect();

        // At 80x24 and 60x24 all 8 cores remain visible via compact adaptation.
        for (width, height) in [(80, 24), (60, 24)] {
            let text = rendered_text(&app, width, height);
            for i in 0..8 {
                assert!(
                    text.contains(&format!("cpu{i}")),
                    "{width}x{height} missing cpu{i}"
                );
            }
            assert!(text.contains("+3 more filesystems"), "{width}x{height}");
            assert!(text.contains("Network metrics unavailable"));
        }

        // At 120x32 cores are rendered one per line.
        let buffer = rendered_buffer(&app, 120, 32);
        let (first_x, first_y) = find_symbol(&buffer, "cpu0");
        for i in 1..8 {
            let (x, y) = find_symbol(&buffer, &format!("cpu{i}"));
            assert_eq!(x, first_x, "cpu{i} aligned with cpu0");
            assert_eq!(y, first_y + i as u16, "cpu{i} on its own line");
        }
    }

    #[test]
    fn footer_shortcuts_and_badge_follow_selected_screen() {
        let app = sample_app();
        let text_120 = rendered_text(&app, 120, 32);
        assert!(text_120.contains("←→ navigate  1-5 jump  ? help  q quit"));

        let mut storage_app = sample_app();
        storage_app.select_screen(Screen::Storage);
        let text_storage = rendered_text(&storage_app, 120, 32);
        assert!(text_storage.contains("STORAGE"));
        assert!(!text_storage.contains("OVERVIEW   refresh"));
    }

    #[test]
    fn narrow_and_tiny_terminals_render_without_panicking() {
        let app = sample_app();
        for width in [0, 1, 20, 40, 59, 60, 61, 75, 89, 90] {
            for height in [0, 1, 5, 10, 17, 18, 23, 24] {
                let _ = rendered_text(&app, width, height);
            }
        }
        let mut help_app = sample_app();
        help_app.show_help = true;
        for width in [0, 1, 20, 40, 59, 60, 80] {
            for height in [0, 1, 8, 12, 18, 24] {
                let _ = rendered_text(&help_app, width, height);
            }
        }
    }
}
