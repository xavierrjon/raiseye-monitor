//! Storage domain models, filesystem classification, and mount deduplication.
//!
//! Storage snapshots describe mounted filesystems rather than physical disks:
//! one block device can expose several filesystems, while one filesystem can be
//! mounted at several paths (for example through bind mounts or Btrfs
//! subvolumes).
//!
//! Filtering rules:
//! - Pseudo filesystems (`proc`, `sysfs`, `tmpfs`, `cgroup2`, ...) are excluded.
//! - System runtime mount points (`/proc`, `/sys`, `/dev`, `/run`) are excluded,
//!   except `/run/media`, where removable user storage is commonly mounted.
//! - Network filesystems (`nfs`, `cifs`, `sshfs`, ...) are classified separately
//!   and excluded from local physical storage instead of being reported as local
//!   disks.
//!
//! Duplicate handling:
//! - Mounts are ordered by mount point and share a filesystem identity when the
//!   operating system reports the same device id (`st_dev`). The first mount is
//!   the primary entry; later mounts of the same filesystem are marked as
//!   aliases. Independent filesystems are never merged by device name alone.

use std::collections::{HashMap, HashSet};

use crate::metrics::usage_percent;

/// A mounted filesystem's storage metrics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesystemMetrics {
    /// Device or source reported by the operating system, when available.
    pub device: Option<String>,
    /// Mount point of this filesystem.
    pub mount_point: String,
    /// Filesystem type reported by the operating system, when available.
    pub file_system: Option<String>,
    /// Total capacity in bytes.
    pub total_bytes: u64,
    /// Used space in bytes.
    pub used_bytes: u64,
    /// Space available to unprivileged users in bytes.
    pub available_bytes: u64,
    /// Whether the operating system considers the device removable.
    pub is_removable: bool,
    /// Whether another mount point in the same snapshot refers to the same
    /// underlying filesystem (for example, a bind mount or duplicate mount).
    pub is_alias: bool,
}

impl FilesystemMetrics {
    /// Returns the usage percentage, or `None` when the total capacity is
    /// unavailable (`0`).
    pub fn usage_percent(&self) -> Option<f32> {
        usage_percent(self.used_bytes, self.total_bytes)
    }
}

/// A snapshot of mounted local filesystems.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StorageMetrics {
    pub filesystems: Vec<FilesystemMetrics>,
}

impl StorageMetrics {
    /// Builds a filtered, deterministically ordered storage snapshot.
    pub fn from_mounts(mounts: impl IntoIterator<Item = MountObservation>) -> Self {
        let mut observations = mounts
            .into_iter()
            .filter(|mount| {
                classify_mount(&mount.file_system, &mount.mount_point, &mount.device)
                    == MountClass::Local
            })
            .collect::<Vec<_>>();

        observations.sort_by(|left, right| {
            left.mount_point
                .cmp(&right.mount_point)
                .then_with(|| left.device.cmp(&right.device))
        });

        let mut seen_ids = HashSet::new();
        let filesystems = observations
            .into_iter()
            .map(|mount| {
                let is_alias = mount.filesystem_id.is_some_and(|id| !seen_ids.insert(id));
                let (used_bytes, available_bytes) =
                    compute_space(mount.total_bytes, mount.available_bytes);

                FilesystemMetrics {
                    device: non_empty(mount.device),
                    mount_point: mount.mount_point,
                    file_system: non_empty(mount.file_system),
                    total_bytes: mount.total_bytes,
                    used_bytes,
                    available_bytes,
                    is_removable: mount.is_removable,
                    is_alias,
                }
            })
            .collect();

        Self { filesystems }
    }

    /// Returns the filesystems shown in the Overview summary: `/`, `/home`,
    /// and `/boot` when present and independently mounted.
    #[allow(dead_code)]
    pub fn overview_filesystems(&self) -> Vec<&FilesystemMetrics> {
        const OVERVIEW_MOUNTS: [&str; 3] = ["/", "/home", "/boot"];

        OVERVIEW_MOUNTS
            .iter()
            .filter_map(|mount| {
                self.filesystems
                    .iter()
                    .find(|filesystem| !filesystem.is_alias && filesystem.mount_point == *mount)
            })
            .collect()
    }
}

/// Identity of a mounted filesystem when the operating system exposes one.
///
/// Linux `major:minor` values from `/proc/self/mountinfo` identify the mounted
/// filesystem even when a filesystem such as Btrfs exposes different `st_dev`
/// values for separate subvolumes. A raw device id is used as a fallback when
/// mount information is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FilesystemId {
    MountInfo { major: u32, minor: u32 },
    Device(u64),
}

/// A mount observation produced by the platform collector before filtering
/// and duplicate detection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MountObservation {
    pub device: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub filesystem_id: Option<FilesystemId>,
    pub is_removable: bool,
}

/// Extracts filesystem identities from Linux `/proc/self/mountinfo` content.
///
/// Only the mount point and the `major:minor` device identifier are needed.
/// Malformed lines are ignored so incomplete mount information cannot break
/// storage collection.
pub(crate) fn parse_mountinfo_identities(content: &str) -> HashMap<String, FilesystemId> {
    content
        .lines()
        .filter_map(parse_mountinfo_line)
        .collect::<HashMap<_, _>>()
}

fn parse_mountinfo_line(line: &str) -> Option<(String, FilesystemId)> {
    let mut fields = line.split_whitespace();
    let _mount_id = fields.next()?;
    let _parent_id = fields.next()?;
    let device = fields.next()?;
    let _root = fields.next()?;
    let mount_point = fields.next()?;

    let (major, minor) = device.split_once(':')?;
    let major = major.parse().ok()?;
    let minor = minor.parse().ok()?;

    Some((
        unescape_mountinfo_path(mount_point),
        FilesystemId::MountInfo { major, minor },
    ))
}

fn unescape_mountinfo_path(path: &str) -> String {
    path.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

/// Classification used to decide whether a mount belongs in local storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MountClass {
    Local,
    Network,
    Virtual,
}

const VIRTUAL_FILESYSTEMS: &[&str] = &[
    "rootfs",
    "proc",
    "sysfs",
    "devtmpfs",
    "devpts",
    "tmpfs",
    "ramfs",
    "cgroup",
    "cgroup2",
    "debugfs",
    "tracefs",
    "securityfs",
    "pstore",
    "configfs",
    "efivarfs",
    "bpf",
    "mqueue",
    "hugetlbfs",
    "autofs",
    "fusectl",
    "nsfs",
    "rpc_pipefs",
    "selinuxfs",
    "binfmt_misc",
    "nfsd",
    "overlay",
    "squashfs",
    "iso9660",
    "fuse.gvfsd-fuse",
    "fuse.portal",
    "fuse.lxcfs",
];

const NETWORK_FILESYSTEMS: &[&str] = &[
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "smbfs",
    "sshfs",
    "fuse.sshfs",
    "davfs",
    "davfs2",
    "fuse.davfs",
    "9p",
    "afs",
    "ceph",
    "cephfs",
    "fuse.ceph",
    "glusterfs",
    "fuse.glusterfs",
    "lustre",
    "fuse.rclone",
    "fuse.s3fs",
    "fuse.curlftpfs",
    "gfs2",
    "ocfs2",
];

/// Classifies a mounted filesystem using its type, mount point, and source.
pub(crate) fn classify_mount(file_system: &str, mount_point: &str, device: &str) -> MountClass {
    let file_system = file_system.trim().to_ascii_lowercase();
    let mount_point = normalize_mount_point(mount_point);

    if is_virtual_filesystem(&file_system) || is_virtual_mount_point(mount_point) {
        return MountClass::Virtual;
    }

    if is_network_filesystem(&file_system) || looks_like_network_source(device) {
        return MountClass::Network;
    }

    MountClass::Local
}

fn is_virtual_filesystem(file_system: &str) -> bool {
    VIRTUAL_FILESYSTEMS.contains(&file_system)
}

fn is_network_filesystem(file_system: &str) -> bool {
    NETWORK_FILESYSTEMS.contains(&file_system)
}

fn is_virtual_mount_point(mount_point: &str) -> bool {
    if is_under(mount_point, "/proc")
        || is_under(mount_point, "/sys")
        || is_under(mount_point, "/dev")
    {
        return true;
    }

    // `/run` contains runtime state, but `/run/media` is a standard location
    // used by desktop automounters for removable user storage.
    is_under(mount_point, "/run") && !is_under(mount_point, "/run/media")
}

fn is_under(path: &str, root: &str) -> bool {
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|remainder| remainder.starts_with('/'))
}

fn normalize_mount_point(path: &str) -> &str {
    let trimmed = path.trim().trim_end_matches('/');
    if trimmed.is_empty() { "/" } else { trimmed }
}

fn looks_like_network_source(device: &str) -> bool {
    let device = device.trim();
    device.starts_with("//") || (device.contains(':') && !device.starts_with('/'))
}

fn non_empty(value: String) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Computes used and available space from total and reported available bytes.
///
/// Available space is clamped to total capacity so inconsistent values from the
/// operating system cannot produce negative used space.
pub(crate) fn compute_space(total_bytes: u64, available_bytes: u64) -> (u64, u64) {
    let available_bytes = available_bytes.min(total_bytes);
    let used_bytes = total_bytes - available_bytes;
    (used_bytes, available_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(
        device: &str,
        mount_point: &str,
        file_system: &str,
        total_bytes: u64,
        available_bytes: u64,
        filesystem_id: Option<u64>,
    ) -> MountObservation {
        MountObservation {
            device: device.to_string(),
            mount_point: mount_point.to_string(),
            file_system: file_system.to_string(),
            total_bytes,
            available_bytes,
            filesystem_id: filesystem_id.map(FilesystemId::Device),
            is_removable: false,
        }
    }

    #[test]
    fn virtual_filesystems_are_excluded() {
        for file_system in [
            "proc",
            "sysfs",
            "tmpfs",
            "devtmpfs",
            "cgroup",
            "cgroup2",
            "debugfs",
            "tracefs",
            "securityfs",
            "pstore",
            "configfs",
        ] {
            let mount = observation("none", "/mnt/virtual", file_system, 1024, 512, Some(1));
            assert_eq!(
                classify_mount(file_system, "/mnt/virtual", "none"),
                MountClass::Virtual,
                "{file_system} should be virtual"
            );
            let storage = StorageMetrics::from_mounts([mount]);
            assert!(storage.filesystems.is_empty());
        }
    }

    #[test]
    fn virtual_mount_points_are_excluded_even_with_unknown_types() {
        for mount_point in [
            "/proc",
            "/proc/sys",
            "/sys",
            "/sys/fs/cgroup",
            "/dev",
            "/dev/shm",
            "/run",
            "/run/user/1000",
        ] {
            assert_eq!(
                classify_mount("customfs", mount_point, "/dev/example"),
                MountClass::Virtual,
                "{mount_point} should be virtual"
            );
        }
    }

    #[test]
    fn legitimate_local_filesystems_are_included() {
        for (file_system, mount_point) in [
            ("ext4", "/"),
            ("btrfs", "/home"),
            ("xfs", "/data"),
            ("vfat", "/boot/efi"),
            ("fuseblk", "/mnt/usb"),
            ("ext4", "/run/media/user/USB"),
            ("zfs", "/tank"),
        ] {
            assert_eq!(
                classify_mount(file_system, mount_point, "/dev/sda1"),
                MountClass::Local,
                "{file_system} at {mount_point} should be local"
            );
        }
    }

    #[test]
    fn mount_point_prefix_does_not_match_unrelated_paths() {
        assert_eq!(
            classify_mount("ext4", "/procedures", "/dev/sda1"),
            MountClass::Local
        );
        assert_eq!(
            classify_mount("ext4", "/system-data", "/dev/sda1"),
            MountClass::Local
        );
        assert_eq!(
            classify_mount("ext4", "/runtime", "/dev/sda1"),
            MountClass::Local
        );
    }

    #[test]
    fn network_filesystems_are_not_classified_as_local_storage() {
        for file_system in [
            "nfs",
            "nfs4",
            "cifs",
            "smb3",
            "fuse.sshfs",
            "9p",
            "ceph",
            "fuse.rclone",
        ] {
            assert_eq!(
                classify_mount(file_system, "/mnt/share", "server:/export"),
                MountClass::Network,
                "{file_system} should be network"
            );
        }

        assert_eq!(
            classify_mount("customfs", "/mnt/share", "server:/export"),
            MountClass::Network
        );
        assert_eq!(
            classify_mount("customfs", "/mnt/share", "//server/share"),
            MountClass::Network
        );

        let mount = observation("server:/export", "/mnt/share", "nfs4", 1000, 500, Some(7));
        let storage = StorageMetrics::from_mounts([mount]);
        assert!(storage.filesystems.is_empty());
    }

    #[test]
    fn space_calculation_handles_normal_and_inconsistent_values() {
        assert_eq!(compute_space(100, 25), (75, 25));
        assert_eq!(compute_space(100, 100), (0, 100));
        assert_eq!(compute_space(100, 0), (100, 0));
        assert_eq!(compute_space(100, 150), (0, 100));
        assert_eq!(compute_space(0, 0), (0, 0));
        assert_eq!(compute_space(0, 50), (0, 0));
    }

    #[test]
    fn usage_percent_handles_zero_total_and_inconsistent_used() {
        let storage = StorageMetrics::from_mounts([
            observation("/dev/sda1", "/", "ext4", 0, 0, Some(1)),
            observation("/dev/sda2", "/data", "ext4", 100, 0, Some(2)),
        ]);

        let root = &storage.filesystems[0];
        assert_eq!(root.usage_percent(), None);
        let data = &storage.filesystems[1];
        assert_eq!(data.usage_percent(), Some(100.0));

        let invalid = FilesystemMetrics {
            device: None,
            mount_point: "/invalid".to_string(),
            file_system: None,
            total_bytes: 100,
            used_bytes: 150,
            available_bytes: 0,
            is_removable: false,
            is_alias: false,
        };
        assert_eq!(invalid.usage_percent(), Some(100.0));
    }

    #[test]
    fn duplicate_mounts_share_identity_and_keep_mount_points() {
        let storage = StorageMetrics::from_mounts([
            observation("/dev/nvme0n1p3", "/home", "btrfs", 1000, 400, Some(38)),
            observation("/dev/nvme0n1p3", "/", "btrfs", 1000, 400, Some(38)),
            observation("/dev/nvme0n1p2", "/boot", "ext4", 500, 350, Some(37)),
        ]);

        let mount_points = storage
            .filesystems
            .iter()
            .map(|filesystem| filesystem.mount_point.as_str())
            .collect::<Vec<_>>();
        assert_eq!(mount_points, ["/", "/boot", "/home"]);

        assert!(!storage.filesystems[0].is_alias);
        assert!(!storage.filesystems[1].is_alias);
        assert!(storage.filesystems[2].is_alias);

        let overview_mounts = storage
            .overview_filesystems()
            .iter()
            .map(|filesystem| filesystem.mount_point.as_str())
            .collect::<Vec<_>>();
        assert_eq!(overview_mounts, ["/", "/boot"]);
    }

    #[test]
    fn independent_filesystems_are_not_combined() {
        let storage = StorageMetrics::from_mounts([
            observation("/dev/sda1", "/", "ext4", 1000, 500, Some(1)),
            observation("/dev/sda1", "/home", "ext4", 500, 100, Some(2)),
            observation(
                "/dev/disk/by-uuid/shared",
                "/boot",
                "ext4",
                250,
                200,
                Some(3),
            ),
            observation("none", "/unknown-a", "customfs", 100, 50, None),
            observation("none", "/unknown-b", "customfs", 100, 50, None),
        ]);

        assert!(
            storage
                .filesystems
                .iter()
                .all(|filesystem| !filesystem.is_alias)
        );
        let overview_mounts = storage
            .overview_filesystems()
            .iter()
            .map(|filesystem| filesystem.mount_point.as_str())
            .collect::<Vec<_>>();
        assert_eq!(overview_mounts, ["/", "/home", "/boot"]);
    }

    #[test]
    fn overview_ignores_unrequested_mounts_and_missing_mounts() {
        let storage = StorageMetrics::from_mounts([
            observation("/dev/sda1", "/", "ext4", 1000, 500, Some(1)),
            observation("/dev/sda2", "/var", "ext4", 500, 100, Some(2)),
        ]);

        let overview_mounts = storage
            .overview_filesystems()
            .iter()
            .map(|filesystem| filesystem.mount_point.as_str())
            .collect::<Vec<_>>();
        assert_eq!(overview_mounts, ["/"]);
    }

    #[test]
    fn mountinfo_parser_extracts_shared_filesystem_identities() {
        let content = "\
46 1 0:38 /root / rw,relatime shared:1 - btrfs /dev/nvme0n1p3 rw
63 46 0:38 /home /home rw,relatime shared:163 - btrfs /dev/nvme0n1p3 rw
73 46 259:2 / /boot rw,relatime - ext4 /dev/nvme0n1p2 rw
1 0 8:1 / /mnt/my\\040disk rw - ext4 /dev/sda1 rw
malformed line
";

        let identities = parse_mountinfo_identities(content);
        assert_eq!(
            identities.get("/"),
            Some(&FilesystemId::MountInfo {
                major: 0,
                minor: 38
            })
        );
        assert_eq!(
            identities.get("/home"),
            Some(&FilesystemId::MountInfo {
                major: 0,
                minor: 38
            })
        );
        assert_eq!(
            identities.get("/boot"),
            Some(&FilesystemId::MountInfo {
                major: 259,
                minor: 2
            })
        );
        assert_eq!(
            identities.get("/mnt/my disk"),
            Some(&FilesystemId::MountInfo { major: 8, minor: 1 })
        );
        assert_eq!(identities.len(), 4);
    }

    #[test]
    fn mountinfo_identity_detects_btrfs_subvolume_duplicates() {
        let btrfs = FilesystemId::MountInfo {
            major: 0,
            minor: 38,
        };
        let storage = StorageMetrics::from_mounts([
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 1000,
                available_bytes: 200,
                filesystem_id: Some(btrfs),
                is_removable: false,
            },
            MountObservation {
                device: "/dev/nvme0n1p3".to_string(),
                mount_point: "/home".to_string(),
                file_system: "btrfs".to_string(),
                total_bytes: 1000,
                available_bytes: 200,
                filesystem_id: Some(btrfs),
                is_removable: false,
            },
        ]);

        assert!(!storage.filesystems[0].is_alias);
        assert!(storage.filesystems[1].is_alias);
        assert_eq!(storage.overview_filesystems().len(), 1);
    }

    #[test]
    fn empty_observations_keep_missing_text_fields_unavailable() {
        let storage =
            StorageMetrics::from_mounts([observation("   ", "/data/", "  ", 4096, 1024, Some(10))]);

        assert_eq!(storage.filesystems.len(), 1);
        let filesystem = &storage.filesystems[0];
        assert_eq!(filesystem.device, None);
        assert_eq!(filesystem.file_system, None);
        assert_eq!(filesystem.used_bytes, 3072);
        assert_eq!(filesystem.available_bytes, 1024);
    }
}
