# CL-029 文档完善方案

## 1. README（`README.md`、`README.zh-CN.md`）

- 两份中文 README 保持内容一致：
  - 功能总览补充“我的电脑”4 卡片由常驻 API 聚合、一键加速由常驻 API 提供；设置中心增加“API 服务”配置项。
  - “局域网 Web 面板与开放 API”补充默认 `127.0.0.1:8765` 自动监听、设置中心保存后立即热应用（失败回滚）、访问地址/令牌展示与轮换、`api-server.json`、完整接口列表（含 `/api/v1/overview/cards` 与 `/api/v1/overview/smart-boost/{run,status,cancel}`）和 PowerShell 调用示例（强调 token 需加引号）。
  - 下载与安装改为“最新版本 v1.1.0”，列出 GitHub Release、Gitee Release（sanway-tech 账号）、资产名称/大小/SHA-256、本地副本与 Gitee 公开镜像仓库链接。
  - 常用命令与验证状态更新为 v1.1.0 实际结果（前端全量/定向、Core/宿主单测、clippy/fmt、构建与发布产物、未验证范围）。
- 多语言 README 的当前版本指针同步为 v1.1.0 并指向 `README.md` / `docs/README.md`。

## 2. 产品功能详细说明（`docs/product-features.md`）

- 头部适用范围更新为 CL-001 ~ CL-027（v1.1.0）。
- 第 3 节补充概览常驻服务 API（卡片聚合 + 一键加速）：与页面行为一致、固定安全方案、进度/取消/分项结果、阻塞返回、并发 409、与旧 `boost` API 的区别。
- 为第 4~10 节主要功能补充简明“使用步骤”（内存/深度/大文件/重复/空间分析/隐私/启动项/系统优化/系统维护/软件管理/悬浮球/监控托盘/AI/任务历史）。
- 第 9 节设置中心新增“API 服务”小节（绑定 IP/端口、应用配置立即生效、访问地址/令牌展示与复制、轮换令牌、错误提示），后续小节顺延。
- 第 11 节扩写：服务启动与配置持久化（`api-server.json`）、访问地址/令牌获取与安全约束、完整接口表（旧/新）、错误码（400/401/404/405/409/500）、PowerShell `curl.exe` 示例、Tauri 本地命令等价列表（含 `web_panel_set_config` 与 `overview_*`）。
- 第 13 节更新 v1.1.0 安装包与 GitHub/Gitee Release、版本升级记录（CL-026/CL-027/CL-028）、数据位置（新增 `api-server.json`）与已知限制。

## 3. 产品使用手册（`docs/user-guide.md`）

- 设置中心 9.1 增加 API 服务入口；第 11 节改为完整操作手册：
  - 默认监听与设置中心配置步骤（含失败回滚说明）；
  - 访问地址/访问令牌获取、复制与轮换（含重启后 token 重新生成说明）；
  - 接口速查表（health、overview/cards、smart-boost run/status/cancel、monitor/snapshot、overview、boost/*）；
  - PowerShell/curl 完整示例并提示 `$TOKEN = "..."` 必须加引号；
  - 鉴权/并发/配置/令牌等常见错误处理；
  - 安全建议。
- 数据位置表增加 `api-server.json`；常见问题表增加 401（token 未加引号/重启/轮换）、409（已有智能加速运行）、配置应用失败、无法获取 token（旧包/设置中心位置）等条目。

## 4. 产品测试文档

- `docs/test-plan.md`：
  - 目标/范围/风险更新到 v1.1.0（含 CL-026/CL-027 常驻服务 API、绑定配置热应用与令牌展示）；
  - 测试分层基线更新为最新实际结果；发布核对命令改为 v1.1.0；补充 API 服务配置/令牌手工冒烟步骤。
- `docs/test-points.md`：新增 CL-027 测试点（默认绑定与启动自动监听、设置中心热应用/失败回滚、配置持久化重启恢复、访问地址/令牌展示复制与轮换、IPv4/IPv6 与端口校验、错误提示与草稿保留），关联新测试用例编号。
- `docs/test-cases.md`：新增 `TC-WEB-010`~`TC-WEB-014` 可执行用例，覆盖热应用成功/旧地址停止、端口占用回滚、令牌展示/复制/轮换、配置持久化与重启、非法输入/失败保留草稿。
- `docs/product-testing.md`：验收范围/基线/发布前清单/文档检查更新至 v1.1.0，并补充设置中心“API 服务”与 Token 获取测试项。
- `docs/test-report.md`：追加 CL-029 文档完善与最终全量验证记录。

## 5. 索引与台账

- 更新 `.dev/plan-action-tree-list.md`（新增 T29）、`.dev/tasks-status-context.md`、`.dev/docs-index.md`、`.dev/changed-log.md`、`.dev/changing-log.md`、`.dev/project-dev-status.md`、`.dev/project-dir-file-index.md` 与 `.dev/ledger/` 作业记录。
- 同步公开镜像说明（不含 `.dev`/tests/内部过程文件）如需后续推送由用户确认。
