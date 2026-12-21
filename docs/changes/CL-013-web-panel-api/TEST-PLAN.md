# CL-013 测试方案

## 自动化验证

- Rust 单元测试：验证 `access_url(address, port, token)` 输出 `http://{address}:{port}/?token={token}`。
- 宿主编译：`cargo check --manifest-path src-tauri/Cargo.toml -p mangodisk --lib`。
- 前端类型检查：`pnpm exec vue-tsc --noEmit`。
- 面板静态检查：确认 `panel.html` 不包含令牌输入框、连接按钮及对应 CSS/脚本逻辑，仅保留监控、加速按钮、高级清理确认与结果提示等业务元素。
- 桌面端静态检查：确认启用 Web 服务后只展示带 `?token=` 的完整访问 URL。

## 手工/服务验证

- 通过 `web_panel_status` 确认 `access_url` 为 `http://172.19.0.1:47810/?token=...`。
- 使用带 `?token=` 的 URL 打开面板，页面应直接进入业务界面并正常轮询数据。
- 使用不带 `token` 的 URL 打开面板，页面应显示可读错误，不提供令牌输入框。
- 使用同一令牌调用 `GET /api/v1/health`、`GET /api/v1/monitor/snapshot`、`GET /api/v1/boost/config`、`GET /api/v1/boost/plan`、`POST /api/v1/boost/run`、`GET /api/v1/boost/last`，验证远程 App 可通过 API 自建 UI。
- 执行无效或缺失令牌的 API 请求，验证仍返回 `401`。

## 安全约束

- 面板页面不显示手工令牌输入控件；令牌仅从访问 URL 的查询参数读取。
- 继续使用 `Authorization: Bearer {token}` 保护业务 API。
- API 保持不变，供远程 App 按需组合数据与按钮能力。
