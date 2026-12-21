# KMaster Web API 与远程面板

KMaster Windows Manager 可以通过内置远程面板在同一台机器或局域网内提供监控与一键加速能力。默认关闭，仅绑定回环地址 `127.0.0.1:47810`；开启 LAN 模式时只绑定当前主机的私有网段地址。

## 安全与访问

- 除 `/`、`/index.html`、`/kmaster.png`、`/favicon.ico` 外，所有 API 都要求请求头：
  `Authorization: Bearer <token>`
- token 由 GUI 侧栏 `W` 按钮开启面板时生成，可在面板设置中轮换（`web_panel_rotate_token`）。
- GUI 展示的访问地址已内嵌 token：`http://{ip}:{port}/?token={token}`。远程面板从 URL 查询参数读取 token 并以 Bearer 方式调用 API，页面不提供手工令牌输入框。
- 远程面板只在内存中保存 token，不落盘。
- 使用 HTTP，仅在可信私有网络内开启；不要把端口暴露到公网。
- 建议仅以当前登录用户运行 KMaster，关闭共享网络。

## 页面资源

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/`、`/index.html` | 嵌入式远程面板，无需 `Authorization` 头；页面从 `?token=` 读取令牌 |
| GET | `/kmaster.png` | 产品 Logo（内嵌） |
| GET | `/favicon.ico` | 站点图标（内嵌） |

## API 端点

### 健康检查

`GET /api/v1/health`

返回：
```json
{
  "ok": true,
  "apiVersion": "1",
  "version": "1.0.0",
  "capabilities": {
    "canBoost": true,
    "canSample": true,
    "canConfigureBoost": true,
    "canProcessCleanup": true
  },
  "endpoints": [
    "/api/v1/health",
    "/api/v1/monitor/snapshot",
    "/api/v1/boost/config",
    "/api/v1/boost/plan",
    "/api/v1/boost/run",
    "/api/v1/boost/last"
  ]
}
```

### 监控快照

`GET /api/v1/monitor/snapshot`

返回 `BoostMonitorSnapshot`：
```json
{
  "schemaVersion": 1,
  "observedAtMs": 1730000000000,
  "cpuPercent": 23.0,
  "memoryPercent": 58.0,
  "systemDiskPercent": 71.0,
  "cpuLevel": "green",
  "memoryLevel": "green",
  "systemDiskLevel": "yellow"
}
```
`cpuPercent` / `memoryPercent` / `systemDiskPercent` 可能为 `null`；`level` 为 `green`、`yellow`、`red` 或 `unknown`。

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

请求体为 `BoostOptions`，可省略：
```json
{ "memoryRelease": true, "processCleanup": false }
```

`processCleanup=true` 属于高级可选操作，可能丢失未保存数据，前端必须先给出显式确认。

返回 `BoostOutcome`：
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
  "durationMs": 2462
}
```
`totalObservedReductionBytes` 是系统级内存使用量前后采样差值，不代表每个进程释放量精确相加。`status` 取值：`completed`、`partial`、`failed`、`busy`、`unsupported`。

### 最近一次加速结果

`GET /api/v1/boost/last`

返回最近一次 `BoostOutcome`，尚未执行过则返回 `null`。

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
- `monitor.unavailable`（500）：监控状态不可用

## Tauri 等价命令

GUI 侧栏一键加速卡与远程面板共享同一套核心：
- `boost_monitor_snapshot`：读取监控快照
- `boost_run`：执行一键加速
- `boost_last_result`：读取最近结果
- `boost_plan`：读取加速计划
- `web_panel_status` / `web_panel_set_enabled` / `web_panel_rotate_token`：管理远程面板

GUI 与远程 WebUI 均展示 CPU/内存/C盘三个等级指标、一键加速小飞机图标、高级进程清理确认、释放 MB/结束进程数/耗时结果，并以 2 秒周期刷新监控快照。