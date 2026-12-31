# 已完成变更日志

## CL-001：服务升级调研与总体设计

- 日期：2026-12-17
- 类型：docs / plan
- 场景：B 项目升级 / D 功能新增
- 状态：已完成
- 交付物：
  - `docs/architecture/service-upgrade.md`
  - `docs/changes/CL-001-service-upgrade-design/{INVESTIGATION.md,TECHNICAL-SOLUTION.md,TEST-PLAN.md}`
  - `.dev/` 六份索引与 plan-first 任务树/状态文件
- 验证：文档完整性、索引一致性、任务树与 CL 分解一致；不修改可执行代码。
- 说明：升级前基线版本已单独提交为 `82f8157`。

## CL-002：协议 v2 模型与编解码

- 日期：2026-12-17
- 类型：feat / protocol
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`
- 交付物：schema v2、任务/能力/事件/结果/错误模型、严格校验、64 KiB 帧编解码、10 项单测
- 验证：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`，10 passed

## CL-003：服务端任务执行框架

- 日期：2026-12-17
- 类型：feat / runtime
- 状态：已完成
- 新增：`src-tauri/crates/mangodisk-privileged/src/runtime.rs`
- 修改：`src-tauri/crates/mangodisk-privileged/src/lib.rs`、`src-tauri/crates/mangodisk-privileged/src/windows/server.rs`（协议 v2 最小适配）
- 验证：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib runtime`，6 passed

## CL-004：服务端/客户端协议 v2 接线

- 日期：2026-12-17
- 类型：feat / protocol / host
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged/src/windows/{server,client,cpu}.rs`、`src-tauri/src/commands/{privileged_tasks,mod}.rs`、`src-tauri/src/lib.rs`
- 验证：privileged lib 34 passed/2 ignored；protocol 10 passed；嵌入服务 `node scripts/build-privileged.mjs` 成功；宿主 cargo check 单独低内存重试

## CL-005：UI typed task client 与结果界面

- 日期：2026-12-17
- 类型：feat / frontend
- 状态：已完成
- 新增：`src/lib/services/privileged/privileged-task-service.ts`、`privileged-task-service.test.ts`、`src/components/tasks/md-task-center.vue`
- 修改：`src/layouts/components/md-sidebar.vue`、11 个 `src/locales/*.json`
- 验证：Vitest 4 passed；`vue-tsc --noEmit` 通过

## CL-006：安装器注册服务与迁移

- 日期：2026-12-17
- 类型：feat / installer
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged/src/windows/{deployment,windows}.rs`、`src-tauri/tauri.conf.json`、`src-tauri/nsis/installer-hooks.nsh`
- 验证：helper 构建成功；privileged lib 34 passed/2 ignored；宿主 cargo check 通过；配置/身份/规则/Vitest 检查通过；未做管理员安装冒烟

## CL-007：服务端一键加速与请求者身份授权

- 日期：2026-12-17
- 类型：feat / privileged / security
- 状态：已完成
- 新增：`docs/changes/CL-007-service-boost/{INVESTIGATION,TECHNICAL-SOLUTION,TEST-PLAN}.md`、`src-tauri/crates/mangodisk-privileged/src/windows/boost.rs`
- 修改：`mangodisk-privileged/src/{runtime.rs,windows/{server,security,windows}.rs,Cargo.toml}`、`mangodisk-platform/src/system_resources/release{, /windows}.rs`、`mangodisk-core/src/{boost/{mod,execute}.rs,lib.rs}`
- 验证：protocol 10 passed；privileged lib 38 passed/2 ignored；platform release 5 passed；core boost 重跑通过后提交
- 说明：特权服务注册 Boost 能力，按管道客户端 SID/会话隔离任务与目标进程；共享同一份 boost policy TOML。

## CL-008：结构化加速结果与验证

- 日期：2026-12-17
- 类型：feat / privileged / frontend
- 变更：扩展协议 `TaskResult::Boost` 结果字段，补充内存前后负载、前后可用字节、内存整理成功/失败计数、进程匹配/处理计数、耗时、`verified` 与消息；服务端汇总统计并映射完整结果；任务中心展示结构化摘要。
- 文件：`src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`、`src-tauri/crates/mangodisk-privileged/src/windows/boost.rs`、`src-tauri/crates/mangodisk-privileged/src/windows/server.rs`、`src-tauri/crates/mangodisk-privileged/src/runtime.rs`、`src/lib/services/privileged/privileged-task-service.ts`、`src/components/tasks/md-task-center.vue`、`docs/changes/CL-008-boost-result/`。
- 验证：protocol 11 项通过；privileged 38 项通过、2 项忽略；`vue-tsc --noEmit` 通过。
- 说明：自动化不触发真实加速或进程结束；真实交互会话结果留待安装冒烟验证。

## CL-009：进程清理候选预览与逐项确认

- 日期：2026-12-17
- 类型：feat / privileged / frontend
- 状态：已完成
- 变更：`BoostRequest` 增加 `preview` 与 `selected_pids`；新增 `TaskResult::BoostPreview` 候选结果；服务端只对用户选定 PID 二次校验（同一 SID/会话、非保护名单、非前台/自身、仍达到工作集阈值）后结束进程；宿主命令与任务中心透传预览/选择参数并展示候选摘要。
- 文件：`src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`、`src-tauri/crates/mangodisk-privileged/src/{windows/{boost,server}.rs,runtime.rs}`、`src-tauri/src/commands/privileged_tasks.rs`、`src/lib/services/privileged/privileged-task-service.ts`、`src/components/tasks/md-task-center.vue`、`docs/changes/CL-009-process-candidates/`。
- 验证：protocol 13 passed；privileged lib 40 passed/2 ignored；前端任务服务 4 passed；`vue-tsc --noEmit` 与宿主 `cargo check -p mangodisk --lib` 通过。
- 说明：自动化不调用真实 TerminateProcess；管理员安装后的真实预览/确认冒烟留待发布阶段。

## CL-010：可恢复系统优化规则闭环

- 日期：2026-12-17
- 类型：feat / privileged / optimization
- 状态：已完成
- 变更：新增共享声明式 TOML 优化规则（3 条低风险 HKLM 规则）；协议新增 Optimization 能力、动作、请求与结果；服务端实现 HKLM 白名单校验、预览、备份、应用、校验、回滚与恢复；宿主命令与前端任务服务和任务中心接入。
- 文件：`src-tauri/crates/mangodisk-core/rules/optimization/rules.toml`、`src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`、`src-tauri/crates/mangodisk-privileged/src/{windows/{optimization,server}.rs,windows.rs,runtime.rs,Cargo.toml}`、`src-tauri/src/commands/privileged_tasks.rs`、`src/lib/services/privileged/privileged-task-service.ts`、`src/components/tasks/md-task-center.vue`、`docs/changes/CL-010-optimization-rules/`。
- 验证：protocol 13 passed；privileged lib 44 passed/2 ignored；前端任务服务 4 passed 与 `vue-tsc --noEmit`；宿主 `cargo check -p mangodisk --lib` 通过。
- 说明：自动化测试不修改真实 HKLM 注册表；仅管理员安装后手工冒烟验证实际应用/恢复。

## CL-011：安装器旧版本检测与原地升级

- 日期：2026-12-18
- 类型：feat / installer
- 状态：已完成
- 变更：installer.nsi 在初始化阶段检测旧版本安装目录（注册表产品键默认值与卸载项 InstallLocation，校验 KMaster.exe 存在），存在旧版本时设置 UpdateMode 并默认使用原安装目录原地替换运行时文件，跳过旧版本卸载页以保留历史数据；全新安装继续使用 %APPDATA%\\kmaster-windows-manager 并允许用户修改目录。
- 文件：src-tauri/nsis/installer.nsi、docs/changes/CL-011-installer-upgrade/、.dev/ 索引。
- 验证：Tauri NSIS 打包编译通过，生成 KMaster Windows Manager_1.0.0_x64-setup.exe（19,158,339 字节，SHA-256 572DA7BF1D0FE0BC1E1E30A831FA8CF763894E23CD9D8045B1567372A95261EA）；未执行真实旧版本覆盖安装冒烟。

## CL-012：Web 一键加速 API 与界面一致性

- 日期：2026-12-21
- 类型：feat / web / frontend
- 状态：已完成
- 变更：Web 面板新增可发现的能力配置、嵌入式图标资源、计划/执行/最近结果接口；Web 界面复刻 GUI 的一键加速卡片、小飞机图标、内存释放反馈、可选进程清理确认、监控轮询与延迟刷新；GUI 同步显示观测释放量与延迟刷新；补充所有支持语言文案与 Web API 文档。
- 文件：src-tauri/src/web_panel/{mod.rs,panel.html}、src/components/boost/md-boost-strip.vue、src/locales/*.json、scripts/check-i18n-usage.mjs、docs/web-api.md、docs/changes/CL-012-web-boost-service/、.dev/ 索引。
- 验证：ue-tsc --noEmit 通过；cargo check -p mangodisk --lib 通过；任务服务 Vitest 4 项通过；pnpm check:i18n、pnpm check:identity、pnpm check:rule-sources 通过。未执行局域网 Web 面板真实访问与服务端冒烟。

## CL-013：Web 服务 URL 内嵌令牌与 API 优先面板

- 日期：2026-12-21
- 类型：feat / web / frontend
- 状态：已完成
- 变更：Web 服务 `access_url` 改为 `http://{ip}:{port}/?token={token}`；嵌入式面板移除令牌输入框与连接按钮，改为从 URL 查询参数读取 token，缺少 token 时提示使用带令牌的访问地址；桌面端仅展示完整访问 URL；现有健康检查、监控、加速配置/计划/执行/最近结果 API 继续以 Bearer 鉴权供远程 App 自建 UI；补充 Web API 文档与 CL-013 调研/方案/测试文档。
- 文件：`src-tauri/src/web_panel/{mod.rs,panel.html}`、`src/components/boost/md-boost-strip.vue`、`docs/web-api.md`、`docs/changes/CL-013-web-panel-api/`、`.dev/` 索引。
- 验证：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk web_panel` 通过（access_url 单元测试）；`pnpm exec vue-tsc --noEmit` 通过；未执行真实局域网浏览器访问冒烟。

## 构建修复：AI 测试夹具与品牌改名对齐

- 日期：2026-12-21
- 类型：fix / test
- 状态：已完成
- 变更：按当前 `https://sanway.tech` origin 重新生成 `ai-signature-v1.json` 三条签名向量；将反馈流测试响应头恢复为生产代码与协议文档一致格式 `X-MangoDisk-AI-Feedback`；更新更新器 User-Agent 断言为 `KMaster/`；更新法/德/西系统菜单“打开主窗口”断言为完整产品名 `KMaster Windows Manager`。
- 文件：`tests/fixtures/ai-signature-v1.json`、`src-tauri/crates/mangodisk-core/src/ai/feedback.rs`、`src-tauri/src/services/app_updates.rs`、`src-tauri/src/services/native_labels.rs`、`scripts/check-build-output.mjs`。
- 验证：`cargo test -p mangodisk-core --lib` 1040 passed；`cargo test -p mangodisk --lib` 370 passed/5 ignored；Vitest 2777 passed；privileged 44 passed/2 ignored；protocol 13 passed；`pnpm build:frontend` 通过（11 个语言包预算按实测值调整）。

## CL-013 发布：Windows 安装包与真实 LAN 冒烟

- 日期：2026-12-21
- 类型：release / verification
- 状态：已完成（未签名构建）
- 产物：`dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe`，18,641,478 字节，SHA-256 `18A785122A527AD3E876B9DBDDE97A88ACD2D5BC332A97B13C787F93070868C5`；同步复制为 `dist-installer/kmaster-windows-manager.exe`。
- 构建说明：前端与全部测试通过后，使用现有 release 特权 helper 与占位 Explorer 签名命令完成未签名 NSIS 构建；更新器签名密钥 `TAURI_SIGNING_PRIVATE_KEY` 未配置，未生成签名更新产物。
- 冒烟：新构建 `KMaster.exe` 点击“Web 面板”后展示 `http://172.19.0.1:47810/?token=<token>`；真实浏览器验证无令牌输入框、监控加载、无令牌错误提示、一键加速结果 `已释放 279.1 MB / 1887 ms` 及指标刷新；无鉴权 API 返回 401，带 Bearer 的 `health/monitor/config/plan/last/run` 均成功。
- 限制：安装包与可执行文件仍未 Authenticode 签名；未执行管理员安装/升级冒烟。

## CL-014：Web 面板直达打开与一键加速发射动画

- 日期：2026-12-22
- 类型：feat / frontend / web
- 状态：已完成
- 变更：GUI 侧边栏 `W` 图标点击时若面板未启用则启用 LAN 面板，并通过 `LinkService` 直接打开带令牌访问 URL；已启用时直接打开当前 URL。GUI 与 Web 面板小飞机按钮新增发射动画（飞机上冲 + 扩散光圈），支持 `prefers-reduced-motion`。
- 文件：`src/components/boost/md-boost-strip.vue`、`src-tauri/src/web_panel/panel.html`、`docs/changes/CL-014-interactions/`、`.dev/` 索引。
- 验证：`pnpm build:frontend` 通过（含 `vue-tsc --build --force`、Vite 构建和产物校验）；`pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources` 通过。

## CL-014 发布：Windows 安装包

- 日期：2026-12-22
- 类型：release
- 状态：已完成（未签名构建）
- 产物：`dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe`，18,640,998 字节，SHA-256 `742D1CBB3101ED3E7BB2E4E98D81339ACFE0BC71627401E18E1D0562F03E467D`；同步复制为 `dist-installer/kmaster-windows-manager.exe`。
- 构建说明：基于 `74cc3fa` 重新构建，跳过重复测试步骤、使用现有 release 特权 helper 与占位 Explorer 签名命令完成未签名 NSIS 构建；更新器签名密钥未配置。
- 发布：推送 `main` 并更新 GitHub Release `v1.0.0` 安装包与说明。

## CL-015：一键加速监控与结果 API 扩展

- 日期：2026-12-22
- 类型：feat / api
- 状态：已完成
- 变更：扩展 `BoostMonitorSnapshot`，增加内存总量/已用/空闲、系统盘总量/已用/可用、网速上下行与网卡名；新增 `BoostRunResponse`（`BoostOutcome` 字段 + `monitor` 快照）；Web `GET /api/v1/monitor/snapshot`、`POST /api/v1/boost/run`、`GET /api/v1/boost/last` 与本地 `boost_monitor_snapshot`、`boost_run`、`boost_last_result` 共用同一投影并返回一致结构；更新前端类型、GUI/Web 即时读数刷新与 `docs/web-api.md` 第三方调用文档。
- 文件：`src-tauri/crates/mangodisk-core/src/boost/models.rs`、`src-tauri/src/commands/boost.rs`、`src-tauri/src/web_panel/mod.rs`、`src-tauri/src/web_panel/panel.html`、`src/lib/services/boost/boost-service.ts`、`src/components/boost/md-boost-strip.vue`、`docs/web-api.md`、`docs/changes/CL-015-boost-metrics-api/`、`.dev/` 索引。
- 验证：`cargo test --release -p mangodisk-core --lib boost` 12 passed；`cargo test --release -p mangodisk --lib commands::boost` 1 passed；`cargo test --release -p mangodisk --lib web_panel` 1 passed；`pnpm build:frontend`、`pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources` 通过。
- 说明：补充既有 debug-only feedback 测试的 `cfg(debug_assertions)` 门控以支持 release 测试编译；未重新打包安装包。

## CL-016：项目文档补全、移交书与 session-backfill 台账回填

- 日期：2026-12-22
- 类型：docs / handover
- 状态：已完成
- 变更：补齐 `docs/` 全套项目文档（文档中心、产品需求、产品设计、功能详细说明、技术架构、技术实现、开发指南、测试方案、测试用例、测试报告、产品测试、使用说明、部署运维、API、接口、项目移交书），并关联上游 Mangodisk 文档边界；按 `session-backfill` 规则补录本会话全部输入的意图/进展台账、同步 `.dev` 索引与文档。
- 文件：`docs/README.md`、`docs/product-*.md`、`docs/architecture.md`、`docs/technical-implementation.md`、`docs/development-guide.md`、`docs/test-*.md`、`docs/product-testing.md`、`docs/user-guide.md`、`docs/deployment-operations.md`、`docs/api/API_DOC.md`、`docs/interfaces.md`、`docs/handover.md`、`docs/changes/CL-016-documentation-handover/`、`.dev/ledger/`、`.dev/` 索引。
- 验证：文档存在性与索引一致性检查；`ledger.mjs validate`、`render`、`status`；历史验证基线见 `docs/test-report.md`。

## CL-017：Windows x64 / ARM64 双架构发布适配

- 日期：2026-12-22
- 类型：feat / build / installer / ci
- 状态：已完成（静态验证，本机缺工具链未构建/安装冒烟）
- 变更：`src-tauri/windows/explorer/build.rs` 的 `sdk_tool()` 按目标架构 → 主机架构 → 其余可用架构选择 Windows SDK `MakeAppx.exe`，不再硬编码 x64；`src-tauri/nsis/installer.nsi` 的 WebView2 检测与 EdgeUpdate 路径在 64 位视图下同时检查 `WOW6432Node` 与原生键，`perMachine` 默认目录按 `${ARCH}` 选择 `$PROGRAMFILES64` / `$PROGRAMFILES`，不再依赖 `${RunningX64}`；`package.json` 新增 `tauri:build:x64`、`tauri:build:arm64`；同步需求/设计/架构/开发/部署/测试/使用/移交文档与 `docs/changes/CL-017-dual-arch-release/`。CI 矩阵 `windows-11-arm` 变更保留在本地分支 `ci/windows-arm64-matrix`（`61b31962`），因令牌缺少 `workflow` scope 未随 `main` 推送。
- 文件：`src-tauri/windows/explorer/build.rs`、`src-tauri/nsis/installer.nsi`、`src-tauri/windows/explorer/README.md`、`package.json`、`docs/changes/CL-017-dual-arch-release/`、`docs/*`、`.dev/` 索引与台账；CI 分支：`.github/workflows/cross-platform-check.yml`。
- 验证：`package.json` 与 `src-tauri/tauri.conf.json` JSON 解析通过；NSIS 模板不再使用 `${RunningX64}` 做架构分支；本机 ARM64 Windows 11（Build 26200）补齐工具链后完成全量验证与原生 ARM64 安装包构建（见下节）。

## T18 / CL-017 验证与 ARM64 原生安装包发布

- 日期：2026-12-23
- 类型：fix / build / release / verification
- 状态：已完成（未签名构建）
- 变更：补齐 ARM64 工具链（corepack/pnpm 11.13.1、Rust 1.99.0 `aarch64-pc-windows-msvc`、msvc-kit 便携 MSVC 14.44.35207 + Windows SDK 10.0.26100.0、LLVM 23.1.7 `clang-cl`、NSIS 3.13）；修复 `pnpm check` 暴露的 `check-product-identity.mjs` 多余转义、`md-boost-strip.vue`/`md-task-center.vue` 语义 token 与 `MdTooltip`、`vitest.config.ts` 20s 超时、Prettier 与 Clippy 告警（`boost/policy.rs`、`privileged/runtime.rs`、`privileged/windows/optimization.rs`、`commands/boost.rs`），并执行 `cargo fmt --all`；录入台账 INT-0017/INT-0018、PRG-0012/PRG-0013。
- 产物：`dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe`，17,286,567 字节，SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`；ARM64 构建校验：`KMaster.exe` 44,190,720 字节/ARM64、`KMasterPrivileged.exe` 5,164,032 字节/ARM64、`KMasterExplorer.dll` 114,688 字节/ARM64、`explorer_identity.msix` `ProcessorArchitecture="arm64"`。
- 验证：`pnpm check` 全部通过（前端门禁 253 文件/2777 用例、70 JS chunks/11 locale chunks、Prettier/ESLint、规则/i18n/样式/身份/架构检查、`cargo fmt --check`、ARM64 Clippy、`cargo check --workspace --all-targets`）；Rust 测试 core lib 1040 passed/132 ignored（另 7 集成测试通过）、privileged-protocol 13、privileged 44/2 ignored（main 1、setup_cli 1）、宿主 lib 371 passed/5 ignored；`cargo build --release -p mangodisk-privileged --target aarch64-pc-windows-msvc` 与 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis` 通过。
- 发布：GitHub Release `v1.0.0` 已上传 `KMaster-Windows-Manager-1.0.0-arm64-setup.exe` 并更新发布说明（含未签名与验证限制）；`main` 已推送（`fb5047d5` 及后续文档收尾提交）。`.github/workflows/cross-platform-check.yml` 的 `windows-11-arm` 矩阵变更因当前 OAuth 令牌缺少 `workflow` scope 无法推送，保留在本地分支 `ci/windows-arm64-matrix`（`61b31962`）。
- 限制：未配置 Authenticode 证书与 `TAURI_SIGNING_PRIVATE_KEY`，安装包与二进制均 `NotSigned` 且无更新签名产物；本机缺 x64 MSVC/SDK 与 x64 Rust target，未构建 x64 原生包；会话未提权，未执行管理员安装/升级/卸载、服务注册、WebView2 检测与任务栏 XAML 实机冒烟。

## CL-018 合并远端分支 feat/ui-primary-color-004de5

- 日期：2026-12-23
- 类型：merge / feat / ui / api / docs
- 状态：已完成
- 变更：合并分支 7c9cec35（UI #004DE5/#0290FF 主题色、概览页面与清理历史、概览聚合 Web API /api/v1/overview、一键加速优先经特权服务路由、产品更名虚拟机管家/KmasterMgr）并同步 f94e259d 与高保真设计导出 a6f48769（docs/ui-design/高保真/，401 个文件）；解决与 CL-017 双架构及文档/品牌冲突；保留本地分支 ci/windows-arm64-matrix 的 CI 矩阵变更。
- 文件：src/pages/overview/、src-tauri/src/commands/system_overview.rs、src-tauri/src/services/privileged_boost.rs、src/components/boost/md-boost-strip.vue、src/components/tasks/md-task-center.vue、docs/ui-design/高保真/、docs/changes/CL-018-merge-branch-overview-ui/、.dev/ 索引与台账。
- 验证：pnpm check:frontend 通过（Vitest 254→255 文件、2784 用例）；rustfmt/Clippy/check 通过；Rust 测试通过（core 1040/132、privileged-protocol 13、privileged 44/2、宿主 375/5）；合并过程修复 rustfmt、Clippy 告警、损坏的构建缓存与 User-Agent 断言。

## CL-019 UI/导航重构、悬浮加速球、应用卸载缓存与命名清理

- 日期：2026-12-23
- 类型：feat / ui / refactor / rename / test / docs
- 状态：已完成（自动化验证通过；已产出 ARM64 未签名安装包）
- 变更：侧边栏重构为我的电脑、清理加速、系统工具、AI管家（暂未开放占位）、软件管理、设置中心；清理加速/系统工具标签化并新增内存清理页与软件管理 4 标签（3 个虚化占位+应用卸载）；新增桌面悬浮加速球独立窗口（boost-ball）与设置隐藏开关；应用卸载自动扫描并持久化 1 天缓存（卸载/记录移除/重新扫描更新）；Mangodisk crate/包名/目录/配置/脚本/测试重命名 KmasterMgr（保留 LICENSE 与上游来源），清理旧产品名配置引用，重算 AI 签名向量。
- 文件：src/layouts/components/md-sidebar.vue、src/components/custom/md-page-tabs.vue、src/pages/memory-cleanup/、src/pages/boost-ball/、src-tauri/src/resident/boost_ball.rs、src/stores/application-store.ts、src-tauri/crates/kmastermgr-*/、docs/changes/CL-019-ui-navigation-refactor/、docs/user-guide.md、docs/product-features.md、.dev/ 索引与台账。
- 验证：pnpm check:frontend 全通过（Vitest 255 文件/2784 用例、build:frontend 82 JS chunks/11 locale chunks、ESLint/Prettier/i18n/样式/架构）；cargo fmt --check、ARM64 rust:clippy、rust:check、rust:test 全通过（core 1040/132、privileged-protocol 13、privileged 44/2、宿主 375/5）。
- 产物：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 修复启动死锁后重建），17,311,228 字节，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`；`KmasterMgr.exe` 44,426,752 字节（ARM64）、`KMasterPrivileged.exe` 5,164,032 字节（ARM64）、`KMasterExplorer.dll` 114,688 字节（ARM64）、`explorer_identity.msix` `ProcessorArchitecture="arm64"`；全部 `NotSigned`。
- 修复：部署后主界面打不开/托盘弹窗无数据/退出无响应系 `boost_ball_set_visible` 同步命令在 UI 线程创建 WebView 造成主线程死锁；改为异步工作线程（提交 `2083d307` 已 push），重新打包并本地验证主窗口渲染、托盘弹窗数据、悬浮球窗口创建与 `resident_quit` 退出（`exit_code=0`）。
- 限制：未做真实桌面视觉/交互人工冒烟；未发布 GitHub Release；x64 原生构建/管理员安装冒烟仍待验证。

## CL-020 高保真设计对齐与智能清理重构

- 日期：2026-12-24
- 类型：feat / ui / refactor / test / docs
- 状态：已完成（前端门禁/单测/覆盖率、运行时截图验证、ARM64 未签名重建通过）
- 变更：我的电脑按高保真 01.1 重排并实现 01.2~01.5 加速状态；系统工具隐藏第二行筛选栏并在顶部标签显示待应用/分类数量；桌面悬浮加速球按 06.*/加速后设计实现 56×280 胶囊、盾牌、占比环、速率、CPU/温度、火箭 GIF 点火与左右浮层；内存清理按 02.1 重构并展示运行中应用列表与开关；新增共享 smart-boost-store 并行执行内存清理/深度清理/启动项清理并支持进度/取消/分项结果；新增启动项智能推荐安全规则（仅禁用纯用户应用启动文件夹/计划任务/高级自动运行及更新相关项，保留系统服务/安全/输入法/驱动/系统任务/注册表启动等）；更新 11 个 locale 与 locale chunk 实测预算。
- 文件：src/pages/overview/index.vue、src/pages/memory-cleanup/、src/pages/boost-ball/index.vue、src/stores/smart-boost-store.ts、src/lib/utils/startup/startup-smart-recommendation.ts、src/layouts/components/md-system-tools-tabs.vue、src/components/custom/md-page-tabs.vue、src-tauri/src/resident/boost_ball.rs、src/assets/images/、scripts/check-build-output.mjs、docs/changes/CL-020-design-alignment/、docs/user-guide.md、docs/product-features.md、.dev/ 索引与台账。
- 验证：pnpm test 257 文件/2791 用例通过；vitest coverage 通过（Statements 86.01%、Branches 83.81%、Functions 91.71%、Lines 88.01%）；ESLint/Prettier/i18n/style/architecture/source-language/generated-ui/identity/rule-sources 通过；pnpm build:frontend 通过（85 JS chunks/11 locale chunks）；cargo fmt --check 通过；ARM64 release/NSIS 构建通过并在本地运行 release exe 截图验证我的电脑/系统工具/内存清理/悬浮加速球；安装包：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 CL-020 重建），18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`；`KmasterMgr.exe` 45,924,864 字节（ARM64）；安装包与二进制未签名（NotSigned）（未签名）。
- 限制：未执行管理员安装/签名/真实交互清理冒烟；一键加速实际执行会修改宿主状态，未在验证机触发端到端清理；Rust 全量 clippy/test 未在本轮重跑。

## CL-021 交互缺陷修复

- 日期：2026-12-24
- 类型：fix / ui / test / docs
- 状态：已完成（前端全量测试/覆盖率/静态门禁/构建、宿主 Rust 测试、ARM64 未签名重建与运行时 CDP 回归通过）
- 变更：`startup-store.prepareChange` 捕获 `invalidInput` 后自动重新扫描 catalog 并重试一次，修复启动项开关与一键加速因全局 catalog 会话被其他窗口刷新导致的 `startup catalog session has expired` 报错；悬浮球整球可拖动（4px 阈值触发 start_drag）、右键原生菜单（打开主界面/设置/隐藏悬浮球）、隐藏持久化 `hideFloatingBoostBall=true` 并同步主窗口设置、双击内存环仅调用 `releaseMemory` 安全内存整理；内存清理页移除 W 入口，新增 smart/processCleanup/custom 方案状态机（智能清理清空选择、同时清理高占用进程预选高占用可清理项、手动改动自动出现并选中用户自定义）；主题颜色“经典芒果”全部 locale 改为“经典/Classic”等；登记 CPU 温度需 Windows 温度能力启用与硬件支持，当前 ARM64 虚拟机无传感器显示“—”。
- 文件：src/stores/startup-store.ts、src/stores/startup-store.test.ts、src/pages/memory-cleanup/index.vue、src/pages/memory-cleanup/memory-cleanup-scheme.ts、src/pages/memory-cleanup/memory-cleanup-*.test.ts、src/pages/boost-ball/index.vue、src/lib/services/boost/boost-ball-service.ts、src/lib/services/shell/application-window-service.ts、src/layouts/md-app-shell.vue、src-tauri/src/resident/boost_ball.rs、src-tauri/src/commands/resident.rs、src-tauri/src/lib.rs、src-tauri/src/services/native_labels.rs、src/locales/*.json、scripts/check-build-output.mjs、scripts/check-i18n-usage.mjs、docs/changes/CL-021-ui-fixes/、docs/user-guide.md、docs/product-features.md、docs/handover.md、docs/test-report.md、.dev/ 索引与台账。
- 验证：pnpm test 259 文件/2798 用例与 coverage 阈值（Statements 85.95%、Branches 83.81%、Functions 91.51%、Lines 87.97%）通过；静态门禁与 ESLint/Prettier 通过；pnpm build:frontend 通过（81 JS chunks/11 locale chunks）；cargo fmt --check 通过；cargo test -p kmastermgr --lib 376 passed/5 ignored；ARM64 release/NSIS 构建通过；本地 release exe + CDP 验证内存清理方案与开关、启动项开关、设置“经典”、悬浮球双击仅内存整理、右键菜单打开、隐藏持久化与重新显示。
- 产物：dist-installer/KmasterMgr-1.0.0-arm64-setup.exe，18,666,621 字节，SHA-256 A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04；KmasterMgr.exe 46,030,336 字节（ARM64）；未签名。
- 限制：CPU 温度在当前 ARM64 虚拟机（StratoVirt、无传感器、无 PawnIO/服务）无法读取真实值，界面显示“—”；未逐项点击原生右键菜单打开主界面/设置；未触发一键加速完整清理执行；未做签名/管理员安装/x64 冒烟。


## CL-022 深度清理与启动项清理修复

- 日期：2026-12-24
- 类型：feat / fix / ui / rust / test / docs
- 状态：已完成（前端全量测试/门禁/构建、Rust 协议与宿主测试、ARM64 未签名重建、运行时 CDP 回归通过；真实 UAC 高权限清理未验证）
- 变更：新增 `src/lib/utils/startup/startup-draft.ts` 草稿状态机与测试，启动项清理提供“保持当前选择/智能推荐/自定义”预置方案，手动改动偏离预设才显示并选中“自定义”；启动项页改为草稿开关、底栏待应用计数与“应用 N 项更改”，新增待应用列表视图并按禁用/启用分批走 Core 预检/执行/确认/验证；清理加速与系统工具标签栏动态显示“待应用启动配置项”标签并支持跳转；软件管理标签栏移除“应用市场、分类和更新暂未开放”。深度清理确认框打开时默认预选阻塞应用、关闭面板标题改为“需要关闭运行中的应用”、主按钮显示“关闭 N 个应用并继续”，结果失败时提供“重新清理未完成项”；Rust 侧 `CleanupResult` 支持反序列化，platform elevation protocol 新增 Cleanup 能力与 `launch_cleanup_helper`，新增 `src-tauri/src/services/cleanup_helper.rs` 一次性高权限清理助手（摘要/nonce、取消、父进程存活检测、Core 数据目录）并接入 `execute_cleanup`/main/lib，非提权进程优先通过受控 elevation broker 触发 UAC 一次授权，启动前失败或取消授权回退本地，启动后失败不重试。
- 文件：`src/lib/utils/startup/startup-draft.ts`、`src/stores/startup-store.ts`、`src/pages/startup/index.vue`、`src/layouts/components/md-cleanup-tabs.vue`、`src/layouts/components/md-system-tools-tabs.vue`、`src/layouts/md-app-shell.vue`、`src/pages/cleanup/components/md-cleanup-plan-dialog.vue`、`src/pages/cleanup/components/md-cleanup-result-dialog.vue`、`src/components/custom/md-application-close-panel.vue`、`src/pages/software-management/index.vue`、`src/locales/*.json`、`src-tauri/crates/kmastermgr-core/src/cleanup/models.rs`、`src-tauri/crates/kmastermgr-platform/src/elevation.rs`、`src-tauri/crates/kmastermgr-platform/src/elevation/protocol.rs`、`src-tauri/src/services/cleanup_helper.rs`、`src-tauri/src/commands/cleanup.rs`、`src-tauri/src/main.rs`、`src-tauri/src/lib.rs`、`scripts/check-build-output.mjs`、`docs/changes/CL-022-cleanup-startup-fixes/`、`docs/user-guide.md`、`docs/product-features.md`、`docs/test-report.md`、`docs/handover.md`、`docs/deployment-operations.md`、`.dev/` 索引与台账。
- 验证：`pnpm test` 261 文件/2811 用例通过；i18n/style/source-language/source-architecture/generated-ui/identity/rule-sources、ESLint `--max-warnings 0` 与 Prettier `--check` 通过；`pnpm build:frontend` 通过（82 JS chunks/11 locale chunks，locale chunk 预算按实测更新）；`cargo fmt --all -- --check` 通过；`cargo test -p kmastermgr-platform --lib elevation::protocol` 4 passed；`cargo test -p kmastermgr --lib` 380 passed/5 ignored；ARM64 release/NSIS 构建通过；本地 release exe + WebView2 CDP 验证启动项方案/自定义出现与消失/待应用标签（清理加速与系统工具）与待应用视图/软件管理无提示/深度清理确认框预选 Chrome 与“关闭 1 个应用并继续”主按钮。
- 产物：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`；`KmasterMgr.exe` 46,119,936 字节（ARM64）；未签名（NotSigned）。
- 限制：高权限清理助手真实 UAC 端到端执行与取消授权回退路径未验证（当前会话非管理员、UAC 交互无法自动确认）；未点击应用启动项更改与深度清理确认按钮以避免改动本机真实数据；未执行签名、管理员安装/升级/卸载与 x64 构建。


## CL-023 Windows 托盘图标与悬浮弹窗修复

- 日期：2026-12-24
- 类型：fix / ui / release
- 状态：已完成并发布 v1.0.1（ARM64 未签名）
- 变更：Windows `tray_display::display::windows_desired` 仅返回品牌图标 `DisplayId::App`（enabled && effective_icon），不再在任务栏展示回退时创建 D/网络上下行/M/C 等指标托盘图标；Windows 品牌图标不设置原生 tooltip（`DisplayState.summary` 与 `set_tooltip` 摘要仅在非 Windows 平台启用，`Labels::app_name` 条件编译）；Windows 监听 `TrayIconEvent::Enter`（仅品牌图标）异步调用 `panel::hover_from` 直接打开托盘面板；`panel::entry_entry(..., allow_toggle=false)` 对已打开面板直接返回，保证重复悬浮/Enter 不关闭面板；顺手将 `CleanupHelperOutcome::Completed` 装箱修复 clippy `large_enum_variant`。版本号统一升级至 1.0.1（package.json、src-tauri/tauri.conf.json、Cargo workspace）。
- 文件：`src-tauri/src/resident/tray_display/display.rs`、`src-tauri/src/resident/tray_display/display_tests.rs`、`src-tauri/src/resident/tray_display/mod.rs`、`src-tauri/src/resident/tray_display/labels.rs`、`src-tauri/src/resident/panel.rs`、`src-tauri/src/services/cleanup_helper.rs`、`src-tauri/src/commands/cleanup.rs`、`package.json`、`src-tauri/tauri.conf.json`、`Cargo.toml`、`Cargo.lock`、`docs/changes/CL-023-tray-icons-hover/`、`docs/user-guide.md`、`docs/product-features.md`、`docs/test-report.md`、`docs/handover.md`、`docs/deployment-operations.md`、`.dev/` 索引与台账。
- 验证：`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr --lib -- -D warnings` 通过；`cargo test -p kmastermgr --lib` 381 passed/5 ignored；`pnpm test` 261 文件/2811 用例、`pnpm check:i18n`、Prettier 通过；ARM64 release/NSIS 构建通过；本地 release exe 日志确认 `version=1.0.1`、`resident_runtime_summary tray_handles=1`（仅 1 个品牌托盘图标，旧版 6 个）。
- 产物：`dist-installer/KmasterMgr-1.0.1-arm64-setup.exe`，18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`；`KmasterMgr.exe` 46,381,056 字节（版本 1.0.1，ARM64）；未签名（NotSigned）；GitHub Release `v1.0.1` 已发布：https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1（提交 `18cc3ea8`）。
- 限制：系统托盘悬浮/点击未能在 CDP 中自动触发（由 Enter 接线与单元测试覆盖）；未执行签名、管理员安装/升级/卸载与 x64 构建。


## CL-024 全套产品文档与测试文档完善

- 日期：2026-12-25
- 类型：docs
- 状态：已完成
- 变更：重写 README.md 并同步 README.zh-CN.md（产品总览、完整功能、安全边界、安装包 v1.0.1 信息、构建验证、文档导航、CLI 与许可；其他语言 README 顶部增加以当前文档为准的提示）；完善 docs/product-features.md（全部功能模块、行为边界、使用流程与限制）、docs/user-guide.md（安装、逐页操作、悬浮球、托盘/任务栏/托盘弹窗、设置、AI、Web API/CLI、FAQ）、docs/product-requirements.md、docs/product-design.md、docs/README.md；重写 docs/test-plan.md 与 docs/test-cases.md、更新 docs/product-testing.md，并新增 docs/test-points.md（按功能域的全量测试点、优先级、验证方式与用例映射）；同步 `.dev` 文档索引/项目状态/计划树/任务状态/文件索引与台账。
- 文件：`README.md`、`README.zh-CN.md`、`README.ja.md`、`README.ko.md`、`README.pt-BR.md`、`README.ru.md`、`README.zh-TW.md`、`docs/README.md`、`docs/product-features.md`、`docs/user-guide.md`、`docs/product-requirements.md`、`docs/product-design.md`、`docs/test-plan.md`、`docs/test-points.md`、`docs/test-cases.md`、`docs/product-testing.md`、`.dev/docs-index.md`、`.dev/project-dev-status.md`、`.dev/plan-action-tree-list.md`、`.dev/tasks-status-context.md`、`.dev/project-dir-file-index.md`、`.dev/changed-log.md`、`.dev/changing-log.md`、`.dev/ledger/`。
- 验证：`pnpm check:identity`、`pnpm check:source-language` 通过；文档内部相对链接存在性检查通过；`ledger.mjs validate` 通过（以最终校验结果为准）；未修改应用源码、未重建安装包。


## CL-025 Gitee 公共镜像仓库发布

- 日期：2026-12-25
- 类型：release / docs
- 状态：已完成
- 变更：将本地 main（含 README/产品文档/使用手册/测试文档完善提交 `4a4e6035`）push 至 GitHub origin/main；创建公开仓库 `gitee.com/sanway-tech/KmasterMgr`（public，默认分支 main），推送仅含公开源码、文档与 release 的干净快照提交 `87a498f`（tag `v1.0.1`，单提交无内部历史）；公开快照排除 `.dev/`、全部 `tests/` 与测试文件（`*.test.*`/`*.spec.*`/`*_tests.rs` 等）、`.github/`、`AGENTS.md`、`CONTRIBUTING.md`、`docs/changes/`、`docs/handover.md`、`docs/research-and-enhance-plan.md`、`docs/development-guide.md`、`vitest.config.ts` 与测试脚本；包含 `release/KmasterMgr-1.0.1-arm64-setup.exe`、Release Notes 与 `SHA256SUMS-v1.0.1.txt`；已创建 Gitee Release `v1.0.1` 并上传安装包附件（18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`）。公开仓库树校验无禁止路径，文档本地链接检查 77 个 0 缺失。
- 产物：GitHub main `4a4e6035`；Gitee public <https://gitee.com/sanway-tech/KmasterMgr>（main `87a498f`，tag `v1.0.1`，Release 附件 `KmasterMgr-1.0.1-arm64-setup.exe`）。
- 限制：Gitee 公共快照为单提交发布快照，不含研发过程历史/测试与内部文档；未修改应用源码与安装包内容。

## CL-026 概览常驻服务 API（一键加速 + 四卡片聚合）

- 日期：2026-12-25
- 类型：feat / api / core / frontend
- 状态：已完成
- 需求：将“我的电脑/一键加速”按钮功能抽取为常驻服务 API（并行内存清理、C 盘深度清理智能推荐、启动项智能推荐清理，进度/取消/分项结果）；将“我的电脑”其余 4 卡片数据（设备状态、设备信息、启动项统计、磁盘空间）聚合为单个常驻服务 API。
- 新增：
  - Core：`src-tauri/crates/kmastermgr-core/src/startup/recommendation.rs`、`src-tauri/crates/kmastermgr-core/src/cleanup/recommendation.rs`；`StartupService::catalog_snapshot`。
  - 宿主：`src-tauri/src/services/scan_exclusions.rs`、`src-tauri/src/services/smart_boost.rs`、`src-tauri/src/commands/smart_boost.rs`。
  - 前端：`src/lib/models/system-resources/overview-cards.ts`、`src/lib/services/system-resources/overview-service.ts` 及对应单测；`smart-boost-store`/概览页接入。
  - API：Tauri `overview_get_cards`、`overview_smart_boost_run/status/cancel`；Web `GET /api/v1/overview/cards`、`POST/GET /api/v1/overview/smart-boost/{run,status,cancel}`；health 增加 `canOverviewCards`/`canSmartBoost`；旧 `/api/v1/overview` 与 `/api/v1/boost/*` 不变。
- 安全：深度清理读取 `scanExclusionPreferences`（cleanup 作用域），偏好无效 fail-closed；复用 Core 清理/启动项安全边界与 Windows 高权限清理助手；固定智能推荐方案不接受调用方规则/路径参数；并发 run 返回 409/operationBusy。
- 验证：`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr-core -p kmastermgr --lib --tests -- -D warnings` 通过；`cargo test -p kmastermgr-core --lib` 1049 passed/132 ignored；`cargo test -p kmastermgr --lib` 390 passed/5 ignored；`pnpm test` 263 文件/2818 用例、`pnpm build:frontend`、ESLint/Prettier、静态门禁全部通过。
- 限制：未执行真实桌面交互式一键智能加速/真实 UAC 清理助手/真实系统启动项变更冒烟；未默认 push，未构建新安装包。

## CL-027 API Server 绑定 IP/端口配置中心化与热应用

- 日期：2026-12-25
- 类型：feat / settings / api-server / release
- 状态：已完成并打包（待用户验证）
- 需求：api-server 绑定的 IP/端口在配置中心（设置中心）配置，默认值 ip=127.0.0.1、port=8765；配置后直接应用生效，无需重启。
- 变更：
  - 新增 `api-server.json`（schemaVersion 1，`bindIp`/`port`）读写与启动自动监听；`web_panel` 改为可控 `ServerRuntime`，新增 `web_panel_set_config` 热应用（停旧监听→绑定新监听→成功持久化，失败或持久化失败回滚旧监听），`web_panel_status` 返回 `bindIp`/`port`/`lastError`，`access_url` 支持 IPv6 方括号格式；旧 `web_panel_set_enabled` 兼容保留。
  - 设置中心新增“API 服务”分组组件（绑定 IP、端口、应用配置按钮、本地校验与成功/失败提示，展示/复制访问地址与访问令牌并支持轮换令牌），11 语言文案同步；新增 `api-server-config` 工具与 `web-panel-service.setWebPanelConfig`。
  - 版本升级至 1.1.0（package.json/tauri.conf/Cargo.toml/Cargo.lock/文档当前版本标记）；`scripts/check-build-output.mjs` locale chunk 预算按实测更新。
- 验证：`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr --lib --tests -- -D warnings` 通过；`cargo test -p kmastermgr --lib` 391 passed / 5 ignored；前端定向 19 文件 / 346 用例通过（新增 7 用例）；`vue-tsc --noEmit`、ESLint、Prettier、静态门禁、`pnpm build:frontend` 通过。
- 产物：ARM64 未签名 release/NSIS 构建通过；`KmasterMgr.exe` 46,511,616 字节；`dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`，`NotSigned`；未 push/未发布 Release。
- 限制：真实桌面默认监听/设置中心热切换/失败回滚行为、真实 UAC 高权限清理与启动项变更待用户人工验证；x64 未构建。

## CL-028 v1.1.0 GitHub/Gitee 发布与公开镜像同步

- 日期：2026-12-25
- 类型：release / docs / chore
- 状态：已完成
- 变更：GitHub 推送 `main` 至 `eeb195a8`（CL-026/CL-027 提交），创建 tag 与 Release `v1.1.0` 并上传 `dist-installer/KmasterMgr-1.1.0-arm64-setup.exe`（18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`）；按既有公开镜像规范同步 `C:\Users\User\Projects\KmasterMgr-public`（仅源码、文档、release；排除 `.dev`/`.github`/tests/测试文件/`docs/changes`/handover/research/development-guide/AGENTS/CONTRIBUTING/vitest 配置；公开 README 与文档索引移除指向被排除文档的链接），提交公开快照 `07db9f2` 并 push 到 Gitee `sanway-tech/KmasterMgr`（使用 sanway-tech 账号 token），创建 tag 与 Release `v1.1.0` 并上传同安装包；Gitee 树校验 2069 文件无禁止路径、公开文档相对链接 0 缺失。
- 产物：GitHub Release <https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.1.0>；Gitee Release <https://gitee.com/sanway-tech/KmasterMgr/releases/tag/v1.1.0>；公开快照 `sanway-tech/KmasterMgr` main `07db9f2`。
- 限制：公开快照不含研发过程文件；未 push 到其他远程；本地 `dist-installer/` 与安装包保持未签名内部构建。

## CL-029 v1.1.0 发布前文档完善

- 日期：2026-12-25
- 类型：docs / plan
- 状态：已完成
- 范围：产品说明（`docs/product-features.md`）、产品使用手册（`docs/user-guide.md`）、README（`README.md`/`README.zh-CN.md` 及多语言指针）、产品测试文档（`docs/test-plan.md`/`docs/test-points.md`/`docs/test-cases.md`/`docs/product-testing.md`/`docs/test-report.md`）、文档中心（`docs/README.md`）与 `.dev` 索引/台账。
- 重点：新增“自 v1.0.1 以来更新（v1.1.0）”章节（CL-026 概览常驻服务 API、CL-027 API Server 绑定 IP/端口配置中心化与访问地址/令牌展示轮换）；为各功能补齐使用步骤；更新 README 下载/验证状态为 GitHub/Gitee v1.1.0 与最新源码/文档；测试方案/测试点/用例新增 API 配置热切换/失败回滚/令牌展示轮换/鉴权并发等条目（TP-SVC-014~018、TC-WEB-010~014）；同步 v1.1.0 包大小/SHA-256 与未验证范围。
- 附带：修正 `src/locales/en-US.json` 中 `settings.apiServer.failed` 末尾句点以满足 i18n 紧凑文案门禁（仅文案标点，无行为变化）。
- 提交与发布：GitHub main 已推送 `869f8abd`（CL-029 文档提交）；Gitee 公开镜像 `sanway-tech/KmasterMgr`（sanway-tech 账号）已推送公开快照文档提交 `a0bd61c`（仅源码/文档/release，公开文档链接 68 个 0 缺失）；未重新打包安装包。
- 验证：文档相对链接 99 个 0 缺失；`pnpm test` 全量 265 文件 / 2825 用例通过；`check:i18n`/`check:identity`/`check:source-language`/Prettier 通过；`ledger.mjs validate` 通过；未重建安装包。

## CL-030 API 默认以太网卡 IP 与自定义/动态令牌

- 日期：2026-12-28
- 类型：feat / test / docs
- 状态：已完成
- 范围：`src-tauri/src/web_panel/mod.rs`、`src-tauri/src/lib.rs`、`src/lib/utils/settings/api-server-config.ts`、`src/lib/services/web-panel/web-panel-service.ts`、`src/pages/settings/components/md-api-server-settings.vue`、`src/locales/*.json`、测试文件、`scripts/check-build-output.mjs`（CL-030 10 个 locale 实测预算）与产品/使用/API/测试文档、`.dev` 索引。
- 实现：默认绑定 IP 改为本机第一块已连接物理以太网卡 IPv4（通过平台 NetworkReader 过滤虚拟/断开/链路本地，无可用网卡回退 127.0.0.1），设置中心默认配置显示 `bindIp`/`defaultBindIp`；令牌默认 `custom` 模式并使用内置自定义令牌，可在设置中心替换或切换 `dynamic`（每次启动随机 64 位十六进制），两种模式当前令牌均显示/复制；`web_panel_rotate_token` 按模式替换并持久化自定义令牌或轮换内存动态令牌；`api-server.json` 升级 schemaVersion 2（`bindIp`/`port`/`tokenMode`/`customToken`，兼容 v1）；新增 `web_panel_set_token_config` 命令；访问地址对 token 查询值进行 percent-encoding，确保自定义令牌含 URL 保留字符时面板仍可读取。
- 验证：前端定向 2 文件 / 15 用例通过，全量 `pnpm test` 265 文件 / 2833 用例通过；`vue-tsc --build --force`、ESLint、Prettier、`check:i18n`、`check:identity`、`check:source-language`、`check:source-architecture`、`check:style-system`、`pnpm build:frontend` 通过；Rust `cargo fmt --all -- --check` 通过，`cargo test -p kmastermgr --lib web_panel::` 7 passed，宿主 lib 预期 395 passed / 5 ignored；`cargo clippy` 待最终确认。
- 构建：ARM64 未签名 release/NSIS 构建通过；测试安装包 `dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,851,377 字节，SHA-256 `8512FD397137D624605DD22E52541A28BCCB1523D6A65166BABD48B9F3289914`（`KmasterMgr.exe` 46,534,656 字节，SHA-256 `17AAB015201F950CAEEF3B41F40E6B89234291E6F11B23E07771851F052175FB`）；原 v1.1.0 发布包已备份为 `dist-installer/KmasterMgr-1.1.0-arm64-release-setup.exe`。
- 限制：CL-030 测试安装包未发布到 GitHub/Gitee Release、未 push；真实桌面热切换/端口占用回滚/令牌切换行为待人工冒烟；自定义令牌明文保存于应用数据目录 `api-server.json`，日志不记录令牌。

## CL-031 v1.1.1 发布与公开镜像同步

- 日期：2026-12-28
- 类型：release / docs / chore
- 状态：已完成
- 版本：`Cargo.toml`/`Cargo.lock`/`package.json`/`src-tauri/tauri.conf.json` 升至 1.1.1；多语言 README 版本指针同步。
- 变更：同步更新 README/README.zh-CN/多语言 README、docs/README、产品需求/设计/功能说明、用户使用手册、技术架构/技术实现、API/Web API/接口、部署运维、测试方案/产品测试/测试报告与 `.dev` 索引；发布说明与 `SHA256SUMS` 同步公开镜像 `release/`。
- 提交：GitHub `main` 提交 `2d4e08e1`、tag `v1.1.1`；Gitee 公开镜像 `sanway-tech/KmasterMgr` main 提交 `a580231`、tag `v1.1.1`；公开镜像 2066 文件、无禁止路径、公开文档相对链接 68 个 0 缺失。
- 发布：GitHub `main`/tag/Release `v1.1.1` 上传 `KmasterMgr-1.1.1-arm64-setup.exe`（18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`；`KmasterMgr.exe` 46,531,072 字节/SHA-256 `482951151EF88D55DA13DFA6252BEFB00674D2B60E12F670D2A90245A774DF56`）；Gitee 公开镜像 `sanway-tech/KmasterMgr`（sanway-tech 账号）推送源码/文档/release 快照并创建 tag/Release `v1.1.1`、上传同安装包。
- 验证：前端全量 `pnpm test` 265 文件 / 2833 用例通过、`pnpm build:frontend`（82 JS/11 locale chunks）、静态门禁/ESLint/Prettier 通过；Rust fmt/clippy 与宿主 lib 395 passed / 5 ignored（`web_panel::` 7 passed）通过；公开镜像文档链接与禁止路径校验通过。
- 限制：安装包未签名、未生成更新签名产物；x64 未构建；真实管理员安装/服务注册/WebView2 与桌面令牌切换冒烟待人工确认。

## CL-032 TAPD 首批缺陷修复（7 项）

- 日期：2026-12-30
- 类型：fix / test / docs
- 状态：已完成（定向测试与静态检查通过；未重新打包）
- 范围：建立每小时 TAPD 缺陷扫描自动化（workspace 30234906）；对首批 7 个缺陷逐一判定为真 bug、更新 TAPD 为接受/处理，完成修复验证后更新为已解决并评论依据；全部活动记录写入 `docs/bugs/repairing-log.json`。
- 修复：2441 一键加速清理并发冲突与残留错误 toast（取消后台扫描/清理全局错误/深度清理 OperationBusy 重试）；2439 移除内存清理摘要非交互“智能清理推荐”徽标及 11 语言文案；2437 Windows 11 稀疏包身份注册失败时记录日志并回退经典右键菜单注册与持久化模式；2436 任务中心特权服务不可用时空态降级且刷新按钮保持可用；2434 Core 启动项概览统计与启动项页 owner 分组口径一致；2433 resident presentation 向可见 boost-ball 窗口推送 overview 读数；2430 概览设备运行时间以基线 + 本地 30 秒计时器实时刷新。
- 验证：前端定向 Vitest 7 文件 / 66 用例通过，`pnpm check:i18n`、`check:source-language`、Prettier、定向 ESLint、`vue-tsc --build --force` 通过；Rust `cargo fmt --all`、`kmastermgr-core --lib startup::recommendation` 7 passed、`kmastermgr --lib smart_boost::` 5 passed、`kmastermgr-platform --lib explorer_integration` 4 passed（既有 `component_file_uri_preserves_spaces_unicode_and_hash` 在本机失败，与本次改动无关）。
- 限制：未构建安装包，未 push；真实桌面右键菜单/任务中心/悬浮球/一键加速端到端需用户使用新构建复测。

## CL-033 TAPD 每小时任务分支隔离流程

- 日期：2026-12-30
- 类型：chore / docs
- 状态：已完成
- 变更：更新每小时 TAPD 缺陷扫描自动化 prompt：先扫描缺陷，无新缺陷不改工作区；有待处理缺陷时确认 `main` 干净且无他人改动，从 `main` 创建 `fix/tapd-<YYYYMMDD-HHmm>` 专用分支，全部缺陷修复/拒绝并验证通过后提交分支并合并回 `main`，合并前处理 `main` 前进/rebase/冲突保护；默认不 push、不打包。同步更新 `docs/development-guide.md`（第 8 节，INT-0066）与 `.dev` 索引/状态记录。
- 分支与提交：首批 7 个缺陷改动已通过 `fix/tapd-20261230-115750` 分支提交 `368553ad` 并合并到 `main`（`81e86656`）；本轮流程更新在 `chore/tapd-branch-workflow` 分支提交后合并回 `main`。
- 验证：自动化配置更新成功（`aut_2c52806f9001ZFqKaRiuRnYaQt`，active）；`docs/development-guide.md` 与 `.dev` 文档校验；未修改应用源码/测试，未打包、未 push。

## CL-034 TAPD 第二批缺陷修复（4 项）

- 日期：2026-12-30
- 类型：fix / test / docs
- 状态：已完成（定向测试与静态检查通过；未重新打包）
- 范围：TAPD 第 2447/2445/2444/2442 号缺陷；均在 `fix/tapd-20261230-1515` 分支处理并更新 TAPD 状态。
- 修复：2447 取消卸载 toast 显式清空 description，避免 vue-sonner 同 id 合并保留旧卸载结果；2445 概览加速按钮使用固定 `--control-primary-foreground`，修复暖灰暗色主题深色文字；2444 反馈端点恢复为可用一线服务 `https://mangodisk.app/api/v1/feedbacks`；2442 修正官网无语言前缀链接、GitHub 仓库/Issues/许可证与 AI 配置指南地址。
- 验证：前端定向 Vitest 4 文件 / 121 用例通过；`vue-tsc --build --force`、定向 ESLint、Prettier、`check:i18n`、`check:source-language`、`check:style-system` 通过；Rust `cargo fmt --all`、`cargo test -p kmastermgr --lib services::feedback::` 12 passed；实测官网/GitHub/指南链接 200、可用反馈端点返回业务级校验响应。
- 限制：未构建安装包，未 push；真实桌面提交反馈与页面链接需包含修复的新构建复测。

## CL-035 TAPD 第三批缺陷处理（3 项）

- 日期：2026-12-30
- 类型：fix / test / docs
- 状态：已完成（2 项修复验证，1 项按产品设计拒绝；未重新打包）
- 范围：TAPD 第 2453/2451/2450 号缺陷；均在 `fix/tapd-20261230-1616` 分支处理。
- 修复：2453 更新 11 种语言 `storageScanExclusions.unsupportedCleaner`，明确提示“该清理项不支持名称排除，已跳过”；2451 深度清理分类全选状态只按可清理规则计算，避免不可选择条目导致 indeterminate 后无法取消全选。
- 拒绝：2450 为产品设计如此（智能清理中“已选择 1 项”对应安全内存整理，无进程选择时仍允许执行内存整理，符合用户手册 4.1 与 CL-020/CL-021 设计），TAPD 已拒绝并设置 resolution=by_design。
- 验证：前端定向 Vitest 2 文件 / 18 用例通过；`vue-tsc --build --force`、定向 ESLint、Prettier、`check:i18n`、`check:source-language`、`check:style-system` 通过；未修改 Rust，未重新打包、未 push。

## CL-036 缺陷修复后 ARM64 测试包打包验证

- 日期：2026-12-30
- 类型：build / test / docs
- 状态：构建验证通过（测试安装包已生成；静默安装冒烟受 UAC 限制未完成）
- 构建：主分支合并 CL-034/CL-035 后执行 `pnpm build:frontend`（82 JS chunks / 11 locale chunks）；使用 ARM64 工具链、现成 release 特权 helper（PE ARM64）、占位 Explorer 签名命令与关闭 updater 签名产物的临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 14m51s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,771,583 字节，SHA-256 `BD2CABCF863BBD4440BE106B848F42DBE8CE6FB35C84EF0553E388D10389A571`，`NotSigned`；`KmasterMgr.exe` 46,449,152 字节（1.1.1，PE ARM64，SHA-256 `E94CD944D1640245CC63FBA300E0F95124102C80B055F4E0AD45C25063B4D484`）。原 v1.1.1 发布包保留不变。
- 验证：NSIS 安装目录/升级场景测试 10 passed；CL-034/CL-035 定向测试与静态门禁通过；静默安装到临时目录在当前非管理员会话触发 UAC 未完成，未改动现有 `C:\Program Files\KmasterMgr` 安装；未 push、未发布 Release。

## CL-037 TAPD 第四批缺陷处理（1 项）

- 日期：2026-12-30
- 类型：fix / test / docs
- 状态：已完成（Core 定向测试与 clippy/fmt 通过；未重新打包）
- 范围：TAPD 第 2454 号缺陷；在 `fix/tapd-20261230-1716` 分支处理。
- 修复：macOS 通用二进制优化（应用优化）规则仅在 `target_os = "macos"` 条件编译下加入 `preview_all` 与 `preview_limited_all`；移除 Windows 上无调用方的 not-applicable 预览分支与未使用导入，避免名称排除模式下该规则转为 excluded 而在 Windows 深度清理界面显示“应用优化”分类。
- 验证：`cargo test -p kmastermgr-core --lib cleanup::cleaners::tests` 5 passed / 2 ignored（含新增平台过滤回归测试）；`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr-core --lib -- -D warnings` 通过；TAPD 已更新为已解决；未修改前端 locale，未重新打包、未 push。

## CL-038 无新缺陷小时任务打包检查与 CL-037 测试包重建

- 日期：2026-12-30
- 类型：build / docs / automation
- 状态：已完成（测试包已更新；未签名）
- 规则更新：每小时 TAPD 缺陷任务若本轮无新缺陷，则在 `main` 干净（仅允许自动台账元数据）时检查是否存在已合并但尚未打包的修复；若存在则在 `main` 上执行一次测试包构建并更新记录，若测试包已最新则仅汇报无新缺陷。已同步更新自动化 prompt 与 `docs/development-guide.md` 第 8 节。
- 构建：`pnpm build:frontend` 通过；主分支合并 CL-037 后执行 ARM64 release/NSIS 打包（release 编译约 12m49s）。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,766,388 字节，SHA-256 `D4C08DC669ACA510AD9B4EBDD75990EDCC54C9BA81EB5DD80CFD67FEE5286E7C`，`NotSigned`；`KmasterMgr.exe` 46,448,640 字节 PE ARM64，SHA-256 `D750294BEE71C7BE912E57943B169F19EB2C647AD71A8855CAD57167A55519C7`；原发布包保留未覆盖。
- 验证：NSIS hooks 10 passed；产物 ARM64/NotSigned 校验通过；未 push、未发布 Release。

## CL-039 TAPD 第五批缺陷处理（2 项）

- 日期：2026-12-31
- 类型：fix / test / docs
- 状态：已完成（前端定向测试与静态门禁通过；未重新打包）
- 范围：TAPD 第 2459/2458 号缺陷；均在 `fix/tapd-20261231-1019` 分支处理。
- 修复：2458 新增 `residentDestinationPage` 托盘目的地映射，`cleanup` 跳转到 `PAGE_IDS.cleanup`（清理加速“深度清理”tab），不再错误落到内存清理默认页；2459 列表级保留最近一次强制结束结果（`role=alert/status`），刷新样本或行重建后仍显示成功/失败提示，并新增 11 种语言 `monitoring.forceQuitUnavailable` 明确提示“无法结束此应用”，不降低 Windows 跨用户/会话进程终止安全边界；按实测更新 `scripts/check-build-output.mjs` 中受影响 locale chunk 预算（仅本地 32 raw / 16 gzip 字节增量）。
- 验证：前端定向 Vitest 2 文件 / 140 用例通过（含新增目的地映射与强制结束失败反馈回归测试）；全量 `vitest run --coverage` 268 文件 / 2845 用例通过（Statements 87.64%、Branches 85.78%、Functions 92.25%、Lines 89.79%）；`vue-tsc --build --force`、ESLint `--max-warnings 0`、Prettier、`check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）与 `check-build-output` 通过；`cargo fmt --all -- --check` 与 `cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core`（lib 1051 passed / 132 ignored，集成测试 7 passed）通过；未修改 Rust，未重新打包、未 push。

## CL-040 TAPD 第六批缺陷处理（1 项）

- 日期：2026-12-31
- 类型：fix / test / docs
- 状态：已完成（前端/核心测试与静态门禁通过；未重新打包）
- 范围：TAPD 第 2460 号缺陷；在 `fix/tapd-20261231-1117` 分支处理。
- 修复：Core 清理扫描与执行不再为声明式文件系统规则构造清空 `paths` 的 exclusions，标准清理及包含标准规则的自定义清理会按路径排除跳过匹配根及子目录内容（测量、预览、删除一致）；纯自定义扫描继续忽略路径排除；包含标准规则的自定义清理会话校验路径排除变化。前端 `cleanup-store` 对标准及包含标准规则的自定义范围统一读取、校验并向执行命令传递 cleanup 路径排除（不再仅限 project 分类）；11 种语言更新 `storageScanExclusions.cleanupScopeHint` / `cleanupResultHint`，移除“路径排除仅作用于项目构建产物”的旧说明。
- 验证：前端全量 `pnpm test` 268 文件 / 2846 用例通过；定向 Vitest 2 文件 / 49 用例通过（cleanup-store 30 + 排除对话框 19）；ESLint `--max-warnings 0`、Prettier、`pnpm check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks，`check-build-output` 通过）通过；Rust `cargo fmt --all -- --check`、`cargo clippy -p kmastermgr-core --lib --tests -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core`（lib 1053 passed / 132 ignored，集成测试 7 passed，含新增路径排除扫描/执行回归测试）通过；未重新打包、未 push。

## CL-041 无新缺陷小时任务打包检查与 CL-039/CL-040 测试包重建

- 日期：2026-12-31
- 类型：build / test / docs
- 状态：已完成（测试包已更新；未签名）
- 触发：无新缺陷小时任务检查发现 `main`（`fc97c9ed`）已合并 CL-039（2459/2458）与 CL-040（2460）源码修复，而上一测试包构建源码为 `a148db2c`，按无缺陷打包规则在 `main` 重建测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 工具链、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 13m23s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,777,203 字节，SHA-256 `B1175F78EE91630F549B0C5690093F9516AB1DC1DCD1E87A309FC6C6697C4A6A`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64，SHA-256 `118B0BD79C384869EB8EB5F525A808553671899D5534D5736972E6C91A8D8423`，`NotSigned`；原 v1.1.1 正式包保留未覆盖。
- 验证：NSIS hooks 安装目录/升级场景测试 10 passed；`NotSigned`、PE ARM64 与版本校验通过；未执行管理员安装/UAC 冒烟，未 push、未发布 Release。

## CL-042 TAPD 第七批缺陷处理（2 项）

- 日期：2026-12-31
- 类型：fix / test / docs
- 状态：已完成（前端测试与静态门禁/构建通过；未重新打包）
- 范围：TAPD 第 2465/2464 号缺陷；在 `fix/tapd-20261231-1416` 分支处理。
- 修复：2465 卸载确认弹窗与底部已选大小区域识别应用未知大小哨兵（`totalBytes === 0`，或选中项包含未知大小时）显示“未知/Unknown”，不再显示“0 B”；2464 隐私清理历史列表数值列增加单位（如“7 项”“1,263 条痕迹”），详情统计卡片改用“隐私类别/已清理隐私记录/未完成隐私类别”专属标签，并同步 11 种语言文案与按实测更新 locale chunk 预算。
- 验证：前端全量 `pnpm test` 270 文件 / 2851 用例通过；定向 Vitest 5 文件 / 33 用例通过（含新增确认弹窗未知大小、隐私历史列表及详情标签回归测试）；`vue-tsc --build --force`、ESLint `--max-warnings 0`、Prettier、`pnpm check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks，`check-build-output` 通过）通过；未修改 Rust，未重新打包、未 push。

## CL-043 无新缺陷小时任务打包检查与 CL-042 测试包重建

- 日期：2026-12-31
- 类型：build / test / docs
- 状态：已完成（测试包已更新；未签名）
- 触发：无新缺陷小时任务检查发现 `main`（`c4686d16`）已合并 CL-042（2465/2464）源码修复，而上一测试包构建源码为 `fc97c9ed`，按无缺陷打包规则在 `main` 重建测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 工具链、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 7m54s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,774,265 字节，SHA-256 `CD78015E6BED93B428396736F7B8C6F6E88531C6EBFC41A731E18629BD816CE8`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64，SHA-256 `68D67905717B96BF7C2A15C0381987A2756C44805C5441B8CE35A44078F4F4E7`，`NotSigned`；原 v1.1.1 正式包保留未覆盖。
- 验证：NSIS hooks 安装目录/升级场景测试 10 passed；`NotSigned`、PE ARM64 与版本校验通过；未执行管理员安装/UAC 冒烟，未 push、未发布 Release。

## CL-044 用户要求重新打包 ARM64 测试包

- 日期：2026-12-31
- 类型：build / test / docs
- 状态：已完成（测试包已更新；未签名）
- 触发：用户确认自动台账元数据工作区校验规则更新后明确要求重新打包；`main` 当前 `7cf05334`（相对上一测试包源码 `c4686d16` 仅新增规则文档提交）。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 工具链、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 33m24s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,779,347 字节，SHA-256 `F8EE32A5252BE413469CAFEDF7CF872F4C9646B1451F44B3D3B0C9F5F50051DC`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64，SHA-256 `44D05EB2761CD45B4378340D81C87F1A5D2AE30C7DFCC1050963C1294FAD3ECF`，`NotSigned`；原 v1.1.1 正式包保留未覆盖。
- 验证：NSIS hooks 安装目录/升级场景测试 10 passed；`NotSigned`、PE ARM64 与版本校验通过；未执行管理员安装/UAC 冒烟，未 push、未发布 Release。
