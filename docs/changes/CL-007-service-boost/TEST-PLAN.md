# CL-007 测试方案

## 自动化测试

- 协议 crate：10 项测试保持通过，确认 schema v2 无回归。
- privileged runtime：新增请求者身份/任务隔离测试，确保 handler 收到管道客户端 SID/会话，任务列表只返回本用户任务，跨用户状态/结果/取消返回 `TaskNotFound`。
- privileged boost：新增共享策略校验与空请求 unsupported 测试（不触发真实进程操作）；既有 CPU/安装/备份测试保持通过。
- core boost：保留 `run_for` 目标身份策略传递测试与既有 11 项测试。
- platform release：保留进程身份与保护逻辑测试（不执行破坏性结束进程）。

## 构建检查

- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-platform --lib system_resources::release`
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core boost`
- 低内存参数：`CARGO_BUILD_JOBS=2`、`RUSTFLAGS='-C debuginfo=0'`。

## 未覆盖范围

- 自动化测试不在真实服务进程调用真实内存整理/进程结束；需管理员安装后在交互会话做冒烟验证。
