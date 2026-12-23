# 虚拟机管家 API 文档

- 版本：v1.0（产品改名同步 + 概览/监控/加速 API 扩展）
- 更新：2026-12-22
- 产品身份：中文名 `虚拟机管家`，英文/包名 `KmasterMgr`；Web 面板标题使用 `虚拟机管家`，日志/User-Agent 使用 `KmasterMgr/`
- 适用范围：Web HTTP API、Tauri 本地 API、特权服务协议摘要
- 快速参考：`docs/web-api.md`

## 1. 通用约定

- 字段命名：Web API 与 Tauri API 统一 `camelCase` JSON。
- 认证：Web API 除静态页面/图标外均要求 `Authorization: Bearer <token>`；无/错 token 返回 401。
- 地址：`http://{lan-ip}:{port}`，默认端口 `47810`；桌面端 `W` 按钮启用后生成带 `?token=` 的访问 URL。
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
    "canBoost": true,
    "canSample": true,
    "canConfigureBoost": true,
    "elevated": false
  },
  "endpoints": [
    "/api/v1/health",
    "/api/v1/overview",
    "/api/v1/monitor/snapshot",
    "/api/v1/boost/config",
    "/api/v1/boost/plan",
    "/api/v1/boost/run",
    "/api/v1/boost/last"
  ]
}
```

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
| 500 | `monitor.unavailable` | 监控状态不可用 |
| 500 | `overview.unavailable` | 概览快照生成失败 |

### 2.10 第三方调用示例

```bash
BASE="http://172.19.0.1:47810"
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
| `web_panel_status` | 无 | `WebPanelStatus` | 面板状态/URL/token |
| `web_panel_set_enabled` | `{ enabled, lan?, port? }` | `WebPanelStatus` | 启停/绑定；LAN 模式绑定私有地址 |
| `web_panel_rotate_token` | 无 | `WebPanelStatus` | 轮换 token |

`BoostOptions`：`{ memoryRelease?: boolean; processCleanup?: boolean }`（默认 true/false）。
`WebPanelStatus`：`{ enabled, lanEnabled, port, bindAddress, accessUrl, token }`。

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

- 当前 API `apiVersion: "v1"`，快照 `schemaVersion: 1`；新增字段保持向后兼容。
- 客户端应容忍未知/新增字段，对 `null` 做降级处理；不要根据自由文本推断状态。
- 修改接口契约必须同步更新本文件、`docs/interfaces.md`、`docs/web-api.md`（Web 变更）与相关测试。
