# CL-031 测试与发布前检查

1. 版本一致性：`Cargo.toml`、`Cargo.lock`、`package.json`、`src-tauri/tauri.conf.json` 均为 `1.1.1`；`KmasterMgr.exe` 文件/产品版本为 `1.1.1`。
2. 自动化：前端 `pnpm test`（265 文件 / 2833 用例）、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）；Rust `cargo fmt --all -- --check`、`cargo clippy -p kmastermgr --lib --tests -- -D warnings`、`cargo test -p kmastermgr --lib`（395 passed / 5 ignored，`web_panel::` 7 passed）；静态门禁与 Prettier。
3. 安装包：ARM64 未签名构建成功；`dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 大小与 SHA-256 记录在测试报告、部署文档与 Release Notes；`NotSigned`。
4. 文档：README/产品/使用/API/架构/实现/部署/测试文档与 `.dev` 索引同步；内部文档相对链接 0 缺失；公开镜像文档相对链接 0 缺失、无禁止路径。
5. 发布校验：GitHub main/tag/Release `v1.1.1` 资产与 Gitee 公开镜像 main/tag/Release `v1.1.1` 资产同源且哈希一致；使用 sanway-tech 账号核实 Gitee main SHA。
6. 限制：未做签名、x64、管理员安装/升级/卸载、真实 UAC 与桌面手动冒烟，需在测试报告中如实记录。
