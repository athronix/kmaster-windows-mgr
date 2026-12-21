# CL-013 技术方案：Web 服务 URL 内嵌令牌与 API 优先面板

## 变更设计

### 后端

- `web_panel/mod.rs`：
  - 新增 `access_url(address, port, token) -> String`，返回 `http://{address}:{port}/?token={token}`。
  - `status_value()` 的 `access_url` 改为内嵌当前令牌。
  - 保留 `WebPanelStatus.token` 字段，供桌面端旋转/状态查询使用；面板不再依赖手工输入令牌。
  - 增加单元测试校验 URL 形态。

### Web 面板

- `panel.html`：
  - 删除令牌输入框和“连接”按钮。
  - 启动时从 `location.search` 读取 `token` 参数。
  - 若 URL 未带令牌，页面显示可读错误并停止轮询，不展示输入框。
  - 保留 CPU/内存/C盘监控、一键加速按钮、高级清理开关、确认弹窗和结果提示，作为业务体验元素。
  - 所有 API 调用继续使用 `Authorization: Bearer {token}`。

### 桌面侧

- `md-boost-strip.vue`：
  - 已启用时只展示带令牌的完整访问 URL，不再拼接单独的 `token` 文案。

## API 能力边界

现有 API 已满足远程 App 自定义 UI 的需要：

- `GET /api/v1/health`：服务与能力清单。
- `GET /api/v1/monitor/snapshot`：CPU/内存/磁盘监控快照。
- `GET /api/v1/boost/config`：加速配置与阈值。
- `GET /api/v1/boost/plan`：默认加速计划。
- `POST /api/v1/boost/run`：执行一键加速。
- `GET /api/v1/boost/last`：查询最近一次加速结果。

远程 App 通过 URL 中的 `?token=` 获取令牌，再以 Bearer 方式调用上述 API。

## 验证

- Rust 单元测试覆盖 `access_url`。
- 构建/类型检查确认前后端改动通过。
- 面板手工冒烟：带 `?token=` 的 URL 可直接展示业务界面并调用 API；无令牌 URL 显示错误。
