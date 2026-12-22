# CL-015 调研：一键加速监控与结果 API 完善

## 现状

- Web `GET /api/v1/monitor/snapshot` 与本地 `boost_monitor_snapshot` 仅返回 CPU 百分比、内存百分比、系统盘百分比及风险等级。
- `ResourceReadings` 实际已经包含：
  - 内存 `MemoryOverview` 的 `total_bytes`、`used_bytes`、`free_bytes`；
  - 系统盘 `DiskUsage` 的 `total_bytes`、`used_bytes`、`available_bytes`；
  - 网卡 `NetworkRate` 的 `received_bytes_per_second`、`transmitted_bytes_per_second` 与 `interface.name`。
- Web `POST /api/v1/boost/run` 与本地 `boost_run` 只返回 `BoostOutcome`（步骤、释放字节、耗时），没有附带操作后的使用情况快照。
- 快照投影逻辑在 `web_panel/mod.rs` 与 `commands/boost.rs` 各维护一份。

## 需求

- 获取 CPU、内存、C 盘容量与网速使用情况数据。
- 一键加速后返回清理效用数据、耗时及上述使用情况数据。
- 两个 Web API 与本地 Tauri API 保持一致，并更新文档供第三方（远程）调用。

## 边界

- 不新增权限或鉴权方式，继续使用 Bearer token。
- 监控采样周期保持不变；操作后快照使用响应时刻最新发布的监控读数。
- 不改变加速计划与执行语义。
