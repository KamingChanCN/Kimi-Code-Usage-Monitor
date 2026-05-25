![Windows](https://img.shields.io/badge/platform-Windows-blue)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

# Kimi Code Usage Monitor

一款轻量级的 Windows 任务栏小组件，用于实时监控 **Kimi Code Plan** 的用量配额和速率限制，同时可选显示 Claude Code 和 Codex 的用量信息。

> 本项目基于 [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor) 进行 fork 和二次开发，感谢原作者 [CodeZeno](https://codezeno.com.au) 的开源贡献。

---

## 功能特性

- **实时用量监控**：任务栏嵌入小组件，直观显示当前用量进度
- **双维度限额显示**：
  - `5h` — 当前 5 小时速率限制（200 请求 / 5 小时）
  - `7d` — 当前周配额（根据订阅计划：1,024 / 2,048 / 7,168 请求）
- **重置倒计时**：进度条右侧实时显示距离限额重置的剩余时间
- **多 Provider 支持**：可选同时显示 Claude Code 和 Codex 用量（默认关闭）
- **系统托盘图标**：显示当前用量百分比徽章，悬停查看详情
- **左键切换显示**：点击托盘图标快速显示/隐藏任务栏小组件
- **右键丰富菜单**：刷新、Provider 切换、更新频率、语言、开机启动、检查更新
- **简体中文界面**：完整的中文化 UI 支持

---

## 系统要求

- Windows 10 或 Windows 11
- 有效的 Kimi `kimi-auth` JWT Token（见下方配置说明）
- 可选：Claude Code 或 Codex CLI（如需显示对应用量）

---

## 安装

### 方式一：直接下载（推荐）

从 [Releases](https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor/releases) 页面下载最新版 `kimi-code-usage-monitor.exe`，双击运行即可。

### 方式二：从源码构建

```powershell
git clone https://github.com/KamingChanCN/Kimi-Code-Usage-Monitor.git
cd Kimi-Code-Usage-Monitor
cargo build --release
```

构建完成后，可执行文件位于 `target\release\kimi-code-usage-monitor.exe`。

---

## 配置

### 获取 Kimi Auth Token

1. 打开浏览器访问 https://www.kimi.com/code/console
2. 按 `F12` 打开开发者工具
3. 切换到 **Application** → **Cookies**
4. 找到 `kimi-auth` Cookie，复制其值（一串 JWT Token）
5. 创建或编辑配置文件：
   ```
   %APPDATA%\KimiCodeUsageMonitor\settings.json
   ```
6. 填入你的 Token：
   ```json
   {
     "kimi_auth_token": "eyJhbGciOiJIUzUxMiIs..."
   }
   ```
7. 右键点击托盘图标选择 **刷新**，或重启应用生效

### Providers 菜单

右键托盘图标，选择 **Providers** 子菜单切换显示的 Provider：

- **Kimi** — 默认启用，紫色主题
- **Claude Code** — 可选启用
- **Codex** — 可选启用

同时启用多个 Provider 时，每个会显示独立的用量进度条和对应颜色。

---

## 界面说明

```
┌─────────────────────────────────────┐
│  5h  ▓▓▓▓▓▓▓░░░  37min             │
│  7d  ▓░░░░░░░░░░  4d18h             │
└─────────────────────────────────────┘
```

- **左侧标签**：`5h` 表示 5 小时速率限制，`7d` 表示周配额
- **进度条**：已用配额的可视化表示
- **右侧文本**：距离该限额重置的剩余时间

---

## 故障排查

### 应用无法获取用量数据

1. 确认 `settings.json` 中的 `kimi_auth_token` 是否有效
2. Token 可能已过期，重新从浏览器获取最新值
3. 右键托盘图标选择 **刷新**

### 任务栏小组件不显示

运行诊断模式查看详细日志：

```powershell
kimi-code-usage-monitor --diagnose
```

日志文件保存位置：
```
%TEMP%\kimi-code-usage-monitor.log
```

### 设置文件位置

```
%APPDATA%\KimiCodeUsageMonitor\settings.json
```

---

## 隐私与安全

本项目**完全开源**，你可以审查所有代码。

**应用读取的内容：**
- 你的 Kimi `kimi-auth` Token（从你手动创建的配置文件中读取）
- 如启用 Claude，读取本地 Claude Code OAuth 凭据
- 如启用 Codex，读取本地 Codex 凭据

**网络请求：**
- 向 Kimi 官方计费端点请求用量数据
- 如启用 Claude/Codex，向对应官方 API 请求数据
- 仅在手动检查更新时向 GitHub 发送请求

**本地存储：**
- 小组件位置
- 轮询频率
- 语言偏好
- 更新检查时间
- Provider 显示偏好
- Kimi auth Token（由你自行管理在配置文件中）

**应用不会：**
- 向除官方 API 之外的任何服务器发送你的凭据
- 使用独立后端服务
- 收集分析或遥测数据
- 上传你的项目文件

---

## 技术架构

| 组件 | 技术 |
|------|------|
| 语言 | Rust 2021 Edition |
| Win32 API | windows-rs 0.58 |
| HTTP 客户端 | ureq + native-tls |
| JSON 处理 | serde_json |
| 架构模式 | Provider Trait（支持多平台扩展） |

---

## 开源协议

本项目采用 **MIT 协议** 开源。

原始项目 [Claude-Code-Usage-Monitor](https://github.com/CodeZeno/Claude-Code-Usage-Monitor) 由 [CodeZeno](https://codezeno.com.au) 创建。

---

## 贡献

欢迎提交 Issue 和 PR！如果你发现了 bug 或有新功能建议，请通过 GitHub Issues 反馈。

---

[English README](README_EN.md)
