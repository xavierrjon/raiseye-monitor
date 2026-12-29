use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Tabs, Wrap},
};

use crate::app::{App, Screen};
use crate::metrics::{
    CpuMetrics, HealthStatus, MemoryMetrics, format_bytes, format_frequency_mhz, usage_percent,
};

const BACKGROUND: Color = Color::Rgb(16, 24, 32);
const PANEL: Color = Color::Rgb(27, 40, 51);
const BORDER: Color = Color::Rgb(47, 67, 82);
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
        Screen::Storage => render_placeholder(
            frame,
            area,
            "Storage",
            "Storage monitoring will be available here.",
        ),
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
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);
        render_cpu_panel(frame, rows[0], app.metrics.cpu.as_ref());
        render_memory_panel(frame, rows[1], app.metrics.memory.as_ref());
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
    render_storage_placeholder_panel(frame, left_rows[1]);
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

fn render_storage_placeholder_panel(frame: &mut Frame, area: Rect) {
    let block = panel_block("Storage");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new("Storage monitoring is not implemented yet.")
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: true }),
        inner,
    );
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
    use ratatui::{Terminal, backend::TestBackend};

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
        })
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
    fn overview_renders_cpu_and_memory_metrics() {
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
    }

    #[test]
    fn overview_renders_unavailable_state_without_fabricating_values() {
        let mut app = sample_app();
        app.metrics = MetricsSnapshot::default();
        let text = rendered_text(&app, 120, 32);

        assert!(text.contains("CPU metrics are not available."));
        assert!(text.contains("Memory metrics are not available."));
        assert!(!text.contains("0%"));
    }
}
