# Kimi Code Usage Monitor — 待办事项

**最后更新**: 2026-05-25

---

## 高优先级（阻塞发布）

### 1. 端到端 API 测试
**说明**: 使用真实的 Kimi `kimi-auth` token 验证整个数据流是否工作。
**步骤**:
1. 准备有效的 `kimi-auth` JWT token
2. 创建 `%APPDATA%\KimiCodeUsageMonitor\settings.json` 并填入 token
3. 运行 `target\release\kimi-code-usage-monitor.exe`
4. 验证：
   - 托盘图标是否显示 Kimi 用量百分比
   - 任务栏 widget 是否显示 5h 和 Weekly 进度条
   - 右键菜单中 Providers 子菜单是否包含 Kimi（默认勾选）
   - 用量数据是否与 kimi.com/code/console 页面一致

**负责人**: 待分配
**依赖**: 需要有效的 Kimi 订阅账号和 token

### 2. 清理编译警告
**说明**: 当前有 68 个 warning，大部分是未使用的代码。
**需要清理的类别**:
- `poller.rs` 中旧的 Claude/Codex 轮询函数（已不再被调用）
- `window.rs` 中未使用的常量（如 `RETRY_BASE_MS`）
- `tray_icon.rs` 中未使用的辅助函数
- 各 provider skeleton 中的未使用导入

**建议做法**:
- 删除确认不再需要的旧代码
- 对仍需保留但暂时未使用的代码添加 `#[allow(dead_code)]`

**负责人**: 待分配

---

## 中优先级（功能完善）

### 3. Claude/Codex Provider 完整实现（Task 10）
**说明**: 当前 ClaudeProvider 和 CodexProvider 的 `fetch_usage()` 返回 placeholder 错误。需要将 `poller.rs` 中遗留的 Claude/Codex 轮询逻辑提取到各自的 Provider 中。
**涉及文件**:
- `src/providers/claude.rs`
- `src/providers/codex.rs`
- `src/poller.rs`（删除旧逻辑）

**负责人**: 待分配

### 4. Token 文件监控（自动重载）
**说明**: 当用户更新 `settings.json` 中的 token 后，应用应自动检测并重新轮询，无需手动点击 Refresh。
**实现思路**:
- 在 auth 错误状态下，监控 `settings.json` 文件的修改时间
- 文件变化时触发一次立即轮询

**涉及文件**:
- `src/window.rs`
- `src/auth/mod.rs`

**负责人**: 待分配

### 5. 错误状态 balloon 通知
**说明**: 当 Kimi token 过期或缺失时，托盘图标显示 "!"，但当前没有 balloon 通知提示用户。
**实现思路**:
- 在 `do_poll` 检测到 `ProviderError::NoCredentials` 或 `TokenExpired` 时
- 调用 `tray_icon::notify_balloon()` 显示一次性通知
- 避免重复骚扰（记录已通知状态）

**涉及文件**:
- `src/window.rs`

**负责人**: 待分配

---

## 低优先级（优化和增强）

### 6. 添加 .gitignore 规则
**说明**: 子代理执行过程中创建了 `.claude/worktrees/` 目录，应将其加入 `.gitignore`。
**涉及文件**:
- `.gitignore`

**负责人**: 待分配

### 7. 其他语言本地化完善
**说明**: 当前 "Providers" 菜单标签在英语中已改为 "Providers"，但其他语言文件（荷兰语、西班牙语等）中可能仍是 "Models" 或其他翻译。需要统一更新。
**涉及文件**:
- `src/localization/dutch.rs`
- `src/localization/spanish.rs`
- `src/localization/french.rs`
- `src/localization/german.rs`
- `src/localization/japanese.rs`
- `src/localization/korean.rs`
- `src/localization/traditional_chinese.rs`

**负责人**: 待分配

### 8. 更精确的用量百分比格式化
**说明**: 当前 `refresh_usage_texts()` 只显示百分比数字。参考原始实现，应使用 `poller::format_line()` 来显示 "X% · Yh" 格式的倒计时。
**涉及文件**:
- `src/window.rs`

**负责人**: 待分配

### 9. 图标资源更新
**说明**: 当前应用仍使用原始的 Claude 图标资源（`src/icons/`）。如需完全品牌化为 Kimi，应替换为 Kimi 相关图标。
**涉及文件**:
- `src/icons/`
- `build.rs`

**负责人**: 待分配

---

## 发布前检查清单

- [ ] 端到端 API 测试通过
- [ ] `cargo build --release` 0 错误
- [ ] 警告数量控制在合理范围（<20）
- [ ] README 截图替换为实际截图
- [ ] GitHub Release 创建并上传 `.exe`
- [ ] WinGet 包 ID 注册（如需要）
