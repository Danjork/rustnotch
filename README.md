
<p align="center">
  <img src="assets/branding/logo.svg"
       alt="RustNotch Logo"
       width="350">
</p>

<h1 align="center">RustNotch</h1>

<p align="center">
  Native Linux Dynamic Notch
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white">
  <img src="https://img.shields.io/badge/Fedora-294172?style=for-the-badge&logo=fedora&logoColor=white">
  <img src="https://img.shields.io/badge/GTK4-4A86CF?style=for-the-badge">
  <img src="https://img.shields.io/badge/Wayland-FFBC00?style=for-the-badge">
</p>

<p align="center">
  <img src="https://img.shields.io/github/v/release/Danjork/rustnotch">
  <img src="https://img.shields.io/github/stars/Danjork/rustnotch">
  <img src="https://img.shields.io/github/last-commit/Danjork/rustnotch">
</p>

<hr>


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
│   ├── branding/
│   │   └── logo.svg
│   ├── screenshots/
│   │   ├── collapsed.png
│   │   └── expanded.png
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
```

## Installation

### Fedora Linux

Install the required system dependencies:

```bash
sudo dnf install gcc git gtk4-devel gtk4-layer-shell-devel pkgconf-pkg-config
```

With Rust and Cargo installed, clone and run the project:

```bash
git clone https://github.com/Danjork/rustnotch.git
cd rustnotch
cargo run
```

A Wayland compositor supporting Layer Shell is required.

## Tested Environment

- Fedora 45
- KDE Plasma
- Wayland
- Rust 1.100.1
- GTK4 4.24.2

## Screenshots

### Collapsed Mode

<p align="center">
  <img src="assets/screenshots/collapsed.png" alt="RustNotch Collapsed Mode">
</p>

### Expanded Mode

<p align="center">
  <img src="assets/screenshots/expanded.png" alt="RustNotch System Monitor">
</p>

## Roadmap

- [x] Wayland integration
- [x] CPU monitoring
- [x] RAM monitoring
- [x] Dynamic expansion
- [ ] CPU temperature
- [ ] Disk monitoring
- [ ] Battery monitoring
- [ ] Multimedia controls
- [ ] Network monitoring
- [ ] Docker integration
- [ ] Remote server monitoring
- [ ] Notifications
- [ ] Custom themes
- [ ] RPM packaging

## Project Vision

RustNotch aims to become a native Linux desktop hub for developers, system administrators and infrastructure engineers.

## Author

Developed by [Danjork](https://github.com/Danjork).

## License

License pending.