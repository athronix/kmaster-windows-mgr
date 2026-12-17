# CL-008 技术方案

## 协议模型

扩展 `TaskResult::Boost` 字段（保持 schema v2 标签 `kind="boost"`）：

- `before_memory_load_percent: Option<u8>`、`after_memory_load_percent: Option<u8>`（<=100）
- `before_available_bytes: Option<u64>`、`after_available_bytes: Option<u64>`
- `total_observed_reduction_bytes: Option<u64>`
- `memory_trimmed_processes: u32`、`memory_failed_processes: u32`
- `process_matched_count: u32`、`processed_count: u32`
- `duration_ms: u64`
- `verified: bool`
- `message: Option<String>`

`validate()` 检查百分比 <=100、消息长度边界；保持 `BoostTaskStatus` 枚举不变。

## 服务端采集

- `MemoryStatus` 从 `MEMORYSTATUSEX` 读取 `dwMemoryLoad` 与 `ullAvailPhys`，返回 `{ load_percent, available_bytes }`。
- `trim_memory` 返回 `MemoryTrimStats { trimmed, failed, matched }`，`failed` 为 `EmptyWorkingSet` 失败计数；无任何可整理进程时仍返回失败错误，保持既有语义。
- `terminate_background` 返回 `ProcessCleanupStats { matched, terminated }`；`matched==0` 时状态记为 Skipped 语义（通过 message/计数表达，不虚报结束成功）。
- `BoostRunSummary` 增加上述字段；`verified` 定义为：内存步骤已请求时 before/after 均成功采样，且整体状态为 Completed/Partial/Failed 而非 Busy/Unsupported；若内存步骤未请求，则要求清理步骤成功执行。
- `duration_ms` 由 `run()` 开始时刻到结束计算。

## 前端与服务映射

- `privileged-task-service.ts` 的 boost 结果类型增加新字段。
- 任务中心摘要显示：状态、可用内存减少 MB、前后加载百分比（若存在）、内存整理数量、进程结束数量、耗时、验证标记。
- 11 个语言包仅新增必要字段/保持既有 taskCenter 文案；如摘要为纯数字+符号则无需新增文案。
- `windows/server.rs` 将 `BoostRunSummary` 全量映射到 `TaskResult::Boost`。

## 测试

- protocol：新增 boost 结果字段边界校验测试（load >100 拒绝、合法结果通过）。
- privileged boost：新增纯映射/统计构造测试（不执行真实系统操作）；空请求 unsupported 保持既有字段。
- 现有 runtime fake handler 的 `TaskResult::Boost` 构造同步更新。
- frontend：Vitest 更新结果类型相关单测（若存在）；运行 `vue-tsc --noEmit`。
