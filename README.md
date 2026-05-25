![Windows](https://img.shields.io/badge/platform-Windows-blue)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

# Kimi Code Usage Monitor

A lightweight Windows taskbar widget for monitoring **Kimi Code Plan** usage, with optional Claude Code and Codex usage display.

Forked from [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor) by CodeZeno.

## What You Get

- A **5h** bar for your current 5-hour Kimi rate limit (200 requests / 5 hours)
- A **Weekly** bar for your current weekly quota (1,024 / 2,048 / 7,168 requests depending on your plan)
- Optional Claude Code and Codex usage bars alongside Kimi
- A live countdown until each limit resets
- A small native widget that lives directly in the Windows taskbar
- System tray icon badges showing your enabled provider usage percentage
- Left-click the tray icon to toggle the taskbar widget on or off
- Right-click options for refresh, displayed providers, update frequency, language, startup, and updates
- Simplified Chinese UI support

## Who This Is For

This app is for Windows users who use **Kimi Code** (https://www.kimi.com/code) and want to keep an eye on their usage limits without opening the browser.

Claude Code and Codex support is optional. To show Claude or Codex usage, enable them from the right-click **Providers** menu.

## Requirements

- Windows 10 or Windows 11
- A valid Kimi `kimi-auth` JWT token (see Setup below)
- Optional: Claude Code (CLI or App) installed and authenticated
- Optional: Codex CLI installed and authenticated

## Install

Download the latest `kimi-code-usage-monitor.exe` from the [Releases](https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor/releases) page and run it directly.

## Setup

### Getting Your Kimi Auth Token

1. Open https://www.kimi.com/code/console in your browser
2. Open Developer Tools (F12)
3. Go to **Application** → **Cookies**
4. Find the `kimi-auth` cookie and copy its value (a JWT token)
5. Create or edit the settings file at:
   ```
   %APPDATA%\KimiCodeUsageMonitor\settings.json
   ```
6. Add your token:
   ```json
   {
     "kimi_auth_token": "eyJhbGciOiJIUzI1NiIs..."
   }
   ```

### Providers Menu

Use the right-click **Providers** menu to choose what the widget displays:

- **Kimi** is enabled by default
- **Claude Code** can be enabled alongside Kimi
- **Codex** can be enabled alongside Kimi

When multiple providers are shown, each has its own usage bar and matching usage text color.

### System Tray Icon

The tray icon shows your current usage as a percentage badge.

If multiple providers are enabled, the app shows a tray icon for each. The Kimi tray icon uses a purple (#8B5CF6) badge style.

Hovering over a tray icon shows the usage values for that provider.

## Diagnostics

If you need to troubleshoot startup or visibility issues, run:

```powershell
kimi-code-usage-monitor --diagnose
```

This writes a log file to:

```text
%TEMP%\kimi-code-usage-monitor.log
```

Settings are saved to:

```text
%APPDATA%\KimiCodeUsageMonitor\settings.json
```

## Building from Source

Requirements:
- Rust toolchain (https://rustup.rs/)
- Windows 10 SDK (for Win32 API)

```powershell
git clone https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor.git
cd Kimi-Code-Usage-Monitor
cargo build --release
```

The release binary will be at:
```
target\release\kimi-code-usage-monitor.exe
```

## Privacy And Security

This project is **open source**, so you can inspect exactly what it does.

What the app reads:
- Your Kimi `kimi-auth` token from `%APPDATA%\KimiCodeUsageMonitor\settings.json`
- If Claude is enabled, your local Claude Code OAuth credentials
- If Codex is enabled, your local Codex credentials

What the app sends over the network:
- Requests to Kimi's billing endpoint to read your usage and rate-limit information
- Requests to Anthropic's Claude endpoints (if Claude is enabled)
- Requests to ChatGPT's Codex usage endpoint (if Codex is enabled)
- Requests to GitHub only if you use the app's update check feature

What the app stores locally:
- Widget position
- Polling frequency
- Language preference
- Last update check time
- Displayed provider preferences
- Your Kimi auth token (in the settings file you create)

What it does **not** do:
- It does not send your credentials to any server other than the official provider APIs
- It does not use a separate backend service
- It does not collect analytics or telemetry
- It does not upload your project files

## How It Works

The monitor:

1. Reads your Kimi auth token from the settings file
2. Calls Kimi's internal billing API to fetch usage data
3. Shows the result directly in the Windows taskbar
4. Refreshes periodically in the background

## License

This project is licensed under MIT.

The original [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor) was created by [CodeZeno](https://codezeno.com.au).
