# CL-021 技术方案

## 1. 启动项过期会话自愈

- `startup-store.ts`：`prepareChange` 首次调用返回 `invalidInput` 时自动调用 `scan()` 刷新 catalog，再用最新 `scanId` 重试一次；只有重试仍失败才向应用报错。
- 维持启动项页面队列和智能加速工作流的既有交互；覆盖测试见 `startup-store.test.ts`。

## 2. 桌面悬浮球

- 调整 `src/pages/boost-ball/index.vue`：
  - 通过 pointerdown/pointermove 阈值（4px）区分点击与拖动，整球可拖动（调用 `start_drag`），不影响双击。
  - 右键打开原生菜单（`boost_ball_show_menu`：打开主界面/设置/隐藏悬浮球）。
  - 隐藏动作保存 `hideFloatingBoostBall=true` 到 settings，通知主窗口刷新设置状态并隐藏悬浮球；主窗口可在设置中心重新显示。
  - 双击内存占用环仅调用 `ResidentService.releaseMemory()` 执行安全内存整理并展示结果浮层，不再调用 `smartBoostStore`。
- Rust `resident/boost_ball.rs`：新增原生菜单构建与菜单事件处理，`open_main` 改为打开主界面；前端 `BoostBallService` 新增 `showMenu/onMenuAction/notifySettingsChanged`。
- 主窗口 `md-app-shell.vue` 通过 `ApplicationWindowService.onSettingsChanged` 监听设置变更。

## 3. 内存清理页面

- 移除 W/Web 面板按钮及相关服务引用。
- 新增 `memory-cleanup-scheme.ts`：`highMemoryProcessIds`（可选且清理建议为高占用后台的进程）与 `resolveMemoryCleanupScheme`（空集=smart；高占用集合=processCleanup；其他=custom）。
- 方案下拉：
  - 智能清理：清空进程选择（仅安全内存整理）；
  - 同时清理高占用进程：预选高占用可清理进程；
  - 当用户手动改动得到其他集合时自动出现并选中“用户自定义”。
- 保留开关点击、已选择数量/预计释放联动；新增页面组件与纯函数测试。

## 4. 本地化

- 设置 `settings.colorThemeMango` 全部语言改为“经典 / Classic”等。
- 新增 `memoryCleanup.schemeProcessCleanup`、`schemeCustom`、`boostBall.failedToast/openMain/hideAction/memoryOnlyHint`；调整悬浮球内存整理文案；移除 `boostBall.viewResults/dragHint`。

## 5. 验证

- 新增/更新测试：启动项会话重试、内存清理方案与页面开关交互。
- 前端完整测试、静态门禁与构建；Rust fmt/编译/NSIS 打包；本地运行验证悬浮球菜单/拖动/双击整理、内存清理方案、启动项开关恢复。
