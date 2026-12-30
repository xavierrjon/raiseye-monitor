use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table, Tabs, Wrap},
};

use crate::app::{App, Screen};
use crate::metrics::{
    CpuMetrics, HealthStatus, MemoryMetrics, format_bytes, format_frequency_mhz, usage_percent,
};
use crate::storage::{FilesystemMetrics, StorageMetrics};

const BACKGROUND: Color = Color::Rgb(16, 24, 32);
const PANEL: Color = Color::Rgb(27, 40, 51);
const BORDER: Color = Color::Rgb(47, 67, 82);
const GAUGE_TRACK: Color = Color::Rgb(29, 44, 56);
const MINT: Color = Color::Rgb(120, 214, 165);
const SKY: Color = Color::Rgb(121, 189, 232);
const AMBER: Color = Color::Rgb(232, 189, 112);
const CORAL: Color = Color::Rgb(232, 121, 121);
const TEXT: Color = Color::Rgb(230, 238, 243);
const MUTED: Color = Color::Rgb(143, 163, 176);

const MIN_WIDTH: u16 = 60;
const MIN_CONTENT_HEIGHT: u16 = 16;
const MIN_TERMINAL_HEIGHT: u16 = MIN_CONTENT_HEIGHT + 8;
const TWO_COLUMN_MIN_WIDTH: u16 = 120;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND)),
        area,
    );

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    render_header(frame, layout[0], app);
    render_navigation(frame, layout[1], app);
    render_content(frame, layout[2], app);
    render_footer(frame, layout[3]);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let status = header_status(app);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "<◉> raiseye",
            Style::default().fg(MINT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("   "),
        Span::styled("SYSTEM MONITOR", Style::default().fg(MUTED)),
        Span::raw("   "),
        status,
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(BORDER)),
    );

    frame.render_widget(header, area);
}

fn header_status(app: &App) -> Span<'static> {
    if let Some(error) = app.collector_error() {
        return Span::styled(
            format!("✖ Metrics unavailable: {error}"),
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        );
    }

    let storage_usage = app.metrics.storage.as_ref().and_then(|storage| {
        storage
            .filesystems
            .iter()
            .filter(|filesystem| !filesystem.is_alias)
            .filter_map(FilesystemMetrics::usage_percent)
            .reduce(f32::max)
    });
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

    let mut worst = HealthStatus::Normal;
    let mut label = None;
    for (name, percent) in candidates {
        if let Some(percent) = percent {
            let status = HealthStatus::from_percent(percent);
            if status_rank(status) >= status_rank(worst) {
                worst = status;
                if status != HealthStatus::Normal {
                    label = Some(format!("{name} {}%", percent.round() as u64));
                }
            }
        }
    }

    let text = match (worst, label) {
        (HealthStatus::Normal, _) => "● System normal".to_string(),
        (status, Some(label)) => format!("{} {}: {}", status.symbol(), status.label(), label),
        (status, None) => format!("{} {}", status.symbol(), status.label()),
    };

    Span::styled(
        text,
        Style::default()
            .fg(status_color(worst))
            .add_modifier(Modifier::BOLD),
    )
}

fn render_navigation(frame: &mut Frame, area: Rect, app: &App) {
    let titles = Screen::ALL
        .iter()
        .map(|screen| Line::from(screen.title()))
        .collect::<Vec<_>>();

    let selected = Screen::ALL
        .iter()
        .position(|screen| *screen == app.current_screen)
        .unwrap_or(0);

    let tabs = Tabs::new(titles)
        .select(selected)
        .highlight_style(Style::default().fg(SKY).add_modifier(Modifier::BOLD))
        .style(Style::default().fg(MUTED))
        .divider("  ")
        .padding(" ", " ")
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(BORDER)),
        );

    frame.render_widget(tabs, area);
}

fn render_content(frame: &mut Frame, area: Rect, app: &App) {
    if area.width < MIN_WIDTH || area.height < MIN_CONTENT_HEIGHT {
        let message = format!(
            "Terminal too small ({}x{}).
Raiseye needs at least {MIN_WIDTH} columns and {MIN_TERMINAL_HEIGHT} rows.",
            area.width, area.height
        );
        frame.render_widget(
            Paragraph::new(message)
                .style(Style::default().fg(MUTED))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true })
                .block(panel_block("Resize terminal")),
            area,
        );
        return;
    }

    match app.current_screen {
        Screen::Overview => render_overview(frame, area, app),
        Screen::Processes => render_placeholder(
            frame,
            area,
            "Processes",
            "Process monitoring will be available here.",
        ),
        Screen::Memory => render_memory_screen(frame, area, app),
        Screen::Storage => render_storage_screen(frame, area, app),
        Screen::Network => render_placeholder(
            frame,
            area,
            "Network",
            "Network monitoring will be available here.",
        ),
    }
}

fn render_overview(frame: &mut Frame, area: Rect, app: &App) {
    if area.width < TWO_COLUMN_MIN_WIDTH {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(31),
                Constraint::Percentage(38),
                Constraint::Percentage(31),
            ])
            .split(area);
        render_cpu_panel(frame, rows[0], app.metrics.cpu.as_ref());
        render_memory_panel(frame, rows[1], app.metrics.memory.as_ref());
        render_storage_panel(frame, rows[2], app.metrics.storage.as_ref());
        return;
    }

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);

    let left_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(columns[0]);

    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(columns[1]);

    render_cpu_panel(frame, left_rows[0], app.metrics.cpu.as_ref());
    render_storage_panel(frame, left_rows[1], app.metrics.storage.as_ref());
    render_memory_panel(frame, right_rows[0], app.metrics.memory.as_ref());
    render_network_placeholder_panel(frame, right_rows[1]);
}

fn render_cpu_panel(frame: &mut Frame, area: Rect, cpu: Option<&CpuMetrics>) {
    let block = panel_block("CPU");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(cpu) = cpu else {
        render_unavailable(frame, inner, "CPU metrics are not available.");
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);

    let (usage_text, status_text, status_style, gauge_ratio) = match cpu.overall_usage {
        Some(usage) => {
            let status = HealthStatus::from_percent(usage);
            (
                format!("{:.0}%", usage),
                format!("{} {}", status.symbol(), status.label()),
                Style::default()
                    .fg(status_color(status))
                    .add_modifier(Modifier::BOLD),
                f64::from(usage.clamp(0.0, 100.0)) / 100.0,
            )
        }
        None => (
            "Collecting...".to_string(),
            "● Waiting for CPU sample".to_string(),
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
            0.0,
        ),
    };

    let top = Paragraph::new(Line::from(vec![
        Span::styled(
            usage_text,
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(status_text, status_style),
    ]));
    frame.render_widget(top, chunks[0]);

    let mut details = Vec::new();
    if let Some(brand) = &cpu.brand {
        details.push(Span::styled(brand.clone(), Style::default().fg(MUTED)));
    }
    if let Some(freq) = cpu.frequency_mhz {
        if !details.is_empty() {
            details.push(Span::raw("  "));
        }
        details.push(Span::styled(
            format_frequency_mhz(freq),
            Style::default().fg(MUTED),
        ));
    }
    if details.is_empty() {
        details.push(Span::styled(
            "CPU information unavailable",
            Style::default().fg(MUTED),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(details)), chunks[1]);

    let overall_gauge = Gauge::default()
        .gauge_style(Style::default().fg(SKY).bg(Color::Rgb(29, 44, 56)))
        .ratio(gauge_ratio)
        .label("Overall usage");
    frame.render_widget(overall_gauge, chunks[2]);

    render_cpu_cores(frame, chunks[3], cpu);
}

fn render_cpu_cores(frame: &mut Frame, area: Rect, cpu: &CpuMetrics) {
    if area.height == 0 {
        return;
    }

    if cpu.cores.is_empty() {
        render_unavailable(frame, area, "No CPU cores reported.");
        return;
    }

    let max_rows = area.height as usize;
    let has_more = cpu.cores.len() > max_rows && max_rows >= 2;
    let show_count = cpu
        .cores
        .len()
        .min(if has_more { max_rows - 1 } else { max_rows });
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Length(1);
            show_count + usize::from(has_more)
        ])
        .split(area);

    for (index, core) in cpu.cores.iter().take(show_count).enumerate() {
        let row = rows[index];
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(8),
                Constraint::Min(10),
                Constraint::Length(7),
            ])
            .split(row);

        let (ratio, percent_text, color) = match core.usage {
            Some(usage) => {
                let status = HealthStatus::from_percent(usage);
                (
                    f64::from(usage.clamp(0.0, 100.0)) / 100.0,
                    format!("{:>3.0}%", usage),
                    status_color(status),
                )
            }
            None => (0.0, "  --%".to_string(), MUTED),
        };

        frame.render_widget(
            Paragraph::new(core.name.clone()).style(Style::default().fg(MUTED)),
            columns[0],
        );

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(color).bg(Color::Rgb(29, 44, 56)))
            .ratio(ratio)
            .label("");
        frame.render_widget(gauge, columns[1]);

        frame.render_widget(
            Paragraph::new(percent_text)
                .style(Style::default().fg(TEXT))
                .alignment(Alignment::Right),
            columns[2],
        );
    }

    if has_more {
        let hidden = cpu.cores.len() - show_count;
        frame.render_widget(
            Paragraph::new(format!("+{hidden} more cores"))
                .style(Style::default().fg(MUTED))
                .alignment(Alignment::Right),
            rows[show_count],
        );
    }
}

fn render_memory_panel(frame: &mut Frame, area: Rect, memory: Option<&MemoryMetrics>) {
    let block = panel_block("Memory");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(memory) = memory else {
        render_unavailable(frame, inner, "Memory metrics are not available.");
        return;
    };

    if inner.height == 0 {
        return;
    }

    if inner.height < 6 {
        render_memory_compact(frame, inner, memory);
        return;
    }

    let mut constraints = vec![
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ];
    if inner.height >= 7 {
        constraints.push(Constraint::Length(1));
    }
    constraints.extend([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ]);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    let swap_start = chunks.len() - 3;
    let available_label = if inner.width < 50 {
        "Avail"
    } else {
        "Available"
    };

    render_memory_summary(frame, chunks[0], "RAM", memory.used_ram, memory.total_ram);
    render_memory_gauge(frame, chunks[1], memory.used_ram, memory.total_ram, MINT);
    render_memory_details(
        frame,
        chunks[2],
        format!(
            "Used: {} / {}  {}: {}",
            format_bytes(memory.used_ram),
            format_bytes(memory.total_ram),
            available_label,
            format_bytes(memory.available_ram)
        ),
    );

    render_swap_summary(
        frame,
        chunks[swap_start],
        memory.used_swap,
        memory.total_swap,
    );
    render_memory_gauge(
        frame,
        chunks[swap_start + 1],
        memory.used_swap,
        memory.total_swap,
        SKY,
    );
    let swap_detail = if memory.total_swap == 0 {
        "Swap is not configured.".to_string()
    } else {
        format!(
            "Used: {} / {}  Free: {}",
            format_bytes(memory.used_swap),
            format_bytes(memory.total_swap),
            format_bytes(memory.free_swap)
        )
    };
    render_memory_details(frame, chunks[swap_start + 2], swap_detail);
}

fn render_memory_summary(frame: &mut Frame, area: Rect, label: &str, used: u64, total: u64) {
    let (percent_text, status_text, style) = match usage_percent(used, total) {
        Some(percent) => {
            let status = HealthStatus::from_percent(percent);
            (
                format!("{percent:.0}%"),
                format!("{} {}", status.symbol(), status.label()),
                Style::default()
                    .fg(status_color(status))
                    .add_modifier(Modifier::BOLD),
            )
        }
        None => (
            "N/A".to_string(),
            "● No data".to_string(),
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
        ),
    };

    let line = Line::from(vec![
        Span::styled(format!("{label} "), Style::default().fg(MUTED)),
        Span::styled(
            percent_text,
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(status_text, style),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

fn render_swap_summary(frame: &mut Frame, area: Rect, used: u64, total: u64) {
    render_memory_summary(frame, area, "Swap", used, total);
}

fn render_memory_gauge(frame: &mut Frame, area: Rect, used: u64, total: u64, color: Color) {
    let percent = usage_percent(used, total);
    let ratio = percent
        .map(|percent| f64::from(percent) / 100.0)
        .unwrap_or(0.0);
    let label = percent
        .map(|percent| format!("{percent:.0}%"))
        .unwrap_or_else(|| "N/A".to_string());
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color).bg(Color::Rgb(29, 44, 56)))
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, area);
}

fn render_memory_details(frame: &mut Frame, area: Rect, text: String) {
    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn render_memory_compact(frame: &mut Frame, area: Rect, memory: &MemoryMetrics) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Length(1); area.height as usize])
        .split(area);

    render_memory_summary(frame, chunks[0], "RAM", memory.used_ram, memory.total_ram);
    if chunks.len() > 1 {
        render_memory_gauge(frame, chunks[1], memory.used_ram, memory.total_ram, MINT);
    }
    if chunks.len() > 2 {
        render_memory_details(
            frame,
            chunks[2],
            format!(
                "Used: {} / {}  Available: {}",
                format_bytes(memory.used_ram),
                format_bytes(memory.total_ram),
                format_bytes(memory.available_ram)
            ),
        );
    }
    if chunks.len() > 3 {
        let swap_text = if memory.total_swap == 0 {
            "Swap is not configured.".to_string()
        } else {
            let percent = usage_percent(memory.used_swap, memory.total_swap)
                .map(|percent| format!(" ({percent:.0}%)"))
                .unwrap_or_default();
            format!(
                "Swap: {} / {}{percent}",
                format_bytes(memory.used_swap),
                format_bytes(memory.total_swap)
            )
        };
        render_memory_details(frame, chunks[3], swap_text);
    }
    if chunks.len() > 4 {
        render_memory_gauge(frame, chunks[4], memory.used_swap, memory.total_swap, SKY);
    }
}

fn render_memory_screen(frame: &mut Frame, area: Rect, app: &App) {
    // Reuse the overview memory panel in a focused screen.
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Min(0)])
        .split(area);
    render_memory_panel(frame, layout[0], app.metrics.memory.as_ref());

    if layout[1].height > 0 {
        let note = Paragraph::new("CPU details are available on the Overview screen.")
            .style(Style::default().fg(MUTED))
            .block(panel_block("Info"));
        frame.render_widget(note, layout[1]);
    }
}

fn render_storage_panel(frame: &mut Frame, area: Rect, storage: Option<&StorageMetrics>) {
    let block = panel_block("Storage");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(storage) = storage else {
        render_unavailable(frame, inner, "Storage metrics are not available.");
        return;
    };
    if storage.filesystems.is_empty() {
        render_unavailable(frame, inner, "No local filesystems detected.");
        return;
    }

    let filesystems = storage.overview_filesystems();
    if filesystems.is_empty() {
        render_unavailable(frame, inner, "No overview filesystems available.");
        return;
    }
    if inner.height == 0 {
        return;
    }

    let warning = filesystems
        .iter()
        .filter_map(|filesystem| {
            filesystem
                .usage_percent()
                .filter(|percent| *percent >= 75.0)
                .map(|percent| (*filesystem, percent))
        })
        .max_by(|left, right| left.1.total_cmp(&right.1));

    let total_rows = inner.height as usize;
    let show_warning = warning.is_some() && total_rows > filesystems.len();
    let available_rows = total_rows - usize::from(show_warning);
    let mut visible_count = filesystems.len().min(available_rows);
    if filesystems.len() > available_rows && available_rows >= 2 {
        visible_count = available_rows - 1;
    }
    let show_more = filesystems.len() > visible_count && available_rows > visible_count;

    let mut y = inner.y;
    for filesystem in filesystems.iter().take(visible_count) {
        render_storage_summary_row(frame, Rect::new(inner.x, y, inner.width, 1), filesystem);
        y = y.saturating_add(1);
    }

    if show_more {
        let hidden = filesystems.len() - visible_count;
        frame.render_widget(
            Paragraph::new(format!("+{hidden} more filesystems"))
                .style(Style::default().fg(MUTED))
                .alignment(Alignment::Right),
            Rect::new(inner.x, y, inner.width, 1),
        );
        y = y.saturating_add(1);
    }

    if show_warning && let Some((filesystem, percent)) = warning {
        let status = HealthStatus::from_percent(percent);
        let text = format!(
            "{} {} is at {:.0}% ({} remaining).",
            status.symbol(),
            filesystem.mount_point,
            percent,
            format_bytes(filesystem.available_bytes)
        );
        frame.render_widget(
            Paragraph::new(text).style(
                Style::default()
                    .fg(status_color(status))
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, y, inner.width, 1),
        );
    }
}

fn render_storage_summary_row(frame: &mut Frame, area: Rect, filesystem: &FilesystemMetrics) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(6),
            Constraint::Min(8),
            Constraint::Length(34),
        ])
        .spacing(1)
        .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            filesystem.mount_point.clone(),
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ))),
        columns[0],
    );

    let percent = filesystem.usage_percent();
    let (ratio, label, color) = match percent {
        Some(percent) => (
            f64::from(percent.clamp(0.0, 100.0)) / 100.0,
            format!("{percent:.0}%"),
            status_color(HealthStatus::from_percent(percent)),
        ),
        None => (0.0, "N/A".to_string(), MUTED),
    };
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color).bg(GAUGE_TRACK))
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, columns[1]);

    let detail = match percent {
        Some(percent) => {
            let status = HealthStatus::from_percent(percent);
            let usage_text = format!(
                "{}/{}",
                format_bytes(filesystem.used_bytes),
                format_bytes(filesystem.total_bytes)
            );
            Line::from(vec![
                Span::styled(
                    format!("{} {} ", status.symbol(), status.label()),
                    Style::default()
                        .fg(status_color(status))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(usage_text, Style::default().fg(TEXT)),
            ])
        }
        None => Line::from(Span::styled("● N/A", Style::default().fg(MUTED))),
    };
    frame.render_widget(Paragraph::new(detail), columns[2]);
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
        } else if width >= 77 {
            Self::Medium
        } else {
            Self::Compact
        }
    }
}

fn render_storage_screen(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel_block("Storage");
    let inner = block.inner(area);
    frame.render_widget(block, area);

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
                .style(Style::default().fg(MUTED))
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
        .style(Style::default().fg(TEXT));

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
            Style::default().fg(BORDER),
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

fn render_network_placeholder_panel(frame: &mut Frame, area: Rect) {
    let block = panel_block("Network");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new("Network monitoring is not implemented yet.")
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: true }),
        inner,
    );
}

fn render_placeholder(frame: &mut Frame, area: Rect, title: &str, message: &str) {
    let panel = Paragraph::new(message)
        .style(Style::default().fg(TEXT))
        .alignment(Alignment::Left)
        .block(panel_block(title));
    frame.render_widget(panel, area);
}

fn render_unavailable(frame: &mut Frame, area: Rect, message: &str) {
    frame.render_widget(
        Paragraph::new(message)
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn panel_block(title: &str) -> Block<'_> {
    Block::default()
        .title(format!(" {title} "))
        .title_style(Style::default().fg(SKY).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER))
        .style(Style::default().bg(PANEL))
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("Q", Style::default().fg(MINT).add_modifier(Modifier::BOLD)),
        Span::styled(" Quit   ", Style::default().fg(MUTED)),
        Span::styled(
            "← →",
            Style::default().fg(MINT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Navigate", Style::default().fg(MUTED)),
    ]))
    .alignment(Alignment::Center);

    frame.render_widget(footer, area);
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
                total_ram: 8 * 1024 * 1024 * 1024,
                used_ram: 7 * 1024 * 1024 * 1024,
                available_ram: 1024 * 1024 * 1024,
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
        assert!(text.contains("✖ Critical"));
        assert!(text.contains("Test CPU"));
        assert!(text.contains("2.40 GHz"));
        assert!(text.contains("cpu0"));
        assert!(text.contains("Memory"));
        assert!(text.contains("RAM"));
        assert!(text.contains("88%"));
        assert!(text.contains("Swap is not configured."));
        assert!(text.contains("Storage"));
        assert!(text.contains("/boot"));
        assert!(text.contains("250.0 GiB/500.0 GiB"));
        assert!(text.contains("▲ /home is at 78% (220.0 GiB remaining)."));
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

        assert!(text.contains("+18 more filesystems"));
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
        assert!(text.contains("RAM 88%"));
        assert!(text.contains("Used: 7.0 GiB / 8.0 GiB  Available: 1.0 GiB"));
        assert!(text.contains("Swap"));
        assert!(text.contains("Swap is not configured."));
        assert!(text.contains("Storage"));
        assert!(text.contains("/boot"));
        assert!(text.contains("250.0 GiB/500.0 GiB"));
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
}
