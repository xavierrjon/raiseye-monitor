use std::time::{Duration, Instant};

use sysinfo::{
    CpuRefreshKind, DiskRefreshKind, Disks, MINIMUM_CPU_UPDATE_INTERVAL, MemoryRefreshKind,
    RefreshKind, System,
};

use crate::metrics::{CpuCoreMetrics, CpuMetrics, MemoryMetrics, clamp_percent};
use crate::storage::{FilesystemId, MountObservation, StorageMetrics, parse_mountinfo_identities};

/// Collects system metrics using `sysinfo`.
///
/// The generic clock parameter allows deterministic tests of the CPU sampling rules
/// without relying on the real system state or wall-clock timing.
pub struct SystemCollector<C = fn() -> Instant> {
    system: System,
    clock: C,
    last_cpu_sample: Option<Instant>,
    cpu_ready: bool,
}

impl SystemCollector<fn() -> Instant> {
    /// Creates a collector using the system clock.
    pub fn new() -> Result<Self, String> {
        Self::with_clock(Instant::now)
    }
}

impl<C: Fn() -> Instant> SystemCollector<C> {
    /// Creates a collector with a custom clock.
    pub fn with_clock(clock: C) -> Result<Self, String> {
        let system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        )
        .map_err(|error| format!("failed to initialize system information: {error}"))?;

        Ok(Self {
            system,
            clock,
            last_cpu_sample: None,
            cpu_ready: false,
        })
    }

    /// Refreshes CPU and memory metrics.
    pub fn refresh(&mut self) {
        self.system
            .refresh_memory_specifics(MemoryRefreshKind::everything());

        let now = (self.clock)();
        let elapsed = self
            .last_cpu_sample
            .map(|last| now.saturating_duration_since(last));

        // CPU usage is derived from the difference between two samples. Ignore refreshes
        // that occur before sysinfo's minimum update interval has elapsed.
        if has_valid_cpu_sample_interval(elapsed.unwrap_or_default()) {
            self.system.refresh_cpu_usage();
            self.cpu_ready = true;
        }

        self.last_cpu_sample = Some(now);
    }

    /// Returns current CPU metrics, if available.
    pub fn cpu_metrics(&self) -> Option<CpuMetrics> {
        let cpus = self.system.cpus();
        if cpus.is_empty() {
            return None;
        }

        let overall_usage = self
            .cpu_ready
            .then(|| clamp_percent(self.system.global_cpu_usage()));

        let cores = cpus
            .iter()
            .map(|cpu| CpuCoreMetrics {
                name: cpu.name().to_string(),
                usage: self.cpu_ready.then(|| clamp_percent(cpu.usage())),
            })
            .collect();

        let brand = cpus
            .iter()
            .map(|cpu| cpu.brand().trim())
            .find(|brand| !brand.is_empty())
            .map(ToOwned::to_owned);

        let frequency_mhz = cpus
            .iter()
            .map(|cpu| cpu.frequency())
            .find(|frequency| *frequency > 0);

        Some(CpuMetrics {
            overall_usage,
            cores,
            brand,
            frequency_mhz,
        })
    }

    /// Returns current memory metrics.
    pub fn memory_metrics(&self) -> Option<MemoryMetrics> {
        if self.system.total_memory() == 0 {
            return None;
        }

        Some(MemoryMetrics {
            total_ram: self.system.total_memory(),
            used_ram: self.system.used_memory(),
            available_ram: self.system.available_memory(),
            total_swap: self.system.total_swap(),
            used_swap: self.system.used_swap(),
            free_swap: self.system.free_swap(),
        })
    }
}

/// Collects storage metrics independently from CPU and memory sampling.
///
/// Keeping storage separate allows a slow or blocked filesystem query to delay
/// only storage updates rather than CPU and memory updates or UI shutdown.
pub struct StorageCollector {
    disks: Option<Disks>,
}

impl StorageCollector {
    pub fn new() -> Self {
        // Storage initialization is optional so failure here never prevents
        // CPU and memory monitoring from running.
        Self {
            disks: Disks::new().ok(),
        }
    }

    /// Refreshes capacity data and returns the current storage snapshot.
    pub fn refresh_and_metrics(&mut self) -> Option<StorageMetrics> {
        if let Some(disks) = self.disks.as_mut() {
            // `sysinfo` caches disk metadata between refreshes and reconciles
            // the mount list; asking only for storage refreshes capacity and
            // usage without collecting per-disk I/O statistics every second.
            disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        }

        self.storage_metrics()
    }

    fn storage_metrics(&self) -> Option<StorageMetrics> {
        let disks = self.disks.as_ref()?;
        // Mountinfo's major:minor pair identifies the mounted filesystem. This
        // is more reliable than `disk.id()` (`st_dev`) for filesystems such as
        // Btrfs, whose subvolumes report different `st_dev` values.
        let mount_identities = read_mountinfo_identities();
        let mounts = disks.iter().map(|disk| {
            let mount_point = disk.mount_point().to_string_lossy().into_owned();
            let filesystem_id = mount_identities
                .get(&mount_point)
                .copied()
                .or_else(|| disk.id().map(FilesystemId::Device));

            MountObservation {
                device: disk.name().to_string_lossy().into_owned(),
                mount_point,
                file_system: disk.file_system().to_string_lossy().into_owned(),
                total_bytes: disk.total_space(),
                available_bytes: disk.available_space(),
                filesystem_id,
                is_removable: disk.is_removable(),
            }
        });

        Some(StorageMetrics::from_mounts(mounts))
    }
}

impl Default for StorageCollector {
    fn default() -> Self {
        Self::new()
    }
}

fn read_mountinfo_identities() -> std::collections::HashMap<String, FilesystemId> {
    match std::fs::read("/proc/self/mountinfo") {
        Ok(content) => parse_mountinfo_identities(&String::from_utf8_lossy(&content)),
        Err(_) => std::collections::HashMap::new(),
    }
}

/// Returns whether a CPU sample interval is long enough to produce a meaningful reading.
pub fn has_valid_cpu_sample_interval(elapsed: Duration) -> bool {
    elapsed >= MINIMUM_CPU_UPDATE_INTERVAL
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cpu_sample_interval_requires_minimum_duration() {
        assert!(!has_valid_cpu_sample_interval(Duration::ZERO));
        assert!(!has_valid_cpu_sample_interval(
            MINIMUM_CPU_UPDATE_INTERVAL - Duration::from_millis(1)
        ));
        assert!(has_valid_cpu_sample_interval(MINIMUM_CPU_UPDATE_INTERVAL));
        assert!(has_valid_cpu_sample_interval(Duration::from_secs(1)));
    }

    #[test]
    fn first_cpu_sample_does_not_report_usage() {
        let now = Cell::new(Instant::now());
        let clock = {
            let now_ref = &now;
            move || now_ref.get()
        };

        let Ok(mut collector) = SystemCollector::with_clock(clock) else {
            return;
        };

        collector.refresh();
        let metrics = collector.cpu_metrics().expect("cpu list should exist");
        assert_eq!(metrics.overall_usage, None);
        assert!(metrics.cores.iter().all(|core| core.usage.is_none()));
    }

    #[test]
    fn second_cpu_sample_reports_usage_after_valid_interval() {
        let now = Cell::new(Instant::now());
        let clock = {
            let now_ref = &now;
            move || now_ref.get()
        };

        let Ok(mut collector) = SystemCollector::with_clock(clock) else {
            return;
        };

        collector.refresh();
        now.set(now.get() + Duration::from_secs(1));
        collector.refresh();

        let metrics = collector.cpu_metrics().expect("cpu list should exist");
        assert!(metrics.overall_usage.is_some());
        assert!(metrics.cores.iter().all(|core| {
            core.usage
                .is_some_and(|usage| (0.0..=100.0).contains(&usage))
        }));
    }
}
