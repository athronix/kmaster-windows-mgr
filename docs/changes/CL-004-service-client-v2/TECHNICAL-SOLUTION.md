# CL-004 技术方案

## 服务端 `windows/server.rs`

- 服务启动时创建单例 `TaskManager`，注册 `Capability::CpuTemperature`（并发组 `cpuTemperature`）及 `CpuTaskHandler`；
- `CpuTaskHandler` 在新工作线程中按需创建 `cpu::Reader`，读取后立即释放驱动句柄；不注册任何修改类能力；
- `exchange` 先校验请求（失败返回 `Rejected invalidRequest`），再按操作分发：
  - Health 返回 protocol_version 与已注册能力；
  - TaskList/TaskStatus/TaskResult 查询有界任务缓存；
  - TaskCancel 设置协作式取消标志并返回最新状态；
  - TaskSubmit 校验能力注册后返回 `TaskAccepted` 或结构化错误（Unsupported/Busy）。

## 客户端 `windows/client.rs`

- 原子递增 `requestId`，新增 `task_list/task_status/task_result/task_cancel/task_submit`；
- 保留 2 秒请求期限、SCM + 受保护镜像认证、命名管道权限不变。

## Tauri 宿主 `commands/privileged_tasks.rs`

- 新增 `privileged_task_list/status/result/cancel/submit` 五个命令，返回协议 Reply JSON；
- 非 Windows 平台返回明确不可用错误；
- 不接收任意命令/路径，提交入口只映射白名单能力名 `cpuTemperature`/`boost`。
