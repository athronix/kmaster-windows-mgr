# 项目任务进展台账（自动生成，请勿手改；源：progress-ledger.json）

- 生成时间：2026-12-25T10:12:24+08:00
- 最近审计：2026-12-25T09:59:29+08:00（job=JOB-20261225-095929-0003-P，input=IN-20261225-095929-0003）

## 任务树
- **ROOT** 项目根
  - `REQ` 项目需求（docs: docs/product-requirements.md）
    - `REQ.1` 项目调研
    - `REQ.2` 项目需求定义
      - `REQ.2.1` 业务需求
      - `REQ.2.2` 功能需求
      - `REQ.2.3` 架构需求
      - `REQ.2.4` 界面需求
      - `REQ.2.5` 产品需求
      - `REQ.2.6` 部署需求
      - `REQ.2.7` 运维需求
      - `REQ.2.8` 规范与约束
    - `REQ.3` 需求文档化（docs: docs/product-requirements.md）
    - `REQ.4` 需求变更
  - `DES` 产品设计
    - `DES.1` 产品调研
    - `DES.2` 产品形态设计
    - `DES.3` UI 设计
    - `DES.4` UX 设计
    - `DES.5` 产品设计文档化（docs: docs/product-design.md）
    - `DES.6` 产品设计变更
  - `TEC` 技术方案设计（docs: docs/architecture.md）
    - `TEC.1` 技术调研
    - `TEC.2` 架构设计（docs: docs/architecture.md）
    - `TEC.3` 模块设计
    - `TEC.4` 类及对象设计
    - `TEC.5` 流程设计
    - `TEC.6` 接口设计（docs: docs/api/API_DOC.md）
    - `TEC.7` 数据设计
    - `TEC.8` 技术规范设计
    - `TEC.9` 设计文档化
    - `TEC.10` 设计变更
  - `IMP` 实现
    - `IMP.1` 逻辑设计
    - `IMP.2` 算法设计
    - `IMP.3` 单元测试用例设计
    - `IMP.4` 设计文档化
    - `IMP.5` 编码实现（docs: docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md, docs/changes/CL-022-cleanup-startup-fixes/TECHNICAL-SOLUTION.md）
    - `IMP.6` 单元测试
  - `TST` 测试（docs: docs/test-report.md）
    - `TST.1` 测试方案设计
    - `TST.2` 测试框架设计
    - `TST.3` 测试设计文档（docs: docs/test-cases.md）
    - `TST.4` 回归测试（docs: docs/changes/CL-020-design-alignment/TEST-PLAN.md）
    - `TST.5` 联调测试
    - `TST.6` 集成测试
    - `TST.7` 测试报告（docs: docs/test-report.md）
  - `OPS` 部署运维（docs: docs/deployment-operations.md）
    - `OPS.1` 部署运维方案设计
    - `OPS.2` 部署运维设计文档化（docs: docs/deployment-operations.md）
    - `OPS.3` 部署运维说明（docs: docs/deployment-operations.md）
    - `OPS.4` 用户手册（docs: docs/user-guide.md）
    - `OPS.5` 部署运维体系实现
    - `OPS.6` 部署运维测试验证
  - `STD` 项目规范化
    - `STD.1` 项目结构规范化
    - `STD.2` 项目文档规范化（docs: .dev/docs-index.md）
    - `STD.3` 项目开发过程规范化
    - `STD.4` 项目产出规范化
    - `STD.5` 项目变更处理规范化（docs: .dev/changing-log.md, .dev/changed-log.md）

## 进展条目
| ID | 名称 | 状态 | 挂载节点 | 关联意图 | 同步文档 |
|---|---|---|---|---|---|
| PRG-0001 | CL-011安装器升级与首版发布 | done | OPS.3 | — | docs/deployment-operations.md<br>docs/test-report.md<br>docs/handover.md<br>.dev/changed-log.md |
| PRG-0002 | CL-012 Web加速API与GUI一致 | done | TEC.6 | INT-0002,INT-0001 | docs/product-features.md<br>docs/api/API_DOC.md<br>docs/web-api.md<br>.dev/changed-log.md |
| PRG-0003 | CL-013内嵌令牌URL与API优先面板 | done | TEC.6 | INT-0004,INT-0005,INT-0006 | docs/product-design.md<br>docs/product-features.md<br>docs/api/API_DOC.md<br>docs/user-guide.md<br>.dev/changed-log.md |
| PRG-0004 | CL-013真实LAN冒烟与安装包发布 | done | TST.7 | INT-0007,INT-0003,INT-0004 | docs/test-report.md<br>docs/test-cases.md<br>docs/deployment-operations.md<br>docs/handover.md<br>.dev/changed-log.md |
| PRG-0005 | CL-014 W图标直达与飞机发射动画 | done | IMP.5 | INT-0008,INT-0009 | docs/product-design.md<br>docs/product-features.md<br>docs/user-guide.md<br>.dev/changed-log.md |
| PRG-0006 | CL-014重新打包并更新Release | done | OPS.3 | INT-0010 | docs/deployment-operations.md<br>docs/test-report.md<br>docs/handover.md<br>.dev/changed-log.md |
| PRG-0007 | CL-015一键加速API扩展与文档 | done | TEC.6 | INT-0011 | docs/product-features.md<br>docs/api/API_DOC.md<br>docs/interfaces.md<br>docs/web-api.md<br>.dev/changed-log.md |
| PRG-0008 | CL-015测试验证与条件编译修复 | done | IMP.6 | INT-0011 | docs/test-report.md<br>.dev/changed-log.md |
| PRG-0009 | CL-016全套文档移交书与台账回填 | done | STD.2 | INT-0012,INT-0013,INT-0014 | docs/README.md<br>docs/product-requirements.md<br>docs/product-design.md<br>docs/product-features.md<br>docs/architecture.md<br>docs/technical-implementation.md<br>docs/development-guide.md<br>docs/test-plan.md<br>docs/test-cases.md<br>docs/test-report.md<br>docs/product-testing.md<br>docs/user-guide.md<br>docs/deployment-operations.md<br>docs/api/API_DOC.md<br>docs/interfaces.md<br>docs/handover.md<br>.dev/changed-log.md<br>.dev/docs-index.md |
| PRG-0010 | 提交并推送完整仓库快照 | done | STD.2 | INT-0015 | docs/handover.md<br>docs/development-guide.md<br>.dev/changed-log.md<br>.dev/docs-index.md |
| PRG-0011 | 移交审阅与本机ARM64发布适配调研 | partial | TEC.1 | INT-0016 | .dev/project-dev-status.md |
| PRG-0012 | CL-017双架构适配与文档提交 | done | TEC.2 | INT-0016 | — |
| PRG-0013 | ARM64工具链补齐、全量验证与原生包发布 | done | OPS.6 | INT-0016,INT-0017 | .dev/changed-log.md<br>docs/changes/CL-017-dual-arch-release/TEST-PLAN.md<br>docs/test-report.md<br>docs/deployment-operations.md<br>docs/handover.md<br>docs/development-guide.md<br>docs/architecture.md<br>docs/test-plan.md |
| PRG-0014 | 合并远端分支 feat/ui-primary-color-004de5 | done | IMP.5 | INT-0019 | .dev/docs-index.md<br>docs/README.md<br>.dev/plan-action-tree-list.md<br>.dev/tasks-status-context.md<br>docs/changes/CL-018-merge-branch-overview-ui/INVESTIGATION.md<br>docs/changes/CL-018-merge-branch-overview-ui/TECHNICAL-SOLUTION.md |
| PRG-0015 | 合并 docs/ui-design/高保真 高保真设计导出 | done | DES.5 | INT-0020 | docs/README.md<br>.dev/docs-index.md<br>.dev/plan-action-tree-list.md |
| PRG-0016 | CL-019 UI导航重构与KmasterMgr命名清理 | done | IMP.5 | INT-0021,INT-0022,INT-0023,INT-0024 | .dev/docs-index.md<br>.dev/plan-action-tree-list.md<br>.dev/tasks-status-context.md<br>docs/changes/CL-019-ui-navigation-refactor/INVESTIGATION.md<br>docs/changes/CL-019-ui-navigation-refactor/TECHNICAL-SOLUTION.md<br>docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md |
| PRG-0017 | 修复启动主线程死锁并推送修复提交 | done | IMP.5 | INT-0026,INT-0027 | .dev/changed-log.md<br>.dev/changing-log.md<br>.dev/project-dev-status.md<br>.dev/tasks-status-context.md<br>.dev/plan-action-tree-list.md<br>docs/test-report.md<br>docs/deployment-operations.md<br>docs/handover.md<br>docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md |
| PRG-0018 | 验证修复版ARM64包并提交运行时回归记录 | done | TST.4 | INT-0025,INT-0026,INT-0027 | docs/test-report.md<br>docs/handover.md<br>docs/deployment-operations.md<br>docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md<br>.dev/changed-log.md<br>.dev/changing-log.md<br>.dev/project-dev-status.md<br>.dev/tasks-status-context.md |
| PRG-0019 | CL-020高保真设计对齐与智能清理重构交付 | done | IMP.5 | INT-0028,INT-0029,INT-0030,INT-0031,INT-0032,INT-0033 | .dev/changed-log.md<br>.dev/changing-log.md<br>.dev/docs-index.md<br>.dev/plan-action-tree-list.md<br>.dev/project-dev-status.md<br>.dev/tasks-status-context.md<br>docs/changes/CL-020-design-alignment/INVESTIGATION.md<br>docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md<br>docs/changes/CL-020-design-alignment/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md<br>docs/test-report.md<br>docs/handover.md<br>docs/deployment-operations.md |
| PRG-0020 | CL-022 启动项预置方案与待应用标签实现 | done | IMP.5 | INT-0043,INT-0044,INT-0045 | .dev/changing-log.md<br>.dev/project-dev-status.md |
| PRG-0021 | CL-022 深度清理确认与高权限清理助手 | done | IMP.5 | INT-0042 | .dev/changing-log.md<br>.dev/project-dev-status.md |
| PRG-0022 | CL-023 Windows 托盘仅品牌图标与悬浮弹窗 | done | IMP.5 | INT-0046,INT-0047 | docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md<br>docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md<br>docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md<br>docs/user-guide.md<br>docs/product-features.md<br>docs/test-report.md |
| PRG-0023 | KmasterMgr v1.0.1 版本构建与 GitHub 发布 | done | OPS.6 | INT-0048 | docs/handover.md<br>docs/deployment-operations.md<br>docs/test-report.md<br>.dev/changed-log.md |
| PRG-0024 | CL-024 全套产品文档与测试文档完善 | done | STD.2 | INT-0049 | README.md<br>README.zh-CN.md<br>docs/README.md<br>docs/product-features.md<br>docs/user-guide.md<br>docs/product-requirements.md<br>docs/product-design.md<br>docs/test-plan.md<br>docs/test-points.md<br>docs/test-cases.md<br>docs/product-testing.md<br>.dev/docs-index.md<br>.dev/changed-log.md |
| PRG-0025 | Gitee 公共镜像仓库 v1.0.1 发布 | done | OPS.6 | INT-0050 | .dev/changed-log.md<br>.dev/docs-index.md |

## 进展明细

### PRG-0001 CL-011安装器升级与首版发布
- 时间：2026-12-21T09:51:18+08:00｜状态：done｜节点：OPS.3｜意图：—
- 描述：完成 CL-001~CL-011 服务化/加速/优化规则/安装器基线；安装器支持旧版本目录检测与原地升级；生成并发布 v1.0.0 未签名安装包。证据：提交 82f8157、6f3fbdf 及 dist-installer 产物。
- 文件：src-tauri/nsis/installer.nsi、src-tauri/nsis/installer-hooks.nsh、src-tauri/crates/mangodisk-privileged/src/runtime.rs
- 同步文档：docs/deployment-operations.md、docs/test-report.md、docs/handover.md、.dev/changed-log.md

### PRG-0002 CL-012 Web加速API与GUI一致
- 时间：2026-12-21T11:43:53+08:00｜状态：done｜节点：TEC.6｜意图：INT-0002, INT-0001
- 描述：实现一键加速 Web API/面板与 GUI 一致体验：监控、配置、计划、执行、最近结果接口与嵌入式面板；更新 11 语言文案、Web API 文档；提交 93e6323。
- 文件：src-tauri/src/web_panel/mod.rs、src-tauri/src/web_panel/panel.html、src/components/boost/md-boost-strip.vue、src/locales/
- 同步文档：docs/product-features.md、docs/api/API_DOC.md、docs/web-api.md、.dev/changed-log.md

### PRG-0003 CL-013内嵌令牌URL与API优先面板
- 时间：2026-12-21T17:20:03+08:00｜状态：done｜节点：TEC.6｜意图：INT-0004, INT-0005, INT-0006
- 描述：实现 Web access_url 内嵌 token、面板移除令牌输入框与连接按钮、从 location.search 读取 token；桌面端仅展示完整 URL；更新 docs/web-api.md 与 CL-013 文档；提交 db89ee3。
- 文件：src-tauri/src/web_panel/mod.rs、src-tauri/src/web_panel/panel.html、src/components/boost/md-boost-strip.vue、docs/web-api.md
- 同步文档：docs/product-design.md、docs/product-features.md、docs/api/API_DOC.md、docs/user-guide.md、.dev/changed-log.md

### PRG-0004 CL-013真实LAN冒烟与安装包发布
- 时间：2026-12-21T19:30:00+08:00｜状态：done｜节点：TST.7｜意图：INT-0007, INT-0003, INT-0004
- 描述：修复品牌遗留测试与 locale 预算后构建未签名安装包；真实浏览器验证带令牌 URL、无输入框、监控与一键加速反馈（释放 279.1 MB/1887ms）、API 鉴权/调用；更新 Release v1.0.0 资产与说明。
- 文件：tests/fixtures/ai-signature-v1.json、src-tauri/src/services/app_updates.rs、src-tauri/src/services/native_labels.rs、scripts/check-build-output.mjs、docs/web-api.md
- 同步文档：docs/test-report.md、docs/test-cases.md、docs/deployment-operations.md、docs/handover.md、.dev/changed-log.md

### PRG-0005 CL-014 W图标直达与飞机发射动画
- 时间：2026-12-22T10:52:21+08:00｜状态：done｜节点：IMP.5｜意图：INT-0008, INT-0009
- 描述：GUI W 图标启用/复用 LAN 面板并通过 LinkService 打开带令牌 URL；GUI 与 Web 面板飞机按钮新增发射动画并支持 prefers-reduced-motion；同步文档与 .dev 索引；提交 74cc3fa。
- 文件：src/components/boost/md-boost-strip.vue、src-tauri/src/web_panel/panel.html
- 同步文档：docs/product-design.md、docs/product-features.md、docs/user-guide.md、.dev/changed-log.md

### PRG-0006 CL-014重新打包并更新Release
- 时间：2026-12-22T11:21:35+08:00｜状态：done｜节点：OPS.3｜意图：INT-0010
- 描述：构建 CL-014 未签名 NSIS 安装包（18,640,998 字节，SHA-256 742D1CBB...467D），复制到 dist-installer，推送 main 并更新 GitHub Release v1.0.0 资产与发布说明；提交 00df499。
- 文件：dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe、docs/changes/CL-014-interactions/TEST-PLAN.md
- 同步文档：docs/deployment-operations.md、docs/test-report.md、docs/handover.md、.dev/changed-log.md

### PRG-0007 CL-015一键加速API扩展与文档
- 时间：2026-12-22T12:10:00+08:00｜状态：done｜节点：TEC.6｜意图：INT-0011
- 描述：扩展 BoostMonitorSnapshot（内存/系统盘容量、网速上下行与网卡名）；新增 BoostRunResponse 附加 monitor；统一 Tauri 与 Web API 投影；更新前端类型与即时刷新；补充 API/接口文档与 CL-015 文档；提交 33e01f4。
- 文件：src-tauri/crates/mangodisk-core/src/boost/models.rs、src-tauri/src/commands/boost.rs、src-tauri/src/web_panel/mod.rs、src-tauri/src/web_panel/panel.html、src/lib/services/boost/boost-service.ts、src/components/boost/md-boost-strip.vue、docs/web-api.md
- 同步文档：docs/product-features.md、docs/api/API_DOC.md、docs/interfaces.md、docs/web-api.md、.dev/changed-log.md

### PRG-0008 CL-015测试验证与条件编译修复
- 时间：2026-12-22T12:10:00+08:00｜状态：done｜节点：IMP.6｜意图：INT-0011
- 描述：运行 core boost 12 项、宿主 commands::boost 1 项、web_panel 1 项测试及前端构建/门禁；修复 debug-only feedback 测试缺少 cfg(debug_assertions) 的 release 编译错误；提交 819c8c8。
- 文件：src-tauri/src/services/feedback.rs、docs/changes/CL-015-boost-metrics-api/TEST-PLAN.md
- 同步文档：docs/test-report.md、.dev/changed-log.md

### PRG-0009 CL-016全套文档移交书与台账回填
- 时间：2026-12-22T12:45:00+08:00｜状态：done｜节点：STD.2｜意图：INT-0012, INT-0013, INT-0014
- 描述：生成 docs/README 及产品需求/设计/功能/架构/实现/开发/测试/使用/部署/API/接口/移交书全套文档；同步 .dev 索引与文档；按 session-backfill 写入意图/进展台账、任务树与审计游标并校验。
- 文件：docs/README.md、docs/handover.md、.dev/ledger/intent-ledger.json、.dev/ledger/progress-ledger.json
- 同步文档：docs/README.md、docs/product-requirements.md、docs/product-design.md、docs/product-features.md、docs/architecture.md、docs/technical-implementation.md、docs/development-guide.md、docs/test-plan.md、docs/test-cases.md、docs/test-report.md、docs/product-testing.md、docs/user-guide.md、docs/deployment-operations.md、docs/api/API_DOC.md、docs/interfaces.md、docs/handover.md、.dev/changed-log.md、.dev/docs-index.md

### PRG-0010 提交并推送完整仓库快照
- 时间：2026-12-22T14:35:00+08:00｜状态：done｜节点：STD.2｜意图：INT-0015
- 描述：提交 CL-016 全套项目文档与移交书（5657f1f），整理 .dev/ledger 台账与 .gitignore（排除 target/dist/dist-installer/生成日志/额外生成图标），并将包含所有源目录与开发过程文件的 main 快照推送至 origin。
- 文件：docs/README.md、docs/handover.md、.dev/ledger/、.gitignore
- 同步文档：docs/handover.md、docs/development-guide.md、.dev/changed-log.md、.dev/docs-index.md

### PRG-0011 移交审阅与本机ARM64发布适配调研
- 时间：2026-12-22T16:01:59+08:00｜状态：partial｜节点：TEC.1｜意图：INT-0016
- 描述：审阅 docs/handover.md 及项目/开发过程文档，确认 CL-001 ~ CL-016 完成状态与 v1.0.0 发布基线；探测本机为 Windows 11 家庭版 ARM64（Build 26200，6 核约 10GB，C 盘可用约 44GB，WebView2 159.x 注册在 WOW6432Node），识别缺失工具链（pnpm、Rust 1.99、MSVC、Windows SDK、NSIS）与会话未提权；梳理双架构发布适配点：explorer/build.rs 硬编码 x64\makeappx.exe、NSIS WebView2 注册表分支、任务栏 XAML 在 x64 模拟下降级、文档/产物命名与更新端点 arch、签名门禁与 ARM64 CPU 温度降级。窗口内未修改仓库文件、未安装工具链、未构建，待补齐工具链后实施双架构适配。
- 文件：docs/handover.md、docs/deployment-operations.md、src-tauri/windows/explorer/build.rs、src-tauri/nsis/installer.nsi、src-tauri/tauri.conf.json、scripts/build-privileged.mjs
- 同步文档：.dev/project-dev-status.md

### PRG-0012 CL-017双架构适配与文档提交
- 时间：2026-12-23T09:44:26+08:00｜状态：done｜节点：TEC.2｜意图：INT-0016
- 描述：完成 CL-017 双架构发布适配并提交 01bf9cd5：explorer/build.rs 按目标/主机/可用架构选择 MakeAppx；NSIS 双注册表视图检测 WebView2 与按 ARCH 选择安装目录；package.json 新增 x64/ARM64 打包入口；CI 矩阵 windows-11-arm 变更保留在本地分支 ci/windows-arm64-matrix（61b31962，缺少 workflow scope 未推送）；同步需求/架构/开发/部署/测试/移交文档与 CL-017 三文档。证据：提交 01bf9cd5、docs/changes/CL-017-dual-arch-release/。
- 文件：src-tauri/windows/explorer/build.rs、src-tauri/nsis/installer.nsi、package.json、.github/workflows/cross-platform-check.yml、docs/changes/CL-017-dual-arch-release/TECHNICAL-SOLUTION.md

### PRG-0013 ARM64工具链补齐、全量验证与原生包发布
- 时间：2026-12-23T09:44:26+08:00｜状态：done｜节点：OPS.6｜意图：INT-0016, INT-0017
- 描述：补齐 ARM64 工具链（corepack/pnpm 11.13.1、Rust 1.99.0 aarch64-pc-windows-msvc、MSVC 14.44.35207 + Windows SDK 10.0.26100.0、LLVM clang-cl、NSIS 3.13），修复 pnpm check 暴露的 ESLint/样式 token/Prettier/Vitest 超时/Clippy 问题；pnpm check 全通过（Vitest 253 文件 2777 用例、前端构建），Rust core 1040 passed/132 ignored、privileged-protocol 13、privileged 44/2 ignored、宿主 371/5 ignored；cargo build --release -p mangodisk-privileged 与 tauri build --target aarch64-pc-windows-msvc --bundles nsis 通过；产物 KMaster.exe/helper/Explorer DLL/msix 均为 ARM64，安装包 17,286,567 字节 SHA-256 94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99；未签名、无更新签名产物，x64 与管理员冒烟未验证。 GitHub Release v1.0.0 已上传 ARM64 安装包并更新未签名限制说明；main 已推送（fb5047d5）。
- 文件：vitest.config.ts、src/components/boost/md-boost-strip.vue、src/components/tasks/md-task-center.vue、scripts/check-product-identity.mjs、src-tauri/crates/mangodisk-privileged/src/windows/optimization.rs、src-tauri/crates/mangodisk-privileged/src/runtime.rs、src-tauri/src/commands/boost.rs、docs/changes/CL-017-dual-arch-release/TEST-PLAN.md
- 同步文档：.dev/changed-log.md、docs/changes/CL-017-dual-arch-release/TEST-PLAN.md、docs/test-report.md、docs/deployment-operations.md、docs/handover.md、docs/development-guide.md、docs/architecture.md、docs/test-plan.md

### PRG-0014 合并远端分支 feat/ui-primary-color-004de5
- 时间：2026-12-23T17:52:52+08:00｜状态：done｜节点：IMP.5｜意图：INT-0019
- 描述：合并远端分支 feat/ui-primary-color-004de5 至 main：包含 UI #004DE5/#0290FF 主题色、概览页面与清理历史、概览聚合 Web API /api/v1/overview、一键加速优先经特权服务路由、产品更名虚拟机管家/KmasterMgr，以及设计笔记 docs/ui-design/功能分类导航.md；同步分支最新提交 f94e259d 并解决与 CL-017 双架构、文档、品牌命名的冲突。前端门禁通过（Vitest 254 文件/2781 用例、74 JS chunk/11 locale chunk），rustfmt/Clippy/rust:check 通过；修复 f7b02d26 后清理损坏缓存重跑 rust:test，验证进行中。
- 文件：src/pages/overview/index.vue、src/pages/overview/overview-history.ts、src-tauri/src/commands/system_overview.rs、src-tauri/src/services/privileged_boost.rs、src-tauri/src/web_panel/mod.rs、src-tauri/src/commands/boost.rs、brand/product.json、docs/ui-design/功能分类导航.md、docs/changes/CL-018-merge-branch-overview-ui/
- 同步文档：.dev/docs-index.md、docs/README.md、.dev/plan-action-tree-list.md、.dev/tasks-status-context.md、docs/changes/CL-018-merge-branch-overview-ui/INVESTIGATION.md、docs/changes/CL-018-merge-branch-overview-ui/TECHNICAL-SOLUTION.md

### PRG-0015 合并 docs/ui-design/高保真 高保真设计导出
- 时间：2026-12-23T18:21:30+08:00｜状态：done｜节点：DES.5｜意图：INT-0020
- 描述：合并远端分支提交 a6f48769 到 main（merge commit 392e935a），纳入 docs/ui-design/高保真/ 401 个文件：Figma 高保真导出截图/specs/metadata、fig2design 解析数据 parsed/、离线 HTML 页面集 html/ 与 .fig 源文件；同步 docs/README.md 与 .dev/docs-index.md 索引。
- 文件：docs/ui-design/高保真/README.md、docs/ui-design/高保真/design-summary.md、docs/README.md、.dev/docs-index.md
- 同步文档：docs/README.md、.dev/docs-index.md、.dev/plan-action-tree-list.md

### PRG-0016 CL-019 UI导航重构与KmasterMgr命名清理
- 时间：2026-12-23T19:19:17+08:00｜状态：done｜节点：IMP.5｜意图：INT-0021, INT-0022, INT-0023, INT-0024
- 描述：完成 CL-019 主体实现：导航/侧栏重构（我的电脑/清理加速/系统工具/AI管家占位/软件管理/设置中心），清理加速与系统工具标签化，内存清理页，软件管理 4 标签（3 个虚化占位+应用卸载），应用卸载自动扫描与 1 天缓存持久化，桌面悬浮加速球独立窗口与设置隐藏开关；将 Mangodisk crate/包名/目录/配置/脚本/测试重命名为 KmasterMgr（保留 LICENSE 与上游来源），清理旧产品名引用。Rust fmt/clippy/check 通过；前端定向用例与构建通过；全量 Vitest 与 Rust 测试进行中。 验证完成：pnpm check:frontend 通过（255 文件/2784 用例、82 JS chunks/11 locale chunks），Rust fmt/clippy/check/test 通过（core 1040/132、privileged-protocol 13、privileged 44/2、宿主 375/5）。 已构建 ARM64 未签名安装包 dist-installer/KmasterMgr-1.0.0-arm64-setup.exe（2026-12-24 修复启动死锁后重建，17,311,228 字节，SHA-256 BB6B0952...5DBDE），KmasterMgr.exe/helper/Explorer DLL/msix 均 ARM64。
- 文件：src/layouts/components/md-sidebar.vue、src/pages/memory-cleanup/index.vue、src/pages/boost-ball/index.vue、src-tauri/src/resident/boost_ball.rs、src/stores/application-store.ts、src-tauri/crates/kmastermgr-core/、src-tauri/crates/kmastermgr-platform/、src-tauri/crates/kmastermgr-privileged/
- 同步文档：.dev/docs-index.md、.dev/plan-action-tree-list.md、.dev/tasks-status-context.md、docs/changes/CL-019-ui-navigation-refactor/INVESTIGATION.md、docs/changes/CL-019-ui-navigation-refactor/TECHNICAL-SOLUTION.md、docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md

### PRG-0017 修复启动主线程死锁并推送修复提交
- 时间：2026-12-24T10:03:12+08:00｜状态：done｜节点：IMP.5｜意图：INT-0026, INT-0027
- 描述：排查部署后主界面打不开、托盘弹窗无数据且退出无响应的故障，通过 WebView2 DevTools 确认前端已加载但 Tauri 命令未响应，定位为 boost_ball_set_visible 同步命令在 UI 线程创建悬浮球 WebView 造成事件循环死锁；将命令改为 async + run_blocking 工作线程执行，提交 2083d307 并 push 到 origin/main；清理磁盘后重建 ARM64 未签名安装包 dist-installer/KmasterMgr-1.0.0-arm64-setup.exe（17,311,228 字节，SHA-256 BB6B0952...5DBDE）；本地运行 release exe 验证主窗口“虚拟机管家”渲染概览、托盘弹窗显示 CPU/应用数据、boost-ball 窗口创建可见、resident_quit 后 application_exit_requested exit_code=0 且进程全部退出。
- 文件：src-tauri/src/commands/resident.rs、src-tauri/src/resident/boost_ball.rs
- 同步文档：.dev/changed-log.md、.dev/changing-log.md、.dev/project-dev-status.md、.dev/tasks-status-context.md、.dev/plan-action-tree-list.md、docs/test-report.md、docs/deployment-operations.md、docs/handover.md、docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md

### PRG-0018 验证修复版ARM64包并提交运行时回归记录
- 时间：2026-12-24T12:24:49+08:00｜状态：done｜节点：TST.4｜意图：INT-0025, INT-0026, INT-0027
- 描述：在本地 ARM64 运行修复版 release exe 完成运行时回归：主窗口“虚拟机管家”渲染概览、托盘弹窗显示 CPU/应用数据、boost-ball 窗口创建可见、调用 resident_quit 后日志记录 application_exit_requested exit_code=0 且进程全部退出；更新安装包校验值（17,311,228 字节，SHA-256 BB6B0952...5DBDE）及 CL-019/CL-020 相关文档，提交 303d15df 记录结果。
- 文件：src-tauri/src/commands/resident.rs、docs/test-report.md、docs/handover.md、docs/deployment-operations.md、.dev/ledger/intent-ledger.json
- 同步文档：docs/test-report.md、docs/handover.md、docs/deployment-operations.md、docs/changes/CL-019-ui-navigation-refactor/TEST-PLAN.md、.dev/changed-log.md、.dev/changing-log.md、.dev/project-dev-status.md、.dev/tasks-status-context.md

### PRG-0019 CL-020高保真设计对齐与智能清理重构交付
- 时间：2026-12-24T16:12:00+08:00｜状态：done｜节点：IMP.5｜意图：INT-0028, INT-0029, INT-0030, INT-0031, INT-0032, INT-0033
- 描述：完成 CL-020 高保真设计对齐与智能清理重构：我的电脑 01.1 布局与 01.2~01.5 加速状态、系统工具顶部标签计数并移除第二行筛选栏、桌面悬浮加速球 56×280 设计组件、内存清理 02.1 页面、共享 smart-boost-store 并行一键智能加速与启动项智能推荐安全规则；更新 11 个 locale 与 locale chunk 实测预算。验证：pnpm test 257 文件/2791 用例通过、vitest coverage 阈值通过（Statements 86.01%）、ESLint/Prettier/i18n/style/architecture/source-language/generated-ui/identity/rule-sources 通过、pnpm build:frontend 通过（85 JS chunks/11 locale chunks）、cargo fmt --check 通过、ARM64 release/NSIS 构建通过、本地 release exe + WebView2 CDP 截图验证概览/系统工具/内存清理/悬浮球；更新 docs 并在本地提交 1a05f7f2（未推送），产物 dist-installer/KmasterMgr-1.0.0-arm64-setup.exe 18,657,210 字节 SHA-256 399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790。
- 文件：src/pages/overview/index.vue、src/pages/boost-ball/index.vue、src/pages/memory-cleanup/index.vue、src/pages/startup/index.vue、src/stores/smart-boost-store.ts、src/lib/utils/startup/startup-smart-recommendation.ts、src-tauri/src/resident/boost_ball.rs、scripts/check-build-output.mjs
- 同步文档：.dev/changed-log.md、.dev/changing-log.md、.dev/docs-index.md、.dev/plan-action-tree-list.md、.dev/project-dev-status.md、.dev/tasks-status-context.md、docs/changes/CL-020-design-alignment/INVESTIGATION.md、docs/changes/CL-020-design-alignment/TECHNICAL-SOLUTION.md、docs/changes/CL-020-design-alignment/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md、docs/test-report.md、docs/handover.md、docs/deployment-operations.md

### PRG-0020 CL-022 启动项预置方案与待应用标签实现
- 时间：2026-12-24T18:50:25+08:00｜状态：done｜节点：IMP.5｜意图：INT-0043, INT-0044, INT-0045
- 描述：新增 src/lib/utils/startup/startup-draft.ts 与单测（保持当前选择/智能推荐/自定义解析、待应用变更与目录刷新协调）；扩展 startup-store 草稿状态机、方案选择与待应用视图；启动项页底栏方案下拉、待应用列表与按禁用/启用分批应用；清理加速与系统工具标签栏动态显示“待应用启动配置项”标签并支持跳转；软件管理标签栏移除“应用市场、分类和更新暂未开放”提示；同步 11 个 locale。pnpm test 261 文件/2811 用例通过，i18n/静态门禁与 vue-tsc 通过。已完成：locale 构建预算按实测更新，ARM64 未签名安装包已构建（18,720,159 字节，SHA-256 52D6E3EB...CA56DE），运行时 CDP 验证方案/自定义/待应用标签与视图/软件管理提示移除，文档回填并提交 6b39ff2a。
- 文件：src/lib/utils/startup/startup-draft.ts、src/stores/startup-store.ts、src/pages/startup/index.vue、src/layouts/components/md-cleanup-tabs.vue、src/layouts/components/md-system-tools-tabs.vue、src/layouts/md-app-shell.vue、src/pages/software-management/index.vue、src/locales/zh-CN.json、docs/changes/CL-022-cleanup-startup-fixes/TEST-PLAN.md
- 同步文档：.dev/changing-log.md、.dev/project-dev-status.md

### PRG-0021 CL-022 深度清理确认与高权限清理助手
- 时间：2026-12-24T18:50:25+08:00｜状态：done｜节点：IMP.5｜意图：INT-0042
- 描述：深度清理确认框打开时预选阻塞清理的运行中应用，主按钮显示“关闭 N 个应用并继续”，关闭面板标题改为“需要关闭运行中的应用”，结果存在失败项时提供“重新清理未完成项”。Rust 侧 CleanupResult 支持反序列化；elevation protocol 新增 Cleanup 能力与 launch_cleanup_helper；新增 src-tauri/src/services/cleanup_helper.rs 一次性高权限清理助手（摘要/nonce 校验、Core 清理、取消与父进程存活检测、Core 数据目录配置）；execute_cleanup 非提权进程优先走高权限助手并触发取消事件，main/lib 接入 helper 模式；cargo check 通过。已完成：Rust 协议/helper 测试（protocol 4、宿主 380 passed/5 ignored）、ARM64 构建、运行时 CDP 验证深度清理确认框默认预选 Chrome 与“关闭 1 个应用并继续”（未确认执行），文档回填并提交 6b39ff2a；真实 UAC 端到端仍未验证。
- 文件：src/pages/cleanup/components/md-cleanup-plan-dialog.vue、src/pages/cleanup/components/md-cleanup-result-dialog.vue、src/components/custom/md-application-close-panel.vue、src-tauri/crates/kmastermgr-core/src/cleanup/models.rs、src-tauri/crates/kmastermgr-platform/src/elevation.rs、src-tauri/crates/kmastermgr-platform/src/elevation/protocol.rs、src-tauri/src/services/cleanup_helper.rs、src-tauri/src/commands/cleanup.rs、src-tauri/src/main.rs、src-tauri/src/lib.rs
- 同步文档：.dev/changing-log.md、.dev/project-dev-status.md

### PRG-0022 CL-023 Windows 托盘仅品牌图标与悬浮弹窗
- 时间：2026-12-24T19:48:00+08:00｜状态：done｜节点：IMP.5｜意图：INT-0046, INT-0047
- 描述：windows_desired 仅返回品牌图标 DisplayId::App，不再回退为 D/网络/M/C 指标托盘图标；Windows 品牌图标不设置原生 tooltip，DisplayState.summary/set_tooltip 仅非 Windows 启用且 Labels::app_name 条件编译；监听 TrayIconEvent::Enter 异步调用 panel::hover_from，entry_should_skip 保证重复悬浮不关闭已打开面板；顺带修复 CleanupHelperOutcome::Completed 装箱 clippy 告警。cargo fmt/clippy、cargo test -p kmastermgr --lib 381 passed/5 ignored、pnpm test 261 文件/2811 用例通过；ARM64 release exe 运行日志 version=1.0.1 且 tray_handles=1。
- 文件：src-tauri/src/resident/tray_display/display.rs、src-tauri/src/resident/tray_display/display_tests.rs、src-tauri/src/resident/tray_display/mod.rs、src-tauri/src/resident/tray_display/labels.rs、src-tauri/src/resident/panel.rs、src-tauri/src/services/cleanup_helper.rs、src-tauri/src/commands/cleanup.rs
- 同步文档：docs/changes/CL-023-tray-icons-hover/INVESTIGATION.md、docs/changes/CL-023-tray-icons-hover/TECHNICAL-SOLUTION.md、docs/changes/CL-023-tray-icons-hover/TEST-PLAN.md、docs/user-guide.md、docs/product-features.md、docs/test-report.md

### PRG-0023 KmasterMgr v1.0.1 版本构建与 GitHub 发布
- 时间：2026-12-24T19:48:00+08:00｜状态：done｜节点：OPS.6｜意图：INT-0048
- 描述：版本号统一升级至 1.0.1（package.json、tauri.conf.json、Cargo workspace/Cargo.lock），ARM64 release/NSIS 构建通过，安装包 dist-installer/KmasterMgr-1.0.1-arm64-setup.exe 18,839,602 字节 SHA-256 583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794 未签名；提交 18cc3ea8 已 push origin/main；GitHub Release v1.0.1 已发布并上传 ARM64 资产。
- 文件：package.json、src-tauri/tauri.conf.json、Cargo.toml、Cargo.lock、dist-installer/KmasterMgr-1.0.1-arm64-setup.exe
- 同步文档：docs/handover.md、docs/deployment-operations.md、docs/test-report.md、.dev/changed-log.md

### PRG-0024 CL-024 全套产品文档与测试文档完善
- 时间：2026-12-25T10:12:00+08:00｜状态：done｜节点：STD.2｜意图：INT-0049
- 描述：重写 README.md/README.zh-CN.md（其他语言 README 标注以当前文档为准），完善 docs/product-features.md、docs/user-guide.md、docs/product-requirements.md、docs/product-design.md、docs/README.md，重写 docs/test-plan.md、docs/test-cases.md、docs/product-testing.md 并新增 docs/test-points.md；同步 .dev 文档索引/状态/计划树/台账。验证：文档本地链接 90 个 0 缺失，check:identity、check:source-language、ledger validate 通过；提交 4a4e6035。
- 文件：README.md、README.zh-CN.md、docs/README.md、docs/product-features.md、docs/user-guide.md、docs/product-requirements.md、docs/product-design.md、docs/test-plan.md、docs/test-points.md、docs/test-cases.md、docs/product-testing.md
- 同步文档：README.md、README.zh-CN.md、docs/README.md、docs/product-features.md、docs/user-guide.md、docs/product-requirements.md、docs/product-design.md、docs/test-plan.md、docs/test-points.md、docs/test-cases.md、docs/product-testing.md、.dev/docs-index.md、.dev/changed-log.md

### PRG-0025 Gitee 公共镜像仓库 v1.0.1 发布
- 时间：2026-12-25T10:12:00+08:00｜状态：done｜节点：OPS.6｜意图：INT-0050
- 描述：将 main 4a4e6035 push 至 GitHub origin/main；创建 public 仓库 gitee.com/sanway-tech/KmasterMgr，推送仅含源码/文档/release 的单提交公开快照 87a498f（tag v1.0.1），排除 .dev、tests/test 文件、.github、AGENTS/CONTRIBUTING、docs/changes、docs/handover、docs/research-and-enhance-plan、docs/development-guide、vitest.config 等研发过程文件；加入 release/KmasterMgr-1.0.1-arm64-setup.exe、RELEASE_NOTES 与 SHA256SUMS；Gitee 树校验 2351 项无禁止路径、公开文档链接 77 个 0 缺失；创建 Gitee Release v1.0.1 并上传安装包附件。
- 文件：README.md、docs/README.md、release/KmasterMgr-1.0.1-arm64-setup.exe
- 同步文档：.dev/changed-log.md、.dev/docs-index.md
