# CL-002 技术方案

## 模型

- `SCHEMA_VERSION = 2`、`MAX_FRAME_BYTES = 64 KiB`；
- 任务限制：最多 64 个任务、每任务 256 条事件、事件分页最多 128、任务分页最多 64；
- `Operation`：`health`、`cpuTemperature`、`taskList`、`taskStatus`、`taskResult`、`taskCancel`、`taskSubmit`；
- `Request { schemaVersion, requestId, operation, params? }`，`validate()` 要求操作与 `params` 匹配；
- `CapabilityRequest { capability, boost? }` 严格校验能力与载荷；
- 任务状态：`queued`、`running`、`completed`、`partial`、`failed`、`cancelled`；
- `TaskEvent` 要求 `seq` 严格递增、`progress <= 100`、阶段/消息有界；
- `Reply` 包含 `Rejected { error }` 结构化错误，`Response::validate` 校验对应操作、任务状态与结果一致性。

## 兼容性

旧 schema v1 请求返回 `Rejected`/解析失败，不崩溃；客户端认证与管道逻辑保持不变由 CL-004 接线。
