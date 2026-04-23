# win-settings

A Rust CLI for managing Windows settings from the terminal.

## Features

- **Display** — get/set per-user DPI scaling (100 % – 300 %)
- **Power** — list, get, and switch power plans via `powercfg`
- **Network** — Wi-Fi status, saved profiles, connect/disconnect via `netsh`
- **Interactive mode** — arrow-key menus when run with no arguments

## Requirements

- Windows 10 or later
- Administrator rights are **not** required for display scaling or Wi-Fi operations.  
  Setting a power plan may require elevation depending on group policy.

## Installation

```powershell
cargo build --release
# Add target\release to PATH, or run directly:
.\target\release\win-settings.exe
```

## Usage

### Interactive mode (no arguments)

```
win-settings
```

Arrow keys to navigate, Enter to select, Esc to go back.

### Direct commands

```powershell
# Display scaling
win-settings display scaling get
win-settings display scaling set 150

# Power plans
win-settings power list
win-settings power get
win-settings power set Balanced
win-settings power set 381b4222-f694-41f0-9685-ff5bb260df2e   # by GUID

# Wi-Fi
win-settings network wifi status
win-settings network wifi list
win-settings network wifi connect "MyNetwork"
win-settings network wifi disconnect
```

### Display scaling values

| Percentage | DPI |
|-----------|-----|
| 100 %     | 96  |
| 125 %     | 120 |
| 150 %     | 144 |
| 175 %     | 168 |
| 200 %     | 192 |
| 225 %     | 216 |
| 250 %     | 240 |
| 300 %     | 288 |

> **Note:** A sign-out and sign-in is required for display scaling changes to take effect.

## Project structure

```
src/
├── main.rs          – CLI entry point (clap)
├── interactive.rs   – Arrow-key menus (inquire)
├── registry.rs      – HKCU registry helpers (Windows only)
└── settings/
    ├── mod.rs
    ├── display.rs   – DPI / scaling via registry
    ├── power.rs     – Power plans via powercfg
    └── network.rs   – Wi-Fi via netsh
```

## Running tests

```powershell
cargo test
```

Tests cover DPI conversion math and command-output parsers for power plans and Wi-Fi; they run on any platform.
