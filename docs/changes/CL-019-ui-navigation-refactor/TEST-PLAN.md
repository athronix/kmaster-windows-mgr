# CL-019 UI / 导航与产品身份升级测试方案

## 1. 前端与构建

- `pnpm check:identity`、`pnpm check:i18n`、`pnpm check:style-system`、`pnpm check:source-architecture`。
- `pnpm exec eslint src scripts vite.config.ts vitest.config.ts --max-warnings 0`、Prettier 检查。
- `pnpm test:coverage`（Vitest 全量）与 `pnpm build:frontend`（含 82 JS chunks / 11 locale chunk 预算校验）。
- 定向用例：`app-settings`（新增隐藏悬浮加速球开关）、`application-shell`（新一级导航与 Linux 平台过滤）、`preference-storage-service`、`app-store`、`application-store`（1 天缓存持久化）。

## 2. Rust 与特权 helper

- `cargo fmt --all -- --check`、`pnpm rust:clippy`、`pnpm rust:check`、`pnpm rust:test`（core / privileged / protocol / desktop）。
- 新增 `boost_ball` 窗口模块与命令（`boost_ball_set_visible` / `boost_ball_open_main`）随 workspace 编译检查；新增 capability 文件参与 Tauri schema 校验。

## 3. 行为验证要点

- 打开应用进入“我的电脑”，侧边栏显示：我的电脑、清理加速、系统工具、AI管家（暂未开放占位）、软件管理、设置中心；底部保留操作历史。
- 清理加速标签切换内存清理/深度清理/大文件/重复文件/空间分析/隐私/启动项，原功能入口不缺失。
- 系统工具标签切换 10 个分类，原有优化/维护页面与执行/确认/风险弹窗行为保留。
- 软件管理标签显示应用市场/应用分类/应用更新占位与应用卸载；首次进入无有效缓存自动扫描；24 小时缓存过期后自动重新扫描；卸载/记录移除/重新扫描后更新缓存。
- 设置中心新增“隐藏桌面悬浮加速球”开关，默认显示；悬浮球可拖动并执行内存加速与打开主界面。
- 代码中不再存在旧 `kmaster windows manager` 或 `Mangodisk` 命名（保留 GPL/上游来源声明与许可 URL）。

## 4. 执行结果（2026-12-23）

- 前端：`pnpm check:frontend` 全部通过（Vitest 255 文件 / 2784 用例、`build:frontend` 82 JS chunks / 11 locale chunks）；`pnpm check:rule-sources`（372）、`check:source-language`、`check:generated-ui`、`check:identity`、`check:i18n`、`check:style-system`、`check:source-architecture` 通过。
- Rust：`cargo fmt --all -- --check`、ARM64 `pnpm rust:clippy`、`pnpm rust:check` 通过；`pnpm rust:test` 通过（core lib 1040 passed / 132 ignored、privileged-protocol 13 passed、privileged 44 passed / 2 ignored、宿主 375 passed / 5 ignored）。
- 修复：`X-MangoDisk-AI-Feedback`/签名前缀随命名清理改为 `kmastermgr`，并重算 AI 签名 golden 向量；应用卸载测试适配首次自动扫描条件；紧凑文案去掉句末句号。
- 启动死锁修复（2026-12-24）：主窗口启动调用 `boost_ball_set_visible` 时同步在 UI 线程创建悬浮球 WebView 导致事件循环死锁，主界面不显示、托盘弹窗数据命令无响应、托盘退出无效；改为 async 命令 + `run_blocking` 工作线程创建窗口（提交 `2083d307`）。重新打包后运行时回归：主窗口标题“虚拟机管家”并渲染概览内容、托盘弹窗显示 CPU 利用率与应用数据、`boost-ball` 窗口创建可见、`resident_quit` 正常退出（`exit_code=0`）。
- ARM64 打包（2026-12-24 重建）：`KmasterMgr_1.0.0_arm64-setup.exe` 17,311,228 字节（本地副本 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`），SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`；`KmasterMgr.exe` 44,426,752 字节、helper 5,164,032 字节、Explorer DLL 114,688 字节及 msix 均 ARM64；未签名。

## 5. 未验证限制

- 当前会话无法进行真实桌面视觉/交互人工冒烟（悬浮球拖动、Tauri 窗口透明效果、AI/软件管理虚化占位视觉）；需在桌面会话中手动确认。
- 未重新构建 Windows 安装包；本次是 UI/功能/命名变更及自动化验证。
