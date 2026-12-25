# CL-027 技术方案

## 1. 配置模型与持久化

- 配置文件：应用 plugin-store 的 `api-server.json`，键 `config`：
  ```json
  { "schemaVersion": 1, "bindIp": "127.0.0.1", "port": 8765 }
  ```
- 默认值：`DEFAULT_API_SERVER_BIND_IP = 127.0.0.1`，`DEFAULT_API_SERVER_PORT = 8765`。
- 读取：启动时 `load_bind_config(app)` 从 `api-server.json` 读取；文件缺失、键缺失或内容非法（schemaVersion≠1、IP 非合法 IPv4/IPv6 字面量、端口不在 1–65535）时记录日志并回退默认值。
- 写入：仅在成功绑定新监听后 `save_bind_config` 写入（`disable_auto_save` + `save`）；写入失败时停止新监听、恢复旧配置/监听并返回错误。

## 2. 后端热应用与生命周期（`src-tauri/src/web_panel/mod.rs`）

- 用 `ServerRuntime { stop: Option<Arc<AtomicBool>>, thread: Option<JoinHandle<()>>, enabled, bind_ip, port, last_error }`（`OnceLock<Mutex<_>>`）替代原全局 `ENABLED/LAN_ENABLED/PORT`。
- `serve(listener, resident, app, stop)` 按 `stop` 标志循环 accept（非阻塞 60ms 间隔），收到停止信号后退出并释放监听。
- `stop_server_locked`：置停止标志并 `join` accept 线程，确保旧端口释放。
- `apply_bind_config(app, resident, bind_ip, port, persist)`：
  1. 校验端口非 0；若当前已按相同地址运行，仅按需持久化并返回。
  2. 停旧监听 → 绑定新地址并启动新线程。
  3. 绑定失败：恢复旧配置与旧监听（若之前已启用），返回错误；旧监听继续服务。
  4. 成功绑定后持久化；持久化失败：停新监听、恢复旧配置与旧监听，返回错误。
- `start_configured(app)`：在 `lib.rs` 的 `setup` 中 `resident::install` 之后调用，读取配置并自动启动监听；绑定失败记录 `api_server_start_failed` 日志，保留配置值与 `lastError`，不阻塞主应用启动。
- Tauri 命令：
  - `web_panel_set_config(bindIp, port, app, state) -> Result<WebPanelStatus, String>`：设置中心即时应用入口。
  - `web_panel_status`：返回 `{ enabled, lanEnabled, bindIp, port, bindAddress, accessUrl, token, lastError }`。
  - 保留 `web_panel_set_enabled`（启用时映射为 `127.0.0.1` 或 LAN 私有 IP 并指定/继承端口，停用时停止监听并返回状态）与 `web_panel_rotate_token`。
- `access_url` 支持 IPv6 字面量（`http://[::1]:8765/?token=...`）。

## 3. 前端配置中心

- `src/lib/utils/settings/api-server-config.ts`：默认值常量、`isValidBindIp`（IPv4 严格四段、IPv6 URL 解析校验）、`parseApiServerDraft`（校验端口 1–65535）。
- `src/lib/services/web-panel/web-panel-service.ts`：`WebPanelStatus` 增加 `bindIp`/`lastError`；新增 `setWebPanelConfig(bindIp, port)` 调用 `web_panel_set_config`。
- 新组件 `src/pages/settings/components/md-api-server-settings.vue`：
  - 挂载时 `readWebPanelStatus` 回填当前绑定 IP/端口（启动失败显示本地化错误）；
  - 绑定 IP、端口输入框与“应用配置”按钮；
  - 提交前本地校验；调用 `setWebPanelConfig` 成功显示“已立即生效，无需重启应用”，失败显示本地化错误并保留草稿供重试；写明“保存后立即生效，无需重启”。
- `src/pages/settings/index.vue` 新增“API 服务”分组渲染该组件。
- 设置中心同组展示当前“访问地址”（含 token）与“访问令牌”，提供复制按钮与“轮换令牌”按钮（`web_panel_rotate_token`），方便测试 API。
- 11 个 locale 同步新增 `settings.apiServer.*` 文案。

## 4. 生效结论

- 配置后**直接应用起效**：无需重启应用；后端自动原子切换监听（失败回滚旧监听）。
- 仅当应用未运行时（下次启动）由启动流程读取 `api-server.json` 自动绑定配置地址。
