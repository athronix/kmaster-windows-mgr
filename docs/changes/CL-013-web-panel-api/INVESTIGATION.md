# CL-013 调研：Web 服务 URL 内嵌令牌与 API 优先面板

## 现状

- `src-tauri/src/web_panel/mod.rs` 已提供局域网/本机 HTTP 服务，支持：
  - 面板静态页：`/`、`/index.html`
  - API：`/api/v1/health`、`/api/v1/monitor/snapshot`、`/api/v1/boost/config`、`/api/v1/boost/plan`、`/api/v1/boost/run`、`/api/v1/boost/last`
  - API 通过 `Authorization: Bearer {token}` 鉴权。
- 当前 `WebPanelStatus.access_url` 只返回 `http://{bind}:{port}/`，未内嵌令牌。
- `panel.html` 当前提供令牌输入框和“连接”按钮，页面并非纯业务体验。
- 桌面侧 `md-boost-strip.vue` 同时展示 `accessUrl` 和 `token`，需要收敛为仅展示带令牌的访问 URL。

## 需求

- 访问 URL 形态为 `http://172.19.0.1:47810/?token=<token>`。
- Web 页面不再显示令牌输入框，只保留监控、一键加速和结果反馈等业务元素。
- 远程 App 可通过现有 JSON API 自行构建 UI：读取监控快照、配置/计划、执行加速、查询最近结果。

## 边界

- 不新增额外鉴权模型，继续使用既有随机令牌。
- 不改变现有路由协议；面板仅改为从 URL 查询参数读取令牌。
- 不将令牌暴露在页面静态资源或额外文案中。
