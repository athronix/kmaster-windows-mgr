# 用户意图台账（自动生成，请勿手改；源：intent-ledger.json）

- 生成时间：2026-12-23T15:20:06+08:00
- 条目统计：总 19 / enable 19 / disable 0

| ID | 意图名称 | 分类 | 来源 | 状态 | 纳入文档 | 实现 |
|---|---|---|---|---|---|---|
| INT-0001 | 保持一键加速默认内存整理逻辑 | 实现方案 | agent+user | enable | docs/product-features.md<br>docs/api/API_DOC.md<br>docs/user-guide.md | done |
| INT-0002 | 一键加速与UI以Web服务/API对外 | 项目需求/功能需求 | user | enable | docs/product-requirements.md<br>docs/product-design.md<br>docs/product-features.md<br>docs/api/API_DOC.md<br>docs/web-api.md | done |
| INT-0003 | 发布最新安装包并本地留档 | 项目需求/部署需求 | user | enable | docs/deployment-operations.md<br>docs/test-report.md<br>docs/handover.md | done |
| INT-0004 | 修复加速反馈刷新与Web URL | 项目需求/界面需求 | user | enable | docs/product-features.md<br>docs/product-design.md<br>docs/api/API_DOC.md<br>docs/user-guide.md | done |
| INT-0005 | Web URL内嵌令牌且无令牌输入框 | 项目需求/界面需求 | user | enable | docs/product-design.md<br>docs/product-features.md<br>docs/api/API_DOC.md<br>docs/user-guide.md<br>docs/web-api.md | done |
| INT-0006 | Web数据与按钮能力以API对外 | 项目需求/架构需求 | user | enable | docs/api/API_DOC.md<br>docs/interfaces.md<br>docs/architecture.md<br>docs/product-requirements.md | done |
| INT-0007 | 真实LAN冒烟并发布CL-013安装包 | 测试方案 | user | enable | docs/test-report.md<br>docs/test-cases.md<br>docs/deployment-operations.md<br>docs/handover.md | done |
| INT-0008 | 点击GUI W图标直接打开URL | 项目需求/界面需求 | user | enable | docs/product-design.md<br>docs/product-features.md<br>docs/user-guide.md | done |
| INT-0009 | 点击小飞机显示发射动画 | 项目需求/界面需求 | user | enable | docs/product-design.md<br>docs/product-features.md<br>docs/user-guide.md | done |
| INT-0010 | 重新打包或发布Windows安装包 | 项目需求/部署需求 | user | enable | docs/deployment-operations.md<br>docs/test-report.md<br>docs/handover.md | done |
| INT-0011 | 完善一键加速监控与结果API | 项目需求/功能需求 | user | enable | docs/api/API_DOC.md<br>docs/product-features.md<br>docs/interfaces.md<br>docs/web-api.md | done |
| INT-0012 | 补全全套项目文档 | 规范/文档规范 | user | enable | docs/README.md<br>docs/product-requirements.md<br>docs/product-design.md<br>docs/product-features.md<br>docs/architecture.md<br>docs/technical-implementation.md<br>docs/development-guide.md<br>docs/test-plan.md<br>docs/test-cases.md<br>docs/test-report.md<br>docs/product-testing.md<br>docs/user-guide.md<br>docs/deployment-operations.md<br>docs/api/API_DOC.md<br>docs/interfaces.md | done |
| INT-0013 | 生成项目移交书 | 规范/文档规范 | user | enable | docs/handover.md<br>docs/README.md<br>docs/development-guide.md | done |
| INT-0014 | 用session-backfill梳理台账并同步文档 | 规范/文档规范 | user | enable | .dev/changed-log.md<br>.dev/docs-index.md<br>docs/handover.md<br>docs/README.md | done |
| INT-0015 | 提交并推送完整项目仓库快照 | 规范/项目规范 | user | enable | docs/handover.md<br>docs/development-guide.md | done |
| INT-0016 | 扩展为x64与ARM64双架构发布 | 项目需求/部署需求 | user | enable | docs/product-requirements.md<br>docs/deployment-operations.md<br>docs/user-guide.md | partial |
| INT-0017 | 补齐工具链并完成ARM64正式发布 | 项目需求/部署需求 | user | enable | docs/deployment-operations.md<br>docs/test-report.md<br>docs/handover.md<br>docs/changes/CL-017-dual-arch-release/TEST-PLAN.md<br>docs/development-guide.md | done |
| INT-0018 | 开发过程遵从ddd-skill流程 | 规范/开发规范 | user | enable | docs/development-guide.md | done |
| INT-0019 | 合并另一项目组分支（UI更新与新增API） | 项目需求/功能需求 | user | enable | — | partial |

## 明细

### INT-0001 保持一键加速默认内存整理逻辑
- 时间：2026-12-21T10:36:48+08:00｜分类：实现方案｜来源：agent+user｜状态：enable
- 内容：接受并保留一键加速默认逻辑：仅执行内存工作集整理（不强制结束进程、不删除文件），不保证 CPU 占用百分比明显下降；高占用进程清理作为可选高级操作并需显式确认。
- 原文：「好的。。」
- 纳入文档：docs/product-features.md、docs/api/API_DOC.md、docs/user-guide.md
- 实现：done — 默认计划与策略已保持；高级清理需确认。

### INT-0002 一键加速与UI以Web服务/API对外
- 时间：2026-12-21T10:36:48+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：一键加速功能与 UI 需以 Web API/Web Service 形式对外提供，确保远程 Web 页面也能体验相同的指标图标与加速功能，Web UI 与 GUI 体验一致。
- 原文：「记得 一键加速这个功能和ui 也要以 web-api 和web-services 的形式对外服务，确保 远超通过web页面也能体验到这几个图标和加速功能。 webui 要和gui 一样的体验」
- 关联：INT-0005(supplemented_by)、INT-0006(supplemented_by)、INT-0011(supplemented_by)
- 纳入文档：docs/product-requirements.md、docs/product-design.md、docs/product-features.md、docs/api/API_DOC.md、docs/web-api.md
- 实现：done — CL-012 已实现 GUI/Web 加速卡与 API 对等。

### INT-0003 发布最新安装包并本地留档
- 时间：2026-12-21T11:43:53+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：发布最新版 Windows 安装包，同时在本地 `dist-installer/` 留存副本。
- 原文：「要发布最新版安装包，本地也要留一份」
- 关联：INT-0016(supplemented_by)
- 纳入文档：docs/deployment-operations.md、docs/test-report.md、docs/handover.md
- 实现：done — CL-012 与 CL-014 均已发布并保留本地副本。

### INT-0004 修复加速反馈刷新与Web URL
- 时间：2026-12-21T14:26:37+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：一键加速完成后必须显示释放 MB、执行耗时、清理进程数、本次加速结果，并立即刷新指标；Web 面板访问 URL 必须可直接打开 UI，不得因拼接空格/分隔符导致 404 unknown route。
- 原文：「点击了飞机后没有显示释放了多少 MB，执行耗时、清理进程数、本次加速结果， 没有立即刷新指标」 「web面板 是 哪个 url ？...报错 ：{"error":{"code":"not_found","message":"unknown route"}}」
- 纳入文档：docs/product-features.md、docs/product-design.md、docs/api/API_DOC.md、docs/user-guide.md
- 实现：done — CL-012/013 完成结果反馈、刷新与完整 URL。

### INT-0005 Web URL内嵌令牌且无令牌输入框
- 时间：2026-12-21T15:53:32+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：Web 服务访问 URL 使用 `http://{ip}:{port}/?token={token}` 形式；页面不显示 token 输入框，只保留业务体验元素。
- 原文：「web-service 的url 应该是 http://172.19.0.1:47810/?token=... , 不要在 页面上显示token的输入框，页面仅仅包含业务体验的元素」
- 关联：INT-0002(supplements)
- 纳入文档：docs/product-design.md、docs/product-features.md、docs/api/API_DOC.md、docs/user-guide.md、docs/web-api.md
- 实现：done — CL-013 已实现 access_url 内嵌 token 与无输入框面板。

### INT-0006 Web数据与按钮能力以API对外
- 时间：2026-12-21T15:53:32+08:00｜分类：项目需求/架构需求｜来源：user｜状态：enable
- 内容：将 Web 服务的数据读取与一键加速按钮能力以 JSON API 形式对外提供，支持远程 App 使用自有 UI 体验。
- 原文：「将 web-service的数据和按钮功能以 api 的形式对外服务」
- 关联：INT-0002(supplements)
- 纳入文档：docs/api/API_DOC.md、docs/interfaces.md、docs/architecture.md、docs/product-requirements.md
- 实现：done — Web API 与本地 API 共用 Core 与响应模型。

### INT-0007 真实LAN冒烟并发布CL-013安装包
- 时间：2026-12-21T17:49:19+08:00｜分类：测试方案｜来源：user｜状态：enable
- 内容：对 Web 面板执行真实局域网浏览器冒烟测试，并重新构建/发布包含该改动的 Windows 安装包。
- 原文：「继续：真实局域网浏览器冒烟测试，以及重新构建/发布包含此改动的 Windows 安装包」
- 纳入文档：docs/test-report.md、docs/test-cases.md、docs/deployment-operations.md、docs/handover.md
- 实现：done — CL-013 LAN 冒烟与 Release 更新完成。

### INT-0008 点击GUI W图标直接打开URL
- 时间：2026-12-22T09:52:25+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：点击 GUI 侧边栏 `W` 图标后，启用或复用 Web 面板并直接使用系统默认浏览器打开带令牌 URL。
- 原文：「1. 点击 GUI“Web 面板”的图标后直接打开url。」
- 纳入文档：docs/product-design.md、docs/product-features.md、docs/user-guide.md
- 实现：done — CL-014 openWebPanel 通过 LinkService 打开 URL。

### INT-0009 点击小飞机显示发射动画
- 时间：2026-12-22T09:52:25+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：点击一键加速小飞机按钮后显示发射小飞机动画，GUI 与 Web 面板保持一致，并遵循减少动态效果设置。
- 原文：「2. 点击小飞机后给个发射小飞机的动画」
- 纳入文档：docs/product-design.md、docs/product-features.md、docs/user-guide.md
- 实现：done — CL-014 实现 GUI/Web 发射动画与 prefers-reduced-motion。

### INT-0010 重新打包或发布Windows安装包
- 时间：2026-12-22T10:52:21+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：重新打包或发布包含最新交互改动的 Windows 安装包。
- 原文：「重新打包或发布 Windows 安装包」
- 关联：INT-0016(supplemented_by)
- 纳入文档：docs/deployment-operations.md、docs/test-report.md、docs/handover.md
- 实现：done — CL-014 安装包已构建并更新 Release v1.0.0 资产。

### INT-0011 完善一键加速监控与结果API
- 时间：2026-12-22T11:30:52+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：完善一键加速：监控 API 提供 CPU、内存、C 盘容量与网速使用数据；一键加速 API 点击后返回清理效用数据、耗时及 CPU/内存/C盘/网速使用情况；同时提供两个 Web API、本地 API 与第三方（远程）调用文档。
- 原文：「完善一键加速（获取cpu,memory，c盘容量，网速的使用情况数据，一键加速功能（点击后返回 功能清理效用数据、耗时和cpu,memory，c盘容量，网速的使用情况数据）两个web-api 和本地api  和相关文档，以供第三方（远程）调用」
- 关联：INT-0002(supplements)
- 纳入文档：docs/api/API_DOC.md、docs/product-features.md、docs/interfaces.md、docs/web-api.md
- 实现：done — CL-015 扩展 BoostMonitorSnapshot 与 BoostRunResponse，Web/Tauri 共用投影。

### INT-0012 补全全套项目文档
- 时间：2026-12-22T12:14:01+08:00｜分类：规范/文档规范｜来源：user｜状态：enable
- 内容：完善补全项目文档体系，包括产品需求、产品设计、功能详细说明、技术架构、技术实现、测试方案、测试用例、测试报告、产品测试、使用说明、部署运维、API 与接口等文档；除一键加速模块外，其余可参考 https://mangodisk.app/zh/docs。
- 原文：「完善补全项目文档（包括但不限于产品需求文档，产品设计文档，产品功能详细说明文档，技术架构文档，技术实现文档，测试方案文档，测试用例文档，测试报告文档，产品测试文档，产品使用说明文档，产品部署运维文档，api文档，接口文档等， 产品改造于Mangodisk，除了“一键加速”模块外，其它都可以参考 https://mangodisk.app/zh/docs ）」
- 纳入文档：docs/README.md、docs/product-requirements.md、docs/product-design.md、docs/product-features.md、docs/architecture.md、docs/technical-implementation.md、docs/development-guide.md、docs/test-plan.md、docs/test-cases.md、docs/test-report.md、docs/product-testing.md、docs/user-guide.md、docs/deployment-operations.md、docs/api/API_DOC.md、docs/interfaces.md
- 实现：done — CL-016 已生成 docs/ 全套文档并更新索引。

### INT-0013 生成项目移交书
- 时间：2026-12-22T12:14:01+08:00｜分类：规范/文档规范｜来源：user｜状态：enable
- 内容：生成一份完善的项目移交书，包含但不限于开发背景、开发进度、后续开发完善计划、期间经验与避坑，供下一位 OpenCode Agent 接手。
- 原文：「生成一份完善的项目移交书（包含但不限于项目的 开发背景，开发进度，后续开发完善计划，期间经验与避坑）」
- 纳入文档：docs/handover.md、docs/README.md、docs/development-guide.md
- 实现：done — docs/handover.md 已生成。

### INT-0014 用session-backfill梳理台账并同步文档
- 时间：2026-12-22T12:14:01+08:00｜分类：规范/文档规范｜来源：user｜状态：enable
- 内容：使用 session-backfill skill 对本会话历史输入进行梳理，回填/校准意图台账、任务进展台账、任务树，并同步完善相关项目文档。
- 原文：「同时用 session-backfill skill 梳理 意图台账、任务进展台账 及同步完善相关文档。」
- 纳入文档：.dev/changed-log.md、.dev/docs-index.md、docs/handover.md、docs/README.md
- 实现：done — 已写入 intent/progress 台账并同步 .dev 索引。

### INT-0015 提交并推送完整项目仓库快照
- 时间：2026-12-22T14:18:07+08:00｜分类：规范/项目规范｜来源：user｜状态：enable
- 内容：提交并推送一版完整项目仓库，包含所有源目录与文件及开发过程文件（含 .dev/ledger/、docs/ 等），但排除编译中间产物与结果（target、dist、dist-installer、生成日志、额外生成图标等）。
- 原文：「提交push一版（所有源目录和文件，包括 开发过程文件，但除去编译过程中间产物和结果）」
- 纳入文档：docs/handover.md、docs/development-guide.md
- 实现：done — 准备提交并推送 main。

### INT-0016 扩展为x64与ARM64双架构发布
- 时间：2026-12-22T15:58:30+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：将项目扩展为支持两种架构发布：Windows x64 与本机架构（经探测为 Windows ARM64），覆盖构建、打包、安装与发布资产。
- 原文：「将项目扩展成支持两种架构发布的项目（x64  的 Windows和 本虚拟机架构 的windows)」
- 关联：INT-0003(supplements)、INT-0010(supplements)、INT-0017(refined_by)
- 纳入文档：docs/product-requirements.md、docs/deployment-operations.md、docs/user-guide.md
- 实现：partial — ARM64 原生未签名安装包已构建发布（PRG-0013，17,286,567 字节，SHA-256 94491AAA...8A5EC99）；x64 原生构建/安装冒烟与正式签名仍待验证。

### INT-0017 补齐工具链并完成ARM64正式发布
- 时间：2026-12-22T16:09:57+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：补齐本机 ARM64 Windows 构建工具链（pnpm、Rust、MSVC/Windows SDK、clang-cl、NSIS），在通过全量检查与测试后完成原生 ARM64 安装包构建、校验、文档索引同步与最终发布。
- 原文：「补齐必须，完成最终发布arm版」 「继续完成任务」
- 关联：INT-0016(refines)
- 纳入文档：docs/deployment-operations.md、docs/test-report.md、docs/handover.md、docs/changes/CL-017-dual-arch-release/TEST-PLAN.md、docs/development-guide.md
- 实现：done — 已补齐 ARM64 工具链，pnpm check 与 Rust 全量测试通过，完成 ARM64 原生未签名安装包构建、校验、文档索引同步与 GitHub Release 发布（PRG-0013）。

### INT-0018 开发过程遵从ddd-skill流程
- 时间：2026-12-22T16:47:44+08:00｜分类：规范/开发规范｜来源：user｜状态：enable
- 内容：项目开发过程必须遵从 ddd-skill 文档驱动开发流程：文档先行、七阶段推进、变更原子化提交、文档逻辑一致性检查与 .dev 索引即时同步，并与 plan-first 协作。
- 原文：「开发过程记得遵从 ddd-skill」
- 纳入文档：docs/development-guide.md
- 实现：done — docs/development-guide.md 已明确遵循 ddd-skill 流程。

### INT-0019 合并另一项目组分支（UI更新与新增API）
- 时间：2026-12-23T15:09:25+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：将另一项目组在 GitHub 分支 `feat/ui-primary-color-004de5` 上的工作合并到当前仓库，并同步该分支后续更新；该分支包含 UI 主题色/概览页面更新、新增概览 Web API 与加速经特权服务路由，以及产品更名为“虚拟机管家 / KmasterMgr”等改动。
- 原文：「另一个项目组新开了一个分支（已提交github）你能将分支工作合并过来吗？」 「这个分支主要更新了ui和多提供了一个api接口」 「再看看，分支已经在 github里了」 「远端github 分支又更新了， 你再同步一下」
- 纳入文档：—
- 实现：partial — 已定位远端分支 feat/ui-primary-color-004de5，正在完成合并、同步最新提交与验证。
