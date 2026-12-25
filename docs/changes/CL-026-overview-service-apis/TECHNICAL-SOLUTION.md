# CL-026 技术方案

## 1. 契约

### 1.1 卡片聚合 API

- Tauri：`overview_get_cards() -> OverviewCardsSnapshot`
- Web：`GET /api/v1/overview/cards`
- 响应（schemaVersion 1，camelCase，缺失值为 `null`，不伪造 0）：

```json
{
  "schemaVersion": 1,
  "generatedAtMs": 1766000000000,
  "observedAtMs": 1766000000000,
  "deviceStatus": {
    "cpuPercent": 12.5,
    "memoryPercent": 58.0,
    "gpuPercent": null,
    "cpuTemperatureCelsius": null,
    "network": {
      "interfaceName": "WLAN",
      "uploadBytesPerSecond": 1200.0,
      "downloadBytesPerSecond": 25000.0
    },
    "diskIo": { "readBytesPerSecond": null, "writeBytesPerSecond": null }
  },
  "deviceInfo": {
    "hostName": "KMaster-PC",
    "cpuModel": "Example CPU",
    "cpuNominalFrequencyMhz": 3200.0,
    "memoryTotalBytes": 17179869184,
    "gpuName": "Example GPU",
    "operatingSystem": "windows",
    "osVersion": "11",
    "architecture": "aarch64",
    "uptimeSeconds": 3600
  },
  "startup": {
    "total": 12,
    "enabled": 8,
    "disabled": 3,
    "leftover": 1,
    "recommendedDisableCount": 2,
    "scanId": "startup-...",
    "catalogRevision": "...",
    "scannedAtMs": 1766000000000,
    "complete": true
  },
  "diskSpace": {
    "systemVolume": {
      "name": "C:",
      "mountPoint": "C:\\",
      "totalBytes": 512000000000,
      "availableBytes": 149000000000,
      "usedBytes": 363000000000
    },
    "volumes": []
  }
}
```

- `deviceStatus` / `deviceInfo` 复用旧概览的设备状态与设备信息投影。
- `startup`：优先复用 Core 当前启动项 catalog 会话（30 秒内视为新鲜）；否则触发 `StartupService::scan()`，扫描失败（含忙）时退回已有缓存，仍不可用则为 `null`。
- 启动项统计规则与前端一致：leftover = `removableOrphan` 或手工清理项（`missingTarget` 且不可移除且非 systemManaged/policyManaged，macOS 过期登录记录例外）；manageable = `toggleable|elevationRequired` 且状态为 enabled/disabled；`total = enabled + disabled + leftover`；`recommendedDisableCount` 为智能推荐禁用项数量。

### 1.2 一键智能加速 API

- Tauri：`overview_smart_boost_run`、`overview_smart_boost_status`、`overview_smart_boost_cancel`
- Web：
  - `POST /api/v1/overview/smart-boost/run`
  - `GET /api/v1/overview/smart-boost/status`
  - `POST /api/v1/overview/smart-boost/cancel`
- `run` 不接受调用方规则/路径参数，固定执行“智能推荐”安全方案；请求同步阻塞直至本次运行结束并返回最终快照。运行期间可通过另外两个端点轮询进度与请求取消。并发调用 `run` 返回 HTTP 409 `{ "error": { "code": "operation_busy", "message": "smart boost is already running" } }`，Tauri 返回 `operationBusy`。
- 快照结构：

```json
{
  "schemaVersion": 1,
  "jobId": "smart-boost-...",
  "status": "completed",
  "progress": 100,
  "cancelRequested": false,
  "startedAtMs": 1766000000000,
  "finishedAtMs": 1766000002400,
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

- `status`：`idle` / `running` / `completed` / `cancelled` / `failed`；`result` 仅在运行结束后非空。
- 步骤状态：`pending` / `running` / `completed` / `cancelled` / `unsupported` / `failed` / `busy`。
- `progress`：运行开始 5，内存步骤终止 +25，深度清理终止 +40，启动项终止 +25，结束 100（运行中最高 95）。
- 总体状态语义：取消请求被接受后为 `cancelled`；否则任一步骤 `completed` 为 `completed`；全部失败/取消且无成功步骤为 `failed`。

## 2. Rust 分层设计

### 2.1 Core（平台无关规则，可单测）

- `kmastermgr-core::startup::recommendation`（新增）：
  - `recommended_startup_disable_item_ids(&StartupCatalog) -> Vec<String>`
  - `is_smart_recommended_startup_disable` / `is_protected_startup_artifact` / `is_update_related_startup`
  - `startup_card_stats(&StartupCatalog) -> StartupCardStats`
  - 规则逐条对齐 `src/lib/utils/startup/startup-smart-recommendation.ts` 与 `startup-view.ts` 统计。
- `kmastermgr-core::cleanup::recommendation`（新增）：
  - `recommended_cleanup_rule_ids(&[ScanRuleResult]) -> Vec<String>`
  - 对齐前端 `recommendedRuleIds` + `bulkSelectableBytesForRule` / `sourceSelectable`（截断源保留规则总量；完整源排除 blocked 源；project 规则的 `requiresClose` 视为可选）。
- `StartupService::catalog_snapshot() -> Option<StartupCatalog>`（新增）：读取当前已缓存的 catalog 会话，供卡片聚合复用。

### 2.2 宿主服务层（`src-tauri/src/services/`）

- `services/scan_exclusions.rs`（新增）：
  - 通过 `tauri_plugin_store` 读取 `settings.json` 的 `scanExclusionPreferences`，解析 `cleanup` 作用域路径与名称排除项。
  - 文件/键不存在 → 空排除项；存在但无效（schemaVersion 非 2/3、条目非法、超限等）→ 返回错误，由调用方 fail-closed，不执行清理。
- `services/smart_boost.rs`（新增）：
  - 全局任务状态机（`idle/running/completed/cancelled/failed`、进度、取消标记、步骤状态、最终结果），单实例互斥（`AtomicBool` + Drop 守卫）。
  - 三个步骤并行执行（`std::thread::scope`），每步开始/结束更新状态：
    1. 内存：`resident::memory_release::execute_configured(&app, false, None)`（沿用偏好/排除项/串行锁），完成后 `ResidentState::wake()`。
    2. 深度清理：读取清理排除项（失败则步骤 `failed`）→ `CleanupScanService::scan_with_exclusions` 标准扫描 → `record_cleanup_scan` → Core 推荐规则 → `CleanupService::execute_deep_cleanup_step_with_exclusions_and_progress`；Windows 非管理员优先 `services::cleanup_helper::execute_with_privileges`（Completed/Cancelled/Fallback 语义与 `execute_cleanup` 一致）。
    3. 启动项：`StartupService::scan()`（忙时短暂重试；取消则中止）→ Core 推荐禁用项 → `prepare_change(disabled)` → `execute_change(plan_id, Some("KmasterMgr requires administrator permission to change startup items"))`；无推荐项或计划无实际变更时直接完成。
  - 取消：置取消标记、调用 Core 取消令牌（清理扫描/清理执行/清理助手/启动项扫描/启动项变更），不新增回滚语义。
  - 日志使用稳定事件名记录开始/步骤结果/完成的状态、数量、耗时与有界错误文本。
- `commands/system_overview.rs`：
  - 新增 `OverviewCardsSnapshot`/`OverviewStartupCard` 与 `overview_get_cards` 命令。
- `commands/smart_boost.rs`（新增）：薄 Tauri 命令适配，使用 `run_blocking` 包装服务层。
- `web_panel/mod.rs`：
  - `handle_connection`/`serve`/`web_panel_set_enabled` 传递 `AppHandle`；新增 4 条路由、409 响应与错误码；`health` 增加 `canOverviewCards`/`canSmartBoost` 与 endpoints。
- `lib.rs`：注册 4 个新 Tauri 命令。

## 3. 前端接入

- 新增 `src/lib/models/system-resources/overview-cards.ts` 与 `src/lib/services/system-resources/overview-service.ts`（`cards`、`smartBoostRun`、`smartBoostStatus`、`smartBoostCancel`）。
- `src/stores/smart-boost-store.ts`：改为调用 `OverviewService.smartBoostRun()`，运行期间轮询 `smartBoostStatus()` 更新进度，取消调用 `smartBoostCancel()`；结果映射为既有 `SmartBoostResult` 字段；完成后刷新托盘读数与系统磁盘。
- `src/pages/overview/index.vue`：
  - 设备信息、启动项卡片、磁盘空间接入 `OverviewService.cards()`（启动项/设备状态保留现有 reading/catalog fallback；设备状态实时值继续来自 reading，缺失时用卡片快照 fallback）。
  - 页面挂载/激活时在启动项扫描后刷新卡片；一键加速完成后刷新清理扫描、启动项 catalog 与卡片数据。

## 4. 文档与兼容

- 旧 `/api/v1/overview`、`overview_get_snapshot`、`/api/v1/boost/*` 保持不变。
- 更新 `docs/api/API_DOC.md`、`docs/web-api.md`、`docs/interfaces.md`、`docs/architecture.md`、`docs/product-features.md`、`docs/test-plan.md`、`docs/test-cases.md` 及 `.dev` 六索引与台账。
