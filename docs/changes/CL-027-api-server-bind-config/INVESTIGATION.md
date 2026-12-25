# CL-027 API Server 绑定 IP/端口配置中心化与热应用

## 用户需求

- `api-server`（常驻服务 API / Web API 服务）绑定的 IP 与端口需要在配置中心（设置中心）中配置，默认值：`ip=127.0.0.1`、`port=8765`。
- 明确配置后的生效方式：直接应用生效，还是需要重启应用后生效。

## 现状调研

- `src-tauri/src/web_panel/mod.rs`：服务默认未启动（仅通过 `web_panel_set_enabled` 启用），默认端口硬编码 `47810`，仅支持“回环地址 / LAN 私有地址”两种模式，没有可持久化的绑定 IP/端口配置项，也不存在设置中心入口。
- `web_panel::serve` 通过全局 `ENABLED/LAN_ENABLED/PORT` 轮询 accept；启停/切换需要外部命令触发，且没有“停旧监听并等待退出后重新绑定”的热切换实现。
- 设置中心 `src/pages/settings/index.vue` 已有通用/扫描/支持/关于分组，但没有 API Server 配置；设置持久化使用 `settings.json`（前端 `AppSettings`）与 `api-server` 独立配置更合适，避免影响现有 `AppSettings` 精确字段校验与多端同步。
- 前端 `src/lib/services/web-panel/web-panel-service.ts` 仅封装 status/enable/rotate；无绑定配置读写接口。

## 范围

- 新增独立配置存储 `api-server.json`（`schemaVersion: 1`、`bindIp`、`port`），默认 `127.0.0.1:8765`；应用启动时自动按配置启动常驻 API Server（绑定失败时记录状态与诊断日志，不影响主应用启动）。
- 设置中心新增“API 服务”分组：绑定 IP、端口输入框与“应用配置”按钮，支持校验与失败提示；同组展示当前访问地址与访问令牌（复制/轮换），解决测试时 token 获取问题。
- 配置保存后**立即生效**：后端先停旧监听、绑定新地址并启动；绑定或持久化失败时回滚恢复旧监听/旧配置，返回错误；无需重启应用。
- 更新 API/接口/架构/产品/使用/部署/测试文档与 `.dev` 索引、台账；提交小版本。
- 保持 `web_panel_set_enabled` 等旧命令兼容（旧接口启用时按原语义映射绑定地址并持久化配置，不再硬编码 47810）。

## 约束与风险

- 默认只监听回环地址 `127.0.0.1:8765`；用户配置非回环地址时保持既有安全提醒（仅可信私有网络使用，HTTP 无 TLS）。
- 新旧监听切换必须等待旧 accept 线程退出后再绑定，避免端口占用；失败时尽力恢复旧监听。
- 绑定/持久化失败不伪造成功状态，配置值只在成功应用后落盘。
- 不破坏已有常驻服务 API 路由、Bearer token 鉴权与 `/api/v1/health` 能力清单。
