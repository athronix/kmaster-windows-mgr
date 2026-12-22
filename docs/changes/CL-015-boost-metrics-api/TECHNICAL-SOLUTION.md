# CL-015 技术方案：一键加速监控与结果 API 完善

## 变更设计

### 统一快照模型

- `src-tauri/crates/mangodisk-core/src/boost/models.rs` 扩展 `BoostMonitorSnapshot`：
  - 内存：`memoryTotalBytes`、`memoryUsedBytes`、`memoryFreeBytes`；
  - 系统盘：`systemDiskTotalBytes`、`systemDiskUsedBytes`、`systemDiskAvailableBytes`；
  - 网速：`networkReceivedBytesPerSecond`、`networkTransmittedBytesPerSecond`、`networkInterfaceName`。
  - 保留已有百分比、`cpuLevel` / `memoryLevel` / `systemDiskLevel` 与 `schemaVersion = 1`，向后兼容。

### 本地 API 与 Web API 共用投影

- `src-tauri/src/commands/boost.rs`：
  - 新增纯函数 `monitor_snapshot_from_resources` 与读取态函数 `monitor_snapshot`，供 Tauri 命令和 Web 面板共同调用，消除重复逻辑。
  - 新增 `BoostRunResponse`：通过 `#[serde(flatten)]` 保留 `BoostOutcome` 全部字段，并附加 `monitor: Option<BoostMonitorSnapshot>`。
  - `boost_run` 返回 `BoostRunResponse`；`boost_last_result` 返回附带当前快照的最近结果；`boost_monitor_snapshot` 返回扩展后的快照。
- `src-tauri/src/web_panel/mod.rs`：
  - `GET /api/v1/monitor/snapshot` 调用共享 `monitor_snapshot`。
  - `POST /api/v1/boost/run` 返回 `run_with_monitor` 生成的 `BoostRunResponse`。
  - `GET /api/v1/boost/last` 返回 `last_result_with_monitor`。

### 前端类型与文档

- `src/lib/services/boost/boost-service.ts` 同步扩展 `BoostMonitorSnapshot` 与 `BoostOutcome.monitor`。
- GUI/Web 面板在加速响应携带 `monitor` 时立即更新读数，原有刷新逻辑保留。
- `docs/web-api.md` 增加第三方调用两个核心 API 的说明、字段含义、示例与本地 Tauri 等价命令。

## 验证

- Rust 单元测试：`monitor_snapshot_exposes_resource_details_and_network_rates` 验证内存容量、系统盘容量、网速字段映射。
- 前端 `pnpm build:frontend` 类型与构建检查。
- 本地/远程 API 冒烟：确认 `boost_monitor_snapshot` 与 `GET /api/v1/monitor/snapshot` 返回新字段，`boost_run` 与 `POST /api/v1/boost/run` 返回清理效用与 `monitor`。
