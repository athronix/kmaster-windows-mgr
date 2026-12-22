# CL-014 技术方案：Web 面板直达打开与一键加速发射动画

## 变更设计

### GUI 侧边栏

- `src/components/boost/md-boost-strip.vue`：
  - `W` 按钮点击改为调用 `openWebPanel`：未启用时调用 `setWebPanelEnabled(true, true)`，已启用且存在 `accessUrl` 时复用当前状态，然后通过 `LinkService.open(accessUrl)` 在系统浏览器打开带令牌 URL。
  - 打开失败时沿用加速失败提示，不静默忽略。
  - 飞机按钮新增 `launching` 状态：点击后启动发射动画，执行期间保持，结束后短暂保留再停止。
  - 使用 CSS `boost-plane-launch` 与 `boost-launch-ring` 动画，并支持 `prefers-reduced-motion`。

### Web 面板

- `src-tauri/src/web_panel/panel.html`：
  - `setBusy` 在运行时切换 `boost` 按钮的 `launching` 类。
  - 添加与 GUI 一致的 `plane-launch` 与 `plane-launch-ring` 动画及减少动态效果媒体查询。

## 验证

- `pnpm build:frontend` 包含 `vue-tsc --build --force`、Vite 构建与产物校验。
- `pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources`。
- 手工确认：点击 `W` 打开系统浏览器中的带令牌面板 URL；点击飞机按钮显示发射动画。
