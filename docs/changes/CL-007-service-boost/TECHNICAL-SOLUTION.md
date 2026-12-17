# CL-007 技术方案

## 请求者身份

- 协议 v2 消息格式不变，身份不进入请求体，防止客户端伪造。
- 服务端 `windows::security::pipe_client_identity` 从命名管道对端进程令牌读取用户 SID 字符串与会话 ID；读取失败直接拒绝请求，不降级为 SYSTEM 身份。

## 任务运行时授权

- `TaskManager` 新增 `RequesterIdentity { user_sid, session_id }`，提交任务时记录 `owner_sid`，并在 `TaskContext` 中提供给 handler。
- 任务列表只返回本用户任务；状态、结果、取消、错误查询对跨用户任务返回 `TaskNotFound`，避免泄露任务存在性。

## 平台与 Core 目标身份

- `mangodisk-platform` 新增 `ProcessOwnerTarget { user_sid, session_id }`，`ReleaseOptions` / `ProcessCleanupOptions` 增加可选 `target`；Windows `Owner` 以 SID 字符串和会话匹配目标进程。
- `mangodisk-core::boost` 新增 `run_for(options, target)`，原有 `run(options)` 保持 `target=None` 行为。

## 服务端 Boost Handler

- 由于 `mangodisk-platform` 已依赖 `mangodisk-privileged` 的共享协议/路径（直接引入 core/platform 会形成包依赖环），服务端 Boost 在 `windows/boost.rs` 中实现为轻量原生处理器，但**编译期共享同一份** `mangodisk-core/rules/boost/policy.toml`（`include_str!`），不复制名单配置。
- `BoostTaskHandler` 校验 `Capability::Boost` 载荷，按请求者 SID/会话过滤目标进程；仅处理同一请求用户进程。
- 内存整理：按工作集降序、白名单/内核排除、最小 20 MB、最多 200 个、超时 10 秒、`EmptyWorkingSet`，操作前后通过 `GlobalMemoryStatusEx` 记录可用物理内存变化。
- 进程清理：仅在显式 `processCleanup=true` 时执行，保护 `never_kill`、前台进程、当前进程、PID <= 4，最小 100 MB、最多 40 个、超时 10 秒，`TerminateProcess` 后最多等待 3 秒。
- 并发互斥：服务内静态执行互斥；协议任务运行时并发组 `"boost"` 也阻止同能力并行。
- 结果映射为 `TaskResult::Boost { status, total_observed_reduction_bytes, processed_count, message }`。
- 在 `service_main` 注册 `Capability::Boost`，健康检查会返回该能力。

## 兼容与回退

- 协议保持 schema v2；用户态 `boost_run` 命令与前端现有加速条保持可用，后续可切换到服务任务入口。
