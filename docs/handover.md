# 虚拟机管家 项目移交书

- 版本：v1.0
- 日期：2026-12-22
- 移交对象：下一位 OpenCode Agent / 维护开发者
- 当前分支/基线：`main`（以 `git log -1` 为准；CL-016 文档提交尚未推送时请先检查 `git status`/`git log origin/main..HEAD`）

## 1. 开发背景

- 上游：MangoDisk 3.0.1 / KMaster（GPL-3.0-only）。目标是在保留上游磁盘清理、空间分析、隐私清理、系统工具、监控与 AI 解读能力的基础上，打造面向 Windows 的 **虚拟机管家（KmasterMgr）**。
- 权属：晟为数科（深圳）科技有限公司 / Sanway Tech Ltd.；标识 `tech.sanway.kmaster`；官网 `https://sanway.tech`；更新端点 `https://sanway.tech/api/updates/latest`。
- 改造主线：
  1. 品牌与属主迁移（CL-001 之前基线 `82f8157`，含产品身份门禁、图标、locale）；
  2. 特权服务任务框架 v2（CL-001 ~ CL-006）；
  3. 一键加速与特权执行（CL-007 ~ CL-009）；
  4. 声明式 HKLM 优化规则与恢复（CL-010）；
  5. Windows 安装器旧版本检测/原地升级（CL-011）；
  6. 一键加速 Web API/面板与 GUI 一致化（CL-012）；
  7. Web URL 内嵌令牌、无令牌输入面板、API 优先（CL-013）；
  8. GUI `W` 直达打开面板 + 飞机发射动画（CL-014）；
  9. 监控/加速 API 扩展（CPU/内存/C盘容量/网速 + 本地/Web 统一，CL-015）；
  10. 文档补全、移交书与台账回填（CL-016）；
  11. Windows x64 / ARM64 双架构发布适配（CL-017）。

## 2. 当前开发进度

| CL | 内容 | 状态 | 关键产物/提交 |
|----|------|------|---------------|
| CL-001~006 | 服务升级设计/协议 v2/任务框架/客户端/UI/安装服务 | 已完成 | 协议 13 测试、服务 44 passed/2 ignored、宿主/前端测试 |
| CL-007 | 服务端 boost + 请求者 SID/会话隔离 | 已完成 | `kmastermgr-privileged/src/windows/boost.rs` |
| CL-008 | 结构化 boost 结果与验证 | 已完成 | `BoostOutcome`、UI 结果 |
| CL-009 | 进程清理候选预览与逐项确认 | 已完成 | 协议 13、privileged 40+ |
| CL-010 | 可恢复声明式 HKLM 优化规则 | 已完成 | `rules/optimization/rules.toml`、UI 任务中心 |
| CL-011 | 安装器旧版本检测与原地升级 | 已完成 | `installer.nsi`、提交 `6f3fbdf` |
| CL-012 | Web 一键加速 API 与界面一致性 | 已完成 | 提交 `93e6323`、`docs/web-api.md` |
| CL-013 | Web URL 内嵌 token、无输入框、API 优先 | 已完成 | 提交 `db89ee3`、LAN 冒烟通过 |
| CL-014 | W 图标直达打开 URL、飞机发射动画 | 已完成 | 提交 `74cc3fa`、Release 包 SHA `742D...467D` |
| CL-015 | 监控快照/加速结果扩展（容量、网速） | 已完成 | 提交 `33e01f4`、core 12 + host 2 测试 |
| CL-016 | 全套文档、移交书、台账回填 | 已完成 | `docs/*`、`docs/handover.md`、`.dev/ledger/` |
| CL-017 | x64 / ARM64 双架构发布适配 | 已完成 ARM64 原生包构建（未签名；x64 原生构建/安装冒烟待验证） | `explorer/build.rs`、`installer.nsi`、`package.json`、CI 矩阵、`docs/changes/CL-017-dual-arch-release/` |
| CL-018 | 合并远端分支 feat/ui-primary-color-004de5 | 已完成 | 概览页/API、特权服务加速路由、虚拟机管家/KmasterMgr 更名、`docs/ui-design/高保真/`、`docs/changes/CL-018-merge-branch-overview-ui/` |
| CL-019 | UI/导航重构、悬浮加速球、应用卸载缓存、Mangodisk→KmasterMgr 命名清理 | 已完成 | `md-sidebar.vue`、`memory-cleanup`、`boost-ball` 窗口、`application-store` 1 天缓存、crate/包/目录重命名、`docs/changes/CL-019-ui-navigation-refactor/` |
| CL-020 | 高保真设计对齐与智能清理重构（我的电脑/系统工具/悬浮球/内存清理/并行一键加速/启动项智能推荐） | 已完成 | `overview`、`boost-ball`、`memory-cleanup`、`smart-boost-store`、`startup-smart-recommendation`、`docs/changes/CL-020-design-alignment/` |
| CL-021 | 交互缺陷修复：启动项会话过期自愈、悬浮球整球拖动/右键菜单/双击仅内存整理/隐藏同步、内存清理方案与开关、移除 W、主题颜色“经典”、CPU 温度限制说明 | 已完成 | `startup-store.ts`、`memory-cleanup-scheme.ts`、`boost-ball.rs`、`docs/changes/CL-021-ui-fixes/` |
| CL-022 | 深度清理关闭应用确认与高权限清理助手、启动项预置清理方案（保持当前选择/智能推荐/自定义）与“待应用启动配置项”标签页、软件管理标签栏提示移除 | 已完成 | `startup-draft.ts`、`cleanup_helper.rs`、`docs/changes/CL-022-cleanup-startup-fixes/` |
| CL-023 | Windows 托盘仅保留品牌图标（移除 D/网络/M/C 指标托盘图标）；悬浮品牌图标不显示原生 tooltip，直接弹出托盘面板 | 已完成 | `tray_display/display.rs`、`tray_display/mod.rs`、`panel.rs`、`docs/changes/CL-023-tray-icons-hover/` |

### 当前发布状态
- GitHub Release v1.0.0：<https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.0>
- ARM64 资产（2026-12-23 原生 ARM64 未签名构建）：
  - `KMaster-Windows-Manager-1.0.0-arm64-setup.exe`
  - 大小 17,286,567 字节；SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`
  - 本地副本：`dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe`
  - 架构：`KMaster.exe`、`KMasterPrivileged.exe`、`KMasterExplorer.dll` 均为 ARM64，`explorer_identity.msix` 为 `arm64`
- x64 资产（CL-014 构建，历史基线）：
  - `KMaster-Windows-Manager-1.0.0-x64-setup.exe`
  - 大小 18,640,998 字节；SHA-256 `742D1CBB3101ED3E7BB2E4E98D81339ACFE0BC71627401E18E1D0562F03E467D`
  - 本地副本：`dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe` 与 `dist-installer/kmaster-windows-manager.exe`（若本机存在）
- 双架构（CL-017）：发布目标为 `x86_64-pc-windows-msvc` 与 `aarch64-pc-windows-msvc`。本机已补齐 ARM64 工具链并完成原生 ARM64 构建；x64 目标仍缺 x64 MSVC/SDK 与 Rust x64 target，未执行构建；所有产物未签名且未生成更新签名产物；管理员安装/升级/卸载、服务注册、WebView2 检测与真实 Explorer 任务栏冒烟未执行。后续按新品牌名 `KmasterMgr` 构建的产物使用 `KmasterMgr-1.0.0-<arch>-setup.exe` 命名。
- CL-020 本地产物（尚未上传 GitHub Release）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`，未签名；
- CL-021 本地产物（尚未上传 GitHub Release）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,666,621 字节，SHA-256 `A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04`，未签名；`KmasterMgr.exe` 46,030,336 字节（ARM64）。
- CL-022 本地产物（尚未上传 GitHub Release）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`，未签名；`KmasterMgr.exe` 46,119,936 字节（ARM64）。深度清理在普通权限下通过既有受控 elevation broker 启动一次性高权限清理助手（KMasterPrivileged 仍未注册清理能力）；真实 UAC 端到端清理未验证。
- CL-023 / v1.0.1 产物：`dist-installer/KmasterMgr-1.0.1-arm64-setup.exe`，18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`，未签名；`KmasterMgr.exe` 46,381,056 字节（版本 1.0.1，ARM64）。GitHub Release `v1.0.1` 已上传该 ARM64 安装包（内部未签名构建；x64 未构建）：https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1；代码提交 `18cc3ea8`。
- CL-019 本地产物（尚未上传 GitHub Release）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 修复启动死锁后重建），大小 17,311,228 字节，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`；`KmasterMgr.exe` 44,426,752 字节、`KMasterPrivileged.exe` 5,164,032 字节、`KMasterExplorer.dll` 114,688 字节均为 ARM64，`explorer_identity.msix` 为 `arm64`；未签名。已本地运行验证主窗口渲染、托盘弹窗数据与退出（`exit_code=0`）。

### 当前验证基线
- 2026-12-23 ARM64 环境 `pnpm check:frontend` 全通过：Vitest 255 文件/2784 用例、`build:frontend` 82 JS chunks/11 locale chunks、ESLint/Prettier/i18n/样式/架构/身份/规则检查通过；`cargo fmt --all -- --check`、ARM64 Clippy、`cargo check --workspace --all-targets` 通过。
- Rust 全量测试：core lib 1040 passed/132 ignored（另有 7 集成测试通过）、privileged-protocol 13 passed、privileged 44 passed/2 ignored（main 1、setup_cli 1）、宿主 lib 375 passed/5 ignored。
- ARM64 原生 release 构建与 NSIS 打包通过（未签名，CL-019 新包）；产物大小与 SHA-256 见 `docs/test-report.md`。
- 2026-12-24 CL-021：`pnpm test` 259 文件/2798 用例、`pnpm test:coverage` 阈值通过（Statements 85.95%、Branches 83.81%、Functions 91.51%、Lines 87.97%）、静态门禁/ESLint/Prettier、`pnpm build:frontend`（81 JS chunks/11 locale chunks）、`cargo fmt --all -- --check`、`cargo test -p kmastermgr --lib`（376 passed/5 ignored）、ARM64 release/NSIS 构建与本地运行时 CDP 回归通过。
- 2026-12-24 CL-022：`pnpm test` 261 文件/2811 用例、静态门禁/ESLint/Prettier、`pnpm build:frontend`（82 JS chunks/11 locale chunks）、`cargo fmt --all -- --check`、`cargo test -p kmastermgr-platform --lib elevation::protocol`（4 passed）、`cargo test -p kmastermgr --lib`（380 passed/5 ignored）、ARM64 release/NSIS 构建与本地运行时 CDP 回归通过（启动项方案/自定义/待应用标签与视图、深度清理确认框预选、软件管理标签栏）；高权限清理助手真实 UAC 端到端未执行。
- 2026-12-24 CL-023 / v1.0.1：`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr --lib -- -D warnings`、`cargo test -p kmastermgr --lib`（381 passed/5 ignored）、`pnpm test`（261 文件/2811 用例）、`pnpm check:i18n`、Prettier 通过；ARM64 release/NSIS 构建与本地运行时日志验证（version=1.0.1，`tray_handles=1` 仅品牌托盘图标）；GitHub Release `v1.0.1` 已上传 ARM64 未签名安装包。
- 详细记录：`docs/test-report.md`、`docs/changes/CL-*/TEST-PLAN.md`、`.dev/changed-log.md`。

## 3. 仓库与关键入口

- 根目录：`C:\Users\User\Projects\kmaster-windows-mgr`（旧机器曾位于 `D:\Users\towyq\Documents\Projects\kmaster-windows-mgr`）
- 规则与约束：`AGENTS.md`、`docs/development-guide.md`
- 文档索引：`docs/README.md`、`.dev/docs-index.md`
- 任务树/计划：`.dev/plan-action-tree-list.md`、`.dev/tasks-status-context.md`、`.dev/project-dev-status.md`
- 变更记录：`.dev/changed-log.md`、`.dev/changing-log.md`
- 台账：`.dev/ledger/{intent-ledger.json,progress-ledger.json}`（`ledger.mjs validate` 校验）
- Web 面板：`src-tauri/src/web_panel/{mod.rs,panel.html}`
- 一键加速 Core：`src-tauri/crates/kmastermgr-core/src/boost/` + `rules/boost/policy.toml`
- 本地 boost 适配：`src-tauri/src/commands/boost.rs`、`src/lib/services/boost/boost-service.ts`、`src/components/boost/md-boost-strip.vue`
- 特权服务：`src-tauri/crates/kmastermgr-privileged/`、`kmastermgr-privileged-protocol/`
- 安装器：`src-tauri/nsis/{installer.nsi,installer-hooks.nsh}`、`scripts/build-privileged.mjs`
- 发布产物（不提交 Git）：`dist-installer/`、`target/`

## 4. 后续开发完善计划（建议路线）

1. **发布流程正式化（高优先）**：
   - 申请/配置 Windows Authenticode 证书与 `KMASTERMGR_PRIVILEGED_SIGN_COMMAND`、`KMASTERMGR_EXPLORER_SIGN_COMMAND`，重新签名构建当前未签名 ARM64/x64 包；
   - 配置 `TAURI_SIGNING_PRIVATE_KEY` 并生成更新产物（`latest.json`/签名）；
   - 安装 x64 MSVC/SDK 与 `x86_64-pc-windows-msvc` Rust target，完成 x64 原生构建与双架构 Release 资产/哈希校验；
   - 在干净 Windows VM 完成管理员安装/升级/卸载、服务注册、旧版本覆盖保留数据冒烟。
2. **权限能力扩展**：
   - 将清理/启动项/系统设置等修改类操作逐步注册到协议 v2 能力白名单（当前仅 `cpuTemperature`/`boost`/`optimization`）；
   - 复用请求者 SID/会话隔离与任务框架；新增能力先协议校验+测试，再 UI 接线。
3. **Web API 完善**：
   - 为远程 App 增加 SSE/WebSocket 推送监控（当前轮询）；
   - 可选 HTTPS/更多鉴权方式、结构化访问审计（注意日志脱敏）；
   - 第三方 SDK/示例（目前 `docs/api/API_DOC.md` 提供 curl/字段示例）。
4. **一键加速体验/策略**：
   - 将加速结果摘要统一展示耗时/释放/进程数/状态（Web 已有耗时行，GUI 可补充）；
   - 评测更多 Windows 内存整理策略与阈值，保持“不伪造收益、不强制杀进程”的原则；
   - 面板网络指标展示/趋势图（API 已返回网速，面板当前只展示 CPU/内存/C盘）。
5. **测试与质量**：
   - 增加 Web 面板/boost-service 组件测试与 API 集成测试；
   - 在干净环境跑真实 HKLM 优化 apply/restore；
   - macOS/Linux 适用检查与发布包验证（如需要跨平台交付）。
6. **文档维护**：
   - 每个 CL 同步 `docs/changes/CL-xxx`、`.dev` 六索引与测试报告；
   - 接口改动同步 `docs/api/API_DOC.md`、`docs/interfaces.md`、`docs/web-api.md`；
   - 使用 `ledger.mjs` 维护意图/进展台账。

## 5. 期间经验与避坑

### 5.1 品牌改名连带问题
- 品牌迁移不是全局搜索替换就结束：测试夹具（AI 签名向量 origin）、HTTP 响应头/User-Agent 断言、原生菜单文案、locale chunk 预算、安装器/资源路径都可能残留旧值或只改一半。
- 已修复的典型：AI golden vector 只改 origin 未重算签名；`X-MangoDisk-AI-Feedback` 被误改名；`KmasterMgr/` User-Agent 断言；法/德/西菜单完整名称；语言包 chunk 预算。
- 产品身份基线：中文名 `虚拟机管家`，英文/包名 `KmasterMgr`，npm 包名 `kmastermgr`；UI 标题固定为 `虚拟机管家`。技术标识 `tech.sanway.kmaster`、`KMasterPrivileged`、`KMasterExplorer` 与 CLI `kmaster` 为兼容既有数据与服务保持不变。

### 5.2 构建与磁盘空间
- Release target 很大；debug+release 同时存在容易占满 D 盘（曾出现 `os error 112` 磁盘空间不足）。测试后可删除 `target/debug`；或把 `CARGO_TARGET_DIR` 指向更大磁盘。
- 低内存环境用 `CARGO_BUILD_JOBS=1`、`RUSTFLAGS='-C debuginfo=0'`；release 测试编译较慢（数分钟到十分钟），建议后台运行并合理超时。
- 命令工具不要让 PowerShell 的 `&&` 进入内联 JSON 参数（会被截断）；把 Tauri `--config` JSON 写到临时文件再引用。
- 清理/压缩历史输出时避免把巨大截图/二进制 base64 打印进上下文；使用 UIAutomation（PowerShell `UIAutomationClient`）读取 WebView 控件比大段 screenshot 更省上下文。

### 5.3 签名门禁
- `scripts/build-privileged.mjs --release` 要求 `KMASTERMGR_PRIVILEGED_SIGN_COMMAND` 且 PowerShell 验证 Authenticode `Valid`；`src-tauri/windows/explorer/build.rs` 在 release 下要求 `KMASTERMGR_EXPLORER_SIGN_COMMAND`。
- 无证书环境内部构建可以占位命令生成未签名安装包，但绝不能在发布说明中称为已签名；正式发布必须替换为真实证书签名。
- `TAURI_SIGNING_PRIVATE_KEY` 与 Authenticode 是两回事：前者用于 Tauri 更新产物签名；缺失时 `tauri build` 在 bundle 生成后报错，但 NSIS 安装包通常已生成。

### 5.4 测试/条件编译
- 仅 `#[cfg(debug_assertions)]` 定义的函数，其测试也必须加相同 cfg，否则 release 测试编译失败（`services/feedback.rs`）。
- 修改 Rust 模型后仅跑 `cargo check` 不够；需跑相关 crate 单测与宿主测试（Web/Tauri 适配器都要编译）。
- 语言包预算调整遵循 `scripts/check-build-output.mjs` 的实测值取整规则（32 raw / 16 gzip），不要全局放宽。
- 项目格式化门禁包含 Prettier：修改 Vue 后运行 `pnpm exec prettier --write <file>` 再提交。

### 5.5 Web 面板与本地 API
- `web_panel_set_enabled(true, ...)` 会重新 bind；对已启用面板不要重复调用，否则会报 `failed to bind web panel`。GUI `W` 打开逻辑已改为复用已启用状态。
- Web token 由 GUI 内存生成，重启会变；集成脚本应从桌面端 `accessUrl` 动态读取，不要把 token 写死/写进文档或日志。
- `monitor` 快照来自周期采样（CPU 2s/内存 3s/网络 1s/磁盘 30s），加速后立即读数可能略有滞后；前端已有 1.2s 延迟刷新。
- 默认加速只整理内存工作集，CPU 百分比不一定下降；进程清理为 opt-in 且必须确认。
- 工具输出中 token 类字符串可能被环境脱敏为占位符；写文档时使用 `<token>` 占位，避免误把示例写死。

### 5.6 ARM64 双架构发布注意事项

- 本机（ARM64 Windows 11 家庭版，Build 26200）的 WebView2 159.x 仅注册在 `HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}`；NSIS 的 `${RunningX64}` 在 ARM64 上为 false，WebView2 检测与 perMachine 目录必须按 `${ARCH}` / 双注册表视图处理。
- Windows SDK `MakeAppx.exe` 需按目标/主机/可用架构选择（`x64`/`arm64`），不能硬编码 `x64`。
- `src-tauri/resources/privileged/KMasterPrivileged.exe` 是两种架构共享的资源路径：`pnpm tauri:build:x64` 与 `pnpm tauri:build:arm64` 必须串行执行，且内部未签名构建覆盖 `beforeBuildCommand` 时要先手动放入对应架构 helper。
- ARM64 构建必须使用 LLVM `clang-cl`（`CC=CXX=clang-cl`）：`aws-lc-sys` 0.45 在 ARM64 上无法用纯 MSVC `cl.exe` 编译；同时需配置便携 MSVC/SDK 的 `Platform`/`VSCMD_ARG_*`/`VCINSTALLDIR`/`VCTools*`/`WindowsSdk*`/`INCLUDE`/`LIB` 与 NSIS `PATH`。`CARGO_BUILD_JOBS=1` 下单 crate 编译可能耗时数十分钟，属正常现象（可观察 `rustc` CPU 时间增长）。
- ARM64 构建期间 `cargo fmt`/Clippy 校验暴露的问题已修复：`check-product-identity.mjs` 多余转义、Vue 语义 token/`MdTooltip`、`vitest.config.ts` 20s 超时、Clippy `is_multiple_of`/`as_chunks`/冗余闭包/生命周期/结构初始化。
- ARM64 与 x64 行为差异：原生 ARM64 可与 ARM64 Explorer 匹配任务栏 XAML；x64 包在 ARM64 上运行降级为 free-gap；CPU 温度能力在 ARM64 上安全返回不支持（虚拟机也无真实传感器/WMI 热区），`windowsCpuTemperatureEnabled` 默认关闭，需在设置中心显式启用并安装受信任驱动后才会采样。
- 自动更新端点已带 `arch={{arch}}`，服务端需按架构返回对应安装包与签名。
- GitHub OAuth 令牌当前仅有 `gist`/`read:org`/`repo` scope；`.github/workflows/cross-platform-check.yml` 的 `windows-11-arm` 矩阵变更保留在本地分支 `ci/windows-arm64-matrix`（`61b31962`），推送前需执行 `gh auth refresh -h github.com -s workflow`。

### 5.7 台账/文档流程
- 本仓库要求严格 DDD/plan-first：每次变更更新 `docs/changes/CL-xxx` 与 `.dev` 六索引；本次已用 `session-backfill` 补录全部历史输入意图与进展台账。
- 任何提交前检查 `git status --short`，不要误提交 `dist-installer/`、`.dev/ledger/transcripts/`、生成的额外图标、临时构建日志等未跟踪文件（除非明确要求）。
- 未明确要求不要 `git push`；发布/推送前确认用户授权。

## 6. 交接检查清单

- [ ] `git status` 了解本地未提交/未跟踪文件（当前已有 `.dev/ledger/`、`dist-installer/`、额外生成图标未跟踪）
- [ ] 阅读 `AGENTS.md`、`docs/README.md`、`docs/development-guide.md`
- [ ] 确认当前分支、提交与 Release 资产哈希
- [ ] 运行最小验证（`pnpm exec vue-tsc --noEmit` / 相关 `cargo test`）
- [ ] 需要发布时按 `docs/deployment-operations.md` 完成签名/打包/冒烟/Release
- [ ] 后续修改同步文档与 `.dev` 索引，必要时运行 `ledger.mjs validate`
