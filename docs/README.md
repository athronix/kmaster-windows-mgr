# 虚拟机管家 文档中心

- 版本：v1.0（CL-016 文档补全）
- 更新：2026-12-22
- 产品：虚拟机管家（英文：KmasterMgr）
- 上游基线：MangoDisk 3.0.1（GPL-3.0-only，已按 Sanway 品牌与 Windows 场景改造）
- 维护者：晟为数科（深圳）科技有限公司 / Sanway Tech Ltd.

## 文档导航

| 类别 | 文档 | 说明 |
|------|------|------|
| 需求 | [产品需求文档](product-requirements.md) | 产品背景、目标、用户、范围、功能与非功能需求、验收标准 |
| 设计 | [产品设计文档](product-design.md) | 信息架构、界面、交互流程、视觉与无障碍设计 |
| 设计 | [UI 功能分类导航](ui-design/功能分类导航.md) | 概览、清理加速、系统工具、软件管理等页面与功能分类设计笔记 |
| 设计 | [高保真 UI 设计资产](ui-design/高保真/README.md) | Figma 高保真导出、离线解析数据、HTML 页面集、截图与图层规范 |
| 功能 | [产品功能详细说明](product-features.md) | 全部功能模块与一键加速、特权服务、Web 面板的详细行为 |
| 架构 | [技术架构文档](architecture.md) | 分层架构、模块边界、进程/权限模型、数据流、安全不变量 |
| 实现 | [技术实现文档](technical-implementation.md) | 代码目录、核心流程、关键文件与实现细节 |
| 开发 | [开发指南](development-guide.md) | 环境、命令、DDD/plan-first、编码规范、提交与发布流程 |
| 测试 | [测试方案](test-plan.md) | 测试策略、分层、环境、自动化与手工验证矩阵 |
| 测试 | [测试用例](test-cases.md) | 可执行测试用例与验收判据 |
| 测试 | [测试报告](test-report.md) | 最新验证结果、安装包校验值、冒烟记录与遗留缺口 |
| 测试 | [产品测试说明](product-testing.md) | 产品验收、安装升级、兼容性与安全测试清单 |
| 使用 | [产品使用说明](user-guide.md) | 安装、各功能页、一键加速、Web 面板、常见问题 |
| 运维 | [部署运维文档](deployment-operations.md) | 构建、打包、发布、安装、服务、日志、备份、回滚与排障 |
| API | [API 文档](api/API_DOC.md) | Web HTTP API、Tauri 本地 API、统一数据模型与示例 |
| 接口 | [接口文档](interfaces.md) | 进程/IPC/命令/资源边界与扩展接口约定 |
| 交接 | [项目移交书](handover.md) | 开发背景、进度、现状、后续计划、经验与避坑 |
| 变更 | [变更记录索引](../.dev/changed-log.md) | CL-001 ~ CL-017 原子变更记录 |

## 与上游文档的关系

产品整体改造自 MangoDisk / KMaster 3.0.1。除“一键加速（boost）”、特权服务任务框架、局域网 Web 面板/API、安装器升级与本次文档补全外，其他模块的功能与交互基本沿用上游 KMaster/MangoDisk：

- 上游产品文档：<https://mangodisk.app/zh/docs>
- 上游仓库基线：MangoDisk 3.0.1 / harry0703/KMaster（GPL-3.0-only）

阅读本仓库文档时请以本目录和 `docs/changes/` 中的 CL 记录为准；涉及未改造模块的通用操作说明可参考上游文档，但品牌、路径、域名、安装方式与 Windows 服务行为以本仓库为准。

## 关键约束速览

- Windows 首发版本；Rust Core 负责文件系统/扫描/清理/监控/加速领域逻辑，Vue 仅为适配层。
- 高权限操作通过 `KMasterPrivileged` 本地命名管道服务执行，受能力白名单和请求者 SID/会话隔离约束。
- 局域网 Web 面板默认关闭；启用后默认端口 `47810`，API 必须携带 `Authorization: Bearer <token>`。
- 当前发布产物未做 Authenticode 签名，未配置 Tauri 更新签名私钥。
- 任何行为/文档变更遵循 `AGENTS.md`、`docs/development-guide.md` 与 `.dev/` 计划/台账流程。
