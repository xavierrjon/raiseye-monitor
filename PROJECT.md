# Raiseye

> **See your system. Understand everything.**

A modern, lightweight, and intuitive system monitor for Linux, built with Rust and Ratatui.

<p align="center">
  <strong>Raiseye</strong><br>
  A clearer view of your Linux system.
</p>

---

## 1. About the Project

### 1.1. What is Raiseye?

Raiseye is a system monitoring tool that runs directly in the terminal (TUI — Terminal User Interface). It is designed to provide a clear, organized, and intuitive view of a Linux computer's resources.

The application will allow users to monitor information such as:

- CPU usage.
- RAM and Swap usage.
- Running processes.
- Storage devices and partitions.
- Network activity.
- System uptime.
- General computer information.

Raiseye aims to be a modern alternative to well-known tools such as `htop` and `btop`, combining the amount of information offered by an advanced monitor with an interface that is more organized, readable, and easy to use.

### 1.2. Origin of the Name

The name **Raiseye** was chosen as a tribute to Raissa.

It combines this personal reference with the English word *Eye*, representing observation, tracking, and monitoring.

This combination conveys the project's main purpose: providing a clear view of how the system is running.

**Identity:**

- Name: Raiseye
- Intended pronunciation: Rai-zê.
- Category: Linux System Monitor.
- Slogan: See your system. Understand everything.
- License: MIT.

### 1.3. Motivation

Tools such as `htop` and `btop` are very useful for monitoring Linux systems. However, there is room for an alternative that prioritizes balanced information presentation, visual organization, and ease of navigation.

Raiseye was created with the following goals:

- Make computer resources easier to understand.
- Display important information without visually overwhelming the user.
- Provide a modern terminal experience.
- Maintain low resource usage.
- Enable real-time monitoring.
- Offer a free and open-source tool.
- Support distribution across different Linux distributions.

### 1.4. Project Vision

Build a reliable, efficient, and portable system monitoring tool within the Linux ecosystem that can be used by both beginners and experienced users.

The project should evolve progressively while maintaining an organized architecture, proper documentation, automated tests, and a consistent user experience.

---

# 2. Visual Identity and Branding

## 2.1. Name

**Raiseye**

## 2.2. Slogan

**See your system. Understand everything.**

## 2.3. Brand Personality

The Raiseye identity should communicate:

- Modernity.
- Clarity.
- Reliability.
- Simplicity.
- Precision.
- Technology.

The interface should be neither excessively minimal nor unnecessarily dense with information.

The goal is to strike a balance between organization, information density, and readability.

## 2.4. Logo and Wordmark

Raiseye uses a typographic wordmark built around a stylized eye. The identity does not require a separate pictorial logo or standalone icon.

**Primary wordmark:**

```text
<◉> raiseye
```

- `<` and `>` represent the eyelids.
- `◉` (U+25C9) represents the iris.
- The symbol and brand name stay on one line, separated by exactly one space.
- Use JetBrains Mono Bold where the typeface can be selected.
- If the terminal or font does not support `◉`, use `<o>` as a fallback.

The repository contains the following logo assets under `docs/assets/`:

- `logo.svg` — primary logo asset.
- `logo-dark.svg` — dark-background variation.
- `logo-light.svg` — light-background variation.

The wordmark must remain recognizable without color and work across GitHub, documentation, release pages, and project materials. In the terminal interface, use the text wordmark rather than relying on an external image asset.

## 2.5. Color Palette

The initial visual identity will use a dark palette, with accent colors to make indicators easier to interpret.

| Color | Hex Code | Usage |
|---|---|---|
| Midnight | `#101820` | Main background |
| Mint | `#78D6A5` | Healthy indicators |
| Sky | `#79BDE8` | Information and metrics |
| Amber | `#E8BD70` | Warning indicators |
| Coral | `#E87979` | Critical indicators |

Colors should be used consistently, without relying on color alone to communicate states.

The interface should also provide a suitable alternative for terminals with limited color support.

## 2.6. Visual Direction

- Dark interface by default.
- Elements organized into sections.
- Compact charts.
- Progress indicators.
- Clear visual hierarchy.
- Readable numbers and units.
- Keyboard navigation.
- Good adaptation to different terminal sizes.

---

# 3. Target Audience

Raiseye will be developed for:

- Linux distribution users.
- Developers.
- System administrators.
- Computer science students.
- Linux enthusiasts.
- Users who want to monitor their computer's performance from the terminal.

The application should be simple enough for beginners while still providing relevant information for advanced users.

---

# 4. Objectives

## 4.1. General Objective

Develop a Linux system monitoring TUI using Rust, focusing on performance, clarity, ease of use, and cross-distribution support.

## 4.2. Specific Objectives

1. Monitor CPU usage in real time.
2. Monitor RAM and Swap usage.
3. List and manage processes.
4. Monitor storage devices and partitions.
5. Track network traffic.
6. Display general system information.
7. Create a responsive terminal interface.
8. Implement customizable settings.
9. Develop automated tests.
10. Provide packages for different Linux distributions.
11. Publish releases with ready-to-use binaries.
12. Keep the project open to the community.

---

# 5. Technologies and Tools

## 5.1. Primary Language

**Rust**

Rust was chosen because it offers:

- High performance.
- Memory safety.
- Low resource usage.
- Strong concurrency capabilities.
- A rich library ecosystem.
- Straightforward distribution of native binaries.

## 5.2. Technology Stack

| Technology | Responsibility |
|---|---|
| Rust | Primary programming language |
| Ratatui | TUI interface |
| Crossterm | Terminal input, output, and control |
| sysinfo | System and process information |
| Clap | Command-line interface |
| Serde | Serialization and deserialization |
| TOML | Configuration format |
| anyhow | Application-level error handling |
| thiserror | Typed errors |
| tracing | Instrumentation and logging |
| tracing-subscriber | Logging configuration |
| unicode-width | Unicode character width calculation |
| Cargo | Project and dependency management |

## 5.3. Concurrency and Updates

Tokio will not be used initially.

Periodic data collection will run on a dedicated thread to avoid blocking interface rendering and user input processing.

The default update interval will be one second.

The architecture should allow other concurrency strategies to be introduced in the future if needed.

---

# 6. Platforms and Distribution

## 6.1. Operating Systems

The initial focus will be Linux.

Planned distributions:

- Fedora.
- Ubuntu.
- Debian.
- Arch Linux.
- openSUSE.
- Other compatible distributions.

## 6.2. Architectures

- x86_64.
- ARM64 / AArch64.

## 6.3. Distribution Channels

| Distribution | Package Format or Channel |
|---|---|
| Fedora | RPM / COPR |
| Ubuntu | DEB |
| Debian | DEB |
| Arch Linux | AUR |
| openSUSE | OBS |
| Other distributions | Binaries on GitHub Releases |

Implementation will be gradual.

Fedora will be the first distribution prioritized, followed by Debian/Ubuntu packages and other channels.

## 6.4. Installation Requirements

- Running the application must not require root privileges.
- Avoid unnecessary external dependencies.
- Provide clear installation instructions.
- Allow updates through the available distribution mechanisms.
- Do not make system changes without authorization.

---

# 7. MVP Functional Scope

The MVP will consist of five main screens.

## 7.1. Dashboard / Overview

The home screen will provide an overview of the computer.

### Information

- Computer name.
- Linux distribution.
- System uptime.
- Total CPU usage.
- Per-core CPU usage.
- CPU usage history.
- Used RAM.
- Available RAM.
- Swap usage.
- Used storage.
- Available storage space.
- Download speed.
- Upload speed.
- Overall system status indicator.

### Overall Status Indicators

Raiseye should display a summarized classification:

- Normal.
- Attention.
- Critical.

Indicators will be based on configurable thresholds.

Proposed initial values:

| Status | Threshold |
|---|---|
| Normal | Below 75% |
| Attention | 75% and above |
| Critical | 90% and above |

These thresholds will be used as general visual alerts, not as a diagnosis of system problems.

Calculations must account for the nature of each metric, avoiding, for example, treating reclaimable cache as actual memory pressure.

## 7.2. Processes

A screen dedicated to monitoring running processes.

### Information

- PID.
- Process name.
- User, when available.
- CPU usage.
- Memory usage.

### Features

- List processes.
- Sort by CPU usage.
- Sort by memory usage.
- Search processes.
- Navigate through the list.
- View process details.
- Terminate processes.

### Process Termination

The system must respect user permissions.

Planned signals:

- SIGTERM: request a normal termination.
- SIGKILL: force termination.

SIGKILL must require explicit confirmation.

The system must not claim that a process has been terminated when it does not have sufficient permissions.

## 7.3. Memory

A screen dedicated to memory monitoring.

### Information

- Total RAM.
- Used memory.
- Available memory.
- Cache.
- Shared memory, when available.
- Total Swap.
- Used Swap.
- Usage history.

### Requirements

- Distinguish used memory from available memory.
- Avoid incorrect interpretations of reclaimable cache.
- Display absolute values and percentages.
- Update information periodically.

## 7.4. Storage

A screen dedicated to monitoring storage devices.

### Information

- Device.
- Partition.
- Mount point.
- Filesystem.
- Total capacity.
- Used space.
- Available space.
- Usage percentage.

### Requirements

- Identify available partitions.
- Update information periodically.
- Handle removable devices.
- Handle unavailable mount points.
- Avoid duplicates caused by virtual filesystems.

Filesystems such as `/proc`, `/sys`, and `tmpfs` must not distort the overall storage indicator.

## 7.5. Network

A screen dedicated to monitoring network activity.

### Information

- Network interfaces.
- Interface status.
- Current download speed.
- Current upload speed.
- Total bytes received.
- Total bytes sent.

### Requirements

- Calculate speeds using the differences between received and transmitted byte samples.
- Update speeds periodically.
- Identify unavailable interfaces.
- Handle interfaces appearing or disappearing while the application is running.

---

# 8. Interface and Navigation

## 8.1. Visual Structure

The interface will be organized into four main regions:

### Header

Displays:

- Raiseye branding.
- Computer name.
- General system information.
- Overall status.

### Navigation

Displays the available screens.

### Main Content

The main area responsible for displaying indicators, tables, and charts for the selected screen.

### Footer

Displays the keyboard shortcuts available on the current screen.

## 8.2. Navigation

| Key | Action |
|---|---|
| `1` | Overview |
| `2` | Processes |
| `3` | Memory |
| `4` | Storage |
| `5` | Network |
| `Tab` | Next screen |
| `Shift + Tab` | Previous screen |
| `↑` | Move up |
| `↓` | Move down |
| `/` | Search |
| `Enter` | Confirm |
| `Esc` | Go back or cancel |
| `?` | Help |
| `q` | Quit |

Additional shortcuts may be defined as needed by each screen.

## 8.3. Responsiveness

The interface must adapt its layout to the terminal size.

### Large Terminal

- Full dashboard.
- Multiple indicators displayed simultaneously.
- Charts and tables.
- Detailed information.

### Medium Terminal

- Reorganized layout.
- Fewer simultaneous columns.
- Prioritize important information.

### Small Terminal

- Simplified interface.
- Fewer items displayed simultaneously.
- Clear message requesting a larger terminal when necessary.

## 8.4. Themes

Planned themes:

- Dark: default.
- Light.
- Auto: when the environment's preferences can be identified reliably.

The interface should support terminals with limited color capabilities.

---

# 9. Command-Line Interface (CLI)

The executable will be named `raiseye`.

Initial commands and options:

```bash
raiseye
raiseye --help
raiseye --version
raiseye --interval 2000
raiseye --no-color
raiseye --page processes
```

### Options

| Option | Description |
|---|---|
| `--help` | Display help |
| `--version` | Display version |
| `--interval` | Set the update interval in milliseconds |
| `--no-color` | Disable colors |
| `--page` | Set the initial screen |

The help and version commands must work without initializing the TUI.

---

# 10. Configuration

Settings will be stored using TOML.

Default path:

```text
~/.config/raiseye/config.toml
```

Initial example:

```toml
[general]
refresh_interval_ms = 1000
theme = "dark"
show_colors = true

[dashboard]
show_cpu = true
show_memory = true
show_storage = true
show_network = true

[alerts]
warning_threshold = 75
critical_threshold = 90
```

### Requirements

- Validate configuration values.
- Use default values when necessary.
- Inform the user when configuration values are invalid.
- Avoid unnecessarily terminating the application because of recoverable configuration errors.
- Allow future expansion of available options.

---

# 11. System Architecture

The architecture will be organized into layers to promote separation of concerns and maintainability.

## 11.1. Presentation Layer

Responsible for the interface.

Technologies:

- Ratatui.
- Crossterm.

Responsibilities:

- Rendering.
- Layout.
- Visual components.
- Charts.
- Tables.
- Visual navigation.

## 11.2. Application Layer

Responsible for application behavior.

Responsibilities:

- Global state.
- Navigation.
- Events.
- Data updates.
- Communication between the interface and services.

## 11.3. Domain Layer

Responsible for models and business rules.

Responsibilities:

- Metric models.
- System data.
- Calculations.
- Indicators.
- Status and alert rules.

## 11.4. Infrastructure Layer

Responsible for communicating with the operating system.

Responsibilities:

- CPU collection.
- Memory collection.
- Process collection.
- Storage collection.
- Network collection.
- Integration with Linux APIs and Rust ecosystem libraries.

---

# 12. Initial Data Modeling

Data will be stored in typed structures.

Conceptual example:

```rust
pub struct SystemSnapshot {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub disks: Vec<DiskMetrics>,
    pub network: Vec<NetworkMetrics>,
    pub processes: Vec<ProcessMetrics>,
    pub uptime_seconds: u64,
}

pub struct CpuMetrics {
    pub usage_percent: f32,
    pub cores: Vec<f32>,
}

pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
}
```

Other models:

```rust
pub struct DiskMetrics {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
}

pub struct NetworkMetrics {
    pub interface_name: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub download_bytes_per_second: f64,
    pub upload_bytes_per_second: f64,
}

pub struct ProcessMetrics {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_bytes: u64,
}
```

These models are a conceptual foundation and may evolve during implementation.

Numeric data must remain separate from presentation.

Conversion into readable formats, such as `7.3 GB` and `850 MB`, will be handled by dedicated modules.

CPU usage calculation will depend on consecutive samples.

---

# 13. Directory Structure

Planned project structure:

```text
raiseye/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── CHANGELOG.md
│
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   │
│   ├── app/
│   │   ├── mod.rs
│   │   ├── state.rs
│   │   ├── event.rs
│   │   └── navigation.rs
│   │
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── models.rs
│   │   ├── metrics.rs
│   │   └── health.rs
│   │
│   ├── collectors/
│   │   ├── mod.rs
│   │   ├── cpu.rs
│   │   ├── memory.rs
│   │   ├── processes.rs
│   │   ├── disks.rs
│   │   └── network.rs
│   │
│   ├── services/
│   │   ├── mod.rs
│   │   ├── monitoring.rs
│   │   └── process_manager.rs
│   │
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── layout.rs
│   │   ├── dashboard.rs
│   │   ├── processes.rs
│   │   ├── memory.rs
│   │   ├── storage.rs
│   │   ├── network.rs
│   │   ├── theme.rs
│   │   └── widgets/
│   │
│   ├── config/
│   │   ├── mod.rs
│   │   └── settings.rs
│   │
│   └── utils/
│       ├── mod.rs
│       ├── format.rs
│       └── units.rs
│
├── tests/
│   ├── collectors_test.rs
│   ├── metrics_test.rs
│   └── app_test.rs
│
├── packaging/
│   ├── rpm/
│   │   └── raiseye.spec
│   ├── deb/
│   └── arch/
│
└── docs/
    ├── architecture.md
    ├── requirements.md
    ├── installation.md
    └── development.md
```

The structure should be created incrementally. There is no need to create empty files before a concrete implementation or responsibility exists.

---

# 14. Functional Requirements

| ID | Requirement |
|---|---|
| FR01 | Display general system information |
| FR02 | Monitor CPU usage |
| FR03 | Display per-core CPU usage |
| FR04 | Monitor RAM |
| FR05 | Monitor Swap |
| FR06 | List processes |
| FR07 | Sort processes by CPU usage |
| FR08 | Sort processes by memory usage |
| FR09 | Search processes |
| FR10 | View process details |
| FR11 | Terminate processes while respecting permissions |
| FR12 | Monitor storage |
| FR13 | Monitor network interfaces |
| FR14 | Calculate download and upload speeds |
| FR15 | Update information periodically |
| FR16 | Support keyboard navigation |
| FR17 | Adapt the interface to terminal size |
| FR18 | Support TOML configuration |
| FR19 | Allow theme changes |
| FR20 | Allow colors to be disabled |
| FR21 | Display overall status indicators |
| FR22 | Display help and version information through the CLI |

---

# 15. Non-Functional Requirements

| ID | Requirement |
|---|---|
| NFR01 | The application should use few system resources |
| NFR02 | The default update interval should be one second |
| NFR03 | It should run on Linux x86_64 and ARM64 |
| NFR04 | It should not require root privileges to start |
| NFR05 | It should handle individual collection errors |
| NFR06 | It should support terminal resizing |
| NFR07 | It should have a modular architecture |
| NFR08 | It should include automated tests |
| NFR09 | It should not collect telemetry by default |
| NFR10 | It should include documentation |
| NFR11 | It should support distribution through native packages |
| NFR12 | It should not block rendering during data collection |
| NFR13 | It should not rely exclusively on colors to communicate information |

## 15.1. Initial Performance Targets

These targets should be verified through tests and benchmarks:

- RSS of approximately 50 MB or less during normal use.
- Metrics updated every second.
- Responsive keyboard input.
- No blocking collection operations on the rendering thread.
- No continuous or unjustified memory growth.

---

# 16. Error Handling and Security

Raiseye should continue running whenever an isolated failure does not compromise the entire application.

Examples:

- A network interface disappears.
- A process exits while the process list is being updated.
- A removable device is disconnected.
- A partition becomes unavailable.
- The user does not have permission to inspect a particular process.
- The configuration file is invalid.

### Security

- Do not require administrative privileges for ordinary monitoring.
- Respect operating system permissions.
- Request confirmation before destructive actions.
- Require explicit confirmation for SIGKILL.
- Do not execute arbitrary commands.
- Do not collect or transmit user information.
- Do not implement telemetry by default.

---

# 17. Testing and Quality

Quality will be part of the development process from the beginning.

## 17.1. Unit Tests

Cover:

- CPU calculations.
- Memory calculations.
- Storage calculations.
- Network speed calculations.
- Status indicators.
- Unit formatting.
- Configuration validation.

## 17.2. Integration Tests

Cover:

- Metric collection.
- Snapshot creation.
- Processes disappearing during collection.
- Unavailable network interfaces.
- Removable devices.
- Permission errors.
- Terminal resizing.
- Invalid configuration.

## 17.3. Continuous Integration

GitHub Actions will be used to automate checks.

Basic commands:

```bash
cargo fmt --all -- --check

cargo clippy --all-targets --all-features -- -D warnings

cargo test --all

cargo build --release
```

The following should also be evaluated:

- Dependency checks.
- x86_64 and ARM64 builds.
- Tests across different distributions.
- Release binary generation.

---

# 18. Development Strategy

The project will be developed incrementally, with features separated into stages.

## Sprint 1 — Foundation

**Estimate: 2 to 3 days**

- Create the repository.
- Set up the Rust project.
- Add Ratatui and Crossterm.
- Create the initial structure.
- Implement the terminal lifecycle.
- Create initial navigation.
- Implement safe application shutdown.

**Expected outcome:** the application starts, navigates between screens, and exits correctly.

## Sprint 2 — Collectors

**Estimate: 3 to 4 days**

- Implement CPU collection.
- Implement memory collection.
- Implement Swap collection.
- Implement process collection.
- Implement storage collection.
- Implement network collection.
- Create models and snapshots.

**Expected outcome:** real data is available to the interface.

## Sprint 3 — Dashboard

**Estimate: 3 to 5 days**

- Create the main layout.
- Implement indicators.
- Implement progress bars.
- Create historical charts.
- Implement alert states.
- Adjust responsiveness.

**Expected outcome:** a functional dashboard displaying real information.

## Sprint 4 — Detailed Screens

**Estimate: 4 to 5 days**

- Implement Processes.
- Implement Memory.
- Implement Storage.
- Implement Network.
- Implement search.
- Implement sorting.
- Implement process termination.

**Expected outcome:** the main features are complete.

## Sprint 5 — Settings and Stability

**Estimate: 3 to 4 days**

- Implement TOML configuration.
- Implement themes.
- Implement CLI options.
- Improve error handling.
- Create tests.
- Evaluate performance.
- Fix issues.

**Expected outcome:** a stable and configurable application.

## Sprint 6 — Distribution

**Estimate: 3 to 5 days**

- Create the RPM package.
- Prepare publication on COPR.
- Create release binaries.
- Prepare the DEB package.
- Document installation.
- Test on Fedora.
- Test on Debian/Ubuntu.
- Publish the initial version.

**Expected outcome:** Raiseye is publicly available for installation.

### Total Estimate

Between 18 and 26 days, assuming approximately 2 to 3 hours of development per day.

The estimate may change depending on technical challenges and testing across different distributions.

---

# 19. Git and GitHub Organization

## 19.1. Repository

Name:

```text
raiseye
```

Description:

```text
A modern, intuitive and lightweight terminal-based system monitor for Linux.
```

Topics:

```text
rust
linux
terminal
tui
system-monitor
ratatui
open-source
```

## 19.2. Branches

| Branch | Responsibility |
|---|---|
| main | Stable releases |
| develop | Feature integration |
| feature/* | New features |
| fix/* | Bug fixes |
| docs/* | Documentation |

## 19.3. Commits

The Conventional Commits convention will be used.

Examples:

```text
feat: add CPU collector
feat: implement initial dashboard
fix: correct available memory calculation
test: add tests for network metrics
docs: document Fedora installation
refactor: separate collection logic from the interface
```

Each feature should preferably be developed in its own branch.

Commits should be small and semantically organized.

## 19.4. Versioning

Semantic Versioning will be used:

```text
MAJOR.MINOR.PATCH
```

Example:

```text
1.0.0
1.1.0
1.1.1
```

Stable releases will be published through tags and GitHub Releases.

---

# 20. Features Outside the MVP

The following features are not part of the first release:

- Advanced temperature monitoring.
- GPU monitoring.
- Battery monitoring.
- Persistent metric history.
- Remote monitoring.
- Plugin system.
- Web interface.
- Container monitoring.
- Advanced widget customization.
- External alerts.
- Integration with third-party services.

These features may be evaluated after the MVP has stabilized.

---

# 21. MVP Acceptance Criteria

The first version will be considered ready when:

- [ ] The project has a release build.
- [ ] The application starts without root privileges.
- [ ] The dashboard displays real data.
- [ ] CPU and memory metrics update correctly.
- [ ] Processes can be searched and sorted.
- [ ] Process termination works safely.
- [ ] Storage information is accurate.
- [ ] Network speeds are calculated correctly.
- [ ] Keyboard navigation works.
- [ ] Terminal resizing is handled.
- [ ] Individual collection failures do not terminate the application.
- [ ] Automated tests pass.
- [ ] The RPM package can be installed on Fedora.
- [ ] The application has been tested on Debian/Ubuntu.
- [ ] The README and installation instructions are available.
- [ ] Version 1.0.0 has been published on GitHub Releases.

---

# 22. Project Principles

Raiseye development should follow these principles:

1. **Clarity over complexity:** information must be easy to understand.
2. **Performance:** the tool must not consume resources unnecessarily.
3. **Reliability:** isolated errors must not compromise the entire application.
4. **Security:** process actions must respect permissions and require appropriate confirmation.
5. **Modularity:** each layer must have clearly defined responsibilities.
6. **Open source:** the project must be accessible and collaborative.
7. **Portability:** prioritize compatibility across Linux distributions.
8. **Accessibility:** the interface must be readable and must not rely on color alone.
9. **Privacy:** no telemetry by default.
10. **Gradual evolution:** new features must be added without compromising stability.

---

# 23. Current Project Status

| Item | Status |
|---|---|
| Raiseye name | Defined |
| Slogan | Defined |
| Visual concept | Defined |
| Initial color palette | Defined |
| Rust language | Defined |
| Ratatui framework | Defined |
| MVP scope | Planned |
| Architecture | Planned |
| Initial models | Planned |
| Directory structure | Planned |
| Functional requirements | Documented |
| Non-functional requirements | Documented |
| Roadmap | Defined |
| Name availability | Pending confirmation |
| Wordmark and logo assets | Defined and added to the repository |
| Visual identity documentation | Documented |
| Overview wireframe | Created and added to the repository |
| Local repository structure | Initialized |
| Public repository status | Pending confirmation |
| Rust implementation | Not started |

---

# 24. Immediate Next Steps

1. Confirm the availability of the Raiseye name across package registries, repositories, and trademarks.
2. Review and complete the repository's initial documentation, including the README.
3. Set up and verify the Rust development environment.
4. Initialize the Rust package with Cargo.
5. Add the initial application dependencies, beginning with Ratatui and Crossterm.
6. Implement the terminal lifecycle, application state, and initial screen navigation.
7. Verify formatting, compilation, and the initial test setup.

The implementation should proceed incrementally. Create modules and files when their responsibilities are introduced rather than generating an extensive set of empty files in advance.

---

# 25. Final Remarks

Raiseye aims to be more than a tool for displaying CPU and memory percentages.

The goal is to develop a system monitor that makes technical information more accessible, organized, and understandable without sacrificing performance or reliability.

With Rust, Ratatui, and a modular architecture, the project will have a foundation prepared to evolve and serve users across different Linux distributions.

**Raiseye — See your system. Understand everything.**