![Windows](https://img.shields.io/badge/platform-Windows-blue)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

# Kimi Code Usage Monitor

A lightweight Windows taskbar widget for monitoring **Kimi Code Plan** usage quotas and rate limits, with optional Claude Code and Codex usage display.

> This project is forked from [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor). Thanks to the original author [CodeZeno](https://codezeno.com.au) for the open-source contribution.

---

## Features

- **Real-time usage monitoring**: Embedded taskbar widget showing current usage progress
- **Dual-dimension limits**:
  - `5h` — Current 5-hour rate limit (200 requests / 5 hours)
  - `7d` — Current weekly quota (1,024 / 2,048 / 7,168 requests depending on your plan)
- **Reset countdown**: Live remaining time until each limit resets, displayed next to progress bars
- **Multi-provider support**: Optionally display Claude Code and Codex usage (disabled by default)
- **System tray icon**: Shows current usage percentage badge; hover for details
- **Left-click toggle**: Click tray icon to quickly show/hide the taskbar widget
- **Rich right-click menu**: Refresh, Providers, update frequency, language, startup, check for updates
- **Simplified Chinese UI**: Full Chinese localization support

---

## Requirements

- Windows 10 or Windows 11
- A valid Kimi `kimi-auth` JWT Token (see Setup below)
- Optional: Claude Code or Codex CLI installed and authenticated

---

## Install

### Option 1: Download Binary (Recommended)

Download the latest `kimi-code-usage-monitor.exe` from the [Releases](https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor/releases) page and run it directly.

### Option 2: Build from Source

```powershell
git clone https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor.git
cd Kimi-Code-Usage-Monitor
cargo build --release
```

The release binary will be at:
```
target\release\kimi-code-usage-monitor.exe
```

---

## Setup

### Getting Your Kimi Auth Token

1. Open https://www.kimi.com/code/console in your browser
2. Press `F12` to open Developer Tools
3. Go to **Application** → **Cookies**
4. Find the `kimi-auth` cookie and copy its value (a JWT token)
5. Create or edit the settings file at:
   ```
   %APPDATA%\KimiCodeUsageMonitor\settings.json
   ```
6. Add your token:
   ```json
   {
     "kimi_auth_token": "eyJhbGciOiJIUzUxMiIs..."
   }
   ```
7. Right-click the tray icon and select **Refresh**, or restart the app

### Providers Menu

Right-click the tray icon and use the **Providers** submenu to toggle displayed providers:

- **Kimi** — Enabled by default, purple theme
- **Claude Code** — Optional
- **Codex** — Optional

When multiple providers are shown, each has its own usage bar and matching accent color.

---

## UI Overview

```
┌─────────────────────────────────────┐
│  5h  ▓▓▓▓▓▓▓░░░  37min             │
│  7d  ▓░░░░░░░░░░  4d18h             │
└─────────────────────────────────────┘
```

- **Left label**: `5h` = 5-hour rate limit, `7d` = weekly quota
- **Progress bar**: Visual representation of used quota
- **Right text**: Remaining time until that limit resets

---

## Troubleshooting

### App cannot fetch usage data

1. Verify `kimi_auth_token` in `settings.json` is valid
2. Token may have expired — re-copy from browser
3. Right-click tray icon and select **Refresh**

### Taskbar widget not visible

Run in diagnose mode for detailed logs:

```powershell
kimi-code-usage-monitor --diagnose
```

Log file location:
```
%TEMP%\kimi-code-usage-monitor.log
```

### Settings file location

```
%APPDATA%\KimiCodeUsageMonitor\settings.json
```

---

## Privacy & Security

This project is **fully open source** — you can inspect every line of code.

**What the app reads:**
- Your Kimi `kimi-auth` token (from the config file you manually create)
- If Claude is enabled, your local Claude Code OAuth credentials
- If Codex is enabled, your local Codex credentials

**Network requests:**
- Requests to Kimi's official billing endpoint for usage data
- Requests to Anthropic/ChatGPT official APIs if Claude/Codex is enabled
- Requests to GitHub only when you manually check for updates

**Local storage:**
- Widget position
- Polling frequency
- Language preference
- Last update check time
- Displayed provider preferences
- Your Kimi auth token (managed by you in the settings file)

**What it does NOT do:**
- Send your credentials to any server other than official provider APIs
- Use a separate backend service
- Collect analytics or telemetry
- Upload your project files

---

## Tech Stack

| Component | Technology |
|-----------|------------|
| Language | Rust 2021 Edition |
| Win32 API | windows-rs 0.58 |
| HTTP Client | ureq + native-tls |
| JSON | serde_json |
| Architecture | Provider Trait (extensible for multiple platforms) |

---

## License

This project is licensed under the **MIT License**.

The original [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor) was created by [CodeZeno](https://codezeno.com.au).

---

## Contributing

Issues and PRs are welcome! If you find a bug or have a feature request, please open a GitHub Issue.

---

[中文 README](README.md)
