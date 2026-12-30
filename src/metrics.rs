use crate::storage::StorageMetrics;

/// CPU metrics collected from the system.
#[derive(Debug, Clone, PartialEq)]
pub struct CpuMetrics {
    /// Overall CPU usage as a percentage in the range `0.0..=100.0`.
    ///
    /// `None` when a meaningful sample is not available yet.
    pub overall_usage: Option<f32>,
    /// Per-core usage metrics.
    pub cores: Vec<CpuCoreMetrics>,
    /// CPU model/brand name, when available.
    pub brand: Option<String>,
    /// CPU frequency in MHz, when available.
    pub frequency_mhz: Option<u64>,
}

/// Per-core CPU usage metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct CpuCoreMetrics {
    /// Core name as reported by the system (for example, `cpu0`).
    pub name: String,
    /// Core usage as a percentage in the range `0.0..=100.0`.
    ///
    /// `None` when a meaningful sample is not available yet.
    pub usage: Option<f32>,
}

/// Memory and swap metrics collected from the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryMetrics {
    /// Total RAM in bytes.
    pub total_ram: u64,
    /// Used RAM in bytes.
    ///
    /// This should reflect memory that is not available for reuse, not reclaimable cache.
    pub used_ram: u64,
    /// Available RAM in bytes, as reported by the operating system.
    pub available_ram: u64,
    /// Total swap in bytes.
    pub total_swap: u64,
    /// Used swap in bytes.
    pub used_swap: u64,
    /// Free swap in bytes.
    pub free_swap: u64,
}

/// A snapshot of system metrics used by the UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MetricsSnapshot {
    pub cpu: Option<CpuMetrics>,
    pub memory: Option<MemoryMetrics>,
    pub storage: Option<StorageMetrics>,
}

/// Health status derived from a usage percentage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Normal,
    Attention,
    Critical,
}

impl HealthStatus {
    /// Returns the status for a usage percentage.
    ///
    /// Thresholds:
    /// - Normal: below 75%
    /// - Attention: 75% to 89%
    /// - Critical: 90% or higher
    pub fn from_percent(percent: f32) -> Self {
        if percent >= 90.0 {
            Self::Critical
        } else if percent >= 75.0 {
            Self::Attention
        } else {
            Self::Normal
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Attention => "Attention",
            Self::Critical => "Critical",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Normal => "●",
            Self::Attention => "▲",
            Self::Critical => "✖",
        }
    }
}

/// Clamps a percentage to the `0.0..=100.0` range.
///
/// Non-finite values are treated as `0.0`.
pub fn clamp_percent(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    value.clamp(0.0, 100.0)
}

/// Calculates usage percentage from used and total values.
///
/// Returns `None` when `total` is zero.
pub fn usage_percent(used: u64, total: u64) -> Option<f32> {
    if total == 0 {
        return None;
    }

    let percent = (used as f64 / total as f64) * 100.0;
    Some(clamp_percent(percent as f32))
}

/// Formats bytes using binary units (B, KiB, MiB, GiB, TiB, PiB).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    format!("{value:.1} {}", UNITS[unit])
}

/// Formats a frequency in MHz as a human-readable string.
pub fn format_frequency_mhz(mhz: u64) -> String {
    if mhz == 0 {
        return "N/A".to_string();
    }

    if mhz >= 1000 {
        let ghz = mhz as f64 / 1000.0;
        if ghz >= 10.0 {
            format!("{ghz:.1} GHz")
        } else {
            format!("{ghz:.2} GHz")
        }
    } else {
        format!("{mhz} MHz")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_percent_calculates_percentage() {
        let percent = usage_percent(50, 200).expect("percent should exist");
        assert!((percent - 25.0).abs() < 0.01);
    }

    #[test]
    fn usage_percent_returns_none_for_zero_total() {
        assert_eq!(usage_percent(0, 0), None);
        assert_eq!(usage_percent(10, 0), None);
    }

    #[test]
    fn usage_percent_clamps_to_100() {
        let percent = usage_percent(300, 200).expect("percent should exist");
        assert_eq!(percent, 100.0);
    }

    #[test]
    fn clamp_percent_handles_invalid_values() {
        assert_eq!(clamp_percent(f32::NAN), 0.0);
        assert_eq!(clamp_percent(f32::INFINITY), 0.0);
        assert_eq!(clamp_percent(f32::NEG_INFINITY), 0.0);
        assert_eq!(clamp_percent(-5.0), 0.0);
        assert_eq!(clamp_percent(105.0), 100.0);
        assert_eq!(clamp_percent(42.5), 42.5);
    }

    #[test]
    fn health_status_uses_documented_thresholds() {
        assert_eq!(HealthStatus::from_percent(0.0), HealthStatus::Normal);
        assert_eq!(HealthStatus::from_percent(74.9), HealthStatus::Normal);
        assert_eq!(HealthStatus::from_percent(75.0), HealthStatus::Attention);
        assert_eq!(HealthStatus::from_percent(89.9), HealthStatus::Attention);
        assert_eq!(HealthStatus::from_percent(90.0), HealthStatus::Critical);
        assert_eq!(HealthStatus::from_percent(100.0), HealthStatus::Critical);
    }

    #[test]
    fn health_status_has_labels_and_symbols() {
        assert_eq!(HealthStatus::Normal.label(), "Normal");
        assert_eq!(HealthStatus::Normal.symbol(), "●");
        assert_eq!(HealthStatus::Attention.label(), "Attention");
        assert_eq!(HealthStatus::Attention.symbol(), "▲");
        assert_eq!(HealthStatus::Critical.label(), "Critical");
        assert_eq!(HealthStatus::Critical.symbol(), "✖");
    }

    #[test]
    fn format_bytes_uses_binary_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KiB");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MiB");
        assert_eq!(format_bytes(7_735_749_632), "7.2 GiB");
        assert_eq!(format_bytes(16 * 1024 * 1024 * 1024), "16.0 GiB");
        assert_eq!(format_bytes(1024_u64.pow(4)), "1.0 TiB");
        assert_eq!(format_bytes(1024_u64.pow(5)), "1.0 PiB");
        assert_eq!(format_bytes(1), "1 B");
        assert_eq!(format_bytes(512), "512 B");
    }

    #[test]
    fn format_frequency_mhz_formats_values() {
        assert_eq!(format_frequency_mhz(0), "N/A");
        assert_eq!(format_frequency_mhz(800), "800 MHz");
        assert_eq!(format_frequency_mhz(2400), "2.40 GHz");
        assert_eq!(format_frequency_mhz(3600), "3.60 GHz");
    }

    #[test]
    fn memory_usage_percent_uses_used_and_total() {
        let total = 16_u64 * 1024 * 1024 * 1024;
        let used = 8_u64 * 1024 * 1024 * 1024;
        let percent = usage_percent(used, total).expect("percent should exist");
        assert!((percent - 50.0).abs() < 0.01);
    }

    #[test]
    fn swap_usage_percent_handles_zero_total() {
        assert_eq!(usage_percent(0, 0), None);
    }

    #[test]
    fn swap_usage_percent_calculates_percentage() {
        let percent = usage_percent(512, 2048).expect("percent should exist");
        assert!((percent - 25.0).abs() < 0.01);
    }
}
