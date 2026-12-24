# 进行中变更日志

- 最后更新：2026-12-24
- 当前无进行中的变更；CL-023 Windows 托盘图标与悬浮弹窗修复已完成并发布 v1.0.1（仅保留品牌托盘图标、移除原生 tooltip、悬浮直接弹出托盘面板；版本 1.0.1 ARM64 未签名安装包已上传 GitHub Release v1.0.1：https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1，提交 18cc3ea8）。
- 下一步待办：安装 v1.0.1 后在真实桌面人工确认托盘悬浮弹窗与品牌图标 tooltip 移除；Authenticode 签名证书与 `TAURI_SIGNING_PRIVATE_KEY`、重新签名发布；x64 原生构建；管理员安装/升级/卸载与服务注册/WebView2/任务栏冒烟；真实 UAC 高权限清理端到端验证；应用卸载缓存的外部安装/更新事件刷新接入。

已完成变更记录见 .dev/changed-log.md。
