# CL-010 技术方案：可恢复的声明式系统优化规则

## 目标

在特权服务中新增 `optimization` 任务能力，按共享 TOML 规则对低风险 HKLM 注册表项执行预览、备份、应用、回读验证与恢复。所有自动化测试只验证解析、过滤与序列化逻辑，不修改真实注册表。

## 规则数据

- 共享规则文件：`src-tauri/crates/mangodisk-core/rules/optimization/rules.toml`，服务端通过 `include_str!` 编译期嵌入。
- 规则字段：`id`、`category`、`hive`、`path`、`value_name`、`value_type`（`string`/`dword`）、`data`。
- 仅允许 `HKLM`，且路径必须位于白名单根：`SOFTWARE\Microsoft\Dfrg\` 与 `SYSTEM\CurrentControlSet\Control\`；拒绝 HKCU 及其他路径。
- 首批三条低风险规则：启动优化标志、关机是否清理页面文件、服务关闭等待超时。

## 协议（schema v2 增量）

- `Capability::Optimization`。
- `OptimizationAction { Preview, Apply, Verify, Restore }`。
- `OptimizationRequest { action }`，挂载到 `CapabilityRequest.optimization`。
- `TaskResult::Optimization { status, action, backup_id, rules, verified, message }`：
  - `status`: `Completed | Partial | Failed | Busy | Unsupported`
  - `rules[]`: `{ ruleId, beforeValue, afterValue, status, message }`，规则状态 `planned | alreadyOptimized | applied | verified | restored | drifted | skipped | failed`。
- 校验：规则报告数量 <= 32、ruleId 非空且去重、消息长度受限。

## 服务实现

- 新增 `mangodisk-privileged/src/windows/optimization.rs`，使用 `winreg` 读写 HKLM 注册表项。
- 备份文件：`%ProgramData%\KMaster\optimization-backup.json`，记录规则、原值是否存在、类型和数据；应用前先持久化备份。
- `preview`：只读当前值并标记 `planned` / `alreadyOptimized`。
- `apply`：写入目标值并回读校验；任一步失败则按备份回滚本次已写项，返回 `failed`。
- `verify`：只读检查所有规则是否达到目标值，漂移标记 `drifted`。
- `restore`：读取备份并恢复原值（原不存在则删除值），回读校验后删除备份文件。
- 服务端静态互斥保证同一时刻只执行一个优化任务；`server.rs` 注册 `OptimizationTaskHandler`（group `optimization`）。

## 宿主与前端适配

- `commands/privileged_tasks.rs` 的 `privileged_task_submit` 增加 `optimization_action` 参数，映射到 `CapabilityRequest::optimization`。
- `privileged-task-service.ts` 增加 `optimization` 能力、结果类型与提交选项；任务中心展示状态、动作、规则计数、验证结果与备份 ID。

## 安全与回退

- 服务不写 HKCU，不操作服务/驱动/启动项/文件。
- 自动化测试不调用真实注册表写入或删除；真实应用需后续管理员安装冒烟验证。
- 失败时回滚本次变更并保留可读错误信息。
