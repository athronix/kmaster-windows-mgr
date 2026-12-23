# KMaster Windows Manager 产品需求文档（PRD）

- 版本：v1.0
- 更新：2026-12-22
- 状态：当前基线（CL-001 ~ CL-016）

## 1. 背景与问题

MangoDisk / KMaster 是一套跨平台磁盘清理与系统分析工具。为满足国内 Windows 用户与 Sanway 品牌交付需求，需要在保留原有磁盘清理、空间分析、隐私清理、系统工具、监控等能力的基础上：

1. 完成品牌与属主迁移：KMaster / 铠大师、Sanway Tech Ltd.、`tech.sanway.kmaster`。
2. 增加适合 Windows 的“一键加速”能力，并提供与桌面 GUI 一致的远程 Web 面板与开放 API。
3. 将受控高权限操作沉淀到常驻特权服务中，安装后稳定可用、按登录用户身份隔离。
4. 支持 Windows 安装、原地升级并保留用户数据；建立可复现的构建、测试与发布流程。

## 2. 产品目标

| 目标 | 说明 | 验收方式 |
|------|------|----------|
| 品牌独立 | 不再使用上游 MangoDisk 域名、图标与属主字段 | `pnpm check:identity` |
| 安全清理 | 所有清理可预览、可确认、执行后验证，不误删用户数据 | Core 单测、手工验收 |
| 一键加速 | 内存工作集整理 + 可选进程清理；不伪造收益、不强制杀进程 | Core/服务测试、LAN 冒烟 |
| 远程与开放 | Web 面板与 API 可被浏览器/第三方 App 使用，鉴权明确 | API 单测与 LAN 冒烟 |
| 服务化权限 | 高权限操作经特权服务执行，能力白名单、SID/会话隔离 | privileged/protocol 测试 |
| 可交付 | NSIS 安装包、升级保留数据、操作文档完备 | 构建产物与测试报告 |
| 可移交 | 文档、台账、计划与经验完整 | 本套文档与移交书 |

## 3. 目标用户与场景

- **普通 Windows 用户**：清理 C 盘、释放内存、管理启动项/应用、查看资源占用。
- **高级/开发用户**：分析磁盘空间、清理构建产物/缓存/AI 模型、管理服务与远程调用。
- **远程/第三方 App 开发者**：通过局域网 Web API 或本地 Tauri API 读取监控数据、触发一键加速、自定义 UI。
- **交付/运维人员**：构建签名安装包、部署服务、排查日志、升级回滚。

## 4. 产品范围

### 4.1 继承上游的核心模块（详见 `docs/product-features.md` 与上游文档）

- 存储空间：深度清理、大文件清理、重复文件清理、磁盘空间分析（含空间变化）。
- 隐私与安全：隐私清理（浏览记录、搜索记录、Cookie、最近项目、剪贴板等）。
- 系统工具：应用卸载与残留清理、启动项管理、系统优化、系统维护、Windows 右键菜单管理。
- 监控与记录：系统监控/托盘/悬浮窗、操作历史、AI 解读（官方/自定义提供方）。
- 多语言：11 种语言资源（en-US、zh-CN、zh-TW、ja-JP、ko-KR、tr-TR、pt-BR、ru-RU、fr-FR、de-DE、es-ES）。

> 除“一键加速”、特权服务、Web 面板与安装器升级外，其余模块的需求与设计参考上游文档：<https://mangodisk.app/zh/docs>。

### 4.2 本次改造新增/强化的模块（Windows 重点）

1. **一键加速**：一键触发内存整理与可选进程清理；展示释放量、耗时、清理进程数、结果状态，并支持监控数据（CPU、内存、C 盘容量、网速）。
2. **局域网 Web 面板/服务**：`W` 图标启用并直接打开带令牌 URL；无令牌输入框的纯业务页面；API 与本地命令对等。
3. **特权服务 v2**：任务化框架、能力注册（CPU 温度、boost、优化规则）、请求者身份隔离、结构化结果。
4. **系统优化规则（声明式）**：低风险 HKLM 白名单规则，预览/备份/应用/验证/恢复。
5. **安装器**：检测旧版本安装目录原地升级、保留数据；全新安装默认 `%APPDATA%\kmaster-windows-manager`。
6. **品牌与交付**：产品身份、图标、安装包与 Release 流程。
7. **双架构发布**：同时支持 Windows x64 与 Windows ARM64（本机原生 ARM64）的构建、安装包与发布资产。

## 5. 功能需求摘要

### 5.1 一键加速

- 入口：主窗口左侧边栏底部加速卡 + Web 面板加速卡。
- 监控指标：CPU 使用率、内存使用率、C 盘使用率及等级（绿/黄/红/未知）；API 额外提供内存总量/已用/空闲、C 盘总量/已用/可用、网速上下行与网卡名。
- 默认计划：仅内存工作集整理（`memoryRelease=true, processCleanup=false`）。
- 高级清理：`processCleanup=true` 可选，前端必须显式二次确认，受保护进程不得结束。
- 执行结果：状态、每步结果、释放字节数（系统级观测）、进程处理数、总耗时、操作后 `monitor` 快照。
- UI 反馈：点击后发射动画；完成后展示释放 MB、耗时、清理进程数（若 >0）与结果状态，并即时/延迟刷新指标。
- 语义约束：默认内存整理不保证 CPU 占用下降；不伪造收益；进程清理不可逆须提示。

### 5.2 Web 服务与 API

- 启用：GUI `W` 图标点击后开启 LAN 面板并直接打开系统浏览器 URL；已启用时直接打开当前 URL。
- URL：`http://{ip}:{port}/?token={token}`，默认端口 `47810`，仅绑定当前私有网卡地址（非 LAN 模式绑定 `127.0.0.1`）。
- 页面：不显示令牌输入框；只包含指标、加速、高级清理确认与结果等业务元素。
- 鉴权：除静态页面/图标外，全部 API 要求 `Authorization: Bearer <token>`；无令牌返回 401。
- 核心 API：
  - `GET /api/v1/monitor/snapshot`：CPU/内存/C盘/网速快照。
  - `POST /api/v1/boost/run`：执行加速，返回清理效用、耗时与 `monitor` 快照。
  - 辅助 API：`GET /api/v1/health`、`/api/v1/boost/config`、`/api/v1/boost/plan`、`/api/v1/boost/last`。
- 本地 API（Tauri invoke）：`boost_monitor_snapshot`、`boost_run`、`boost_last_result`、`boost_plan`、`web_panel_*`，响应结构与 Web API 对齐。
- 远程 App 可仅调用上述两个核心 API 构建自有 UI。

### 5.3 特权服务与优化规则

- 服务名 `KMasterPrivileged`，位于受保护目录 `C:\Program Files\KMasterPrivileged\`，通过本地命名管道通信，不监听网络。
- 协议 v2：长度前缀 JSON 帧、schemaVersion=2、能力白名单、任务状态机（queued/running/completed/partial/failed/cancelled）。
- 能力：`cpuTemperature`、`boost`、`optimization`。
- 请求者身份：从管道客户端 PID 解析 SID/会话，boost 任务只作用于请求者会话与属主进程；任务结果仅返回给同一请求者。
- 优化规则：声明式 TOML，只允许低风险 HKLM 根路径，支持预览/备份/应用/校验/恢复；备份位于 `%ProgramData%\KMaster\optimization-backup.json`。

### 5.4 安装与升级

- 安装包：NSIS，同时支持 Windows x64 与 Windows ARM64 双架构发布，产品名 `KMaster Windows Manager`，版本 `1.0.0`，默认当前用户安装。
- 旧版本检测：读取注册表产品键与卸载项 `InstallLocation`，校验 `KMaster.exe` 存在后采用原目录覆盖更新，跳过旧卸载页，保留历史数据。
- 全新安装默认目录：`%APPDATA%\kmaster-windows-manager`。
- 安装期调用 helper 注册基础服务。

## 6. 非功能需求

| 类别 | 要求 |
|------|------|
| 安全 | 清理/加速/优化前预览或确认；受保护路径/进程白名单；特权服务不接收任意命令；Web API 必须鉴权；日志不记录凭据 |
| 性能 | 扫描/监控采样有界；托盘/服务空闲低占用；前端构建有 chunk 预算门禁 |
| 可靠性 | 操作失败返回结构化错误；安装升级/服务替换可回滚；监控不可用返回 null 不伪造 0 |
| 兼容性 | Windows 10/11 x64 与 ARM64（WebView2 ≥ 111）；ARM64 使用原生构建，CPU 温度能力在 ARM64 安全降级为不支持；monorepo 同时保留 macOS/Linux 代码路径 |
| 可维护性 | 领域边界清晰（cleanup/storage/applications/filesystem/history/reporting/platform）；规则 TOML 声明式 |
| 可观测性 | 日志含对象、阶段、错误码、结果；任务/结果可查询；Web `/health` 能力发现 |
| 国际化 | 11 语言同步；用户文案在 locale 资源中 |
| 文档 | 需求/设计/实现/测试/使用/部署/API/接口/移交文档与 `.dev` 索引同步 |

## 7. 明确不在本期范围

- Authenticode 代码签名与自动更新私钥配置（受发布证书约束）。
- 将清理/启动项/系统设置能力全部迁移到特权服务（协议已预留，CL-007 ~ CL-010 仅落地 CPU 温度、boost、optimization）。
- Linux/macOS 发布包签名与完整验收（源码保留，主要验证 Windows）。
- 云端账号/同步服务。

## 8. 验收标准

1. `pnpm build:frontend`、`pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources` 通过。
2. `cargo test` 核心/服务/协议/宿主相关测试通过（以最新 `docs/test-report.md` 为准）。
3. 一键加速桌面端与 Web 面板行为一致，加速返回释放量/耗时/进程数/状态与 `monitor`。
4. Web URL 带 `?token=` 直接打开业务页面；无令牌输入框；无令牌 API 返回 401。
5. 安装器可生成、旧版检测与升级逻辑存在、本地产物与 Release 资产哈希一致（如已发布）。
6. 文档与 `.dev` 索引/台账同步，移交书可供新 agent 接手。
7. 双架构（x64 / ARM64）安装包可按文档构建并区分命名，发布资产与目标架构匹配。
