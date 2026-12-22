# CL-014 调研：Web 面板直达打开与一键加速发射动画

## 现状

- GUI 侧边栏 `W` 图标当前只切换 Web 服务开关并显示 URL；用户仍需手动复制 URL 到浏览器。
- `LinkService.open` 已封装 `@tauri-apps/plugin-opener` 的外链打开能力，并限制允许 `http`/`https`/`mailto`。
- GUI 与 Web 面板的小飞机按钮只改变禁用/忙碌状态，缺少点击后的发射反馈动画。

## 需求

- 点击 GUI `W` 图标后直接使用系统浏览器打开带令牌的 Web 面板 URL。
- 点击小飞机按钮后展示飞机发射动画，GUI 与 Web 面板保持一致。

## 边界

- 复用现有 `web_panel_set_enabled` 与 `accessUrl`，不新增后端鉴权或路由。
- 不改变 Web API 协议与安全边界。
- 动画遵循 `prefers-reduced-motion`，仅影响视觉反馈，不改变加速流程与结果。
