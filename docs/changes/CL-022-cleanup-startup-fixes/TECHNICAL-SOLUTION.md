# CL-022 技术方案

## 1. 深度清理

- `src/pages/cleanup/components/md-cleanup-plan-dialog.vue`：打开确认框时预选全部 `closeGroups`；关闭面板标题在需要关闭应用时显示“需要关闭运行中的应用”（`ApplicationClosePanel` 新增可选 `title` prop）。
- `src/pages/cleanup/components/md-cleanup-result-dialog.vue`：存在失败项时显示“重新清理未完成项”按钮，父页面关闭结果框并重新打开确认框；Core 执行后未完成的规则仍保留在选择集中。
- Rust 高权限清理助手：
  - `kmastermgr-platform/src/elevation/protocol.rs` 新增 `cleanup` 启动能力（请求/响应文件、摘要、取消 token、父进程 PID），`elevation.rs` 暴露 `launch_cleanup_helper`；
  - `src-tauri/src/services/cleanup_helper.rs` 实现一次性 `--kmastermgr-cleanup-helper-v1` 助手模式：校验参数/摘要/路径/nonce，配置当前用户 Core 数据目录，调用同一 `CleanupService::execute_deep_cleanup_step_with_exclusions_and_progress`，支持命名事件 + 父进程存活取消；响应写回结构化 `CleanupResult`；
  - `commands/cleanup.rs` 的 `execute_cleanup` 在 Windows、非 dry-run、标准范围、非提权进程时优先通过助手执行，并发送初始进度事件以保持取消流程；安全回退条件仅限未启动（如用户取消 UAC）；`cancel_cleanup_execution` 同时触发助手取消事件；
  - Core `CleanupResult` 增加 `Deserialize` 以接收助手响应。

## 2. 启动项清理预置方案与待应用标签页

- 新增 `src/lib/utils/startup/startup-draft.ts`：`startupDraftStatesForPreset`（current/smart）、`startupPendingChanges`、`startupGroupDraftState`、`resolveStartupScheme`、`reconcileStartupDraft`。
- `stores/startup-store.ts` 增加 `desiredStates`、`scheme`、`activeView` 与对应 actions/getters：`resetDraft`、`reconcileDraft`、`applyScheme`、`setArtifactDesiredState`、`setArtifactsDesiredState`、`showPendingView`、`showItemsView`；扫描成功后重置草稿，执行返回目录后按方案/自定义保留未完成覆盖。
- `pages/startup/index.vue`：
  - 开关操作改为修改草稿；底栏新增待应用计数、方案下拉（保持当前选择/智能推荐，仅在自定义时显示自定义）与“应用 N 项更改”按钮，按禁用/启用分批进入既有预检/执行队列；
  - 增加待应用列表视图（`MdCatalogList`/`MdCatalogListItem` + 待启用/待停用指示 + 开关）；
  - `MdStartupRow` 按草稿状态显示开关与待处理标记。
- `layouts/components/md-cleanup-tabs.vue` 与 `md-system-tools-tabs.vue` 在有待应用启动项时动态插入“待应用启动配置项”标签，携带数量并跳转到启动项待应用视图。

## 3. 软件管理提示

- 移除 `application-uninstall/index.vue` 的 `PageTabs` note 插槽，删除 11 个 locale 中 `softwareManagement.comingSoonNote`。

## 4. 本地化

- 11 个 locale 新增 `startup.scheme.*`、`startup.pending.*`、`applicationClose.requiredTitle`、`cleanup.retryRemaining`；移除 `startup.smartCleanup` 与 `softwareManagement.comingSoonNote`。
