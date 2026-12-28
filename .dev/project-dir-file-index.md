# 项目目录与文件索引

- 当前版本：1.0.0
- 最后更新：2026-12-28
- 文档版本：v1.0

## 核心目录

| 目录 | 说明 | 关键文件 |
|------|------|----------|
| `src/` | Vue 3 前端适配层 | `src/lib/services/boost/boost-service.ts`、`src/lib/services/privileged/privileged-task-service.ts`、`src/components/tasks/md-task-center.vue`、`src/layouts/components/md-sidebar.vue` |
| `src-tauri/src/` | Tauri 宿主与桌面常驻 UI | `src-tauri/src/lib.rs`、`src-tauri/src/commands/boost.rs`、`src-tauri/src/commands/privileged_tasks.rs`、`src-tauri/src/web_panel/mod.rs` |
| `src-tauri/crates/kmastermgr-core/` | 领域核心 | `src-tauri/crates/kmastermgr-core/src/boost/`、`rules/boost/policy.toml`、`src-tauri/crates/kmastermgr-core/rules/optimization/rules.toml` |
| `src-tauri/crates/kmastermgr-platform/` | OS 契约与实现 | `src-tauri/crates/kmastermgr-platform/src/system_resources/release.rs` |
| `src-tauri/crates/kmastermgr-privileged-protocol/` | 特权服务 IPC 协议（schema v2） | `src-tauri/crates/kmastermgr-privileged-protocol/src/lib.rs` |
| `src-tauri/crates/kmastermgr-privileged/src/runtime.rs` | 服务任务运行时（任务队列、并发组、取消、有界缓存） | `src-tauri/crates/kmastermgr-privileged/src/runtime.rs` |
| `src/components/tasks/md-task-center.vue` | 任务中心与结果展示 | `src/components/tasks/md-task-center.vue` |
| `src-tauri/crates/kmastermgr-privileged/` | Windows 特权服务与任务运行时 | `src-tauri/crates/kmastermgr-privileged/src/runtime.rs`、`src-tauri/crates/kmastermgr-privileged/src/windows/{server,client,deployment,boost,optimization,security}.rs` |
| `src-tauri/nsis/` | Windows 安装器脚本 | `src-tauri/nsis/installer.nsi` |
| `docs/` | 架构与变更文档 | `docs/architecture/service-upgrade.md`、`docs/changes/CL-001-service-upgrade-design/` |
| `.dev/` | DDD 与 plan-first 索引 | 本目录 |

## 关键文件索引

| 文件 | 用途 | 版本 |
|------|------|------|
| `brand/product.json` | 品牌与产品身份基线 | v1.0 |
| `src-tauri/tauri.conf.json` | Tauri 打包、产品名、NSIS 配置 | v1.0.0 |
| `src-tauri/crates/kmastermgr-core/rules/boost/policy.toml` | 一键加速声明式策略 | v1.0 |
| `src-tauri/crates/kmastermgr-privileged/README.md` | 特权服务安全边界说明 | v1.0 |
| `docs/architecture/service-upgrade.md` | 服务执行框架与 UI 展示框架升级设计 | v2.0 |
| `src/lib/utils/startup/startup-draft.ts` | 启动项草稿状态机与预置方案解析 | v1.0 |
| `src-tauri/src/services/cleanup_helper.rs` | 一次性高权限深度清理助手协议与执行接线 | v1.0 |
| `src-tauri/src/services/smart_boost.rs` | 概览一键智能加速常驻服务编排（并行/进度/取消/分项结果） | v1.0 |
| `src-tauri/src/services/scan_exclusions.rs` | 常驻服务读取 `scanExclusionPreferences`（fail-closed） | v1.0 |
| `src-tauri/crates/kmastermgr-core/src/startup/recommendation.rs` | 启动项智能推荐与卡片统计规则（Rust 权威实现） | v1.0 |
| `src-tauri/crates/kmastermgr-core/src/cleanup/recommendation.rs` | 清理智能推荐规则选择语义 | v1.0 |
| `src/lib/services/system-resources/overview-service.ts` | 前端调用概览常驻服务 API（cards / smart-boost） | v1.0 |
| `src-tauri/src/web_panel/mod.rs` | 内嵌 API Server 生命周期、`api-server.json` 绑定配置与热应用 | v1.1 |
| `src/pages/settings/components/md-api-server-settings.vue` | 设置中心“API 服务”绑定 IP/端口配置组件 | v1.1 |
| `src/lib/utils/settings/api-server-config.ts` | API Server 绑定配置默认值与校验工具 | v1.1 |

## 文档索引

完整文档清单见 `.dev/docs-index.md`。
- docs/web-api.md：局域网 Web 面板与一键加速 API 文档。
- docs/changes/CL-012-web-boost-service/：CL-012 调研、方案与测试文档。
- docs/changes/CL-013-web-panel-api/：CL-013 Web 访问 URL 内嵌令牌与 API 优先面板的调研、方案与测试文档。
- docs/changes/CL-014-interactions/：CL-014 Web 面板直达打开与一键加速发射动画的调研、方案与测试文档。
- docs/changes/CL-015-boost-metrics-api/：CL-015 一键加速监控与结果 API 扩展的调研、方案与测试文档。
- docs/README.md：文档中心；覆盖产品/设计/功能/架构/实现/开发/测试/使用/部署/API/接口/移交书。
- docs/handover.md：项目移交书（背景、进度、后续计划、经验与避坑）。
- docs/changes/CL-016-documentation-handover/：CL-016 文档补全与移交调研、方案与测试文档。
- docs/changes/CL-017-dual-arch-release/：CL-017 x64/ARM64 双架构发布适配调研、技术方案与测试/验证文档。
- `src-tauri/resources/privileged/KMasterPrivileged.exe`：特权 helper 打包资源（按目标架构构建，ARM64 构建前需确认 PE 架构一致）。
- `docs/changes/CL-018-merge-branch-overview-ui/`：合并远端分支 feat/ui-primary-color-004de5（UI/概览/API/品牌更名）调研、方案与测试文档。
- `docs/changes/CL-019-ui-navigation-refactor/`：UI/导航重构、悬浮加速球、软件管理合并与产品身份命名清理调研、方案与测试文档。
- `src/pages/memory-cleanup/index.vue`：清理加速-内存清理页面。
- `src/pages/boost-ball/index.vue`、`boost-ball.html`、`src/boost-ball.ts`：桌面悬浮加速球窗口前端。
- `src-tauri/src/resident/boost_ball.rs`、`src-tauri/capabilities/boost-ball.json`：悬浮加速球 Tauri 窗口与权限。
- `src/components/custom/md-page-tabs.vue`、`src/layouts/components/md-cleanup-tabs.vue`、`src/layouts/components/md-system-tools-tabs.vue`：页面标签栏组件。
- `docs/changes/CL-022-cleanup-startup-fixes/`：CL-022 深度清理与启动项清理修复调研、技术方案与测试文档。
- `docs/changes/CL-023-tray-icons-hover/`：CL-023 Windows 托盘图标与悬浮弹窗修复调研、技术方案与测试文档。
- `docs/test-points.md`：v1.0.1 全量产品测试点、优先级与用例映射。
- `docs/changes/CL-026-overview-service-apis/`：CL-026 概览常驻服务 API（一键加速按钮 API、我的电脑 4 卡片聚合 API）调研、技术方案与测试计划。
- `docs/changes/CL-027-api-server-bind-config/`：CL-027 API Server 绑定 IP/端口配置中心化与热应用调研、技术方案与测试计划。
- `docs/changes/CL-029-v1.1.0-docs/`：CL-029 v1.1.0 发布前产品说明/使用手册/README/测试文档完善调研、方案与测试计划。
- `docs/changes/CL-030-api-default-ip-token-modes/`：CL-030 API Server 默认以太网卡 IP 与自定义/动态令牌调研、技术方案与测试计划。
- `docs/changes/CL-031-v1.1.1-release/`：CL-031 v1.1.1 发布、文档同步与公开镜像同步调研、技术方案与测试计划。
