use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::collector::{StorageCollector, SystemCollector};
use crate::metrics::MetricsSnapshot;
use crate::storage::StorageMetrics;

const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

/// Background worker that periodically collects system metrics.
pub struct MetricsWorker {
    receiver: Receiver<MetricsSnapshot>,
    shutdown: Sender<()>,
    handle: Option<JoinHandle<()>>,
    storage_shutdown: Sender<()>,
}

impl MetricsWorker {
    /// Starts the collector threads.
    pub fn start(mut collector: SystemCollector) -> Result<Self, String> {
        let (sender, receiver) = mpsc::channel();
        let (shutdown, shutdown_receiver) = mpsc::channel();
        let (storage_sender, storage_receiver) = mpsc::channel();
        let (storage_shutdown, storage_shutdown_receiver) = mpsc::channel();

        let handle = thread::Builder::new()
            .name("raiseye-metrics".to_string())
            .spawn(move || {
                let mut latest_storage = None;

                loop {
                    collector.refresh();
                    drain_latest_storage(&storage_receiver, &mut latest_storage);
                    let snapshot = MetricsSnapshot {
                        cpu: collector.cpu_metrics(),
                        memory: collector.memory_metrics(),
                        storage: latest_storage.clone(),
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

        // Keep storage collection off the CPU/memory thread. This thread is
        // intentionally detached: a filesystem query blocked on an
        // unresponsive mount must not delay CPU/memory updates or shutdown.
        let _ = thread::Builder::new()
            .name("raiseye-storage".to_string())
            .spawn(move || {
                let mut collector = StorageCollector::new();
                loop {
                    if storage_sender
                        .send(collector.refresh_and_metrics())
                        .is_err()
                    {
                        break;
                    }

                    match storage_shutdown_receiver.recv_timeout(REFRESH_INTERVAL) {
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {}
                    }
                }
            });

        Ok(Self {
            receiver,
            shutdown,
            handle: Some(handle),
            storage_shutdown,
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

fn drain_latest_storage(
    receiver: &Receiver<Option<StorageMetrics>>,
    latest: &mut Option<StorageMetrics>,
) {
    while let Ok(storage) = receiver.try_recv() {
        *latest = storage;
    }
}

impl Drop for MetricsWorker {
    fn drop(&mut self) {
        let _ = self.shutdown.send(());
        let _ = self.storage_shutdown.send(());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        // The storage thread is deliberately detached so a blocked storage
        // syscall cannot hold up application shutdown.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::FilesystemMetrics;

    fn storage_at(used_bytes: u64) -> StorageMetrics {
        StorageMetrics {
            filesystems: vec![FilesystemMetrics {
                device: Some("/dev/test".to_string()),
                mount_point: "/".to_string(),
                file_system: Some("ext4".to_string()),
                total_bytes: 100,
                used_bytes,
                available_bytes: 100 - used_bytes,
                is_removable: false,
                is_alias: false,
            }],
        }
    }

    #[test]
    fn storage_updates_keep_only_the_latest_snapshot() {
        let (sender, receiver) = mpsc::channel();
        let mut latest = None;

        // An empty channel must not block or clear existing data.
        drain_latest_storage(&receiver, &mut latest);
        assert_eq!(latest, None);

        sender.send(Some(storage_at(25))).expect("send should work");
        sender.send(Some(storage_at(75))).expect("send should work");
        drain_latest_storage(&receiver, &mut latest);
        assert_eq!(latest, Some(storage_at(75)));

        sender.send(None).expect("send should work");
        drain_latest_storage(&receiver, &mut latest);
        assert_eq!(latest, None);
    }
}
