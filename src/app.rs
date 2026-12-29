use crate::collector::SystemCollector;
use crate::metrics::MetricsSnapshot;
use crate::worker::MetricsWorker;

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
}

pub struct App {
    pub running: bool,
    pub current_screen: Screen,
    pub metrics: MetricsSnapshot,
    collector_error: Option<String>,
    worker: Option<MetricsWorker>,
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
            collector_error,
            worker,
        }
    }

    /// Creates an application with a fixed metrics snapshot for UI tests.
    #[cfg(test)]
    pub fn with_metrics(metrics: MetricsSnapshot) -> Self {
        Self {
            running: true,
            current_screen: Screen::Overview,
            metrics,
            collector_error: None,
            worker: None,
        }
    }

    pub fn quit(&mut self) {
        self.running = false;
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

    /// Applies the latest metrics from the collector thread without blocking.
    pub fn poll_metrics(&mut self) {
        if let Some(worker) = &self.worker
            && let Some(snapshot) = worker.try_recv()
        {
            self.metrics = snapshot;
        }
    }

    pub fn collector_error(&self) -> Option<&str> {
        self.collector_error.as_deref()
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
