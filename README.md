# win-settings

A Rust CLI for managing Windows settings from the terminal.

## Features

- **Display** — get/set per-user DPI scaling (100 % – 300 %)
- **Power** — list, get, and switch power plans via `powercfg`
- **Network** — Wi-Fi status, saved profiles, connect/disconnect via `netsh`
- **Interactive mode** — arrow-key menus launched when run with no arguments

## Installation

### Option 1 — PowerShell one-liner (no Rust required)

Paste this into an elevated or regular PowerShell window:

```powershell
irm https://raw.githubusercontent.com/SeffSoftware/wincfg/main/install.ps1 | iex
```

The script:
- Downloads the latest `win-settings.exe` from GitHub Releases
- Installs it to `%LOCALAPPDATA%\Programs\win-settings\` (no admin required)
- Adds that directory to your user `PATH`

Open a new terminal after installation and run `win-settings --help`.

To install to a custom location:

```powershell
.\install.ps1 -InstallDir "C:\Tools\win-settings"
```

### Option 2 — Download manually

Go to the [Releases page](https://github.com/SeffSoftware/wincfg/releases/latest),
download `win-settings-vX.Y.Z-x86_64-pc-windows-msvc.exe`, rename it to
`win-settings.exe`, and place it anywhere on your `PATH`.

### Option 3 — cargo binstall (downloads pre-built binary)

```powershell
cargo binstall win-settings
```

### Option 4 — Build from source

```powershell
cargo install --git https://github.com/SeffSoftware/wincfg
```

Or clone and build locally:

```powershell
git clone https://github.com/SeffSoftware/wincfg
cd wincfg
cargo build --release
# binary is at target\release\win-settings.exe
```

## Requirements

- **Windows 10 or later** (the binary is Windows-only)
- No administrator rights required for display scaling or Wi-Fi.  
  Changing power plans may require elevation depending on group policy.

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

### Display scaling reference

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

> A sign-out and sign-in is required for display scaling changes to take effect.

## Releasing a new version

1. Update `version` in `Cargo.toml`
2. Commit and tag: `git tag v0.2.0 && git push --tags`
3. GitHub Actions builds the binary and publishes a GitHub Release automatically.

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
.github/workflows/
├── ci.yml           – Run tests on every push / PR
└── release.yml      – Build & publish .exe on version tags
install.ps1          – One-command PowerShell installer
```

## Running tests

```powershell
cargo test
```

Tests cover DPI conversion math and command-output parsers for power plans and
Wi-Fi; they run on any platform.
