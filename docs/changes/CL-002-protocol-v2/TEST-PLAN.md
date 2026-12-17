# CL-002 测试方案与结果

命令：

```sh
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol
```

覆盖：未知字段/非法版本/参数匹配、能力载荷校验、帧边界、响应匹配、任务回复状态/结果/事件顺序校验、协议 JSON 稳定性、温度读取校验。

结果：10 个单元测试全部通过（2026-12-17）。
