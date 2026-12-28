# 虚拟机管家 技术架构文档

- 版本：v1.1.1
- 更新：2026-12-28
- 关联：`docs/architecture/service-upgrade.md`（服务化升级详细设计）

## 1. 总体分层

```text
┌────────────────────────────────────────────────────────────────────┐
│ 适配层（用户会话）                                                │
│  Vue 3 + Vite + Pinia + vue-i18n（src/）                          │
│   页面 / 组件 / services（invoke 封装） / stores / locales         │
│  Tauri 2 宿主（src-tauri/src）                                     │
│   commands/（IPC 命令） resident/（常驻采样/托盘）                │
│   services/（更新、反馈、监控等宿主服务） web_panel/（HTTP 服务）  │
└───────────────┬───────────────────────────────┬────────────────────┘
                │ Tauri IPC / 事件               │ 本地命名管道（协议 v2）
┌───────────────▼───────────────────────────────▼────────────────────┐
│ 领域与平台层（Rust 独立 crate）                                    │
│  kmastermgr-core：业务领域与策略                                    │
│   cleanup / storage / duplicates / applications / filesystem /     │
│   history / reporting / boost / ai / system_resources / ...        │
│  kmastermgr-platform：OS 契约与原生实现                             │
│  kmastermgr-privileged-protocol：服务 IPC 类型/校验（schema v2）     │
│  kmastermgr-privileged：LocalSystem 特权服务（任务框架+能力）        │
│  kmastermgr-cli：命令行入口                                         │
└────────────────────────────────────────────────────────────────────┘
```

原则：Rust Core 拥有文件系统访问、平台安全、扫描编排、清理执行与持久化；Vue 仅是交互适配层；Tauri/CLI/Web 是同一 Core 用例的并列适配器。

## 2. 进程与权限模型

| 进程/组件 | 身份 | 职责 | 边界 |
|-----------|------|------|------|
| `KmasterMgr.exe` | 当前登录用户 | 主窗口、托盘、常驻采样、Web 面板（用户态）、调用本地 Core/Tauri 命令 | 不加载 SYSTEM 权限；高权限操作经命名管道交给服务 |
| `KMasterPrivileged.exe` | LocalSystem（Windows 服务） | 本地命名管道 IPC、能力白名单、任务调度、受控高权限执行 | 不监听网络、不运行 UI、不接收任意命令/路径 |
| `KMasterService.exe` | 系统服务（安装器/监控辅助） | 安装/监控相关服务入口（Windows monitoring） | 由安装/服务模块管理 |
| Web 面板 HTTP 线程 | 用户进程内 | 静态页面与 JSON API；同进程调用 Core/ResidentState | 默认绑定第一块以太网卡 IPv4 或回环，可配置私有/回环 IP，Bearer token 鉴权 |

### 2.1 特权服务安全不变量

1. 协议拒绝未知字段/非法版本/越界参数；只支持注册能力（`cpuTemperature`、`boost`、`optimization`）。
2. 从命名管道客户端 PID 获取 SID/会话/进程路径，身份不由请求体自报；任务按 owner 隔离。
3. boost 仅作用于请求者 SID 与会话的进程；保护名单/最少工作集/最大进程数/超时策略来自共享 TOML。
4. 优化规则仅允许低风险 HKLM 根路径，HKCU 禁止；操作前备份、操作后校验，可恢复。
5. 服务安装目录受保护；服务升级随安装包；请求者/任务结果校验在协议层完成。

## 3. Core 领域边界

| 域 | 职责 | 位置 |
|----|------|------|
| `cleanup` | 清理规则、候选扫描、分类、适用性、执行与验证 | `src-tauri/crates/kmastermgr-core/src/cleanup/` |
| `storage` | 磁盘遍历、分析索引、大文件、空间快照 | `.../storage/` |
| `duplicates` | 精确内容重复文件检测与删除计划 | `.../duplicates/` |
| `applications` | 已安装应用、卸载、残留、强制退出 | `.../applications/` |
| `filesystem` | 路径解析、受保护路径、永久删除、身份校验 | `.../filesystem/` |
| `history` / `reporting` | 操作历史、报告导出 | `.../history/`、`.../reporting/` |
| `boost` | 一键加速策略、计划、执行、结果、监控快照模型 | `.../boost/` |
| `ai` | AI 解释上下文、提示词、官方/自定义传输与反馈 | `.../ai/` |
| `system_resources` | CPU/内存/GPU/磁盘/网络采样读数、阈值、释放内存 | `.../system_resources/` |
| `privacy` / `startup` / `system_settings` / `system_maintenance` | 隐私、启动项、系统设置、系统维护任务 | 对应目录 |
| `http_client` | 统一 User-Agent 与官方请求元数据 | `.../http_client.rs` |

禁止创建宽泛的 `common`、`misc`、`manager`、`optimization` 聚合模块；规则作为声明式资源放在 core 资源目录并由构建/门禁校验；业务模块禁止 barrel 文件。

## 4. 数据流

### 4.1 一键加速（桌面端）
1. `md-boost-strip.vue` 点击飞机 → `accelerate()` → Tauri `invoke('boost_run', options)`。
2. `commands::boost::boost_run` 在 `spawn_blocking` 中调用 `run_with_monitor`：
   - Windows 优先调用 `services::privileged_boost`：通过命名管道向常驻 `KMasterPrivileged` 服务提交 `boost` 任务并轮询结果；需要进程清理时先以只读 preview 任务取得候选 PID；
   - 服务不可用、未注册 `boost` 能力或没有可清理候选时回退到 Core `run_boost(&options)`；
   - `monitor_snapshot(&ResidentState)` 读取最新发布读数；
   - 返回 `BoostRunResponse`（flatten `BoostOutcome` + `monitor`），并记录宿主最近结果供 `/api/v1/boost/last` 查询。
3. Core `boost::execute::run`/服务端 Boost handler 各通过互斥锁串行执行；按共享 policy 调用内存整理与可选进程清理。
4. 前端更新快照、显示结果，并延迟刷新（1.2s）与周期刷新（2s）。

### 4.2 一键加速（Web API）
1. 客户端 `POST /api/v1/boost/run`（Bearer token）。
2. `web_panel::handle_connection` 解析请求体为 `BoostOptions`，调用同一 `commands::boost::run_with_monitor`（含特权服务优先与本地回退）。
3. 返回同一 `BoostRunResponse` JSON。`GET /api/v1/monitor/snapshot` 调用 `monitor_snapshot`；`GET /api/v1/boost/last` 调用 `last_result_with_monitor`；`GET /api/v1/overview` 调用 `commands::system_overview::overview_snapshot`。

### 4.2.1 概览数据（Web API / 常驻进程）
- `commands::system_overview::overview_snapshot` 聚合 `ResidentState.published_reading`、平台设备身份/卷信息、最近一次清理扫描摘要和 `HistoryService` 7/30/90 天清理历史，返回 `OverviewSnapshot`（camelCase JSON，缺失值为 `null`）。
- 该函数由用户会话常驻的 `KmasterMgr.exe` 内嵌 HTTP 服务（`web_panel`）和 Tauri 命令 `overview_get_snapshot` 共用；HTTP 服务监听与鉴权边界保持不变。特权服务不监听网络、不直接承载 HTTP API。
- API Server 绑定配置：`web_panel` 在应用启动时从 `api-server.json` 读取绑定 IP/端口/令牌模式（schemaVersion 2 兼容 v1）；无配置时通过平台 `NetworkReader` 选择第一块已连接物理以太网卡的 IPv4（无可用网卡回退 `127.0.0.1`），端口默认 `8765`；设置中心“API 服务”调用 `web_panel_set_config` 后先停旧监听、再绑定新地址与启动新线程，成功则持久化，失败则回滚恢复旧监听，因此配置修改直接生效无需重启应用。令牌支持长期有效的自定义令牌（默认，持久化于 `api-server.json`）与启动随机生成的动态令牌（仅内存），通过 `web_panel_set_token_config` 保存后即时切换。
- 概览常驻服务 API（CL-026）：
  - `commands::system_overview::overview_cards_snapshot` 聚合 4 卡片（`deviceStatus`/`deviceInfo`/`startup`/`diskSpace`），启动项统计来自 Core `startup_card_stats` 与当前 catalog 会话（30 秒新鲜缓存，否则只读扫描并安全回退）；由 Tauri `overview_get_cards` 与 `GET /api/v1/overview/cards` 共用。
  - `services::smart_boost` 实现“一键加速”按钮的常驻编排：并行内存整理（`resident::memory_release`）、C 盘深度清理智能推荐（`services::scan_exclusions` fail-closed 读取 `scanExclusionPreferences` → Core 标准扫描 → `recommended_cleanup_rule_ids` → 高权限清理助手/Core 执行）、启动项智能推荐清理（Core `recommended_startup_disable_item_ids` → `StartupService::prepare_change`/`execute_change`）；持有单实例状态机、进度计算与取消入口，由 Tauri `overview_smart_boost_*` 与 `/api/v1/overview/smart-boost/{run,status,cancel}` 共用。
  - 智能推荐规则在 Core 中实现并有单测（`startup::recommendation`、`cleanup::recommendation`），与前端既有 TypeScript 规则语义保持一致。

### 4.3 常驻监控
- `resident` 协调采样器（`sampling_workers`/`coordinator`）按周期采集 CPU、GPU、内存、网络、磁盘等，写入 `published_reading`。
- 网络速率来自 `system_resources::network`（选中物理网卡计数器差值），磁盘容量来自 `DiskUsage`（系统卷），内存来自 `MemoryOverview`。
- 采样失败/过期以 `MetricReading.status`/`value=None` 表达，投影到 Boost 快照时输出 `null`。

### 4.4 特权服务任务
1. 宿主 `services` / `commands::privileged_tasks` 通过 `ServiceClient` 向命名管道发送协议 v2 请求。
2. 服务端认证客户端身份、校验参数、入队 `TaskManager`，由能力 handler 执行。
3. 客户端轮询 `taskStatus` 增量事件与 `taskResult`；任务/事件有界缓存（64 任务/256 事件）。
4. 优化任务备份/恢复读写 `%ProgramData%\KMaster\optimization-backup.json`。

### 4.5 安装升级
- NSIS 脚本 `src-tauri/nsis/installer.nsi` + hooks `installer-hooks.nsh`。
- `.onInit` 检测旧安装目录并设置 `UpdateMode=1`；升级路径跳过旧卸载页，覆盖 runtime 文件，保留用户数据与自启设置。
- 安装器调用 `KMasterPrivileged` helper 安装/注册服务；需管理员权限。

## 5. 持久化与存储

| 数据 | 位置/形式 |
|------|-----------|
| 应用配置/窗口状态 | Tauri Store / `tech.sanway.kmaster` 应用数据目录 |
| 操作历史与用量 | Core 持久化文件/SQLite（见 core storage/history 模块） |
| 优化备份 | `%ProgramData%\KMaster\optimization-backup.json` |
| Web token | 自定义/动态令牌状态：自定义令牌明文保存于 `api-server.json`，动态令牌仅进程内存；日志不记录令牌 |
| 任务/事件缓存 | 特权服务内存（有界） |
| 日志 | `%LOCALAPPDATA%\tech.sanway.kmaster\logs\KMaster.log` + 轮转 |

## 6. 安全边界汇总

- 文件系统：路径规范化、受保护路径、reparse point/链接处理、身份校验，禁止跟随越界链接。
- 清理执行：预览 → 显式确认 → 预检 → 执行 → 验证；失败可回滚/部分结果可解释。
- 网络：Web 面板仅私有网段/回环，Bearer token；不做公网暴露；HTTP 无 TLS，要求可信网络。
- 外部链接：`LinkService` 仅允许 http/https/mailto，经 Tauri opener capability 限制。
- 日志：不记录凭据/token/文档内容；控制字符转义。
- 构建：`check:source-language`、`check:source-architecture`、`check:generated-ui`、`check:style-system`、`check:identity`、`check:i18n`、`check:rule-sources` 门禁。

## 7. 构建与发布架构

- 前端：Vue 3 + Vite 8 + TypeScript 6 + Tailwind 4；`pnpm build:frontend` 运行 `vue-tsc --build --force`、Vite 构建与 `scripts/check-build-output.mjs`（应用与语言包 chunk 预算）。
- Rust：Cargo workspace（`src-tauri/Cargo.toml` + crates）；Windows helper 由 `scripts/build-privileged.mjs --release` 构建并复制到 `src-tauri/resources/privileged/KMasterPrivileged.exe`。
- Tauri：`pnpm tauri:build:x64` / `pnpm tauri:build:arm64`（等价 `pnpm tauri build --target <triple> --bundles nsis`）分别生成 `target/<triple>/release/bundle/nsis/KmasterMgr_1.0.0_{x64,arm64}-setup.exe`；默认不带 `--target` 时输出到 `target/release/`。
- 双架构：`x86_64-pc-windows-msvc` 与 `aarch64-pc-windows-msvc`；特权 helper 按 `TAURI_ENV_TARGET_TRIPLE` 构建并复制到共享资源路径，两个架构需串行构建；Explorer MSIX 的 `MakeAppx.exe` 按目标/主机/可用架构优先级从 Windows SDK 选择；NSIS 安装器按 `${ARCH}` 选择安装目录并在两种注册表视图下检测 WebView2；CI 计划通过 `windows-latest` 与 `windows-11-arm` 覆盖两种 Windows 架构（`windows-11-arm` 工作流变更保留在本地分支 `ci/windows-arm64-matrix`，待具备 `workflow` scope 的凭证推送）。
- release 约束：`build-privileged.mjs` 和 `windows/explorer/build.rs` 要求有效 Authenticode 签名与签名命令环境变量；当前环境未配置证书，发布流程使用占位命令生成未签名包（见 `docs/deployment-operations.md` 限制说明）。
- 更新：`tauri-plugin-updater` 配置公钥与按 `arch` 查询的更新端点；未配置 `TAURI_SIGNING_PRIVATE_KEY` 时无法生成签名更新产物（不影响安装包本体构建）。

## 8. 相关文档

- 详细服务设计：`docs/architecture/service-upgrade.md`
- 实现细节：`docs/technical-implementation.md`
- 接口契约：`docs/api/API_DOC.md`、`docs/interfaces.md`
- 变更历史：`.dev/changed-log.md`、`docs/changes/CL-*/`
