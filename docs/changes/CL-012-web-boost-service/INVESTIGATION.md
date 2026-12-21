# CL-012 调研：一键加速 Web API / Web 服务与 Web UI 体验对齐

## 背景

用户反馈点击一键加速小飞机后，GUI 中看不到明显的 CPU/内存占用变化；同时要求一键加速功能和 UI 以 web-api / web-services 的形式对外服务，远程用户通过 Web 页面也能获得与 GUI 一致的指标卡片、小飞机图标和加速体验。

## 现状调研

- GUI 入口：`src/components/boost/md-boost-strip.vue`，包含 3 个指标块（CPU / 内存 / C 盘）、圆形小飞机按钮、Web 面板开关 W、高级进程清理复选框和行内确认框。
- Tauri 命令：`src-tauri/src/commands/boost.rs` 暴露 `boost_plan`、`boost_run`、`boost_last_result`、`boost_monitor_snapshot`。
- Web 服务：`src-tauri/src/web_panel/mod.rs` 使用标准库实现 HTTP 服务，默认关闭，端口 47810，支持本机或私有局域网绑定，Bearer Token 鉴权。
- 现有 Web API：
  - `GET /api/v1/health`
  - `GET /api/v1/monitor/snapshot`
  - `GET /api/v1/boost/plan`
  - `POST /api/v1/boost/run`
  - `GET /api/v1/boost/last`
- 现有 Web UI：`src-tauri/src/web_panel/panel.html`，指标块无图标样式细节、加速按钮使用 ✈ 字符、进程清理使用浏览器原生 `confirm`、仅展示观测释放量但不完全对齐 GUI 文案与结构。
- GUI 问题：
  - 完成后只显示“加速完成”，没有展示 `outcome.totalObservedReductionBytes`。
  - 监控快照读取缓存 `ResidentState.published_reading`，内存采样周期约 3 秒；加速后立即刷新可能拿到旧值。
  - 一键加速整理工作集，不会降低实时 CPU 使用率。

## 变更目标

1. 扩展 Web API 服务能力：暴露策略/阈值元数据接口与品牌图标静态资源，便于远程页面和其他客户端一致消费。
2. 重做 Web UI，使其与 GUI Boost Strip 的视觉和交互一致：相同指标块、相同小飞机 SVG 图标、行内确认框、相同加速结果反馈（含观测释放 MB、结束进程数、耗时）。
3. GUI 同步补充观测释放量反馈，并在加速后触发刷新/延迟刷新，避免用户看不到反馈。
4. 文档化 Web API / Web 服务接口，便于局域网远程访问和二次集成。