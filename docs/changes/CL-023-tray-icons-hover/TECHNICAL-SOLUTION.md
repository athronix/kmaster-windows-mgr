# CL-023 技术方案

## 变更

1. **Windows 仅保留品牌托盘图标**
   - `tray_display::display::windows_desired` 在 `enabled && effective_icon()` 时只返回 `DisplayId::App`，不再回退为各指标托盘图标；任务栏展示、悬浮窗与托盘面板继续承载指标数据。
   - `DisplayState.summary` 与品牌图标 tooltip 更新仅在非 Windows 平台启用；`Labels::app_name` 在 Windows 不再使用并条件编译，避免死代码告警。
2. **悬浮品牌图标直接显示托盘弹窗**
   - `tray_display::mod` 在 Windows 监听 `TrayIconEvent::Enter`（仅 `DisplayId::App`），通过异步任务调用 `panel::hover_from`，避免在原生托盘回调中创建 WebView2。
   - `panel::hover_from` 复用 `entry_entry(..., allow_toggle=false)`：面板已打开时直接忽略重复 Enter，不执行点击切换的隐藏逻辑；面板关闭时按既有入口流程打开并定位到品牌图标附近。
   - Windows 品牌图标不再设置任何原生 tooltip；左键点击切换、移出托盘图标后的失焦/延迟关闭逻辑保持不变。

## 安全与边界

- 托盘回调只投递异步打开请求，不阻塞原生消息循环。
- 复用既有面板定位、焦点与失焦处理，未扩大 Tauri 权限或修改 Core 清理/启动项逻辑。
