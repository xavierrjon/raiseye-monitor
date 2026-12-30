use crate::collector::SystemCollector;
use crate::metrics::MetricsSnapshot;
use crate::worker::MetricsWorker;

pub const REFRESH_INTERVAL_SECS: u64 = 1;
const CPU_HISTORY_CAPACITY: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Processes,
    Memory,
    Storage,
    Network,
}

impl Screen {
    pub const ALL: [Screen; 5] = [
        Screen::Overview,
        Screen::Processes,
        Screen::Memory,
        Screen::Storage,
        Screen::Network,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Overview => "Overview",
            Screen::Processes => "Processes",
            Screen::Memory => "Memory",
            Screen::Storage => "Storage",
            Screen::Network => "Network",
        }
    }

    pub fn number(self) -> usize {
        match self {
            Screen::Overview => 1,
            Screen::Processes => 2,
            Screen::Memory => 3,
            Screen::Storage => 4,
            Screen::Network => 5,
        }
    }

    pub fn from_number(number: usize) -> Option<Self> {
        match number {
            1 => Some(Screen::Overview),
            2 => Some(Screen::Processes),
            3 => Some(Screen::Memory),
            4 => Some(Screen::Storage),
            5 => Some(Screen::Network),
            _ => None,
        }
    }
}

pub struct App {
    pub running: bool,
    pub current_screen: Screen,
    pub metrics: MetricsSnapshot,
    pub show_help: bool,
    collector_error: Option<String>,
    worker: Option<MetricsWorker>,
    cpu_history: Vec<u64>,
}

impl App {
    pub fn new() -> Self {
        let (worker, collector_error) = match SystemCollector::new().and_then(MetricsWorker::start)
        {
            Ok(worker) => (Some(worker), None),
            Err(error) => (None, Some(error)),
        };

        Self {
            running: true,
            current_screen: Screen::Overview,
            metrics: MetricsSnapshot::default(),
            show_help: false,
            collector_error,
            worker,
            cpu_history: Vec::new(),
        }
    }

    /// Creates an application with a fixed metrics snapshot for UI tests.
    #[cfg(test)]
    pub fn with_metrics(metrics: MetricsSnapshot) -> Self {
        let mut app = Self {
            running: true,
            current_screen: Screen::Overview,
            metrics,
            show_help: false,
            collector_error: None,
            worker: None,
            cpu_history: Vec::new(),
        };
        app.push_cpu_history_sample();
        app
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn next_screen(&mut self) {
        let current = Screen::ALL
            .iter()
            .position(|screen| *screen == self.current_screen)
            .unwrap_or(0);

        let next = (current + 1) % Screen::ALL.len();
        self.current_screen = Screen::ALL[next];
    }

    pub fn previous_screen(&mut self) {
        let current = Screen::ALL
            .iter()
            .position(|screen| *screen == self.current_screen)
            .unwrap_or(0);

        let previous = if current == 0 {
            Screen::ALL.len() - 1
        } else {
            current - 1
        };

        self.current_screen = Screen::ALL[previous];
    }

    pub fn select_screen(&mut self, screen: Screen) {
        self.current_screen = screen;
    }

    /// Applies the latest metrics from the collector thread without blocking.
    pub fn poll_metrics(&mut self) {
        if let Some(worker) = &self.worker
            && let Some(snapshot) = worker.try_recv()
        {
            self.metrics = snapshot;
            self.push_cpu_history_sample();
        }
    }

    pub fn collector_error(&self) -> Option<&str> {
        self.collector_error.as_deref()
    }

    pub fn refresh_interval_secs(&self) -> u64 {
        REFRESH_INTERVAL_SECS
    }

    pub fn cpu_history(&self) -> &[u64] {
        &self.cpu_history
    }

    fn push_cpu_history_sample(&mut self) {
        let Some(cpu) = self.metrics.cpu.as_ref() else {
            return;
        };
        let Some(usage) = cpu.overall_usage else {
            return;
        };
        let value = usage.clamp(0.0, 100.0).round() as u64;
        self.cpu_history.push(value);
        if self.cpu_history.len() > CPU_HISTORY_CAPACITY {
            let excess = self.cpu_history.len() - CPU_HISTORY_CAPACITY;
            self.cpu_history.drain(0..excess);
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_from_number_maps_tabs() {
        assert_eq!(Screen::from_number(1), Some(Screen::Overview));
        assert_eq!(Screen::from_number(2), Some(Screen::Processes));
        assert_eq!(Screen::from_number(3), Some(Screen::Memory));
        assert_eq!(Screen::from_number(4), Some(Screen::Storage));
        assert_eq!(Screen::from_number(5), Some(Screen::Network));
        assert_eq!(Screen::from_number(0), None);
        assert_eq!(Screen::from_number(6), None);
    }

    #[test]
    fn select_screen_changes_current_screen() {
        let mut app = App::with_metrics(MetricsSnapshot::default());
        assert_eq!(app.current_screen, Screen::Overview);
        app.select_screen(Screen::Network);
        assert_eq!(app.current_screen, Screen::Network);
        app.select_screen(Screen::Storage);
        assert_eq!(app.current_screen, Screen::Storage);
    }

    #[test]
    fn toggle_help_changes_visibility() {
        let mut app = App::with_metrics(MetricsSnapshot::default());
        assert!(!app.show_help);
        app.toggle_help();
        assert!(app.show_help);
        app.toggle_help();
        assert!(!app.show_help);
    }

    #[test]
    fn cpu_history_receives_samples() {
        let app = App::with_metrics(MetricsSnapshot {
            cpu: Some(crate::metrics::CpuMetrics {
                overall_usage: Some(42.0),
                cores: vec![],
                brand: None,
                frequency_mhz: None,
            }),
            memory: None,
            storage: None,
        });
        assert_eq!(app.cpu_history(), &[42]);
    }
}
