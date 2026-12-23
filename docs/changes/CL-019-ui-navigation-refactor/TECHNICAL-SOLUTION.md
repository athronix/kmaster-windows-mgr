# CL-019 UI / 导航与产品身份升级技术方案

## 1. 导航与页面

- `application-shell.ts` 改为一级导航列表：我的电脑（overview）、清理加速（默认 memory-cleanup）、系统工具（默认 system-optimization + pending）、AI管家（禁用占位，带“暂未开放”徽标）、软件管理（application-uninstall）、设置中心（settings）；操作历史保留底部入口。
- 新增 `memory-cleanup` 页面承接原侧边栏一键加速能力（监控快照、一键加速、进程清理确认、Web 面板入口）。
- 清理加速页面族共用标签栏（`MdCleanupTabs`）；系统工具标签栏（`MdSystemToolsTabs`）通过 `appStore.systemToolCategory` 驱动 `system-optimization` / `system-maintenance` 的分类筛选；页面标题统一为一级导航名。
- 软件管理在应用卸载页内提供 4 个标签：应用市场/应用分类/应用更新为虚化占位，应用卸载保留原完整功能。
- `MdPageShell` 增加 `tabs` 插槽，页面统一使用白色圆角内容卡片与顶部标签栏风格。

## 2. 悬浮加速球

- 新增 Rust `resident::boost_ball` 模块与 `boost-ball` Tauri 窗口（透明无边框、置顶、跳过任务栏）；命令 `boost_ball_set_visible` 按设置显示/隐藏。
- 新增 `boost-ball.html` / `src/boost-ball.ts` / `src/pages/boost-ball/index.vue`，使用现有 `boost-service`（`runBoost` / `readBoostSnapshot`）执行内存整理并显示监控与结果；支持拖动，不依赖主窗口。
- `AppSettings.showFloatingBoostBall` 默认 `true`；设置中心新增“隐藏桌面悬浮加速球”开关；主窗口加载/保存设置后同步窗口可见性。
- 侧边栏移除 `MdBoostStrip`，原能力在新页面与悬浮球中保留。

## 3. 应用卸载自动扫描与 1 天缓存

- `PreferenceStorageService` 增加 `applicationUninstallCatalog` 持久化键（catalog + cachedAtMs）。
- `application-store` 初始化恢复未过期缓存；`scanUninstallCatalog` 成功后写入缓存；卸载完成/移除记录后更新缓存；超过 24 小时视为失效。
- 应用卸载页面挂载时若没有有效缓存则自动触发扫描，刷新页面后仍可复用未过期结果。

## 4. 产品身份与命名清理

- `AppSettings`、页面标题、导航、文案统一为“虚拟机管家 / KmasterMgr”。
- 将代码、脚本、配置、Cargo 包名与 5 个 Rust crate 目录/导入标识由 `mangodisk` 重命名为 `kmastermgr`；保留 `brand/product.json` 的 `upstreamNotice`、`LICENSE`、README/文档中的上游版权与 GPL 来源声明。
- 修复分支更名后遗留的更新的 User-Agent 断言（`KmasterMgr/`）。

## 5. 验证

- 前端：`pnpm check:frontend`（含 Vitest、`build:frontend` 预算校验）与新增 settings/store 单元测试。
- Rust：`cargo fmt --all -- --check`、`pnpm rust:clippy`、`pnpm rust:check`、完整测试；新增 boost ball 与缓存逻辑测试。
- 记录 UI 视觉/交互未在真实桌面人工冒烟的限制。
