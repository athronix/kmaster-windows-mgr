# CL-002 协议 v2 模型与编解码

## 调研

现有 `mangodisk-privileged-protocol` 为 schema v1，仅支持 `health`/`cpuTemperature` 两个只读操作，单帧上限 8 KiB，缺少任务模型、错误结构和能力请求校验。

## 目标

- 升级到 schema v2 与 64 KiB 帧上限；
- 保持 `health`、`cpuTemperature` 强类型语义；
- 新增 `taskList`、`taskStatus`、`taskResult`、`taskCancel`、`taskSubmit`；
- 定义有界任务摘要/快照/事件/结果、结构化错误与分页参数校验；
- 所有请求/响应继续 `deny_unknown_fields`，拒绝非法任务 ID 与不匹配参数。

## 结论

协议 crate 保持独立、无 OS 依赖；变更集中于 `src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`。任务执行实现由 CL-003 负责。
