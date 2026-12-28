# 虚拟机管家 API 文档

- 版本：v1.1（v1.1.1 发布，含 CL-030 API 默认网卡地址与自定义/动态令牌）
- 更新：2026-12-28
- 产品身份：中文名 `虚拟机管家`，英文/包名 `KmasterMgr`；Web 面板标题使用 `虚拟机管家`，日志/User-Agent 使用 `KmasterMgr/`
- 适用范围：Web HTTP API、Tauri 本地 API、特权服务协议摘要
- 快速参考：`docs/web-api.md`

## 1. 通用约定

- 字段命名：Web API 与 Tauri API 统一 `camelCase` JSON。
- 认证：Web API 除静态页面/图标外均要求 `Authorization: Bearer <token>`；无/错 token 返回 401。
- 地址：`http://{bind-ip}:{port}`，无已保存配置时默认绑定本机第一块已连接物理以太网卡的 IPv4 地址（无可用网卡回退 `127.0.0.1`）与端口 `8765`；可在设置中心“API 服务”配置绑定 IP 与端口，保存后立即热应用（无需重启），应用启动时按 `api-server.json` 自动监听并返回带 `?token=` 的访问 URL。
- 令牌模式：默认使用长期有效的自定义令牌（内置默认自定义令牌，可在设置中心替换；明文保存于 `api-server.json`），也可切换为每次启动随机生成的动态令牌（仅进程内存）；两种模式下当前令牌均在设置中心展示并复制。`api-server.json` 为 `schemaVersion: 2`（`bindIp`/`port`/`tokenMode`/`customToken`），兼容读取 v1（按自定义令牌默认值）。
- 空值：采样不可用时字段为 `null`，不伪造 0；`level` 为 `green`/`yellow`/`red`/`unknown`。
- 时间/单位：`observedAtMs` 毫秒时间戳；字节字段单位 bytes；网速单位 bytes/second；百分比 0–100；耗时 `durationMs` 毫秒。
- 版本兼容：`apiVersion` 为 `v1`；新增字段保持向后兼容，客户端应忽略未知字段并对 `null` 做降级处理。

## 2. Web HTTP API

### 2.1 页面与静态资源

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/`、`/index.html` | 嵌入式业务面板，无需 `Authorization`；JS 从 `?token=` 读取令牌 |
| GET | `/kmaster.png` | 产品 Logo |
| GET | `/favicon.ico` | 站点图标 |

### 2.2 `GET /api/v1/health`

```json
{
  "ok": true,
  "version": "1.0.0",
  "apiVersion": "v1",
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

- 常驻 API Server 在应用启动时按保存的绑定配置（默认本机第一块以太网卡 IPv4 / `8765`，无可用网卡回退 `127.0.0.1`）自动启动；绑定失败时 `WebPanelStatus.lastError` 返回诊断状态且不阻塞主应用启动。设置中心“API 服务”通过 `web_panel_set_config` 提交 `{ bindIp, port }`，成功后立即切换监听，失败时保留旧监听并返回错误。设置中心通过 `web_panel_set_token_config` 选择 `custom`/`dynamic` 模式与自定义令牌（校验 1–256 个可见 ASCII 字符且不含空格，保存失败不改变当前令牌）；同时展示并允许复制当前访问地址与访问令牌，`web_panel_rotate_token` 在自定义模式下替换并持久化新自定义令牌、动态模式下轮换内存动态令牌。

### 2.3 `GET /api/v1/monitor/snapshot`

返回 `BoostMonitorSnapshot`：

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

字段说明：

| 字段 | 类型 | 说明 |
|------|------|------|
| `cpuPercent` | number\|null | CPU 使用率 |
| `memoryPercent` | number\|null | 内存使用率 |
| `memoryTotalBytes` / `memoryUsedBytes` / `memoryFreeBytes` | number\|null | 物理内存总量/已用/空闲 |
| `systemDiskPercent` | number\|null | 系统盘（通常 C 盘）使用率 |
| `systemDiskTotalBytes` / `systemDiskUsedBytes` / `systemDiskAvailableBytes` | number\|null | 系统盘总量/已用/可用 |
| `networkReceivedBytesPerSecond` / `networkTransmittedBytesPerSecond` | number\|null | 选中物理网卡接收/发送速率（字节/秒） |
| `networkInterfaceName` | string\|null | 网卡名称 |
| `cpuLevel` / `memoryLevel` / `systemDiskLevel` | string | 绿/黄/红/未知等级 |

### 2.4 `GET /api/v1/boost/config`

返回能力、默认值、阈值与内存整理/进程清理策略摘要（来自 `rules/boost/policy.toml`）：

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
    "excludedNames": ["..."],
    "minWorkingSetMb": 20,
    "maxProcesses": 200,
    "timeoutSeconds": 10,
    "skipForeground": false
  },
  "processCleanup": {
    "neverKill": ["..."],
    "minWorkingSetMb": 100,
    "maxProcesses": 40,
    "timeoutSeconds": 10,
    "skipForeground": true
  }
}
```

### 2.5 `GET /api/v1/boost/plan`

返回默认 `{memoryRelease:true, processCleanup:false}` 的 `BoostPlan`：

```json
{
  "schemaVersion": 1,
  "supported": true,
  "steps": [
    { "id": "memory_release", "kind": "memoryRelease" }
  ]
}
```

### 2.6 `POST /api/v1/boost/run`

请求体（可省略，空体使用默认值）：

```json
{ "memoryRelease": true, "processCleanup": false }
```

- `processCleanup=true` 为高级可选操作，可能丢失未保存数据，GUI/面板必须先显式确认。
- 返回 `BoostRunResponse`：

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
  "memory": {
    "schemaVersion": 1,
    "status": "completed",
    "observedReductionBytes": 1449172992
  },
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

- 清理效用：`steps`（步骤状态、`observedReductionBytes`、`processedCount`、`durationMs`）、`totalObservedReductionBytes`、`memory`。
- 耗时：`durationMs`（总耗时）+ 每步 `durationMs`。
- 使用情况：`monitor` 为响应时刻最新发布的监控快照；不可用为 `null`；受采样周期影响可能略滞后于操作完成。
- `status`：`completed` / `partial` / `failed` / `busy` / `unsupported`。
- `totalObservedReductionBytes` 是系统级内存使用量前后采样差值，不代表逐进程释放量精确相加。

### 2.7 `GET /api/v1/boost/last`

返回最近一次 `BoostRunResponse`（其中 `monitor` 为查询时刻当前快照）；从未执行返回 `null`。

### 2.8 `GET /api/v1/overview`

返回概览页所需的全部结构化数据。数据来自常驻进程的采样状态、平台卷信息、最近一次清理扫描摘要和持久化清理历史；没有数据时对应字段为 `null`：

```json
{
  "schemaVersion": 1,
  "generatedAtMs": 1730000000000,
  "observedAtMs": 1730000000000,
  "deviceStatus": {
    "cpuPercent": 31.0,
    "memoryPercent": 86.0,
    "gpuPercent": 13.0,
    "cpuTemperatureCelsius": 61.0,
    "network": {
      "interfaceName": "Wi-Fi",
      "uploadBytesPerSecond": 45000.0,
      "downloadBytesPerSecond": 1250000.0
    },
    "diskIo": {
      "readBytesPerSecond": 43400000.0,
      "writeBytesPerSecond": 1350000.0
    }
  },
  "deviceInfo": {
    "hostName": "PC-NAME",
    "cpuModel": "Example CPU",
    "cpuNominalFrequencyMhz": 3600.0,
    "memoryTotalBytes": 68719476736,
    "gpuName": "Example GPU",
    "operatingSystem": "Windows",
    "osVersion": "11",
    "architecture": "x86_64",
    "uptimeSeconds": 1303680
  },
  "spaceCleanup": {
    "recommendedBytes": 66944000000,
    "safeBytes": 61000000000,
    "reclaimableBytes": 74000000000,
    "diskName": "C:",
    "scannedAtMs": 1730000000000
  },
  "diskSpace": {
    "systemVolume": {
      "name": "C:",
      "mountPoint": "C:\\",
      "totalBytes": 994660000000,
      "availableBytes": 115320000000,
      "usedBytes": 879340000000
    },
    "volumes": []
  },
  "cleanupHistory": {
    "ranges": [
      {
        "days": 30,
        "totalReleasedBytes": 7730000000,
        "cleanupCount": 11,
        "buckets": [
          { "dateKey": 20261209, "timestampMs": 1730000000000, "releasedBytes": 1024000000, "cleanupCount": 2 }
        ]
      }
    ]
  }
}
```

- `spaceCleanup` 取最近一次 `scan_cleanup_candidates` 结果；未扫描时各字段为 `null`。
- `cleanupHistory.ranges` 固定包含 `7`、`30`、`90` 天窗口，按本地日期聚合实际清理字节数；干跑记录不计入。
- 这是只读接口，不会触发扫描或清理。

### 2.8.1 `GET /api/v1/overview/cards`

“我的电脑”其余 4 个卡片数据的常驻服务聚合 API（设备状态、设备信息、启动项统计、磁盘空间）。响应 `schemaVersion: 1`，缺失值为 `null`，不伪造 0：

```json
{
  "schemaVersion": 1,
  "generatedAtMs": 1730000000000,
  "observedAtMs": 1730000000000,
  "deviceStatus": {
    "cpuPercent": 31.0,
    "memoryPercent": 86.0,
    "gpuPercent": 13.0,
    "cpuTemperatureCelsius": 61.0,
    "network": { "interfaceName": "Wi-Fi", "uploadBytesPerSecond": 45000.0, "downloadBytesPerSecond": 1250000.0 },
    "diskIo": { "readBytesPerSecond": 43400000.0, "writeBytesPerSecond": 1350000.0 }
  },
  "deviceInfo": {
    "hostName": "PC-NAME",
    "cpuModel": "Example CPU",
    "cpuNominalFrequencyMhz": 3600.0,
    "memoryTotalBytes": 68719476736,
    "gpuName": "Example GPU",
    "operatingSystem": "Windows",
    "osVersion": "11",
    "architecture": "x86_64",
    "uptimeSeconds": 1303680
  },
  "startup": {
    "total": 12,
    "enabled": 8,
    "disabled": 3,
    "leftover": 1,
    "recommendedDisableCount": 2,
    "scanId": "startup-...",
    "catalogRevision": "...",
    "scannedAtMs": 1730000000000,
    "complete": true
  },
  "diskSpace": {
    "systemVolume": {
      "name": "C:",
      "mountPoint": "C:\\",
      "totalBytes": 994660000000,
      "availableBytes": 115320000000,
      "usedBytes": 879340000000
    },
    "volumes": []
  }
}
```

- `deviceStatus` / `deviceInfo` 与旧 `/api/v1/overview` 同名字段结构一致。
- `startup` 数据来自当前启动项 catalog：30 秒内缓存视为新鲜；过期/无缓存时触发一次只读扫描，扫描失败或与其他扫描冲突时退回已有缓存，仍不可用则为 `null`。
- 启动项统计：`leftover` 为可移除孤立项或手工清理项；`enabled`/`disabled` 仅统计可管理且非 leftover 项；`total = enabled + disabled + leftover`；`recommendedDisableCount` 为“智能推荐”可禁用项数量。

### 2.8.2 概览一键智能加速 API

将“我的电脑 / 一键加速”按钮能力抽取为常驻服务 API，固定执行“智能推荐”安全方案（并行内存整理、C 盘深度清理智能推荐、启动项智能推荐清理），不接受调用方传入规则名或路径：

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/v1/overview/smart-boost/run` | 执行一次智能加速并阻塞返回最终快照 |
| GET | `/api/v1/overview/smart-boost/status` | 查询当前/最近一次运行快照（进度、步骤状态、结果） |
| POST | `/api/v1/overview/smart-boost/cancel` | 请求取消当前运行并返回当前快照 |

- 同一时刻只允许一个运行；运行中再次调用 `run` 返回 HTTP 409，错误体 `{ "error": { "code": "operation_busy", "message": "smart boost is already running" } }`。
- 取消语义：置取消标记并调用清理扫描/清理执行/清理助手/启动项扫描/启动项变更取消；已完成的清理或启动项变更不自动回滚；内存整理一旦开始原生调用不会被中途打断。

`SmartBoostSnapshot`：

```json
{
  "schemaVersion": 1,
  "jobId": "smart-boost-...",
  "status": "completed",
  "progress": 100,
  "cancelRequested": false,
  "startedAtMs": 1730000000000,
  "finishedAtMs": 1730000002400,
  "durationMs": 2400,
  "steps": {
    "memory": "completed",
    "deepCleanup": "completed",
    "startup": "completed"
  },
  "result": {
    "schemaVersion": 1,
    "status": "completed",
    "memoryFreedBytes": 1449172992,
    "memoryItems": 1,
    "deepFreedBytes": 123456,
    "deepItems": 3,
    "startupItems": 2,
    "totalItems": 6,
    "durationMs": 2400,
    "memory": {
      "status": "completed",
      "items": 1,
      "observedReductionBytes": 1449172992,
      "durationMs": 2120
    },
    "deepCleanup": {
      "status": "completed",
      "items": 3,
      "releasedBytes": 123456,
      "failedItems": 0,
      "ruleIds": ["..."],
      "durationMs": 1800
    },
    "startup": {
      "status": "completed",
      "items": 2,
      "plannedItems": 2,
      "failedItems": 0,
      "itemIds": ["..."],
      "durationMs": 500
    }
  }
}
```

- `status`：`idle`（从未运行）/ `running` / `completed` / `cancelled` / `failed`；`result` 仅在运行结束后非空。
- 步骤状态：`pending` / `running` / `completed` / `cancelled` / `unsupported` / `failed` / `busy`。
- `progress`：开始 5；内存步骤终止 +25、深度清理终止 +40、启动项终止 +25；结束后 100（运行中最高 95）。
- 总体状态：存在取消请求为 `cancelled`；否则任一步骤 `completed` 为 `completed`；全部失败/取消/忙且无成功步骤为 `failed`。
- 深度清理读取 `settings.json` 的 `scanExclusionPreferences`（`cleanup` 作用域）；偏好存在但无效时深度清理步骤 `failed`（fail-closed），不会以空排除项执行。Windows 非管理员优先通过既有高权限清理助手执行，失败按既有语义回退 Core。
-  启动项步骤使用与桌面端一致的智能推荐规则（Core `startup::recommendation`）：仅禁用已启用、可管理的启动文件夹/计划任务/高级自动运行用户项；保留系统/安全/输入法/驱动/Windows 路径等受保护项。

### 2.9 错误格式

```json
{ "error": { "code": "unauthorized", "message": "missing or invalid token" } }
```

| HTTP | code | 说明 |
|------|------|------|
| 400 | `invalid_request` | 请求体 JSON/字段非法 |
| 400 | `bad_request` | HTTP 格式错误 |
| 400 | `request_too_large` | 请求超过 64 KiB |
| 401 | `unauthorized` | 缺少/错误 Bearer token |
| 404 | `not_found` | 未知路由 |
| 405 | `method_not_allowed` | 路径存在但方法不支持 |
| 409 | `operation_busy` | 已有智能加速任务在运行 |
| 500 | `boost.unavailable` | 智能加速执行失败 |
| 500 | `monitor.unavailable` | 监控状态不可用 |
| 500 | `overview.unavailable` | 概览快照生成失败 |

### 2.10 第三方调用示例

```bash
BASE="http://172.16.100.2:8765"  # 按实际绑定 IP/端口替换
TOKEN="<token>"

# 1) 获取监控数据
curl -sS -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/monitor/snapshot"

# 2) 获取概览页结构化数据
curl -sS -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/overview"

# 3) 一键加速（返回清理效用、耗时与操作后监控数据）
curl -sS -X POST \
  -H "Authorization: Bearer ${TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"memoryRelease":true,"processCleanup":false}' \
  "${BASE}/api/v1/boost/run"

# 4) 我的电脑 4 卡片聚合数据
curl -sS -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/overview/cards"

# 5) 一键智能加速（阻塞返回最终快照）
curl -sS -X POST -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/overview/smart-boost/run"

# 6) 查询进度 / 取消
curl -sS -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/overview/smart-boost/status"
curl -sS -X POST -H "Authorization: Bearer ${TOKEN}" "${BASE}/api/v1/overview/smart-boost/cancel"
```

## 3. Tauri 本地 API（invoke）

| 命令 | 请求参数 | 返回 | 说明 |
|------|----------|------|------|
| `boost_monitor_snapshot` | 无 | `BoostMonitorSnapshot` | 与 Web 监控快照完全一致 |
| `boost_plan` | `{ options?: BoostOptions }` | `BoostPlan` | 计划预览 |
| `boost_run` | `{ options?: BoostOptions }` | `BoostRunResponse` | 执行加速并返回 `monitor`；Windows 优先走常驻特权服务 `boost` 任务，不可用时回退用户态 |
| `boost_last_result` | 无 | `BoostRunResponse \| null` | 最近结果 + 当前 `monitor` |
| `system_overview_info` | 无 | `DeviceOverviewInfo` | 设备名称/系统/架构/运行时间 |
| `overview_get_snapshot` | 无 | `OverviewSnapshot` | 与 `GET /api/v1/overview` 相同结构 |
| `overview_get_cards` | 无 | `OverviewCardsSnapshot` | 与 `GET /api/v1/overview/cards` 相同结构（4 卡片聚合） |
| `overview_smart_boost_run` | 无 | `SmartBoostSnapshot` | 与 `POST /api/v1/overview/smart-boost/run` 相同；并发返回 `operationBusy` |
| `overview_smart_boost_status` | 无 | `SmartBoostSnapshot` | 与 `GET /api/v1/overview/smart-boost/status` 相同 |
| `overview_smart_boost_cancel` | 无 | `SmartBoostSnapshot` | 与 `POST /api/v1/overview/smart-boost/cancel` 相同 |
| `web_panel_status` | 无 | `WebPanelStatus` | 状态：`enabled/lanEnabled/bindIp/defaultBindIp/port/bindAddress/accessUrl/token/tokenMode/customToken/lastError` |
| `web_panel_set_config` | `{ bindIp: string, port: number }` | `WebPanelStatus` | 设置绑定 IP/端口并立即热应用（持久化到 `api-server.json`；失败回滚旧监听返回错误） |
| `web_panel_set_token_config` | `{ mode: "custom" \| "dynamic", customToken?: string }` | `WebPanelStatus` | 选择令牌模式/保存自定义令牌并立即生效（持久化 schemaVersion 2；失败返回错误且当前令牌不变） |
| `web_panel_set_enabled` | `{ enabled, lan?, port? }` | `WebPanelStatus` | 启停/绑定；LAN 模式绑定私有地址（内部持有 `AppHandle` 供常驻服务 API 使用） |
| `web_panel_rotate_token` | 无 | `WebPanelStatus` | 轮换 token：自定义模式替换并持久化新自定义令牌，动态模式轮换内存动态令牌 |

`BoostOptions`：`{ memoryRelease?: boolean; processCleanup?: boolean }`（默认 true/false）。
`WebPanelStatus`：`{ enabled, lanEnabled, bindIp, defaultBindIp, port, bindAddress, accessUrl, token, tokenMode, customToken, lastError }`。`token` 是当前生效令牌（自定义或动态），`defaultBindIp` 为后端探测的默认以太网卡 IP（无可用网卡时为 `127.0.0.1`）。

其他本地命令（清理、分析、应用、隐私、启动项、系统设置、历史、特权任务等）注册于 `src-tauri/src/lib.rs`，参数/返回类型见 `src-tauri/src/commands/` 与前端 `src/lib/services/`；这些模块保持上游语义并已做品牌/身份适配。

## 4. 特权服务协议 v2（摘要）

- 传输：本地命名管道，4 字节小端长度前缀 + UTF-8 JSON，单帧 ≤ 64 KiB。
- 请求：`schemaVersion: 2`、`requestId`、`operation`、`params`；拒绝未知字段。
- 操作：`health`、`cpuTemperature`、`taskList`、`taskStatus`、`taskResult`、`taskCancel`、`taskSubmit`。
- 能力：`cpuTemperature`、`boost`、`optimization`。
- 任务状态：`queued`/`running`/`completed`/`partial`/`failed`/`cancelled`。
- 隔离：服务端由管道客户端 PID 解析 SID/会话；任务/结果按请求者隔离；boost 仅作用于请求者会话与属主进程。
- 结果：`CpuTemperature`、`Boost`、`BoostPreview`、`Operation`、`Optimization`；`Optimization` 含 `backupId`、`rules[]`、`verified`。
- 完整 Rust 类型与校验：`src-tauri/crates/kmastermgr-privileged-protocol/src/lib.rs`。

## 5. 版本与兼容策略

- 当前 API `apiVersion: "v1"`，快照 `schemaVersion: 1`；新增字段保持向后兼容；CL-026 新增 `/api/v1/overview/cards` 与 `/api/v1/overview/smart-boost/*`，旧 `/api/v1/overview`、`/api/v1/boost/*` 契约不变；CL-030 扩展 `WebPanelStatus` 字段与 `web_panel_set_token_config`，`api-server.json` 升级 schemaVersion 2 并兼容读取 v1。
- 客户端应容忍未知/新增字段，对 `null` 做降级处理；不要根据自由文本推断状态。
- 修改接口契约必须同步更新本文件、`docs/interfaces.md`、`docs/web-api.md`（Web 变更）与相关测试。
