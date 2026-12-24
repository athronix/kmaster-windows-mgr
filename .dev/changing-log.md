# 进行中变更日志

- 最后更新：2026-12-24
- 当前无进行中的变更；CL-019 启动死锁修复已完成（`boost_ball_set_visible` 改为异步工作线程，提交 `2083d307` 已 push），ARM64 未签名安装包已重建并完成本地运行时回归（`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`）。
- 下一步待办：Authenticode 签名证书与 `TAURI_SIGNING_PRIVATE_KEY`、重新签名发布；x64 原生构建；管理员安装/升级/卸载与服务注册/WebView2/任务栏冒烟；桌面 UI 人工冒烟；应用卸载缓存的外部安装/更新事件刷新接入。

已完成变更记录见 .dev/changed-log.md。
