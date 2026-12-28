# 虚拟机管家 Web API 与远程面板

- 适用版本：v1.1.1（含 CL-030）

> 完整 API 文档见 [docs/api/API_DOC.md](api/API_DOC.md)，产品文档总索引见 [docs/README.md](README.md)。

虚拟机管家（英文/包名 `KmasterMgr`）可以通过内置常驻 API Server/远程面板在同一台机器或局域网内提供监控、概览与一键加速能力。应用启动时自动按绑定配置启动，无配置时默认绑定本机第一块已连接物理以太网卡的 IPv4 地址（无可用网卡回退 `127.0.0.1`）与端口 `8765`；绑定 IP/端口可在设置中心“API 服务”中配置，保存后立即热应用、无需重启应用（绑定失败回滚旧监听）；配置持久化在应用数据目录 `api-server.json`（schemaVersion 2，含令牌模式/自定义令牌，兼容 v1）。

## 安全与访问

- 除 `/`、`/index.html`、`/kmaster.png`、`/favicon.ico` 外，所有 API 都要求请求头：
  `Authorization: Bearer <token>`
- 令牌支持两种模式：**自定义令牌**（默认，长期有效，内置默认自定义令牌，可在设置中心替换；明文保存在 `api-server.json`）与**动态令牌**（每次应用启动随机生成，仅保存在进程内存）；在 **设置中心 → API 服务** 中无论哪种模式都可查看/复制当前“访问地址”（`http://{bindIp}:{port}/?token=<token>`）和“访问令牌”，也可点击“轮换令牌”（对应旧命令 `web_panel_rotate_token`）立即失效旧 token。
- GUI 展示的访问地址已内嵌 token：`http://{ip}:{port}/?token={token}`。远程面板从 URL 查询参数读取 token 并以 Bearer 方式调用 API，页面不提供手工令牌输入框。
- 远程面板页面仅在内存中使用 URL 传入的 token，不额外保存；自定义令牌仅明文存于应用数据目录 `api-server.json`，动态令牌不落盘；日志不记录 token。
- 使用 HTTP，仅在可信私有网络内开启；不要把端口暴露到公网。
- 建议仅以当前登录用户运行虚拟机管家，关闭共享网络；若在设置中心将绑定 IP 改为非回环地址，请确保仅在可信私有网络使用。

## 绑定地址配置

- 默认值：`bindIp` 为本机第一块已连接物理以太网卡的 IPv4 地址（例如本机 `172.16.100.2`；无可用网卡/读取失败回退 `127.0.0.1`），`port=8765`；默认绑定属于局域网暴露面，请仅在可信私有网络使用。
- 设置中心“API 服务”分组可修改绑定 IP（IPv4/IPv6 字面量）与端口（1–65535），点击“应用配置”调用 `web_panel_set_config` / `web_panel_set_enabled` 兼容路径；后端立即停止旧监听、绑定新地址并启动，**直接应用生效，无需重启**。
- 令牌设置在“令牌模式”选择“自定义令牌”（默认，内置默认令牌可替换为新令牌并点击“应用令牌”，校验 1–256 个可见 ASCII 字符且不含空格）或“动态令牌”；调用 `web_panel_set_token_config` 保存后立即生效，保存失败不改变当前令牌。
- 绑定失败（如端口被占用）或配置持久化失败时：旧监听保持/恢复可用，命令返回错误，设置页显示本地化失败提示并保留输入草稿供重试。
- 应用启动时读取 `api-server.json` 自动启动；若启动绑定失败，`web_panel_status.lastError` 记录错误且主应用继续运行。

## 页面资源

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/`、`/index.html` | 嵌入式远程面板，无需 `Authorization` 头；页面从 `?token=` 读取令牌 |
| GET | `/kmaster.png` | 产品 Logo（内嵌） |
| GET | `/favicon.ico` | 站点图标（内嵌） |

## API 端点

### 第三方远程调用（核心 API）

第三方远程 App 可通过以下接口完成概览、监控与一键加速：

1. `GET /api/v1/overview`：获取概览页的设备状态、设备信息、空间清理摘要、磁盘空间与 7/30/90 天清理历史。
2. `GET /api/v1/overview/cards`：获取“我的电脑”4 个卡片聚合数据（设备状态、设备信息、启动项统计、磁盘空间）。
3. `POST /api/v1/overview/smart-boost/run`：执行“我的电脑/一键加速”按钮的智能加速流程（并行内存整理、C 盘深度清理智能推荐、启动项智能推荐清理），返回最终分项结果。
4. `GET /api/v1/overview/smart-boost/status`：轮询当前/最近一次智能加速进度与结果。
5. `POST /api/v1/overview/smart-boost/cancel`：请求取消正在运行的智能加速。
6. `GET /api/v1/monitor/snapshot`：获取当前 CPU、内存、C 盘容量和网速使用情况。
7. `POST /api/v1/boost/run`：执行一键加速（旧的默认内存整理/可选进程清理流程），返回清理效用数据、耗时以及操作后的同类使用情况快照。

请求头均需携带 `Authorization: Bearer <token>`。示例：

```bash
BASE="http://172.16.100.2:8765"  # 按实际绑定 IP/端口替换
TOKEN="<token>"

curl -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/monitor/snapshot"

curl -X POST \
  -H "Authorization: Bearer ${TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"memoryRelease":true,"processCleanup":false}' \
  "${BASE}/api/v1/boost/run"
```

### 健康检查

`GET /api/v1/health`

返回：
```json
{
  "ok": true,
  "apiVersion": "1",
  "version": "1.0.0",
  "capabilities": {
    "canOverview": true,
    "canOverviewCards": true,
    "canSmartBoost": true,
    "canBoost": true,
    "canSample": true,
    "canConfigureBoost": true,
    "elevated": false
  },
  "endpoints": [
    "/api/v1/health",
    "/api/v1/overview",
    "/api/v1/overview/cards",
    "/api/v1/overview/smart-boost/run",
    "/api/v1/overview/smart-boost/status",
    "/api/v1/overview/smart-boost/cancel",
    "/api/v1/monitor/snapshot",
    "/api/v1/boost/config",
    "/api/v1/boost/plan",
    "/api/v1/boost/run",
    "/api/v1/boost/last"
  ]
}
```

### 概览数据（旧契约，保持兼容）

`GET /api/v1/overview`

一次性返回概览页的结构化数据：`deviceStatus`（CPU/内存/GPU/CPU 温度/网速/磁盘 IO）、`deviceInfo`（设备名/CPU/内存/GPU/系统/运行时间）、`spaceCleanup`（最近一次清理扫描摘要）、`diskSpace`（系统卷与全部卷）、`cleanupHistory`（7/30/90 天按日聚合清理历史）。缺失数据以 `null` 返回，不伪造零值。完整字段示例见 [docs/api/API_DOC.md](api/API_DOC.md)。

### 四卡片聚合 API

`GET /api/v1/overview/cards`

返回“我的电脑”其余 4 个卡片数据（`schemaVersion: 1`）：`deviceStatus`、`deviceInfo`、`startup`（`total`/`enabled`/`disabled`/`leftover`/`recommendedDisableCount` 与 catalog 元信息，缺失为 `null`）、`diskSpace`（`systemVolume`/`volumes`）。启动项统计复用 30 秒内缓存；否则只读触发一次启动项扫描，扫描忙/失败时退回缓存或 `null`。字段示例见 [docs/api/API_DOC.md](api/API_DOC.md)。

### 一键智能加速 API

- `POST /api/v1/overview/smart-boost/run`
- `GET /api/v1/overview/smart-boost/status`
- `POST /api/v1/overview/smart-boost/cancel`

`run` 固定执行“智能推荐”安全方案（并行内存整理、C 盘深度清理智能推荐、启动项智能推荐清理），阻塞返回 `SmartBoostSnapshot`（含 `status`/`progress`/`steps`/`result` 分项结果：`memory`、`deepCleanup`、`startup`）。运行中可通过 `status` 轮询进度（`progress` 0–100、步骤状态）并通过 `cancel` 请求取消；同一时刻仅允许一个运行，重复调用 `run` 返回 HTTP 409：

```json
{ "error": { "code": "operation_busy", "message": "smart boost is already running" } }
```

深度清理使用清理作用域扫描排除项（`scanExclusionPreferences`），偏好损坏时 fail-closed 使该步骤失败；启动项沿用与桌面端一致的智能推荐规则。`result` 仅在运行结束后非空；取消不回滚已完成变更。完整快照示例见 [docs/api/API_DOC.md](api/API_DOC.md)。

### 监控快照

`GET /api/v1/monitor/snapshot`

返回 `BoostMonitorSnapshot`，包含 CPU、内存、系统盘（通常为 C 盘）容量与当前网速：
```json
{
  "schemaVersion": 1,
  "observedAtMs": 1730000000000,
  "cpuPercent": 23.0,
  "memoryPercent": 58.0,
  "memoryTotalBytes": 34359738368,
  "memoryUsedBytes": 19900000000,
  "memoryFreeBytes": 14400000000,
  "systemDiskPercent": 71.0,
  "systemDiskTotalBytes": 512000000000,
  "systemDiskUsedBytes": 363000000000,
  "systemDiskAvailableBytes": 149000000000,
  "networkReceivedBytesPerSecond": 1250000.0,
  "networkTransmittedBytesPerSecond": 45000.0,
  "networkInterfaceName": "WLAN",
  "cpuLevel": "green",
  "memoryLevel": "green",
  "systemDiskLevel": "yellow"
}
```
- `cpuPercent` / `memoryPercent` / `systemDiskPercent` 为使用率百分比，可能为 `null`。
- `memory*Bytes` 为物理内存总量、已用和空闲字节数，可能为 `null`。
- `systemDisk*Bytes` 为系统盘总量、已用和可用字节数；`systemDiskAvailableBytes` 是系统显示可用空间（不保证分配一定成功），可能为 `null`。
- `networkReceivedBytesPerSecond` / `networkTransmittedBytesPerSecond` 为当前选中物理网卡的接收/发送速率（字节/秒）；`networkInterfaceName` 为网卡名称；无法采样或未连接时对应字段为 `null`。
- `cpuLevel` / `memoryLevel` / `systemDiskLevel` 为 `green`、`yellow`、`red` 或 `unknown`；网络速率当前不设风险等级。

### 一键加速配置

`GET /api/v1/boost/config`

返回加速能力、默认选项、阈值以及内存整理/进程清理策略摘要（来自共享的 `rules/boost/policy.toml`）：
```json
{
  "schemaVersion": 1,
  "capabilities": {
    "memoryRelease": true,
    "processCleanup": true,
    "preview": false,
    "elevated": false
  },
  "defaults": {
    "memoryRelease": true,
    "processCleanup": false
  },
  "thresholds": {
    "cpuYellow": 70,
    "cpuRed": 85,
    "memoryYellow": 70,
    "memoryRed": 85,
    "diskYellow": 80,
    "diskRed": 90
  },
  "memory": {
    "minWorkingSetMb": 20,
    "maxProcesses": 200,
    "timeoutSeconds": 10,
    "skipForeground": false,
    "excludedNameCount": 10
  },
  "processCleanup": {
    "minWorkingSetMb": 100,
    "maxProcesses": 40,
    "timeoutSeconds": 10,
    "skipForeground": true,
    "protectedNameCount": 24
  }
}
```

### 加速计划

`GET /api/v1/boost/plan`

返回默认 `{ memoryRelease: true, processCleanup: false }` 对应的 `BoostPlan`。

### 执行一键加速

`POST /api/v1/boost/run`

Windows 下会优先通过常驻的 `KMasterPrivileged` 系统服务 `boost` 任务能力执行（进程清理先做只读候选预览）；服务不可用或未注册该能力时回退到用户态 Core 实现。无论哪条路径，响应结构与状态语义保持一致。

请求体为 `BoostOptions`，可省略：
```json
{ "memoryRelease": true, "processCleanup": false }
```

`processCleanup=true` 属于高级可选操作，可能丢失未保存数据，前端必须先给出显式确认。

返回扩展后的 `BoostRunResponse`（`BoostOutcome` 字段 + `monitor` 快照）：
```json
{
  "schemaVersion": 1,
  "status": "completed",
  "steps": [
    {
      "id": "memory_release",
      "kind": "memoryRelease",
      "status": "completed",
      "observedReductionBytes": 1449172992,
      "processedCount": null,
      "durationMs": 2462
    }
  ],
  "totalObservedReductionBytes": 1449172992,
  "memory": { "schemaVersion": 1, "status": "completed", "observedReductionBytes": 1449172992 },
  "durationMs": 2462,
  "monitor": {
    "schemaVersion": 1,
    "observedAtMs": 1730000002462,
    "cpuPercent": 23.0,
    "memoryPercent": 54.0,
    "memoryTotalBytes": 34359738368,
    "memoryUsedBytes": 18500000000,
    "memoryFreeBytes": 15800000000,
    "systemDiskPercent": 71.0,
    "systemDiskTotalBytes": 512000000000,
    "systemDiskUsedBytes": 363000000000,
    "systemDiskAvailableBytes": 149000000000,
    "networkReceivedBytesPerSecond": 1250000.0,
    "networkTransmittedBytesPerSecond": 45000.0,
    "networkInterfaceName": "WLAN",
    "cpuLevel": "green",
    "memoryLevel": "green",
    "systemDiskLevel": "yellow"
  }
}
```
- 清理效用数据：`steps`（每步状态、`observedReductionBytes`、`processedCount`、`durationMs`）、`totalObservedReductionBytes` 和 `memory`。
- `totalObservedReductionBytes` 是系统级内存使用量前后采样差值，不代表每个进程释放量精确相加。
- 总耗时：`durationMs`。
- 操作后使用情况数据：`monitor` 为响应时刻最新发布的监控快照，字段与 `/api/v1/monitor/snapshot` 完全一致；监控不可用时为 `null`（采样存在周期，读数可能略滞后于操作完成瞬间）。
- `status` 取值：`completed`、`partial`、`failed`、`busy`、`unsupported`。

### 最近一次加速结果

`GET /api/v1/boost/last`

返回最近一次 `BoostRunResponse`（结构同 `/api/v1/boost/run`，其中 `monitor` 为查询时刻的当前监控快照），尚未执行过则返回 `null`。

## 错误格式

HTTP 状态码非 2xx 时返回：
```json
{ "error": { "code": "unauthorized", "message": "missing or invalid token" } }
```

常见错误码：
- `unauthorized`（401）：缺少或错误 Bearer token
- `invalid_request`（400）：请求体 JSON 无效
- `bad_request`（400）：HTTP 请求格式错误
- `not_found`（404）：未知路由
- `method_not_allowed`（405）：方法不支持
- `operation_busy`（409）：智能加速正在运行
- `boost.unavailable`（500）：智能加速执行失败
- `monitor.unavailable`（500）：监控状态不可用
- `overview.unavailable`（500）：概览快照生成失败

## Tauri 等价命令（本地 API）

GUI 侧栏一键加速卡与远程面板共享同一套核心与响应结构，本地插件/桌面端可通过 `invoke` 调用：
- `overview_get_snapshot`：读取概览页数据，字段与 `GET /api/v1/overview` 一致。
- `overview_get_cards`：读取 4 卡片聚合数据，字段与 `GET /api/v1/overview/cards` 一致。
- `overview_smart_boost_run`：执行一键智能加速并返回 `SmartBoostSnapshot`，字段与 `POST /api/v1/overview/smart-boost/run` 一致；并发返回 `operationBusy`。
- `overview_smart_boost_status`：查询智能加速进度/结果快照，字段与 `GET /api/v1/overview/smart-boost/status` 一致。
- `overview_smart_boost_cancel`：请求取消智能加速并返回当前快照，字段与 `POST /api/v1/overview/smart-boost/cancel` 一致。
- `web_panel_set_config`：设置绑定 IP/端口并立即热应用，持久化到 `api-server.json`；`web_panel_set_token_config`：选择 `custom`/`dynamic` 令牌模式并可选保存自定义令牌；`web_panel_status` 返回 `bindIp`/`defaultBindIp`/`port`/`tokenMode`/`customToken`/`token`/`lastError` 等状态。
- `boost_monitor_snapshot`：读取监控快照，字段与 `GET /api/v1/monitor/snapshot` 一致（CPU、内存容量、C 盘容量、网速上下行）。
- `boost_run`：执行一键加速，返回 `BoostRunResponse`（`BoostOutcome` 全部字段 + `monitor` 使用情况快照），字段与 `POST /api/v1/boost/run` 一致。
- `boost_last_result`：读取最近一次 `BoostRunResponse`，尚未执行过返回 `null`。
- `boost_plan`：读取加速计划。
- `web_panel_status` / `web_panel_set_enabled` / `web_panel_rotate_token`：管理远程面板；`web_panel_rotate_token` 在自定义模式下替换并持久化新的自定义令牌，在动态模式下轮换内存动态令牌。

GUI 与远程 WebUI 均展示 CPU/内存/C盘三个等级指标、一键加速小飞机图标、高级进程清理确认、释放 MB/结束进程数/耗时结果，并以 2 秒周期刷新监控快照。