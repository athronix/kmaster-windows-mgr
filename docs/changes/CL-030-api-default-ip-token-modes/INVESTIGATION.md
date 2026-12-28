# CL-030 API Server 默认网卡 IP 与自定义/动态令牌调研

## 背景

v1.1.0（CL-027）将 API Server 绑定 IP/端口配置中心化，默认监听 `127.0.0.1:8765`，令牌为每次启动随机生成的动态 token。用户提出两项后续改进：

1. 默认绑定 IP 改为本地第一块以太网卡的 IPv4 地址（当前机器为 `172.16.100.2`），并在设置中心默认配置中体现；无可用以太网卡时回退 `127.0.0.1`。
2. 令牌除动态生成外，支持用户在设置中心设置长期有效的自定义令牌（默认启用自定义令牌，内置默认值；可替换或切换回动态令牌）。无论当前是自定义还是动态令牌，设置中心都显示并提供复制。

## 现状

- 后端 `src-tauri/src/web_panel/mod.rs`：
  - `DEFAULT_API_SERVER_BIND_IP` 固定为 `127.0.0.1`；`load_bind_config` 缺少/非法配置时回退该值；`web_panel_status` 仅返回当前绑定 IP/端口/token。
  - token 由全局 `OnceLock<Mutex<String>>` 保存，启动时生成、`web_panel_rotate_token` 重新生成；`api-server.json` 仅保存 `bindIp`/`port`（schemaVersion 1）。
- 平台网络接口能力：`kmastermgr_platform::system_resources::network::NetworkReader` 已提供接口类型（`InterfaceKind::Ethernet`）、连接状态、physical 标记与地址列表；Windows 实现基于 `GetIfTable2`/`GetUnicastIpAddressTable`，可过滤虚拟/隧道网卡。
- 前端：`src/lib/utils/settings/api-server-config.ts` 含默认 `127.0.0.1` 回退与 IP/端口校验；`md-api-server-settings.vue` 提供绑定 IP/端口、访问地址和 token 展示/复制/轮换；`web-panel-service.ts` 对应 Tauri 命令。
- 持久化：`api-server.json` 由 plugin-store 写入 `config`，schemaVersion 1，仅 `bindIp`/`port`。

## 方案选择

- **默认 IP 探测放后端**：在 Tauri 适配层调用平台 `NetworkReader`，选择第一块已连接且 physical 的 Ethernet 接口上的非回环/非链路本地 IPv4；失败回退 `127.0.0.1`。启动无配置时使用探测结果，并通过 `WebPanelStatus.defaultBindIp`/`bindIp` 传递给设置中心，避免前端硬编码主机地址。
- **令牌模式纳入同一配置**：`api-server.json` 升级为 schemaVersion 2，增加 `tokenMode`（`custom`/`dynamic`）与 `customToken`；读取兼容 v1（默认 `custom` + 内置默认自定义令牌），v3+ 拒绝。校验自定义令牌为非空、1–256 个可见 ASCII 字符且无空白。
- **默认使用用户自定义令牌**：运行时默认 `tokenMode=custom`、`customToken=DEFAULT_CUSTOM_TOKEN`（用户指定默认值）；切换模式/修改自定义令牌时先持久化成功再更新运行时，失败不改变当前令牌；动态令牌每次启动生成并在切换/轮换时重新生成 64 位十六进制随机值。
- **设置中心显式保存令牌设置**：新增令牌模式选择、自定义令牌输入、应用令牌按钮与错误/成功提示；当前生效令牌（自定义或动态）始终在令牌行展示并支持复制；轮换按钮在自定义模式下会替换并持久化新的自定义令牌，在动态模式下轮换内存中的动态令牌。
- **兼容性**：旧 `web_panel_status`/`web_panel_rotate_token` 名称保持；状态新增字段；`web_panel_set_token_config` 新命令；旧 schemaVersion 1 配置自动按默认令牌设置读取。
