# CL-004 测试方案与结果

- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`：34 passed，2 ignored（真实系统 PawnIO 集成测试保持忽略）
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`：10 passed
- `node scripts/build-privileged.mjs`：嵌入的 KMasterPrivileged.exe 构建成功
- `cargo check --manifest-path src-tauri/Cargo.toml -p mangodisk --lib`：见验证记录；首次与测试并行编译时环境 OOM，改为单独低内存配置重试

未执行：真实 Windows 服务安装后的端到端 IPC 冒烟（需要管理员安装且签名环境，CL-006 统一验证并记录限制）。
