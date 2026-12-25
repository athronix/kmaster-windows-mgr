# CL-026 概览常驻服务 API（一键加速 + 四卡片聚合）

## 用户需求

- 开发两个基于常驻系统服务的 service-api：
  1. 将“我的电脑 / 一键加速”按钮功能抽取为独立 API，等价覆盖并行内存清理、C 盘深度清理智能推荐、启动项智能推荐清理，并支持进度、取消与分项结果。
  2. 将“我的电脑”其余 4 个卡片数据（设备状态、设备信息、启动项统计、磁盘空间）聚合抽取为单个 API。
- 流程要求：先理解、调研、设计、实现、测试、验证，提交一个小版本；遵循 `ddd-skill` 与 `plan-first`（INT-0051~INT-0054）。

## 现状调研

### 前端当前实现

- `src/stores/smart-boost-store.ts`：在浏览器侧用 `Promise.allSettled` 并行编排三项任务：
  - 内存释放 `ResidentService.releaseMemory()` → `monitoring_release_memory` → `resident::memory_release::execute_configured`（已读取内存释放偏好/排除项并串行化）。
  - 深度清理：读取/触发标准范围只读扫描（`scan_cleanup_candidates`，使用 `scanExclusionPreferences` 的 `cleanup` 路径/名称排除项），按 `defaultSelectedRuleIds`（`recommendedSelected && bulkSelectableBytesForRule > 0`）选择规则后执行 `execute_cleanup`（非管理员走 `cleanup_helper`，失败回退 Core）。
  - 启动项：读取/触发 `scan_startup_catalog`，按 `startup-smart-recommendation.ts` 计算推荐禁用项，`prepare_startup_change(disabled)` 后 `execute_startup_change`。
  - 进度为前端定时器模拟；取消调用清理/启动项取消命令。
- `src/pages/overview/index.vue`：4 个卡片分别来自 `ResidentReading`（设备状态）、`DeviceOverviewService.info()`（设备信息）、`useStartupStore().catalog`（启动项统计）、`appStore.disk`（磁盘空间）；页面挂载时另外触发清理扫描和启动项扫描用于“一键加速”前发现摘要。

### 后端与常驻服务现状

- `src-tauri/src/commands/system_overview.rs`：已有旧 `overview_get_snapshot`/`GET /api/v1/overview`（`OverviewSnapshot`：deviceStatus/deviceInfo/spaceCleanup/diskSpace/cleanupHistory），字段未包含启动项卡片与智能清理摘要，仍保留以兼容旧契约。
- `src-tauri/src/web_panel/mod.rs`：用户会话常驻的 `KmasterMgr.exe` 内嵌 HTTP 服务（Bearer token 鉴权）当前提供 health/overview/monitor/boost 路由；`handle_connection` 仅持有 `Arc<ResidentState>`，未持有 `AppHandle`，无法读取基于 plugin-store 的偏好。
- `src-tauri/src/services/`：已有 `privileged_boost.rs`、`cleanup_helper.rs` 等适配层服务；Core 已有 `cleanup`/`startup`/`system_resources` 安全边界与单测，但启动项智能推荐规则仅存在于 TypeScript。
- 扫描排除偏好：前端 `PreferenceStorageService` 使用 `@tauri-apps/plugin-store` 读写 `settings.json` 的 `scanExclusionPreferences`（schemaVersion 3，`folders[].scopes` 与 `names[].scopes` 含 `cleanup` 等作用域）；Rust 可通过 `tauri_plugin_store::StoreExt::store_builder("settings.json")` 读取同一文档。

## 范围

### 包含

- 新增常驻服务 API（Tauri 命令 + Web HTTP 同步暴露）：
  - 卡片聚合：`overview_get_cards` / `GET /api/v1/overview/cards`。
  - 一键智能加速：`overview_smart_boost_run` / `POST /api/v1/overview/smart-boost/run`（阻塞返回最终快照），配套 `overview_smart_boost_status` / `GET /api/v1/overview/smart-boost/status` 与 `overview_smart_boost_cancel` / `POST /api/v1/overview/smart-boost/cancel` 提供进度轮询与取消。
- Rust 侧等价实现：启动项智能推荐与卡片统计规则（Core）、清理推荐规则选择（Core）、清理扫描排除项读取（fail-closed）、一键加速并行编排与取消/进度状态机（宿主服务层）。
- 前端 `smart-boost-store` 改由新 Tauri API 驱动；概览页卡片数据接入新聚合 API（保留实时 reading 与既有 fallback）。
- 文档、测试、`.dev` 索引与台账同步；形成一个小版本提交（不默认 push）。

### 不包含

- 不修改旧 `/api/v1/overview` 与 `/api/v1/boost/*` 契约（保持向后兼容）。
- 不改清理/启动项的安全边界、规则与历史持久化格式；不新增进程强杀或任意路径删除参数。
- 不修改远程 Web 面板 HTML 页面逻辑（新 API 主要供 GUI/本地与第三方调用）。

## 约束与风险

- 排除项读取失败必须 fail-closed（不得在偏好损坏时以空排除项执行清理）。
- 一键加速沿用 Core 的 dry-run/受保护路径/确认/验证/权限降级边界；Windows 非管理员仍优先通过高权限清理助手执行，失败可回退但不重复已接受任务。
- 智能推荐规则必须与现有 TypeScript 规则保持一致（来源类型、作用域、受保护关键词/Unicode 中文关键词、Windows 目录路径、更新相关识别、系统分组保护）。
- 同一时刻只允许一个智能加速任务；并发请求返回稳定 `operationBusy`。
