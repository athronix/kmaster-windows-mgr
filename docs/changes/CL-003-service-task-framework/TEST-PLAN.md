# CL-003 测试方案与结果

命令：

```sh
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib runtime
```

覆盖：

- 完成任务的 result/status/增量事件；
- Partial/Failed/Unsupported/CPU 任务状态映射；
- 并发组 Busy、取消、终态取消幂等与释放并发组；
- 64 任务有界缓存与分页；
- 事件有界与分页；
- 阻塞任务期间 Running 状态与事件。

结果：6 个运行时单元测试全部通过（2026-12-17）。
