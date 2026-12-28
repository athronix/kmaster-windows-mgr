# 虚拟机管家 文档中心

- 版本：v1.1.1
- 更新：2026-12-28
- 产品：虚拟机管家（英文：KmasterMgr，包标识 `tech.sanway.kmaster`）
- 上游基线：MangoDisk 3.0.1 / KMaster（GPL-3.0-only，已按 Sanway 品牌与 Windows 场景改造）
- 维护者：晟为数科（深圳）科技有限公司 / Sanway Tech Ltd.
- 项目总览与快速入口：[README.md](../README.md)

## 文档导航

| 类别 | 文档 | 说明 |
|------|------|------|
| 总览 | [README.md](../README.md) | 项目简介、功能总览、安装包、构建验证、文档导航与许可 |
| 需求 | [产品需求文档](product-requirements.md) | 产品背景、目标、用户、范围、功能与非功能需求、验收标准（v1.1.1/CL-001~030） |
| 设计 | [产品设计文档](product-design.md) | 信息架构、页面/交互、状态与反馈、无障碍、响应式设计 |
| 设计 | [UI 功能分类导航](ui-design/功能分类导航.md) | 概览、清理加速、系统工具、软件管理等页面与功能分类设计笔记 |
| 设计 | [高保真 UI 设计资产](ui-design/高保真/README.md) | Figma 高保真导出、离线解析数据、HTML 页面集、截图与图层规范 |
| 功能 | [产品功能详细说明](product-features.md) | 全部功能模块、行为边界、使用步骤与数据/安全约束（含 CL-026/CL-027/CL-030 及自 v1.0.1 以来更新） |
| 使用 | [产品使用手册](user-guide.md) | 安装、界面、逐页操作、悬浮球、托盘/任务栏、设置、AI、Web API/CLI、FAQ |
| 测试 | [测试方案](test-plan.md) | 测试目标、范围、分层、环境、命令、进入/退出准则、缺陷管理 |
| 测试 | [测试点](test-points.md) | 按功能域的全量产品测试点、优先级、验证方式与用例映射 |
| 测试 | [测试用例](test-cases.md) | 可执行测试用例（`TC-*`）与验收判据 |
| 测试 | [产品测试文档](product-testing.md) | 产品验收范围、发布前检查清单、回归策略与缺陷分级 |
| 测试 | [测试报告](test-report.md) | 最新验证结果、安装包大小/SHA-256、运行时记录与未验证范围 |
| 架构 | [技术架构文档](architecture.md) | 分层架构、模块边界、进程/权限模型、数据流、安全不变量 |
| 实现 | [技术实现文档](technical-implementation.md) | 代码目录、核心流程、关键文件与实现细节 |
| 开发 | [开发指南](development-guide.md) | 环境、命令、DDD/plan-first、编码规范、提交与发布流程 |
| 运维 | [部署运维文档](deployment-operations.md) | 构建、打包、发布、安装、服务、日志、备份、回滚与排障 |
| API | [API 文档](api/API_DOC.md) | Web HTTP API、Tauri 本地 API、统一数据模型与示例 |
| API | [Web API 文档](web-api.md) | 局域网 Web 面板/API 使用说明与第三方调用示例 |
| 接口 | [接口文档](interfaces.md) | 进程/IPC/命令/资源边界与扩展接口约定 |
| 交接 | [项目移交书](handover.md) | 开发背景、进度、现状、后续计划、经验与避坑 |
| 变更 | [变更记录索引](../.dev/changed-log.md) | CL-001 ~ CL-030 原子变更记录与发布记录 |

## 与上游文档的关系

产品整体改造自 MangoDisk / KMaster 3.0.1。除“一键智能加速/悬浮球（boost/boost-ball）”、特权服务与 elevation 清理助手、局域网 Web 面板/API（含 v1.1.0 概览常驻服务 API 与 API Server 绑定配置/令牌展示）、安装器升级、UI/高保真重构与文档完善外，部分通用模块能力参考上游设计与文档：

- 上游产品文档：<https://mangodisk.app/zh/docs>
- 上游仓库基线：MangoDisk 3.0.1 / harry0703/KMaster（GPL-3.0-only）

阅读本仓库文档时请以本目录和 `docs/changes/CL-*` 记录为准；涉及品牌、路径、域名、安装方式、Windows 服务、托盘/任务栏行为时以本仓库实现和测试报告为准。

## 自 v1.0.1 以来更新（v1.1.0 / v1.1.1）

- **CL-026 概览常驻服务 API**：一键智能加速 API（`overview_smart_boost_run/status/cancel`、`/api/v1/overview/smart-boost/{run,status,cancel}`）与“我的电脑”4 卡片聚合 API（`overview_get_cards`、`/api/v1/overview/cards`）；Core 启动项/清理智能推荐规则、扫描排除 fail-closed、前端接入。
- **CL-027 API Server 配置中心化与令牌展示**：启动自动监听、`api-server.json` 持久化、设置中心“API 服务”修改绑定 IP/端口后立即热应用（失败回滚旧监听）、访问地址/令牌展示复制与轮换。
- **CL-028/CL-029**：GitHub/Gitee v1.1.0 发布与公开镜像同步；产品说明、使用手册、README 与测试文档完善。
- **CL-030 API 默认网卡与自定义/动态令牌**：默认绑定本机第一块已连接物理以太网卡 IPv4（无可用网卡回退 `127.0.0.1`）并在设置中心默认配置显示；默认自定义令牌（可替换/轮换）或动态令牌（每次启动随机）模式，两种模式当前令牌均展示/复制；`api-server.json` 升级 schemaVersion 2 并兼容 v1。
- **CL-031 v1.1.1 发布**：包含 CL-030 的 ARM64 未签名安装包 `KmasterMgr-1.1.1-arm64-setup.exe`，同步 GitHub Release、Gitee Release 与公开镜像（源码/文档/release）。

## 当前版本关键约束速览（v1.1.1）

- 当前发布为 Windows ARM64 未签名内部构建（`KmasterMgr-1.1.1-arm64-setup.exe`，18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`）；x64 原生构建、Authenticode 签名、管理员安装/升级/卸载冒烟未完成。
- Rust Core 负责文件系统/扫描/清理/监控/加速等领域逻辑，Vue 为适配层；Tauri 命令与前端服务只做适配。
- 安全边界：扫描默认只读；清理/删除/卸载/优化前确认；受保护路径/进程/reparse point 策略；启动项关闭不影响当前运行程序；监控不可用不伪造 0。
- 高权限：`KMasterPrivileged` 本地命名管道服务（协议 v2，能力 `cpuTemperature`/`boost`/`optimization`）；标准深度清理在普通权限下通过受控 elevation broker 启动一次性清理助手（UAC 一次授权，取消/启动前失败回退本地）。
- 启动项清理为草稿模式：保持当前选择/智能推荐/自定义；待应用时清理加速与系统工具标签栏显示“待应用启动配置项”标签。
- Windows 托盘仅保留品牌图标（无指标托盘图标）；悬浮品牌图标不显示原生 tooltip，直接弹出托盘弹窗。
- 常驻 API Server 随应用启动自动监听，默认绑定本机第一块以太网卡 IPv4（无可用网卡回退 `127.0.0.1`）与 `8765`；可在设置中心“API 服务”配置绑定 IP/端口、自定义/动态令牌并立即热应用（无需重启）；API 需 `Authorization: Bearer <token>`；自定义令牌明文保存在 `api-server.json`（可替换），动态令牌仅内存，日志不记录 token。
- 任何行为/文档变更遵循 `AGENTS.md`、`docs/development-guide.md` 与 `.dev/` 计划/台账流程；`ledger.mjs validate` 须通过。
