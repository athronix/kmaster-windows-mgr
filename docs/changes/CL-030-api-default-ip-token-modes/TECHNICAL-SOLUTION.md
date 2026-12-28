# CL-030 技术方案

## 1. 后端（`src-tauri/src/web_panel/mod.rs`）

- 默认绑定 IP：
  - 新增 `resolve_default_bind_ip()`：调用 `NetworkReader::default().read()`，通过 `first_ethernet_ipv4` 选择第一块 `InterfaceKind::Ethernet && connected && physical` 接口的第一个可用 IPv4（排除 loopback/link-local/unspecified）；无结果回退 `FALLBACK_API_SERVER_BIND_IP = 127.0.0.1`。
  - `load_config(app, default_bind_ip)` 在配置缺失/非法时使用探测结果作为 `bindIp` 回退；`start_configured` 每次启动重新探测并写入 `ServerRuntime.default_bind_ip`。
  - `WebPanelStatus` 新增 `defaultBindIp`，并保持 `bindIp` 为当前/默认配置地址，设置中心据此显示默认配置。
- 配置持久化：
  - `api-server.json` 的 `config` 升级为 `schemaVersion: 2`，字段 `bindIp`、`port`、`tokenMode`（`custom`/`dynamic`）、`customToken`。
  - `parse_config` 兼容 schemaVersion 1（缺少令牌字段时使用 `custom` + 默认自定义令牌）；拒绝未知版本、非法 IP/端口、非法模式或非法自定义令牌。
  - 绑定配置变更与令牌配置变更共用 `save_config`，保存失败不改变已运行监听/令牌状态；绑定保存失败仍回滚旧监听。
- 令牌运行时：
  - `ServerRuntime` 持有 `token_mode`、`custom_token`、`dynamic_token`；`effective_token()` 按模式选择。
  - `DEFAULT_CUSTOM_TOKEN` 为内置默认自定义令牌（用户指定的默认值），`generate_token()` 使用 `Uuid::new_v4()` 生成 64 位十六进制随机串。
  - 启动：`start_configured` 加载配置，设置默认 `custom` 模式并使用已保存自定义令牌；动态令牌每次启动重新生成。
  - 命令：
    - `web_panel_status`：返回 `enabled/lanEnabled/bindIp/defaultBindIp/port/bindAddress/accessUrl/token/tokenMode/customToken/lastError`。
    - `web_panel_set_token_config(mode, customToken?, app)`：校验并持久化后立即切换令牌模式/自定义令牌；`dynamic` 模式从 `custom` 切入时生成新的动态令牌；不重启监听。
    - `web_panel_rotate_token(app)`：自定义模式生成新随机串并持久化为新的自定义令牌（保存失败返回错误且不切换）；动态模式仅更新内存中的动态令牌。
    - `web_panel_set_config` / `web_panel_set_enabled`：保存绑定配置时保留当前令牌模式与自定义令牌。
  - 日志记录模式/绑定信息，不记录令牌值；token 仅通过状态返回设置中心。
- 命令注册：`src-tauri/src/lib.rs` 增加 `web_panel_set_token_config`。

## 2. 前端

- `src/lib/utils/settings/api-server-config.ts`：新增 `ApiServerTokenMode`、`API_SERVER_DEFAULT_TOKEN_MODE = 'custom'`、`isValidCustomToken`、`parseCustomTokenDraft`；保留 `127.0.0.1` 仅作为后端不可用时的最后回退。
- `src/lib/services/web-panel/web-panel-service.ts`：`WebPanelStatus` 增加 `defaultBindIp`、`tokenMode`、`customToken`；新增 `setWebPanelTokenConfig(mode, customToken?)` 调用 `web_panel_set_token_config`。
- `src/pages/settings/components/md-api-server-settings.vue`：
  - 绑定 IP/端口行与“应用配置”保持原行为；加载时使用 `bindIp || defaultBindIp || 127.0.0.1`。
  - 新增“令牌模式”选择（自定义/动态）、“自定义令牌”输入行、“应用令牌”按钮与独立错误/成功状态；自定义模式本地校验令牌，动态模式不发送自定义令牌草稿；失败保留输入草稿。
  - 当前生效令牌（`token`）和访问地址继续展示并提供复制；轮换按钮按当前模式调用 `web_panel_rotate_token`。
- 11 个 locale 同步更新 `settings.apiServer.*` 文案（默认 IP 说明、令牌模式、自定义令牌、校验与保存错误）。

## 3. 兼容性与限制

- 现有 schemaVersion 1 的 `api-server.json` 可直接读取；首次保存后升级为 schemaVersion 2。
- 自定义令牌以明文保存在应用数据目录 `api-server.json`（用于长期生效并在设置中心显示/复制），该文件不应提交到仓库或分享；日志仍不记录令牌。
- 安装包未重新构建（本次仅源码与文档变更）。
