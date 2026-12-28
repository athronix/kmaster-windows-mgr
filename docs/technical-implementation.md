# 虚拟机管家 技术实现文档

- 版本：v1.1.1
- 更新：2026-12-28

## 1. 仓库结构

```text
.
├─ src/                         Vue 3 前端（页面/组件/services/stores/locales）
│  ├─ components/boost/         md-boost-strip.vue（一键加速卡、发射动画、W 按钮）
│  ├─ lib/services/boost/       boost-service.ts（Tauri invoke 封装与类型）
│  ├─ lib/services/web-panel/   web-panel-service.ts（状态/启停/token 轮换）
│  ├─ lib/services/shell/       link-service.ts（安全外链打开）
│  └─ locales/                  11 语言 JSON 资源
├─ src-tauri/
│  ├─ src/
│  │  ├─ commands/boost.rs      本地 boost 命令与统一快照投影/BoostRunResponse
│  │  ├─ commands/…             清理、监控、应用、系统设置等 IPC 适配
│  │  ├─ resident/              常驻采样、托盘、悬浮窗、任务栏显示
│  │  ├─ services/              更新、反馈、特权任务桥、监控等服务
│  │  ├─ web_panel/mod.rs       嵌入式 HTTP 服务、鉴权与路由
│  │  ├─ web_panel/panel.html   嵌入式 Web 面板（HTML/CSS/JS）
│  │  └─ lib.rs                 Tauri 应用入口、插件与命令注册
│  ├─ crates/
│  │  ├─ kmastermgr-core/        领域核心与内嵌规则
│  │  ├─ kmastermgr-platform/    OS 原生能力实现
│  │  ├─ kmastermgr-privileged-protocol/ 协议 v2 类型与校验
│  │  ├─ kmastermgr-privileged/  特权服务
│  │  └─ kmastermgr-cli/         CLI
│  ├─ nsis/                     installer.nsi / installer-hooks.nsh
│  ├─ resources/privileged/     打包用 KMasterPrivileged.exe（构建产物）
│  └─ capabilities/default.json Tauri 权限
├─ scripts/                     构建/校验/图标/门禁脚本
├─ docs/                        项目文档（见 docs/README.md）
├─ tests/fixtures/              AI 签名/上下文等夹具
└─ .dev/                        DDD 索引、计划、台账
```

## 2. 一键加速实现

### 2.1 Core
- `kmastermgr-core/src/boost/models.rs`：
  - `BoostOptions { memory_release: bool (默认 true), process_cleanup: bool (默认 false) }`；
  - `BoostPlan`、`BoostStep`、`BoostStepKind`、`BoostOutcome`、`BoostStepResult`、`BoostMonitorSnapshot`（含内存/磁盘容量、网速、等级）。
- `boost/policy.rs`：`include_str!("../../rules/boost/policy.toml")` 解析并校验阈值/进程名单/边界。
- `boost/plan.rs`：按选项生成步骤（memoryRelease / processCleanup）。
- `boost/execute.rs`：
  - `EXECUTION: Mutex<()>` 串行保护；
  - `release_memory_with(&memory_release_options(target))`；
  - 可选 `terminate_processes_with(&process_cleanup_options(target))`；
  - `LAST_RESULT` 保存最近 `BoostOutcome`；
  - 日志 `boost_finished status=... steps=... duration_ms=... observed_reduction_bytes=...`。
- `system_resources/release.rs`：`ReleaseOptions`、`MemoryReleaseResult`、观测内存释放量语义。

### 2.2 宿主投影与本地 API（`src-tauri/src/commands/boost.rs`）
- `monitor_snapshot_from_resources(&ResourceReadings)` 纯函数：
  - `resources.cpu.value` → `cpu_percent`；
  - `resources.memory.value.memory` → `memory_percent/total/used/free`；
  - `resources.disk.value` → `system_disk_percent/total/used/available`；
  - `resources.network.value` → `network_received_bytes_per_second`、`network_transmitted_bytes_per_second`、`network_interface_name`；
  - `boost_policy().{cpu_level,memory_level,disk_level}`。
- `monitor_snapshot(&ResidentState)` 读取 `published_reading`（失败返回字符串错误）。
- `run_with_monitor(&ResidentState, &BoostOptions)` 执行 `run_boost` 并附加 `monitor`。
- `BoostRunResponse`：`#[serde(flatten)] outcome: BoostOutcome` + `monitor: Option<BoostMonitorSnapshot>`。
- Tauri 命令：
  - `boost_monitor_snapshot(state)`；
  - `boost_run(options, state)`（`spawn_blocking` 中跑 `run_with_monitor`）；
  - `boost_last_result(state)`（`last_result_with_monitor`）；
  - `boost_plan(options)`。
- 单元测试 `monitor_snapshot_exposes_resource_details_and_network_rates` 覆盖所有容量/速率字段映射。

### 2.3 Web 面板（`src-tauri/src/web_panel/mod.rs` + `panel.html`）
- 服务状态：`SERVER: OnceLock<Mutex<ServerRuntime>>` 持有监听线程/地址/端口与令牌模式（`tokenMode`/`customToken`/`dynamicToken`）；`resolve_default_bind_ip()` 通过平台 `NetworkReader` 选择第一块已连接物理以太网卡的可用 IPv4，失败回退 `127.0.0.1`。
- `generate_token()`：`Uuid::new_v4()` 生成 64 位十六进制随机串；`access_url(address, port, token)` 生成 `http://{address}:{port}/?token={token}`，并对 token 查询值做 percent-encoding（自定义令牌可含 URL 保留字符）。
- 配置与启动：应用启动时 `web_panel::start_configured` 从 plugin-store `api-server.json` 读取配置（schemaVersion 2：`bindIp`/`port`/`tokenMode`/`customToken`，兼容 v1 并以自定义默认令牌读取）；缺少配置时使用探测默认以太网卡 IP 与 `8765` 端口；`serve(listener, resident, app, stop)` 按停止标志循环 accept 并每连接起线程。
- `web_panel_set_config(bind_ip, port, app, state)`：设置中心“API 服务”热应用入口——先停旧监听并等待线程退出，再绑定新地址启动；绑定失败恢复旧监听并返回错误，成功后才持久化配置（失败不落盘）；`web_panel_status` 返回 `bindIp/defaultBindIp/port/bindAddress/accessUrl/token/tokenMode/customToken/lastError`。
- `web_panel_set_token_config(mode, customToken?, app)`：校验并持久化后切换 `custom`/`dynamic` 模式或保存自定义令牌（1–256 可见 ASCII、无空格）；保存失败不改变当前运行时令牌。`web_panel_rotate_token(app)` 在自定义模式下生成并持久化新自定义令牌，在动态模式下轮换内存动态令牌。
- `web_panel_set_enabled(enabled, lan, port, state)`：兼容旧接口；启用时映射为 `127.0.0.1`（LAN 时校验 `primary_private_ip()` 私有地址）并应用配置，停用时停止监听。
- `handle_connection`：
  - 3 秒读超时；收集请求头/JSON body（>64KiB 拒绝）；
  - 解析首行与 `Authorization` 头；
  - `/`、`/index.html` 返回内嵌 `panel.html`；`/kmaster.png`、`/favicon.ico` 返回内嵌资源；
  - 其余 `/api/v1/*` 校验 `Bearer {current_token()}`；
  - 路由：health、boost/config、monitor/snapshot（`monitor_snapshot`）、boost/plan、POST boost/run（`run_with_monitor`）、boost/last（`last_result_with_monitor`）；其他 404/405。
- `panel.html`：
  - 启动时 `new URLSearchParams(location.search).get('token') || ''`；
  - 面板与设置中心只展示/复制当前生效令牌，日志不记录 token；
  - 无 token 显示“请使用带令牌的访问地址”且不轮询；
  - 2 秒轮询 monitor；加速后 `renderOutcome` + 若存在 `outcome.monitor` 则 `renderSnapshot`，并延迟刷新；
  - `setBusy` 切换 `launching` 类触发飞机发射动画；CSS 动画尊重 `prefers-reduced-motion`。

### 2.4 前端（`src/components/boost/md-boost-strip.vue` 等）
- `boost-service.ts`：`readBoostSnapshot()` → `invoke('boost_monitor_snapshot')`；`runBoost(options)` → `invoke('boost_run', {options})`；类型与 Rust camelCase 对齐（含新增 `monitor` 与容量/网速字段）。
- `md-boost-strip.vue`：
  - 2 秒刷新快照；`accelerate()` 调 `playLaunchAnimation()`，根据 `advancedCleanup` 展示确认区；执行后更新结果摘要（释放 MB/进程数/状态），若响应带 `monitor` 立即更新快照，finally 刷新并延迟刷新；
  - `openWebPanel()`：未启用/无 `accessUrl` 时调用 `setWebPanelEnabled(true, true)`，再 `LinkService.open(status.accessUrl)`；失败显示失败提示；
  - 发射动画 CSS：`boost-plane-launch`（平移+旋转+缩放+透明）与 `boost-launch-ring`（光圈扩散）。

## 3. 常驻监控与网络速率

- `src-tauri/src/resident/runtime.rs`：`ResidentState { published_reading: Mutex<ResidentReading>, network_traffic, preferences, ... }`。
- `ResourceReadings`（core）：`cpu: MetricReading<CpuUsage>`、`memory: MetricReading<SystemResourceSnapshot>`、`disk: MetricReading<DiskUsage>`、`network: MetricReading<NetworkRate>`、`volumes` 等；schemaVersion 39。
- 采样间隔（`system_resources/metrics.rs`）：CPU/GPU 2s、内存 3s、网络 1s、磁盘 30s；新鲜度过期时间 5s/10s/90s。
- 网络速率来自 `NetworkDelta::sample` 差值（字节/秒）；选择策略优先手动/默认路由/物理回退，VPN/虚拟网卡默认不选。

## 4. 特权服务实现要点

- `kmastermgr-privileged-protocol/src/lib.rs`：schemaVersion=2；`MAX_TASKS=64`、`MAX_EVENTS_PER_TASK=256`、`MAX_SELECTED_PIDS=40`、`MAX_OPTIMIZATION_RULES=32`；`validate()` 完整校验请求/响应/结果。
- `kmastermgr-privileged/src/runtime.rs`：`CapabilityRegistry`/`TaskManager`/事件序列/并发组/取消/有界缓存。
- `windows/boost.rs`：从请求者 SID/会话生成 `ProcessOwnerTarget`，调用 `run_boost_for`；支持 `BoostPreview` 候选与选定 PID 清理；结果映射到协议 `TaskResult::Boost`。
- `windows/optimization.rs`：读取规则 TOML、白名单校验、备份与恢复文件；不支持/失败返回结构化状态。
- 宿主侧客户端：`services/privileged/*`、`commands/privileged_tasks.rs`；前端 `privileged-task-service.ts` 与任务中心展示。

## 5. 安装器实现要点

- `src-tauri/nsis/installer.nsi`：
  - `.onInit` 读取产品注册表与卸载项 `InstallLocation`，校验 `KmasterMgr.exe`，设置 `$DetectedPreviousInstallDir` 与 `UpdateMode=1`；
  - 更新模式跳过旧卸载页（`SkipIfPassive`/`UpdateMode` 判断），覆盖安装 runtime，保留数据与自启配置；
  - 安装完成运行 helper 注册服务（`installer-hooks.nsh`）。
- `src-tauri/tauri.conf.json`：productName `虚拟机管家`、version `1.0.0`、identifier `tech.sanway.kmaster`、NSIS 配置、bundle resources `resources/privileged/KMasterPrivileged.exe`。
- 构建脚本：
  - `scripts/build-privileged.mjs`：Cargo 构建 helper、复制资源、release 时执行签名命令与 PowerShell Authenticode 校验；
  - `src-tauri/windows/explorer/build.rs`：构建 `KMasterExplorer.dll` 与 MSIX 身份包，release 要求 `KMASTERMGR_EXPLORER_SIGN_COMMAND`；
  - `scripts/check-build-output.mjs`：校验 70 个 JS chunk、11 个 locale chunk 及大小/压缩预算。

## 6. 关键陷阱与实现注意

- 品牌改名后测试夹具/断言易残留（已修复：AI 签名向量、反馈响应头、User-Agent、原生菜单文案、语言包预算）。
- `cfg(debug_assertions)` 仅在 debug 编译的代码，其测试必须同样加 cfg，否则 release 测试编译失败（`services/feedback.rs` 已修复）。
- release 构建必须给 `KMASTERMGR_EXPLORER_SIGN_COMMAND`；当前无证书环境用占位命令仅用于内部未签名构建，不能替代正式签名。
- `KMasterPrivileged.exe` 资源文件由构建脚本生成并复制，提交/打包前需确认其存在且为最新 release 构建。
- 磁盘空间：调试 target 可达 20+GB；低内存环境设置 `CARGO_BUILD_JOBS=1`、`RUSTFLAGS='-C debuginfo=0'` 并在测试后清理 `target/debug` 以释放空间。
- 语言包预算调整遵循实测值取整规则，不能随意放宽全局预算。
