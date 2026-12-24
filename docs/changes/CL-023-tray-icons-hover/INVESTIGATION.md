# CL-023 托盘图标与悬浮弹窗调研

## 用户反馈

- 托盘溢出区出现一排指标图标（D / 网络上下行 / M / C），要求去掉这些托盘图标。
- 鼠标悬浮在托盘「虚拟机管家 / KmasterMgr」品牌图标上时显示原生 tooltip（应用名 + CPU/内存/磁盘/网络摘要），要求不显示该 tooltip，直接显示托盘弹窗。

## 现状与根因

- `src-tauri/src/resident/tray_display/display.rs` 的 `windows_desired` 在 Windows 任务栏展示未生效（回退到托盘）时返回 `desired(preferences)`，为 CPU、内存、磁盘、网络上下行等每个指标分别创建独立托盘图标；`ensure` 在 Windows 为指标图标绘制动态位图并设置 tooltip。
- `src-tauri/src/resident/tray_display/mod.rs` 的 `render` 将品牌图标 tooltip 更新为「应用名 + 各项指标摘要」，对应截图 2。
- 托盘事件仅处理左键抬起（点击切换面板）与 Windows `Leave`，未处理 `Enter`，因此悬浮时不会直接打开托盘面板。
