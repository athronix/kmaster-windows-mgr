# 虚拟机管家 测试方案

- 版本：v1.1.1
- 更新：2026-12-28
- 关联：[测试点](test-points.md) · [测试用例](test-cases.md) · [产品测试说明](product-testing.md) · [测试报告](test-report.md) · [产品功能详细说明](product-features.md) · [使用手册](user-guide.md)

## 1. 测试目标

验证虚拟机管家（KmasterMgr）v1.1.1 在产品声明范围内的功能正确性、安全边界、数据一致性、多语言与发布产物一致性：

1. 导航、我的电脑、清理加速（7 个标签）、系统工具、软件管理、设置中心、悬浮加速球、托盘/任务栏/悬浮监控、AI 解读、操作历史/任务中心均可正常使用。
2. 高危操作（清理、完全删除、卸载、启动项修改、系统优化/维护）具备只读预览/确认/取消/验证/历史记录与安全边界。
3. 深度清理关闭应用、高权限清理助手、启动项草稿方案与待应用标签、Windows 托盘仅品牌图标与悬浮弹窗等 CL-020~CL-023 行为符合需求；自 v1.0.1 以来的 CL-026 概览常驻服务 API（一键加速/4 卡片聚合）、CL-027 API Server 绑定配置/令牌展示与 CL-030 默认第一以太网卡 IP/自定义与动态令牌行为符合需求。
4. 一键智能加速与 Web/本地 boost/概览常驻服务 API 语义清晰、结果一致、不伪造收益；旧 `/api/v1/overview` 与 `/api/v1/boost/*` 保持兼容。
5. 高权限服务协议 v2、请求者隔离、能力白名单、Web API 鉴权与错误处理正确；API Server 无配置时默认绑定本机第一块已连接物理以太网卡 IPv4（无可用网卡回退 `127.0.0.1`）与端口 `8765` 自动监听，设置中心配置绑定 IP/端口后立即热应用（失败回滚）；默认自定义令牌可替换/持久化、可切换动态令牌，当前访问地址/令牌可复制与轮换。
6. 构建门禁、ARM64 安装包/Release 资产大小与 SHA-256、文档/台账一致；未验证范围如实记录。

## 2. 测试范围

### 2.1 范围内

- 桌面 UI：全部页面、组件、状态与交互（Windows 主验证环境）。
- Rust Core：清理规则与执行、启动项、存储分析、重复文件、应用卸载、文件系统安全、监控投影、历史/报告。
- Rust Platform：Windows 监控、系统维护/优化、elevation cleanup helper、Explorer 集成、WebView2 检测、启动项/进程/服务操作边界。
- Tauri 适配层：命令、事件、窗口、托盘/任务栏/悬浮窗/悬浮加速球、设置中心 API 服务（默认以太网卡绑定 IP/端口、令牌模式/自定义令牌、访问地址/令牌复制、轮换）、Web 面板/API。
- 构建与发布：静态门禁、前端测试/覆盖率/构建预算、Rust fmt/clippy/check/test、ARM64 NSIS 构建与哈希校验。
- 文档与台账：README、docs 全套、`.dev` 索引/计划树/台账。

### 2.2 本轮未覆盖或受环境限制

- Authenticode 签名、Tauri 更新签名/在线更新发布链路、代码签名校验。
- 管理员安装/升级/卸载、服务真实注册/升级/卸载、WebView2 真实安装检测。
- 真实 UAC 弹窗确认后的高权限深度清理成功路径与取消授权回退路径（当前会话非管理员，UAC 交互无法自动化；由 helper fail-closed 单测与代码路径覆盖）。
- 真实物理机系统托盘悬浮（Enter）/点击交互（由 TrayIconEvent 接线、单元测试与运行时日志 `tray_handles=1` 覆盖；CDP 无法触发系统托盘事件）。
- x64 原生构建、macOS/Linux 目标发布与实机验收；ARM64 虚拟机无 CPU 温度传感器。
- 真实清理/启动项写入等破坏性宿主操作（测试使用只读扫描、临时隔离数据或取消确认，避免修改宿主状态）。
- CL-026 一键智能加速真实桌面交互执行（含真实 UAC 高权限清理助手/真实系统启动项变更）、CL-027/CL-030 设置中心热切换/端口占用回滚/令牌模式切换与自定义令牌保存的真实网络行为（由服务层/Core 单测、前端定向测试与代码路径覆盖，待人工桌面冒烟补充结论）。

## 3. 测试分层与工具

| 层级 | 范围 | 工具/命令 | 通过标准 |
|------|------|-----------|----------|
| 静态门禁 | 规则源、源码语言、生成 UI 边界、产品身份、i18n、样式系统、源码架构 | `pnpm check:rule-sources`、`check:source-language`、`check:generated-ui`、`check:identity`、`check:i18n`、`check:style-system`、`check:source-architecture` | 全部退出码 0 |
| 前端类型/构建 | Vue/TS 类型、Vite 生产构建、chunk 预算 | `pnpm exec vue-tsc --build --force`、`pnpm build:frontend` | 类型无错；chunk/locale 在预算内 |
| 前端单元/组件 | 工具函数、Pinia Store、组件、服务与本地化 | `pnpm test`、`pnpm test:coverage`（Vitest） | 全部通过；当前基线 265 文件 / 2833 用例（CL-026 全量 263/2818；CL-027 新增 2 文件/7 用例；CL-030 修改 API 配置/设置组件测试新增 7 用例） |
| Core 单测 | 规则解析/扫描/清理安全、大文件/重复/空间分析、应用/启动项/隐私/监控/boost/AI | `cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib` | 全部通过；忽略项限于真实环境/凭据（当前记录 1049 passed / 132 ignored） |
| Platform/协议/服务 | elevation helper、协议 v2 编解码与校验、任务运行时/能力/隔离/优化规则 | `cargo test -p kmastermgr-platform --lib`、`cargo test -p kmastermgr-privileged-protocol --lib`、`cargo test -p kmastermgr-privileged --lib` | 通过；协议 13、服务 44 passed / 2 ignored（依赖本机签名/PawnIO 的项忽略并说明） |
| 宿主单测 | Tauri 命令、监控投影、Web 面板、清理 helper、托盘/面板/悬浮球逻辑 | `cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib` | 全部通过；当前 395 passed / 5 ignored（CL-030 web_panel 新增 4 项） |
| Rust 静态检查 | 格式、Clippy、全 workspace 检查 | `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo check --workspace --all-targets` | 无错误/告警（ARM64 环境使用 clang-cl 配置） |
| 运行时交互 | release exe + WebView2 CDP：页面/弹窗/状态/标签/日志 | 本地 ARM64 release exe + CDP/日志（见测试报告） | 交互与日志符合预期 |
| 系统与集成 | 真实托盘/悬浮球/任务栏、Web API/curl、特权服务双会话、安装升级 | 手工 + 工具（浏览器/curl/PowerShell/安装器） | 关键路径通过或如实记录未验证 |
| 发布校验 | 安装包文件名/大小/SHA-256、Release 资产/说明与 Gitee 公开镜像 | `Get-FileHash`、`gh release view v1.1.1`、Gitee Release/仓库文件校验 | 本地/远端一致；公开镜像仅源码/文档/release；限制说明完整 |

## 4. 测试环境

| 环境 | 配置 |
|------|------|
| 当前自动化/运行时环境 | Windows 11 家庭 ARM64 Build 26200；Node.js 24，pnpm 11.13.1（corepack）；Rust 1.99（`aarch64-pc-windows-msvc`，rustfmt/clippy）；便携 MSVC 14.44.35207 + Windows SDK 10.0.26100 + LLVM `clang-cl`；NSIS 3.13；WebView2；低内存使用 `CARGO_BUILD_JOBS=1/2` |
| 构建占位 | `KMASTERMGR_EXPLORER_SIGN_COMMAND='["node","-e","0","{file}"]'`（仅内部未签名构建；不得用于正式签名发布） |
| 运行时验证 | release exe（`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe`）+ `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`；日志 `%LOCALAPPDATA%\tech.sanway.kmaster\logs\KmasterMgr.log` |
| Web/API 冒烟 | 默认第一块以太网卡 IPv4/回退 `127.0.0.1` + `8765`、设置中心配置绑定 IP/端口立即热应用、自定义/动态令牌与轮换、带 token URL、curl/浏览器 |
| 安装/升级（待补） | 干净 Windows 10/11 VM（管理员/标准用户双场景、旧版本安装目录、ARM64 WebView2 注册表） |
| 特权服务（待补） | 管理员安装服务 + 管理员/普通用户双会话，验证 SID/会话隔离与优化规则备份/恢复 |
| 测试数据原则 | 清理/删除/卸载/启动项写入优先使用临时隔离目录/测试夹具或取消确认；不提交原始机器日志、私有路径或凭据 |

## 5. 测试设计与优先级

- 测试点全集见 [test-points.md](test-points.md)，按模块与风险划分；P0 为发布必过，P1 为主要功能/回归重点，P2 为次要体验/兼容项。
- 测试用例见 [test-cases.md](test-cases.md)，每条包含前置条件、操作步骤与预期结果；可按 `TC-*` 与测试点对应执行。
- 风险优先策略：
  1. 数据安全与安全边界（受保护路径/进程、reparse point、确认/取消、提权校验、token 鉴权、日志脱敏）。
  2. 核心流程（深度清理关闭应用/高权限助手、启动项草稿方案/待应用标签/分批应用、一键智能加速、应用卸载、系统优化/维护）。
  3. 状态一致性与降级（启动项 catalog 过期、UAC 取消、任务栏显示不可用、监控空值、服务不可用）。
  4. 国际化/构建预算/发布产物与文档一致性。

## 6. 自动化命令清单

```sh
# 前端静态门禁（按需单独执行）
pnpm check:rule-sources
pnpm check:source-language
pnpm check:generated-ui
pnpm check:identity
pnpm check:i18n
pnpm check:style-system
pnpm check:source-architecture

# 前端测试、覆盖率与生产构建
pnpm test
pnpm test:coverage
pnpm build:frontend

# 前端 lint / 格式
pnpm lint
pnpm format:check

# Rust 检查与测试（ARM64 环境变量见部署运维文档）
cargo fmt --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-platform --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-privileged-protocol --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-privileged --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib

# 全量门禁（提交/发布前）
pnpm check

# 安装包构建（ARM64，内部未签名配置）
pnpm tauri:build:arm64

# 产物与发布核对
Get-FileHash dist-installer/KmasterMgr-1.1.1-arm64-setup.exe -Algorithm SHA256
gh release view v1.1.1 --json tagName,name,url,isDraft,isPrerelease,assets
# Gitee Release：https://gitee.com/sanway-tech/KmasterMgr/releases/tag/v1.1.1
# 公开镜像仓库：https://gitee.com/sanway-tech/KmasterMgr（sanway-tech 账号，仅源码/文档/release）

# 台账校验
node "<plugin_root>/scripts/ledger.mjs" validate --project .
```

## 7. 手工/运行时测试方法

### 7.1 运行时 CDP 验证

1. 关闭已运行的 `KmasterMgr.exe`（避免单实例拦截）。
2. 设置 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222 --remote-allow-origins=*`，启动本地 release exe。
3. 通过 `http://127.0.0.1:9222/json` 获取主窗口/托盘弹窗页面 WebSocket，执行点击/输入/读取 DOM 并断言文本、开关状态、弹窗标题与按钮。
4. 验证结束后退出测试进程；不点击会修改宿主真实数据的最终执行按钮（如应用启动项更改、确认深度清理），除非在隔离测试环境。

### 7.2 日志验证

- 观察 `KmasterMgr.log` 中关键字段：`application_started version=... architecture=...`、`resident_taskbar_state ...`、`resident_runtime_summary ... tray_handles=...`、`resident_panel_*`、清理/启动项操作结果与失败原因；验证无会话过期/权限崩溃未处理错误。

### 7.3 安装/升级/服务（待补环境）

- 干净 Windows VM 上验证全新安装、旧版检测原地升级、保留历史数据、服务注册/启动、卸载清理、ARM64 WebView2 检测；管理员/标准用户分别验证权限提示与降级路径。

### 7.4 API Server 配置与令牌手工验证（v1.1.1 + CL-030）

1. 清空 `api-server.json` 后启动应用，在“设置中心 → API 服务”确认默认绑定 IP 为本机第一块已连接物理以太网卡 IPv4（本机为 `172.16.100.2`；无可用网卡回退 `127.0.0.1`）、端口 `8765`，默认令牌模式为“自定义令牌”且内置默认令牌显示在“访问令牌/自定义令牌”中；使用组内“访问地址”打开 Web 面板；复制“访问令牌”，在 PowerShell 中用带引号赋值（`$TOKEN = "..."`）执行健康检查、`GET /api/v1/overview/cards` 与 `POST /api/v1/overview/smart-boost/run`。
2. 修改端口/绑定 IP 并点击“应用配置”：确认提示“已立即生效，无需重启应用”、旧地址停止、新地址可访问、无需重启应用；重启应用后读取 `api-server.json`（schemaVersion 2）恢复配置。
3. 占用目标端口后再次应用配置或修改为非法 IP/端口：确认显示本地化错误、草稿保留、旧监听仍可用；非法值不调用后端。
4. 输入新自定义令牌并点击“应用令牌”，确认立即生效无需重启、旧令牌 401、新令牌 200、重启后仍保留；切换“动态令牌”并应用，确认展示新的动态令牌、旧令牌 401、重启后仍为动态模式且动态令牌重新生成；切回自定义模式恢复已保存自定义令牌。
5. 在自定义与动态模式下分别点击“轮换令牌”：确认页面令牌与访问地址更新、旧 token 请求返回 401、新 token 可访问；自定义模式轮换后的新令牌重启保留，动态令牌仅内存不落盘；检查日志无 token 记录。
6. 输入空/含空格/超长自定义令牌点击“应用令牌”：确认本地提示且不调用后端；模拟保存失败确认错误提示、草稿保留且当前令牌不变。

## 8. 进入与退出准则

### 进入准则

- 需求/变更方案与影响范围明确，文档/界面文案一致；
- 开发自测与受影响域定向测试通过，无阻塞构建错误；
- 测试数据与环境准备就绪（必要时使用隔离环境/取消破坏性最终确认）。

### 退出准则（发布门禁）

1. P0 用例/测试点全部通过（或仅剩明确记录且经评审接受的未验证范围）。
2. 静态门禁、前端测试/构建、Rust fmt/clippy/check/test 通过；核心清理/启动项/提权/API 契约有自动化或运行时验证证据。
3. 核心用户路径（启动、导航、我的电脑、内存清理、深度清理确认、启动项方案/待应用、系统工具、软件管理页、托盘/悬浮球/显示设置、设置中心）手动/CDP 冒烟通过。
4. ARM64 安装包生成且大小/SHA-256 与 Release 资产一致；未签名与架构/冒烟限制写入测试报告和 Release Notes。
5. `docs/` 全套文档（README、产品功能、使用手册、测试方案/点/用例/报告、产品测试说明）与 `.dev` 索引/台账同步。
6. 无未处理的 P0/P1 缺陷；P2/P3 记录并在发布说明中如实标注。

## 9. 缺陷管理与记录

| 级别 | 定义 | 示例 | 处置 |
|------|------|------|------|
| P0 | 数据丢失/安全越权/无法启动/核心流程不可用 | 清理误删、未鉴权 API 可执行加速、安装失败、启动死锁 | 阻塞发布，立即修复并回归 |
| P1 | 主要功能错误/明显体验回归 | 加速结果缺失、启动项方案错误、待应用标签不出现、卸载失败、升级丢配置 | 修复并回归后发布 |
| P2 | 次要错误/文案/兼容性问题 | 布局溢出、非关键文案、边缘降级提示 | 可排期修复，记录已知问题 |
| P3 | 建议/优化 | 交互优化、文档改进 | 纳入后续路线图 |

- 缺陷记录包含环境、复现步骤、期望/实际、日志/证据（脱敏）、修复提交与回归结果；安全/数据风险优先处理。
- 测试执行结果统一记录到 `docs/test-report.md`、`docs/changes/CL-*/TEST-PLAN.md` 与 `.dev/changed-log.md`；原始机器日志/私有数据不得提交仓库。
- 未验证范围必须如实记录，不得用自动化通过代替真实设备/管理员冒烟结论。
