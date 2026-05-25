# Kimi Code Usage Monitor — 已知问题

**最后更新**: 2026-05-25

---

## 编译时问题

### 1. 68 个未使用代码警告
**严重程度**: 低（不影响功能）
**描述**: `cargo check` 和 `cargo build` 会产生约 68 个 warning，主要是 `dead_code` 和 `unused` 相关的警告。
**根因**:
- `poller.rs` 中遗留的旧 Claude/Codex 轮询函数已不再被调用（被 Provider 架构替代）
- `tray_icon.rs` 中一些辅助函数当前未被使用
- 各 provider skeleton 中的导入和函数暂时未完全连接
- `window.rs` 中的 `RETRY_BASE_MS` 常量未使用
**影响**: 无功能影响，但影响编译输出的整洁度
** workaround**: 无
**修复计划**: 见 `docs/todo.md` 第 2 项

---

## 功能问题

### 2. Claude/Codex Provider 未实现
**严重程度**: 中（不影响 Kimi 核心功能）
**描述**: ClaudeProvider 和 CodexProvider 的 `fetch_usage()` 方法返回 `Err(ProviderError::RequestFailed("Not yet implemented"))`。
**根因**: Task 10（提取旧轮询逻辑到 Provider）尚未完成
**影响**: 用户在右键菜单中勾选 Claude Code 或 Codex 后，对应 provider 显示 "!" 错误状态
**workaround**: 不使用 Claude/Codex 功能（它们默认关闭）
**修复计划**: 见 `docs/todo.md` 第 3 项

### 3. Token 变更需要手动刷新
**严重程度**: 低
**描述**: 用户更新 `settings.json` 中的 `kimi_auth_token` 后，需要右键点击 Refresh 或重启应用才能生效。
**根因**: 当前没有实现文件监控自动重载机制
**影响**: 用户体验稍有不便
**workaround**: 手动点击 Refresh 菜单项
**修复计划**: 见 `docs/todo.md` 第 4 项

---

## 待验证问题

### 4. 尚未进行端到端 API 测试
**严重程度**: 高（阻塞发布）
**描述**: 整个 Kimi 用量获取流程（从读取 token → 调用 API → 解析响应 → 渲染 UI）尚未用真实 token 验证。
**需要验证的点**:
- JWT payload 解码是否能正确提取 `device_id` / `ssid` / `sub`
- HTTP 请求是否能成功到达 Kimi 的 billing 端点
- 响应 JSON 解析是否正确处理各种字段组合
- 用量百分比计算是否与 kimi.com/code/console 一致
- 托盘图标和任务栏 widget 是否正确渲染紫色主题
- 右键菜单中的 Providers 子菜单是否正确显示和切换

**测试步骤**: 见 `docs/todo.md` 第 1 项

### 5. Kimi API 响应格式变更风险
**严重程度**: 中
**描述**: Kimi 的 `GetUsages` 端点是内部 API，可能在没有通知的情况下更改响应格式。
**根因**: 非公开 API，无版本保证
**影响**: 如果响应格式变更，应用可能无法正确解析用量数据
**缓解措施**:
- 健壮的错误处理（解析失败时显示 "!" 状态而非崩溃）
- `diagnose.rs` 日志记录原始响应内容，便于排查
- 监控 CodexBar（Swift 参考项目）的更新，同步适配

---

## 架构债务

### 6. AppState 同时存在新旧两种数据模型
**严重程度**: 低
**描述**: `window.rs` 中的 `AppState` 仍保留旧的硬编码字段（`session_percent`, `codex_session_percent` 等）以及 `data: Option<AppUsageData>`，同时又通过 Provider 架构获取数据。
**根因**: 为最小化改动而保留旧字段，避免大面积重构 `window.rs`
**影响**: 代码中存在一些冗余字段，但不影响功能
**修复建议**: 未来可将所有 provider 状态统一为 `Vec<ProviderState>` 结构，完全移除旧字段

### 7. 颜色/样式信息分散在两个地方
**严重程度**: 低
**描述**: Provider 的 accent color 定义在 `providers/kimi.rs` 中，但 `window.rs` 的 `paint_content()` 和 `tray_icon.rs` 中也有颜色相关的硬编码逻辑。
**根因**: UI 渲染层尚未完全通用化，仍有一些 provider-specific 的颜色分支
**影响**: 新增第四个 provider 时需要修改多个文件
**修复建议**: 未来可将颜色/样式完全从 Provider trait 获取，UI 层零硬编码

---

## 环境与构建问题

### 8. 子代理 worktree 残留
**严重程度**: 低
**描述**: 子代理执行过程中在 `.claude/worktrees/` 创建了临时 git worktree，部分被意外提交到了仓库中。
**影响**: 仓库体积略微增大，克隆时可能包含嵌套仓库警告
**修复**: 运行 `git rm --cached -r .claude/worktrees/` 并从 `.gitignore` 中排除 `.claude/`

### 9. Windows 平台限制
**严重程度**: 信息
**描述**: 应用仅支持 Windows 10/11，无法在其他平台运行。
**原因**: 大量使用了 Win32 API（windows-rs crate）
**预期行为**: 按设计如此
