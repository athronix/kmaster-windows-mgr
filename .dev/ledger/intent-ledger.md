# 用户意图台账（自动生成，请勿手改；源：intent-ledger.json）

- 生成时间：2026-12-25T10:12:24+08:00
- 条目统计：总 50 / enable 50 / disable 0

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
| INT-0019 | 合并另一项目组分支（UI更新与新增API） | 项目需求/功能需求 | user | enable | — | done |
| INT-0020 | 合并远端分支 docs/ui-design/高保真 到 main | 项目需求/界面需求 | user | enable | docs/README.md<br>.dev/docs-index.md | done |
| INT-0021 | 按设计稿重构UI导航与页面结构 | 项目需求/界面需求 | user | enable | docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md | done |
| INT-0022 | 新增桌面悬浮加速球与设置隐藏开关 | 项目需求/界面需求 | user | enable | docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md | done |
| INT-0023 | 应用卸载自动扫描与1天缓存 | 项目需求/功能需求 | user | enable | docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md | done |
| INT-0024 | 产品名称统一与Mangodisk命名清理 | 规范/实现规范 | user | enable | docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md | done |
| INT-0025 | 打包 ARM64 安装包 | 项目需求/部署需求 | user | enable | — | done |
| INT-0026 | 修复部署后启动死锁导致主界面/托盘/退出无响应 | 项目需求/功能需求 | user | enable | — | done |
| INT-0027 | 编译前先提交并 push 一版 | 规范/开发规范 | user | enable | — | done |
| INT-0028 | 我的电脑页严格对齐高保真01.1布局 | 项目需求/界面需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0029 | 系统工具隐藏第二行标签栏并显示计数 | 项目需求/界面需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0030 | 桌面悬浮球严格按06.*与加速后设计 | 项目需求/界面需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0031 | 内存清理标签页按02.1设计实现 | 项目需求/界面需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0032 | 一键加速并行执行三项智能清理 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0033 | 启动项智能推荐安全方案规则 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md | done |
| INT-0034 | 一键加速点击报错修复 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0035 | 设备状态卡片与悬浮球显示 CPU 温度 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0036 | 悬浮球整球拖动与右键隐藏菜单 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0037 | 悬浮球双击内存环仅执行安全内存整理 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0038 | 启动项开关切换报错修复 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0039 | 内存清理页移除 W 图标并修复开关响应 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0040 | 内存清理方案两套预定义与用户自定义切换 | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0041 | 主题颜色“经典芒果”改名为“经典” | 项目需求/功能需求 | user | enable | docs/user-guide.md<br>docs/product-features.md<br>docs/changes/CL-021-ui-fixes/INVESTIGATION.md<br>docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-021-ui-fixes/TEST-PLAN.md | pending |
| INT-0042 | 深度清理关闭应用提示与高权限执行 | 项目需求/功能需求 | user | enable | docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0043 | 启动项清理预置方案 | 项目需求/功能需求 | user | enable | docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0044 | 待应用启动配置项标签页 | 项目需求/功能需求 | user | enable | docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0045 | 软件管理标签栏移除暂未开放提示 | 项目需求/功能需求 | user | enable | docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md<br>docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0046 | 移除 Windows 托盘指标图标 | 项目需求/界面需求 | user | enable | docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md<br>docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md<br>docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0047 | 悬浮托盘图标直接显示托盘弹窗 | 项目需求/界面需求 | user | enable | docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md<br>docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md<br>docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0048 | CL-023 完善后提交 push 并打包发布新版本 | 项目需求/部署需求 | user | enable | docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md<br>docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md<br>docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md | done |
| INT-0049 | 完善全套产品说明、使用手册、README 与测试文档 | 规范/文档规范 | user | enable | README.md<br>README.zh-CN.md<br>docs/README.md<br>docs/product-requirements.md<br>docs/product-design.md<br>docs/product-features.md<br>docs/user-guide.md<br>docs/test-plan.md<br>docs/test-points.md<br>docs/test-cases.md<br>docs/product-testing.md | done |
| INT-0050 | 提交 push 并创建 Gitee 公开仓库发布项目 | 项目需求/部署需求 | user | enable | .dev/changed-log.md<br>.dev/docs-index.md | done |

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
- 关联：INT-0020(supplemented_by)
- 纳入文档：—
- 实现：done — 分支 feat/ui-primary-color-004de5 已合并（22e4eba1/35b01a6e）并同步高保真设计导出 a6f48769（392e935a）；前端/Rust 验证通过。

### INT-0020 合并远端分支 docs/ui-design/高保真 到 main
- 时间：2026-12-23T18:20:41+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：将远端分支 `feat/ui-primary-color-004de5` 新增的 `docs/ui-design/高保真/` 高保真设计导出（Figma 离线解析数据、HTML 页面集、截图、specs、metadata 与 `.fig` 源文件）合并到 `main`，并同步文档索引。
- 原文：「合并 分支上的 do'cs/ui-design/高保真 到main」
- 关联：INT-0019(supplements)
- 纳入文档：docs/README.md、.dev/docs-index.md
- 实现：done — 已合并 a6f48769 到 main（merge commit 392e935a），共 401 个高保真设计文件并登记文档索引。

### INT-0021 按设计稿重构UI导航与页面结构
- 时间：2026-12-23T18:27:45+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：按照 docs/ui-design/高保真 与功能分类导航调整导航/标签/页面布局、字号间隔图标色调与卡片命名：一级导航为我的电脑、清理加速（内存清理/深度清理/大文件/重复文件/空间分析/隐私数据清理/启动项清理）、系统工具（待应用更改配置项/系统修复/网络维护/搜索与界面/性能响应/效率体验/隐私与干扰/存储维护/游戏体验/外观偏好配置）、AI管家（暂未开放虚化占位）、软件管理（应用市场/应用分类/应用更新虚化占位，应用卸载为第4标签）、设置中心；移除侧栏一键加速模块；未设计交互与执行/扫描流程、托盘弹窗、AI解读/Tooltip/风险标签保持或仅做必要风格适配；功能不削减。
- 原文：「主要是UI要完善一下（参见ui设计， docs/ui-design/高保真 （figma设计，高效使用figma设计参考figma-design skill)， 主要是参考，功能导航和布局，页面设计、UI风格、图标、 色调，但设计并不完整，仅ui和交互设计示意参考，并非要照搬，没有设计到的部分，暂时不用改动或自行完善，除非需要更新适配。 ）：
- 功能分类与导航有所调整...
- 原先左栏中的“一键加速” ui模块 去掉， 变身为 桌面 “悬浮加速球”...
- 各个页面的字号、间隔、 图标、 色调、layout 和设计样例尽可能保持一致
- 当前ui设计里没有设计到的 ui及交互 设计 仍保留原样...
- 功能没有削减，仅仅是路径、展现和交互有所调整...
- 托盘弹窗设计基本保持不变...
- 设置 变为设置中心...
- 左栏多出"AI管家"导航（虚化，暂时不实现）
- "应用管理"/{应用市场，应用分类，应用更新} 标签页暂时虚化不实现...
- 打开应用卸载页面如果没有缓存数据就自动扫描...
- 产品名称改为“虚拟机管家”...
- 代码、包名、文件、文件名中的"Mangodisk"...都改为 "KmasterMgr"」
- 关联：INT-0028(supplemented_by)、INT-0029(supplemented_by)、INT-0031(supplemented_by)
- 纳入文档：docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md
- 实现：done — 已完成实现与验证（PRG-0016，Vitest 255 文件/2784 用例、Rust 全量测试通过）。

### INT-0022 新增桌面悬浮加速球与设置隐藏开关
- 时间：2026-12-23T18:27:45+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：将原左侧一键加速模块改为桌面悬浮加速球（默认显示、可拖动、可执行内存加速并打开主界面），在设置中心增加“隐藏桌面悬浮加速球”开关并持久化。
- 原文：「主要是UI要完善一下（参见ui设计， docs/ui-design/高保真 （figma设计，高效使用figma设计参考figma-design skill)， 主要是参考，功能导航和布局，页面设计、UI风格、图标、 色调，但设计并不完整，仅ui和交互设计示意参考，并非要照搬，没有设计到的部分，暂时不用改动或自行完善，除非需要更新适配。 ）：
- 功能分类与导航有所调整...
- 原先左栏中的“一键加速” ui模块 去掉， 变身为 桌面 “悬浮加速球”...
- 各个页面的字号、间隔、 图标、 色调、layout 和设计样例尽可能保持一致
- 当前ui设计里没有设计到的 ui及交互 设计 仍保留原样...
- 功能没有削减，仅仅是路径、展现和交互有所调整...
- 托盘弹窗设计基本保持不变...
- 设置 变为设置中心...
- 左栏多出"AI管家"导航（虚化，暂时不实现）
- "应用管理"/{应用市场，应用分类，应用更新} 标签页暂时虚化不实现...
- 打开应用卸载页面如果没有缓存数据就自动扫描...
- 产品名称改为“虚拟机管家”...
- 代码、包名、文件、文件名中的"Mangodisk"...都改为 "KmasterMgr"」
- 关联：INT-0026(supplemented_by)、INT-0030(refined_by)、INT-0032(supplemented_by)
- 纳入文档：docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md
- 实现：done — 已完成实现与验证（PRG-0016，Vitest 255 文件/2784 用例、Rust 全量测试通过）。

### INT-0023 应用卸载自动扫描与1天缓存
- 时间：2026-12-23T18:27:45+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：软件管理的应用卸载标签页在无有效缓存时自动扫描，无需用户点击；扫描结果缓存有效期 1 天；卸载、重新扫描、记录移除等行为更新缓存。
- 原文：「主要是UI要完善一下（参见ui设计， docs/ui-design/高保真 （figma设计，高效使用figma设计参考figma-design skill)， 主要是参考，功能导航和布局，页面设计、UI风格、图标、 色调，但设计并不完整，仅ui和交互设计示意参考，并非要照搬，没有设计到的部分，暂时不用改动或自行完善，除非需要更新适配。 ）：
- 功能分类与导航有所调整...
- 原先左栏中的“一键加速” ui模块 去掉， 变身为 桌面 “悬浮加速球”...
- 各个页面的字号、间隔、 图标、 色调、layout 和设计样例尽可能保持一致
- 当前ui设计里没有设计到的 ui及交互 设计 仍保留原样...
- 功能没有削减，仅仅是路径、展现和交互有所调整...
- 托盘弹窗设计基本保持不变...
- 设置 变为设置中心...
- 左栏多出"AI管家"导航（虚化，暂时不实现）
- "应用管理"/{应用市场，应用分类，应用更新} 标签页暂时虚化不实现...
- 打开应用卸载页面如果没有缓存数据就自动扫描...
- 产品名称改为“虚拟机管家”...
- 代码、包名、文件、文件名中的"Mangodisk"...都改为 "KmasterMgr"」
- 纳入文档：docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md
- 实现：done — 已完成实现与验证（PRG-0016，Vitest 255 文件/2784 用例、Rust 全量测试通过）。

### INT-0024 产品名称统一与Mangodisk命名清理
- 时间：2026-12-23T18:27:45+08:00｜分类：规范/实现规范｜来源：user｜状态：enable
- 内容：页面产品标题统一中文“虚拟机管家”，英文名“KmasterMgr”；代码或配置中的 KMaster Windows Manager（忽略大小写）改为 KmasterMgr；代码、包名、文件、文件名中的 Mangodisk（忽略大小写）改为 KmasterMgr/KmasterMgr 标识（Rust crate 使用 kmastermgr），但保留 GPL/上游来源与许可证声明（MangoDisk 3.0.1、LICENSE、上游 URL）。
- 原文：「主要是UI要完善一下（参见ui设计， docs/ui-design/高保真 （figma设计，高效使用figma设计参考figma-design skill)， 主要是参考，功能导航和布局，页面设计、UI风格、图标、 色调，但设计并不完整，仅ui和交互设计示意参考，并非要照搬，没有设计到的部分，暂时不用改动或自行完善，除非需要更新适配。 ）：
- 功能分类与导航有所调整...
- 原先左栏中的“一键加速” ui模块 去掉， 变身为 桌面 “悬浮加速球”...
- 各个页面的字号、间隔、 图标、 色调、layout 和设计样例尽可能保持一致
- 当前ui设计里没有设计到的 ui及交互 设计 仍保留原样...
- 功能没有削减，仅仅是路径、展现和交互有所调整...
- 托盘弹窗设计基本保持不变...
- 设置 变为设置中心...
- 左栏多出"AI管家"导航（虚化，暂时不实现）
- "应用管理"/{应用市场，应用分类，应用更新} 标签页暂时虚化不实现...
- 打开应用卸载页面如果没有缓存数据就自动扫描...
- 产品名称改为“虚拟机管家”...
- 代码、包名、文件、文件名中的"Mangodisk"...都改为 "KmasterMgr"」
- 关联：INT-0025(depended_on_by)
- 纳入文档：docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md
- 实现：done — 已完成实现与验证（PRG-0016，Vitest 255 文件/2784 用例、Rust 全量测试通过）。

### INT-0025 打包 ARM64 安装包
- 时间：2026-12-23T19:18:50+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：在 CL-019 UI/导航重构与命名清理完成后，重新构建并打包原生 Windows ARM64 安装包（内部未签名构建，发布说明需标注未签名限制）。
- 原文：「要打包一个arm64 的安装包出来」
- 关联：INT-0024(depends_on)、INT-0048(supplemented_by)
- 纳入文档：—
- 实现：done — 已构建 ARM64 未签名安装包 dist-installer/KmasterMgr-1.0.0-arm64-setup.exe（2026-12-24 修复启动死锁后重建，17,311,228 字节，SHA-256 BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE）；KmasterMgr.exe 44,426,752 字节/helper/Explorer DLL/msix 均 ARM64。

### INT-0026 修复部署后启动死锁导致主界面/托盘/退出无响应
- 时间：2026-12-24T09:35:33+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：修复部署后打开应用时主界面打不开、托盘弹窗没有数据（托盘指标可显示）、托盘弹窗 Quit 与右键托盘“退出”均无响应的启动阻塞缺陷，确保主界面、托盘弹窗数据与退出功能恢复正常。
- 原文：「部署完成后打开应用，主界面打不开，托盘弹窗没有数据，托盘指标可以显示」 「点击托盘弹窗quit也退不出来」 「右键托盘图标，点击 “退出” 也没响应」
- 关联：INT-0022(supplements)、INT-0027(supplemented_by)、INT-0046(supplemented_by)、INT-0047(supplemented_by)、INT-0049(supplemented_by)
- 纳入文档：—
- 实现：done — 已定位为 boost_ball_set_visible 同步 Tauri 命令在 UI 线程创建悬浮球 WebView 造成主线程死锁；改为 async + run_blocking 工作线程并提交推送 2083d307；重建 ARM64 安装包后本地运行时回归通过：主窗口渲染概览、托盘弹窗显示 CPU 与应用数据、boost-ball 窗口创建可见、resident_quit 退出 exit_code=0。

### INT-0027 编译前先提交并 push 一版
- 时间：2026-12-24T10:01:35+08:00｜分类：规范/开发规范｜来源：user｜状态：enable
- 内容：在编译验证修复前，先将当前修复改动 commit 并 push 到远端 origin/main 一版，再开始编译打包。
- 原文：「编译前先提交push 一版」
- 关联：INT-0026(supplements)
- 纳入文档：—
- 实现：done — 已提交 2083d307 并 push 到 origin/main。

### INT-0028 我的电脑页严格对齐高保真01.1布局
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：“我的电脑”页面 UI 布局与格调严格按照 docs/ui-design/高保真 01.1 设计实现：顶部电脑加速主视觉，下方设备状态、设备信息、启动项、磁盘空间 2×2 卡片；并参考 01.2~01.5 实现一键加速点击前、进行中（进度/取消）、收尾与完成状态。
- 原文：「我的电脑 页面 ui layout 和格调 要 严格按照 设计进行 "01.1-我的电脑.png"」 「我的电脑/一键加速 整个点击前、中后的 卡片设计 可以参考 这5张设计 "01.{1-5}-我的电脑*.png"」
- 关联：INT-0021(supplements)、INT-0035(supplemented_by)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — 已按 01.1 重排 overview 页面并实现 01.2~01.5 加速状态；高保真布局经本地运行时截图比对。

### INT-0029 系统工具隐藏第二行标签栏并显示计数
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：系统工具页面第一行标签栏已完整覆盖所有分类，不再显示第二行标签/筛选栏；将第二行页标签中的数量显示到第一行对应标签中。
- 原文：「系统工具 页面的 第1行标签页bar里的标签已经完整了，不再用显示第2行标签bar了，但建议将第二行页标签中数字显示再第一行对应的标签中。」
- 关联：INT-0021(supplements)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — MdPageTabs 支持计数；MdSystemToolsTabs 汇总优化待应用/分类与维护分类数量显示在顶部标签；移除两页第二行分类筛选栏。

### INT-0030 桌面悬浮球严格按06.*与加速后设计
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：桌面悬浮加速球严格按照 docs/ui-design/高保真 06.*.png 与 加速后.png 设计实现（56×280 深色竖版组件：盾牌拖拽、内存占比环、上下行速率、CPU/温度、火箭点火动效与加速浮层）。
- 原文：「桌面悬浮球的设计应该严格按照设计进行 "{06.*.png，加速后.png}"，加速球指的是桌面上的这个显示组件」
- 关联：INT-0022(refines)、INT-0035(supplemented_by)、INT-0036(refined_by)、INT-0037(refined_by)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — 已实现 56×280 boost-ball 窗口、设计组件样式、火箭 GIF 点火、左右浮层与展开/收起命令；本地运行时截图比对。

### INT-0031 内存清理标签页按02.1设计实现
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：清理加速→内存清理标签页严格按照 docs/ui-design/高保真 02.1 设计实现：摘要条（占用率/说明/智能清理推荐）、进程名称/内存占用/清理建议/清理开关列表、说明条与底栏（已选择数量/预计释放/清理方案/立即清理）。
- 原文：「内存清理标签页的设计 "02.1-清理加速-·-内存清理.png"」
- 关联：INT-0021(supplements)、INT-0039(refined_by)、INT-0040(refined_by)、INT-0042(supplemented_by)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — 已重写 memory-cleanup 页面为 02.1 布局，基于运行中应用内存列表生成可切换进程行，保留 Web 面板 W 入口，立即清理执行正常退出请求与内存整理；运行时截图比对。

### INT-0032 一键加速并行执行三项智能清理
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：点击一键加速时并行执行内存清理、C 盘深度清理与启动项清理，并以“智能推荐”安全清理方案直接执行，支持进度、取消与完成分项结果；概览页与桌面悬浮球共用该工作流。
- 原文：「其中的逻辑为，点击一键加速就是 并行进行 （内存清理、深度清理、启动项清理）并以“智能推荐“ 的安全清理方案直接执行」
- 关联：INT-0022(supplements)、INT-0033(depends_on)、INT-0033(supplemented_by)、INT-0033(depends_on)、INT-0034(supplemented_by)、INT-0037(refined_by)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — 新增 smart-boost-store 通过 Promise.allSettled 并行执行内存释放、标准清理推荐规则执行与启动项推荐禁用；提供进度/取消/分项结果并接入 overview 与 boost-ball。

### INT-0033 启动项智能推荐安全方案规则
- 时间：2026-12-24T11:07:31+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：启动项清理的“智能推荐”安全清理方案：禁用纯用户应用的启动文件夹、计划任务、高级自动运行及更新相关启动项；保留系统服务、安全防护、输入法、驱动、系统计划任务、注册表启动等系统/受保护启动项。
- 原文：「启动项清理 的 "智能推荐" 安全清理方案就是 disable 纯用户应用（计划任务、启动文件夹、高级自动运行类型的启动项，与update相关的启动项）的启动项，保留涉及到系统服务、安全防护、输入法、驱动相关、系统计划任务的启动项（系统项，服务、注册表启动等启动项 ）」
- 关联：INT-0032(supplements)、INT-0032(depended_on_by)、INT-0038(supplemented_by)、INT-0043(refined_by)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md
- 实现：done — 新增 startup-smart-recommendation 纯函数规则与单测，接入 smart-boost-store 和启动项页“智能推荐清理”按钮。

### INT-0034 一键加速点击报错修复
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：点击“我的电脑/一键加速”后不得出现报错；修复启动项预检会话过期导致的 request invalid 错误。
- 原文：「我的电脑/一键加速 点击后有报错 @pasted-image-1.png」
- 关联：INT-0032(supplements)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0035 设备状态卡片与悬浮球显示 CPU 温度
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：设备状态卡片和桌面悬浮加速球需显示 CPU 温度值；无可用传感器/不支持硬件时如实显示不可用占位。
- 原文：「设备状态卡片 和桌面悬浮加速球的cpu温度没显示值 @pasted-image-2.png」
- 关联：INT-0028(supplements)、INT-0030(supplements)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0036 悬浮球整球拖动与右键隐藏菜单
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：桌面悬浮加速球整球可移动位置；右键菜单可设置隐藏悬浮球（并可在设置中心重新显示）。
- 原文：「桌面悬浮加速球应该可以移动位置，右键还可以设置隐藏与否。」
- 关联：INT-0030(refines)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0037 悬浮球双击内存环仅执行安全内存整理
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：仅双击悬浮球 memory 占用圆环图标时触发“清理加速/内存清理”的仅安全内存整理，不执行“我的电脑/一键加速”的并行磁盘与启动项清理。
- 原文：「只有双击memory占用图标时才启用 清理加速/内存清理（仅安全的内存整理），非 我的电脑/一键加速 功能。」
- 关联：INT-0032(refines)、INT-0030(refines)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0038 启动项开关切换报错修复
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：启动项清理页面点击切换启动项开关时不得报错；全局 catalog 会话过期时自动刷新并重试。
- 原文：「启动项清理页面 点击切换 启动项的开关时 报错 @pasted-image-3.png」
- 关联：INT-0033(supplements)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0039 内存清理页移除 W 图标并修复开关响应
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：内存清理页面移除 “W” Web 图标；修复点击进程项目开关切换按钮无响应，确保选中状态与选择集更新。
- 原文：「内存清理页面 去掉 “w" web 图标，点击项目开关切换按钮没响应，」
- 关联：INT-0031(refines)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0040 内存清理方案两套预定义与用户自定义切换
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：内存清理方案下拉提供“智能清理”（不选任何进程，仅安全内存整理）与“同时清理高占用进程”（预选高占用可清理进程，清理时同时结束）两套预定义方案；切换方案自动切换进程选择集；用户手动改动选择集与两套预定义不同时，下拉自动增加并选中“用户自定义”。
- 原文：「清理方案的下拉选择框里应该有两种预定义方案：智能清理（仅仅是安全整理，无进程项被选择清理） 和 同时清理高占用进程  （会预先选择一些可清理的高占用进程，清理时除了内存整理外，会清理这些进程）， 当切换方案时会自动切换进程项选择集，当选项集不同与上面两个集合时——用户手动改动进程选择项，清理方案下拉选择框多一个”用户自定义“ 项目，并选择此项目。 @pasted-image-4.png」
- 关联：INT-0031(refines)
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0041 主题颜色“经典芒果”改名为“经典”
- 时间：2026-12-24T16:10:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：设置中心“主题颜色”中的“经典芒果”改为“经典”（所有支持语言同步）。
- 原文：「这里的“经典芒果” 改为“经典” @pasted-image-5.png」
- 纳入文档：docs/user-guide.md、docs/product-features.md、docs/changes/CL-021-ui-fixes/INVESTIGATION.md、docs/changes/CL-021-ui-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-021-ui-fixes/TEST-PLAN.md
- 实现：pending

### INT-0042 深度清理关闭应用提示与高权限执行
- 时间：2026-12-24T18:50:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：深度清理需要关闭应用时必须弹窗提示并允许关闭应用；权限不足的清理动作应通过高权限执行通道触发，修复因应用占用或无权限导致的跳过失败。
- 原文：「深度清理中几项不能成功完成： 需要关闭应用时没弹窗提示关闭应用，权限不够（不是部署时安装了高权限的系统服务了吗？ 执行这些清理动作可由高权限系统服务触发，就应该没圈的问题了）」
- 关联：INT-0031(supplements)
- 纳入文档：docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md、docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-022 已完成并通过前端 261 文件/2811 用例、门禁/构建、Rust 测试、ARM64 未签名安装包与运行时 CDP 回归，提交 6b39ff2a（真实 UAC 清理仍待人工验证）。

### INT-0043 启动项清理预置方案
- 时间：2026-12-24T18:50:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：启动项清理提供预置清理方案：保持当前选择（系统现状）、智能推荐（智能清理配置），当开关项配置集与前两个预置集合不同时才显示并选中自定义。
- 原文：「启动项清??要给出几个预置的清理方案（保持当前选择——系统现状，智能推荐——智能清理配置，自定义——当开关项配置集与 前面两个配置集不同才显示），类似与这个性能体验配置页面ui」
- 关联：INT-0033(refines)、INT-0044(supplemented_by)
- 纳入文档：docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md、docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-022 已完成并通过前端 261 文件/2811 用例、门禁/构建、Rust 测试、ARM64 未签名安装包与运行时 CDP 回归，提交 6b39ff2a（真实 UAC 清理仍待人工验证）。

### INT-0044 待应用启动配置项标签页
- 时间：2026-12-24T18:50:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：对启动项开关配置做出修改后，在系统工具标签栏增加“待应用启动配置项”标签页（带数量），列出将要改动的启动项及待启用/待停用状态，类似待应用更改配置项页面。
- 原文：「在有对启动项开关配置作了修改时在系统工具的标签栏多出一个“待应用启动配置项”标签页，列出要改动的启动项，类似这个页面ui」
- 关联：INT-0043(supplements)
- 纳入文档：docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md、docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-022 已完成并通过前端 261 文件/2811 用例、门禁/构建、Rust 测试、ARM64 未签名安装包与运行时 CDP 回归，提交 6b39ff2a（真实 UAC 清理仍待人工验证）。

### INT-0045 软件管理标签栏移除暂未开放提示
- 时间：2026-12-24T18:50:00+08:00｜分类：项目需求/功能需求｜来源：user｜状态：enable
- 内容：软件管理页标签栏去掉文字提示“应用市场、分类和更新暂未开放”。
- 原文：「软件管理 的标签栏 去掉 文字提示 “应用市场、分类和更新暂未开放”」
- 纳入文档：docs/changes/CL-022-cleanup-startup-fixes/INVESTIGATION.md、docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md、docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-022 已完成并通过前端 261 文件/2811 用例、门禁/构建、Rust 测试、ARM64 未签名安装包与运行时 CDP 回归，提交 6b39ff2a（真实 UAC 清理仍待人工验证）。

### INT-0046 移除 Windows 托盘指标图标
- 时间：2026-12-24T19:20:00+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：Windows 托盘仅保留虚拟机管家品牌图标，去掉 D/网络上下行/M/C 等指标托盘图标；指标继续通过任务栏展示、悬浮窗与托盘弹窗呈现。
- 原文：「去掉托盘这些 图标」
- 关联：INT-0026(supplements)
- 纳入文档：docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md、docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md、docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-023 已实现 Windows 仅保留品牌托盘图标（移除指标托盘图标），提交 18cc3ea8 并随 v1.0.1 发布；运行时日志 tray_handles=1 验证（PRG-0022）。

### INT-0047 悬浮托盘图标直接显示托盘弹窗
- 时间：2026-12-24T19:20:00+08:00｜分类：项目需求/界面需求｜来源：user｜状态：enable
- 内容：鼠标悬浮在 Windows 托盘 KmasterMgr 品牌图标上时不显示原生 tooltip 摘要，直接显示托盘弹窗；重复悬浮/Enter 不得关闭已打开的面板。
- 原文：「鼠标悬浮在托盘kmasterMgr图标上 不用显示这些信息，直接显示 托盘弹窗 即可」
- 关联：INT-0026(supplements)
- 纳入文档：docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md、docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md、docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-023 已移除 Windows 品牌图标原生 tooltip，监听 Enter 异步 hover_from 直接打开托盘面板并防止重复悬浮关闭面板，提交 18cc3ea8 并随 v1.0.1 发布（PRG-0022）。

### INT-0048 CL-023 完善后提交 push 并打包发布新版本
- 时间：2026-12-24T19:20:00+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：完成托盘图标与悬浮弹窗修复并验证后，提交本地改动、push main、构建 ARM64 安装包并发布新版本（版本号 1.0.1），发布说明如实标注未签名与未验证范围。
- 原文：「完善后 提交 push 并 打包 发布 一个新版」
- 关联：INT-0025(supplements)、INT-0050(supplemented_by)
- 纳入文档：docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md、docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md、docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md
- 实现：done — CL-023 已提交并 push main（18cc3ea8），版本 1.0.1 已构建 ARM64 未签名安装包并发布 GitHub Release v1.0.1（PRG-0023）。

### INT-0049 完善全套产品说明、使用手册、README 与测试文档
- 时间：2026-12-25T10:05:00+08:00｜分类：规范/文档规范｜来源：user｜状态：enable
- 内容：生成/更新完善完整的 v1.0.1 产品说明（包含所有详细的功能和使用说明）、产品使用手册、README 文档与产品测试文档（测试方案、测试点、测试用例），并同步文档索引与台账。
- 原文：「帮我生成/更新完善完整的产品的产品说明（包含所有的详细的功能和使用说明）文档、产品使用手册，readme文档、和产品测试文档（产品测试方案、产品测试点、测试用例）」
- 关联：INT-0026(supplements)
- 纳入文档：README.md、README.zh-CN.md、docs/README.md、docs/product-requirements.md、docs/product-design.md、docs/product-features.md、docs/user-guide.md、docs/test-plan.md、docs/test-points.md、docs/test-cases.md、docs/product-testing.md
- 实现：done — CL-024 已完成：重写 README.md/README.zh-CN.md，完善 docs/product-features.md、docs/user-guide.md、docs/product-requirements.md、docs/product-design.md、docs/README.md；重写 docs/test-plan.md、docs/test-cases.md、docs/product-testing.md 并新增 docs/test-points.md；同步 .dev 索引/状态/台账，链接/身份/语言/台账校验通过。

### INT-0050 提交 push 并创建 Gitee 公开仓库发布项目
- 时间：2026-12-25T10:12:00+08:00｜分类：项目需求/部署需求｜来源：user｜状态：enable
- 内容：完成文档后提交 push 当前仓库；创建公开仓库 gitee.com/sanway-tech/KmasterMgr，推送源码、文档与 release，不推送 .dev、test 等研发过程目录与文件；发布 v1.0.1 安装包与 Release。
- 原文：「完成后，提交push一版。 然后创建一个gitee.com/sanway-tech/KmasterMgr public repo , push 本项目（源码，文档， release， 不要push .dev, test 等研发过程目录与文件）」
- 关联：INT-0048(supplements)
- 纳入文档：.dev/changed-log.md、.dev/docs-index.md
- 实现：done — 已 push GitHub main 至 4a4e6035；创建 Gitee public sanway-tech/KmasterMgr，推送公开快照 main 87a498f/tag v1.0.1（排除 .dev/tests 等研发过程文件，含 release 安装包与 SHA256SUMS），创建 Gitee Release v1.0.1 并上传安装包附件；树校验无禁止路径。
