use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::collector::SystemCollector;
use crate::metrics::MetricsSnapshot;

const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

/// Background worker that periodically collects system metrics.
pub struct MetricsWorker {
    receiver: Receiver<MetricsSnapshot>,
    shutdown: Sender<()>,
    handle: Option<JoinHandle<()>>,
}

impl MetricsWorker {
    /// Starts the collector thread.
    pub fn start(mut collector: SystemCollector) -> Result<Self, String> {
        let (sender, receiver) = mpsc::channel();
        let (shutdown, shutdown_receiver) = mpsc::channel();

        let handle = thread::Builder::new()
            .name("raiseye-metrics".to_string())
            .spawn(move || {
                loop {
                    collector.refresh();
                    let snapshot = MetricsSnapshot {
                        cpu: collector.cpu_metrics(),
                        memory: collector.memory_metrics(),
                    };

                    // Stop if the application has dropped its receiver.
                    if sender.send(snapshot).is_err() {
                        break;
                    }

                    match shutdown_receiver.recv_timeout(REFRESH_INTERVAL) {
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {}
                    }
                }
            })
            .map_err(|error| format!("failed to start metrics collector: {error}"))?;

        Ok(Self {
            receiver,
            shutdown,
            handle: Some(handle),
        })
    }

    /// Returns the latest collected snapshot, if one has arrived.
    pub fn try_recv(&self) -> Option<MetricsSnapshot> {
        let mut latest = None;
        while let Ok(snapshot) = self.receiver.try_recv() {
            latest = Some(snapshot);
        }
        latest
    }
}

impl Drop for MetricsWorker {
    fn drop(&mut self) {
        let _ = self.shutdown.send(());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}
