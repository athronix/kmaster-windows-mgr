# CL-023 测试计划

## 自动化

- 更新 `display_tests.rs`：覆盖所有指标开关与 `show_icon` 组合，断言 `windows_desired` 只返回 0 或 1 个品牌图标，不再返回指标托盘图标。
- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo check`、宿主库测试与前端 `pnpm check`。
- ARM64 release/NSIS 构建与安装包校验。

## 运行时

- 启动 ARM64 release 包：检查运行日志 `resident_runtime_summary tray_handles=1`（仅品牌图标，无 D/网络/M/C 指标托盘图标）。
- 托盘面板/悬浮/点击行为与版本展示检查（悬浮直接弹窗、无原生 tooltip；无法自动化的系统托盘悬浮交互如实记录）。
- 发布：本地提交、push `main`、构建新版本安装包并上传 GitHub Release。

## 结果

- 自动化：`cargo fmt --all -- --check` 通过；`cargo clippy --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib -- -D warnings` 通过；`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib` 381 passed / 5 ignored（含 `windows_tray_never_falls_back_to_metric_notification_icons` 与 `hover_entry_never_toggles_an_open_panel`）；`pnpm test` 261 个文件 / 2811 个用例通过；`pnpm check:i18n` 与 `pnpm exec prettier --check package.json` 通过。
- 构建：ARM64 release/NSIS 构建通过；`KmasterMgr.exe` 46,381,056 字节（版本 1.0.1，ARM64）；`dist-installer/KmasterMgr-1.0.1-arm64-setup.exe` 18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`，未签名（NotSigned）。
- 运行时（本地 ARM64 release exe）：日志 `application_started version=1.0.1 ... architecture=aarch64`；当前环境 `resident_taskbar_state previous=Tray current=ShellUnavailable`（旧版本会回退为 D/网络/M/C 等指标托盘图标），新版本日志 `resident_runtime_summary tray_renders=Some(0) tray_handles=1`，确认仅保留 1 个品牌托盘图标。系统托盘悬浮/点击快捷键未能在 WebView2 CDP 中自动触发，由代码路径与单元测试覆盖。
- 发布：提交 `18cc3ea8` 已 push `main`，并创建 GitHub Release `v1.0.1`（https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1），上传 ARM64 未签名安装包。
