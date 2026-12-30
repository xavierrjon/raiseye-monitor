# Raiseye

\<p align="center">   \<img src="docs/assets/logo-dark.svg" alt="Raiseye logo" width="220"> \</p>

\<h3 align="center">See your system. Understand everything.\</h3>

\<p align="center">   A modern, lightweight system monitor for your terminal, built with Rust and Ratatui. \</p>

\<p align="center">   \<img src="[https://img.shields.io/badge/language-Rust-orange?style=flat-square&logo=rust](https://img.shields.io/badge/language-Rust-orange?style=flat-square\&logo=rust)" alt="Rust">   \<img src="[https://img.shields.io/badge/interface-TUI-79BDE8?style=flat-square](https://img.shields.io/badge/interface-TUI-79BDE8?style=flat-square)" alt="TUI">   \<img src="[https://img.shields.io/badge/platform-Linux-78D6A5?style=flat-square&logo=linux&logoColor=101820](https://img.shields.io/badge/platform-Linux-78D6A5?style=flat-square\&logo=linux\&logoColor=101820)" alt="Linux">   \<img src="[https://img.shields.io/badge/status-in%20development-E8BD70?style=flat-square](https://img.shields.io/badge/status-in%20development-E8BD70?style=flat-square)" alt="In development"> \</p>

---

## Overview

Raiseye is a terminal-based system monitor designed to make system resource usage easy to understand at a glance.

Built with **Rust** and **Ratatui**, it combines real-time system metrics with a clean, responsive terminal interface.

Monitor your CPU, memory, swap, and storage usage through a unified dashboard, with a focus on clarity, performance, and simplicity.

## Features

- **CPU monitoring** — Overall CPU utilization, per-core usage, processor information, and real-time usage history.
- **Memory monitoring** — RAM usage, available memory, and utilization status.
- **Swap monitoring** — Swap usage, free capacity, and utilization status.
- **Storage monitoring** — Local filesystem capacity, used space, available space, and usage percentages.
- **System health** — A global status indicator that identifies the resource requiring attention.
- **Responsive interface** — Dashboard layouts that adapt to different terminal sizes.
- **Keyboard navigation** — Navigate screens and access help without leaving the keyboard.
- **Lightweight architecture** — Background metric collection keeps the interface responsive.

## Preview

\<p align="center">   \<img src="docs/design/overview.png" alt="Raiseye Overview dashboard" width="100%"> \</p>

\<p align="center">   \<sub>Raiseye Overview — system metrics at a glance.\</sub> \</p>

## Interface

The Overview dashboard organizes system information into four panels:

| Panel   | Information                                                               |
| ------- | ------------------------------------------------------------------------- |
| CPU     | Total utilization, processor details, usage history, and individual cores |
| Memory  | RAM utilization, used memory, and available memory                        |
| Storage | Local filesystems, capacity, usage, and mount points                      |
| Network | Reserved interface for future network monitoring                          |

Dedicated Memory and Storage screens provide additional views of their respective resources.

Processes and Network monitoring are planned for future development.

## System Health

Raiseye evaluates resource utilization and displays a health status to help identify potential resource pressure.

| Status    |   Utilization | Meaning                                   |
| --------- | ------------: | ----------------------------------------- |
| Normal    |     Below 75% | Resource usage is within the normal range |
| Attention |        75–89% | Resource usage is elevated                |
| Critical  | 90% or higher | Resource usage is critically high         |

The global status considers CPU, RAM, Swap, and local Storage usage.

## Installation

### Requirements

- Linux
- Rust toolchain
- Cargo
- A terminal emulator with Unicode support

### Clone the repository

```bash
git clone <repository-url>
cd raiseye
```

### Run in development mode

```bash
cargo run
```

### Build for release

```bash
cargo build --release
```

The optimized executable will be available at:

```bash
target/release/raiseye
```

## Keyboard Shortcuts

| Key       | Action                    |
| --------- | ------------------------- |
| `←` / `→` | Navigate between screens  |
| `1` – `5` | Jump directly to a screen |
| `?`       | Toggle help               |
| `Esc`     | Close help or exit        |
| `q`       | Quit                      |

## Screens

| Screen    | Status    |
| --------- | --------- |
| Overview  | Available |
| Processes | Planned   |
| Memory    | Available |
| Storage   | Available |
| Network   | Planned   |

## Technology Stack

Raiseye uses a small set of Rust libraries to provide a responsive terminal experience.

| Technology                                             | Purpose                                 |
| ------------------------------------------------------ | --------------------------------------- |
| [Rust](https://www.rust-lang.org/)                     | Systems programming language            |
| [Ratatui](https://ratatui.rs/)                         | Terminal user interface                 |
| [Crossterm](https://github.com/crossterm-rs/crossterm) | Terminal input and output               |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo)   | System information and resource metrics |

## Architecture

The application separates system data collection, application state, and interface rendering.

```text
src/
├── main.rs       # Application entry point
├── app.rs        # Application state and navigation
├── collector.rs  # System metrics collection
├── metrics.rs    # Metric data models
├── storage.rs    # Storage domain logic
├── worker.rs     # Background metric collection
├── terminal.rs   # Terminal initialization and restoration
└── ui.rs         # Terminal interface rendering
```

Metric collection runs in background threads, allowing the interface to remain responsive while system information is updated.

## Development

Run the following commands before submitting changes:

```bash
# Check formatting
cargo fmt --all -- --check

# Check compilation
cargo check

# Run tests
cargo test --all

# Run Clippy
cargo clippy --all-targets --all-features -- -D warnings

# Build optimized release
cargo build --release
```

## Project Goals

Raiseye aims to provide:

- A clear and intuitive terminal interface.
- Reliable system metrics.
- Responsive navigation and rendering.
- Efficient background data collection.
- A modular and maintainable Rust codebase.

The project is actively evolving, with additional monitoring capabilities planned.

---

\<p align="center">   \<strong>Raiseye\</strong>   \<br>   \<sub>See your system. Understand everything.\</sub> \</p>
