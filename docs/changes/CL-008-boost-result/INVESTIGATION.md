# CL-008 结构化加速结果调研

## 现状

- 服务端 `windows/boost.rs` 已采集 `GlobalMemoryStatusEx` 的可用物理内存前后值，但 `BoostRunSummary` 只暴露 `status`、`total_observed_reduction_bytes`、`processed_count`。
- `TaskResult::Boost`（协议 v2）只有 4 个字段，无法展示整理前后内存占用、内存整理成功/失败数、进程清理匹配数、耗时及验证状态。
- 前端任务中心只渲染一行摘要，无法区分内存整理与进程清理效果。
- 进程清理在无候选时仍返回成功状态（`terminate_background` 返回 `Ok(0)`），需要区分 skipped/完成。

## 目标

在不增加破坏性操作面的前提下，把已有测量与计数结构化透出，并补充结果验证状态：

- 内存占用百分比（dwMemoryLoad）前后值与可用物理内存前后值；
- 内存整理处理进程数/失败数；
- 进程清理匹配数/结束数；
- 总耗时（毫秒）与 `verified` 标记；
- 协议严格校验数值范围；前端任务中心显示结构化摘要。
