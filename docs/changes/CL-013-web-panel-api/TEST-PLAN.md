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

## 2026-12-21 冒烟结果

- 新构建的 `target/release/KMaster.exe` 启动后点击 GUI 的“Web 面板”按钮，界面展示带令牌的完整访问地址 `http://172.19.0.1:47810/?token=<token>`，服务监听 `172.19.0.1:47810`。
- 真实浏览器打开该地址：标题为 `KMaster Windows Manager · Web 面板`，页面无 `text` 输入框，仅保留 `process-cleanup` 复选框与加速按钮，CPU/内存/C盘读数正常加载。
- 打开不带 `token` 的地址：页面无文本输入框，显示错误“请使用带令牌的访问地址”。
- 面板点击一键加速后展示结果：`加速完成 · 已释放 279.1 MB`、`耗时：1887 ms`，随后监控读数刷新。
- API 验证：无鉴权 `GET /api/v1/health` 返回 `401`；带 `Authorization: Bearer <token>` 调用 `health`、`monitor/snapshot`、`boost/config`、`boost/plan`、`boost/last` 成功；`POST /api/v1/boost/run` 返回 `status=completed`、`durationMs=1887`、释放约 `279.1 MB`。
- 浏览器会话已关闭；冒烟使用的进程与窗口未影响其他系统服务。
