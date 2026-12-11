# RustNotch

Native dynamic notch for Linux, built with **Rust**, **GTK4**, and **Wayland**.

RustNotch is a lightweight desktop widget designed to simulate a modern dynamic notch experience on Linux desktops while providing useful real-time system information such as CPU and RAM usage.

## Features

- Native **Wayland** integration
- Built with **Rust**
- GTK4 user interface
- Top-centered notch layout
- Expand / collapse animation
- Real-time **CPU monitoring**
- Real-time **RAM monitoring**
- Color-coded resource usage
- Modular code structure for future growth

## Current Status

**Version:** `v0.2.0`

RustNotch is currently in active development.

### Implemented
- Wayland notch window
- CPU usage monitor
- RAM usage monitor
- Expandable detail panel
- GTK4 custom styling

### Planned
- CPU temperature
- Disk usage
- Battery monitoring
- Network monitoring
- Multimedia controls
- Docker/container status
- Notifications
- Themes and customization

## Tech Stack

- **Rust**
- **GTK4**
- **gtk4-layer-shell**
- **sysinfo**

## Project Structure

```text
rustnotch/
├── assets/
│   └── style.css
├── src/
│   ├── services/
│   │   ├── mod.rs
│   │   └── system.rs
│   └── main.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
└── README.md