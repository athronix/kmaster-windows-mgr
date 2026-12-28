# 虚拟机管家 接口文档

- 版本：v1.1（v1.1.1 发布，含 CL-030）
- 更新：2026-12-28
- 关联：[API 文档](api/API_DOC.md)、`docs/web-api.md`、`docs/architecture/service-upgrade.md`

本文件描述跨进程/跨层接口与边界；字段级 HTTP/Tauri JSON 契约见 `docs/api/API_DOC.md`。

## 1. Web HTTP 接口

- 服务：用户态 `KmasterMgr.exe` 内嵌 HTTP 服务（`src-tauri/src/web_panel/mod.rs`）。
- 监听：无配置时默认绑定本机第一块已连接物理以太网卡的 IPv4 地址（无可用网卡回退 `127.0.0.1`）与端口 `8765`（应用启动时按 `api-server.json` 自动启动，schemaVersion 2 兼容 v1）；在设置中心“API 服务”配置绑定 IP/端口后立即热应用（无需重启，失败回滚旧监听）；LAN 兼容命令仍可绑定当前主私有 IP。
- 鉴权：`Authorization: Bearer <token>`；令牌模式为自定义（默认长期有效，明文保存在 `api-server.json`，可替换）或动态（每次启动随机、仅进程内存），当前令牌均在设置中心“API 服务”显示/复制；自定义令牌可保存替换，“轮换令牌”/`web_panel_rotate_token` 按模式替换并持久化自定义令牌或轮换内存动态令牌。
- 路由表：

| 方法 | 路径 | 鉴权 | 说明 |
|------|------|------|------|
| GET | `/`、`/index.html` | 否 | 嵌入式 Web 面板；从 `?token=` 读取令牌 |
| GET | `/kmaster.png` | 否 | 产品 Logo |
| GET | `/favicon.ico` | 否 | 站点图标 |
| GET | `/api/v1/health` | 是 | 服务与能力发现 |
| GET | `/api/v1/overview` | 是 | 概览页结构化数据（设备状态/设备信息/清理建议/磁盘空间/清理历史） |
| GET | `/api/v1/overview/cards` | 是 | “我的电脑”4 卡片聚合（设备状态/设备信息/启动项统计/磁盘空间） |
| POST | `/api/v1/overview/smart-boost/run` | 是 | 执行一键智能加速并返回最终 `SmartBoostSnapshot`（并发 409） |
| GET | `/api/v1/overview/smart-boost/status` | 是 | 查询一键智能加速当前/最近快照（进度、步骤、结果） |
| POST | `/api/v1/overview/smart-boost/cancel` | 是 | 请求取消一键智能加速并返回当前快照 |
| GET | `/api/v1/monitor/snapshot` | 是 | CPU/内存/磁盘/网速快照 |
| GET | `/api/v1/boost/config` | 是 | 策略、阈值、能力与默认值 |
| GET | `/api/v1/boost/plan` | 是 | 默认加速计划 |
| POST | `/api/v1/boost/run` | 是 | 执行加速并返回 `BoostRunResponse` |
| GET | `/api/v1/boost/last` | 是 | 最近一次结果 + 当前 `monitor` |

- 错误响应：`{"error":{"code":"unauthorized|invalid_request|bad_request|not_found|method_not_allowed|operation_busy|monitor.unavailable|overview.unavailable|boost.unavailable|request_too_large","message":"..."}}`（`operation_busy` 为 HTTP 409）。
- 约束：单请求 body/头总缓冲 ≤ 64 KiB；3 秒读超时；`Content-Type: application/json`（对外文档约定）。

## 2. Tauri 本地命令接口（IPC）

通过 `@tauri-apps/api/core` 的 `invoke` 调用；权限由 `src-tauri/capabilities/default.json` 与命令注册表约束。

### 2.1 一键加速/概览/监控
| 命令 | 参数 | 返回 |
|------|------|------|
| `boost_monitor_snapshot` | 无（注入 `State<Arc<ResidentState>>`） | `BoostMonitorSnapshot` |
| `boost_plan` | `{ options?: BoostOptions }` | `BoostPlan` |
| `boost_run` | `{ options?: BoostOptions }` | `BoostRunResponse` |
| `boost_last_result` | 无 | `BoostRunResponse \| null` |
| `system_overview_info` | 无 | `DeviceOverviewInfo` |
| `overview_get_snapshot` | 无（注入 `State<Arc<ResidentState>>`） | `OverviewSnapshot` |
| `overview_get_cards` | 无（注入 `State<Arc<ResidentState>>`） | `OverviewCardsSnapshot`（4 卡片聚合） |
| `overview_smart_boost_run` | 无（注入 `AppHandle` + `State<Arc<ResidentState>>`） | `SmartBoostSnapshot`（并发返回 `operationBusy`） |
| `overview_smart_boost_status` | 无 | `SmartBoostSnapshot` |
| `overview_smart_boost_cancel` | 无 | `SmartBoostSnapshot` |

- Windows 下 `boost_run`（以及 Web API 的 `/api/v1/boost/run`）优先通过 `KMasterPrivileged` 服务 `boost` 任务能力执行；服务不可用或未注册该能力时回退到用户态 Core，避免损失现有功能。服务任务一旦接受不会在本地重复执行。
- `overview_smart_boost_run` 与 Web 的 `/api/v1/overview/smart-boost/*` 共用 `services::smart_boost`：并行执行内存整理、C 盘深度清理智能推荐与启动项智能推荐清理，提供进度/取消/分项结果；深度清理沿用高权限清理助手与 Core 安全边界，扫描排除项读取失败时 fail-closed。

### 2.2 Web 面板管理
| 命令 | 参数 | 返回 |
|------|------|------|
| `web_panel_status` | 无 | `WebPanelStatus` |
| `web_panel_set_enabled` | `{ enabled: bool, lan?: bool, port?: number }` | `WebPanelStatus`（绑定失败返回错误） |
| `web_panel_set_config` | `{ bindIp: string, port: number }` | `WebPanelStatus`（立即热应用并持久化；失败回滚旧监听并返回错误） |
| `web_panel_set_token_config` | `{ mode: "custom" \| "dynamic", customToken?: string }` | `WebPanelStatus`（立即生效并持久化；校验失败或保存失败返回错误且当前令牌不变） |
| `web_panel_rotate_token` | 无 | `WebPanelStatus`（自定义模式替换并持久化自定义令牌；动态模式轮换内存动态令牌） |

`WebPanelStatus`：`{ enabled, lanEnabled, bindIp, defaultBindIp, port, bindAddress, accessUrl, token, tokenMode, customToken, lastError }`。

### 2.3 其他宿主命令
- 常驻/监控：`resident_get_display_status`、`resident_floating_page`、`monitoring_network_addresses`、`monitoring_reset_network_traffic`、`windows_monitoring_*`。
- 清理/分析/应用/隐私/启动项/系统设置/历史等命令位于 `src-tauri/src/commands/`，前端通过对应 `src/lib/services/*` 封装调用；完整列表见 `src-tauri/src/lib.rs` 的 `generate_handler!` 注册表与 `docs/api/API_DOC.md`。
- 特权任务：`privileged_task_submit` 等（`commands/privileged_tasks.rs`）。

### 2.4 Tauri 事件
- `resident-reading`：常驻采样发布事件（`ResidentReading`，`serde(flatten) ResourceReadings`）。
- `store://change`：settings 变更监听（用于刷新原生标签/语言）。
- 特权任务进度/状态事件由任务客户端转发至前端任务中心。

## 3. 特权服务本地命名管道协议（v2）

- 传输：Windows 本地命名管道；4 字节小端长度前缀 + UTF-8 JSON 帧；单帧上限 64 KiB。
- 顶层：`Request { schemaVersion: 2, requestId: u64, operation, params? }`；`Response { schemaVersion, requestId, reply }`。
- 操作：`health`、`cpuTemperature`、`taskList(offset,limit)`、`taskStatus(taskId,sinceSeq)`、`taskResult(taskId)`、`taskCancel(taskId)`、`taskSubmit(CapabilityRequest)`。
- 能力：`cpuTemperature`、`boost`、`optimization`（`Capability` 枚举）。
- 身份：服务端从管道客户端 PID 获取 SID/会话/路径；请求体不携带身份；任务与结果按请求者隔离。
- 约束：`deny_unknown_fields`；任务列表最多 64 条、每任务事件 256 条、分页上限 64；选定 PID 最多 40；优化规则最多 32。
- 结果类型：
  - `CpuTemperature { status, reading }`；
  - `Boost { status, before/after memory load/available bytes, ... }`；
  - `BoostPreview { candidates }`；
  - `Optimization { status, backupId, rules[], verified, message }`；
  - `Operation { ... }`。
- 类型与校验权威文件：`src-tauri/crates/kmastermgr-privileged-protocol/src/lib.rs`。

## 4. 共享数据契约

### 4.1 BoostMonitorSnapshot（camelCase）
`schemaVersion, observedAtMs, cpuPercent, memoryPercent, memoryTotalBytes, memoryUsedBytes, memoryFreeBytes, systemDiskPercent, systemDiskTotalBytes, systemDiskUsedBytes, systemDiskAvailableBytes, networkReceivedBytesPerSecond, networkTransmittedBytesPerSecond, networkInterfaceName, cpuLevel, memoryLevel, systemDiskLevel`。

### 4.2 BoostRunResponse
`BoostOutcome` 全字段（`schemaVersion,status,steps,totalObservedReductionBytes,memory,durationMs`）+ `monitor: BoostMonitorSnapshot | null`。

### 4.3 OverviewCardsSnapshot / SmartBoostSnapshot
- `OverviewCardsSnapshot`：`schemaVersion, generatedAtMs, observedAtMs, deviceStatus, deviceInfo, startup, diskSpace`；`startup` 为 `null` 或 `{ total, enabled, disabled, leftover, recommendedDisableCount, scanId, catalogRevision, scannedAtMs, complete }`。
- `SmartBoostSnapshot`：`schemaVersion, jobId, status(idle|running|completed|cancelled|failed), progress, cancelRequested, startedAtMs, finishedAtMs, durationMs, steps{memory,deepCleanup,startup}, result`；`result` 为 `null` 或包含顶层摘要（`memoryFreedBytes,memoryItems,deepFreedBytes,deepItems,startupItems,totalItems,durationMs`）与分项 `memory`、`deepCleanup`、`startup`。

### 4.4 文件/路径/规则接口
- Core 规则资源：`rules/boost/policy.toml`（阈值/白名单/边界）、`rules/optimization/rules.toml`（HKLM 低风险规则）。
- 优化备份：`%ProgramData%\KMaster\optimization-backup.json`。
- 清理规则：core 资源目录下 TOML/说明资源；UI 文案在 locales；规则 ID 稳定。

## 5. 扩展与兼容约定

1. 新增协议字段/能力必须更新 `kmastermgr-privileged-protocol` 校验与测试；保持未知字段拒绝。
2. Web API 字段为只增不改；新增可选字段/空值用 `null`，不伪造默认值；`schemaVersion` 升级时在文档与测试中明示。
3. 新规则只加 TOML + 校验测试，不在代码中硬编码规则分支。
4. 日志与错误使用稳定错误码；不要从自由文本推断状态。
5. 任何接口变更同步更新 `docs/api/API_DOC.md`、`docs/interfaces.md`、`docs/web-api.md`（如涉及 Web）与 `.dev` 索引。
