# CL-007 服务端一键加速能力调研

## 现状

- `src-tauri/crates/mangodisk-core/src/boost/` 已实现策略驱动的一键加速：内存整理 + 显式开启的进程清理，策略内嵌于 `rules/boost/policy.toml`。
- Tauri 命令 `boost_run` 当前在用户态宿主进程内直接调用 `mangodisk_core::run_boost`。
- 特权服务协议 v2 已定义 `Capability::Boost`、`BoostRequest` 与 `TaskResult::Boost`，`TaskManager` 支持任务提交/状态/结果/取消/有界事件缓存。
- `src-tauri/crates/mangodisk-privileged/src/windows/server.rs` 仅注册了 `CpuTaskHandler`，未注册 Boost 能力。
- 服务以 LocalSystem 运行在 Session 0；用户态内存清理实现按当前进程令牌的 SID/会话过滤目标进程，直接搬入服务会把目标变成 SYSTEM/Session 0，无法整理交互用户进程。
- 现有任务运行时没有任务所有者和请求者身份，任何管道客户端都能查看/取消其他用户提交的任务。

## 目标

1. 服务端注册 `Boost` 任务能力，通过同一策略与核心域执行一键加速；
2. 服务从命名管道客户端进程令牌取得请求者 SID/会话，按该身份整理/清理目标进程；
3. 任务运行时记录任务所有者并限制任务列表/状态/结果/取消只能访问本用户任务；
4. 保留用户态回退路径，未注册能力或服务不可用时继续使用现有实现。

## 风险与约束

- 不新增任意路径/命令/注册表接口；Boost 仍仅接受白名单布尔选项。
- 不能对 SYSTEM 自身或 Session 0 执行用户态一键加速。
- 真实内存整理/进程结束属于系统变更操作，自动化测试只验证策略、映射、身份隔离与协议校验，不调用真实 boost 执行。
- 复用 `mangodisk-core` 的 Boost 策略和 `mangodisk-platform` 的进程身份实现，避免在服务中复制规则。
