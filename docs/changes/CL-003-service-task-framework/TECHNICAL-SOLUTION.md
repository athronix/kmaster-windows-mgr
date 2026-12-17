# CL-003 技术方案

## 文件

- 新建 `src-tauri/crates/mangodisk-privileged/src/runtime.rs`
- `src-tauri/crates/mangodisk-privileged/src/lib.rs` 导出 `runtime`
- `src-tauri/crates/mangodisk-privileged/src/windows/server.rs` 仅做协议 v2 `Health.protocol_version` 与新增操作的最小编译适配（CL-004 完整接线）

## 设计

- `TaskManager` 持有 `Mutex<ManagerState>` 与 `Condvar`，`submit()` 校验请求和能力注册后生成 `task-N` 并启动工作线程；
- 同能力并发组存在非终态任务时返回 `Busy`；任务缓存达到 64 个时淘汰最旧终态任务，无终态可淘汰返回 `Busy`；
- `TaskContext` 提供 `is_cancelled()` 与 `stage()/stage_message()`，事件序号单调递增并按 `MAX_EVENTS_PER_TASK` 截断；
- handler 结果映射：`Completed/Partial/Failed`，取消或 `Cancelled` 错误映射为 `Cancelled`，非注册能力返回 `Unsupported`；
- `task_status` 返回 `sinceSeq` 之后最多 128 条事件；`list_tasks` 返回最新优先分页摘要。

## 安全

测试全部使用内存 fake handler；真实能力注册由后续 CL 按权限边界接入。
