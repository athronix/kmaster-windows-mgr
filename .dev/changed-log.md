# 已完成变更日志

## CL-001：服务升级调研与总体设计

- 日期：2026-12-17
- 类型：docs / plan
- 场景：B 项目升级 / D 功能新增
- 状态：已完成
- 交付物：
  - `docs/architecture/service-upgrade.md`
  - `docs/changes/CL-001-service-upgrade-design/{INVESTIGATION.md,TECHNICAL-SOLUTION.md,TEST-PLAN.md}`
  - `.dev/` 六份索引与 plan-first 任务树/状态文件
- 验证：文档完整性、索引一致性、任务树与 CL 分解一致；不修改可执行代码。
- 说明：升级前基线版本已单独提交为 `82f8157`。

## CL-002：协议 v2 模型与编解码

- 日期：2026-12-17
- 类型：feat / protocol
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged-protocol/src/lib.rs`
- 交付物：schema v2、任务/能力/事件/结果/错误模型、严格校验、64 KiB 帧编解码、10 项单测
- 验证：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`，10 passed

## CL-003：服务端任务执行框架

- 日期：2026-12-17
- 类型：feat / runtime
- 状态：已完成
- 新增：`src-tauri/crates/mangodisk-privileged/src/runtime.rs`
- 修改：`src-tauri/crates/mangodisk-privileged/src/lib.rs`、`src-tauri/crates/mangodisk-privileged/src/windows/server.rs`（协议 v2 最小适配）
- 验证：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib runtime`，6 passed

## CL-004：服务端/客户端协议 v2 接线

- 日期：2026-12-17
- 类型：feat / protocol / host
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged/src/windows/{server,client,cpu}.rs`、`src-tauri/src/commands/{privileged_tasks,mod}.rs`、`src-tauri/src/lib.rs`
- 验证：privileged lib 34 passed/2 ignored；protocol 10 passed；嵌入服务 `node scripts/build-privileged.mjs` 成功；宿主 cargo check 单独低内存重试

## CL-005：UI typed task client 与结果界面

- 日期：2026-12-17
- 类型：feat / frontend
- 状态：已完成
- 新增：`src/lib/services/privileged/privileged-task-service.ts`、`privileged-task-service.test.ts`、`src/components/tasks/md-task-center.vue`
- 修改：`src/layouts/components/md-sidebar.vue`、11 个 `src/locales/*.json`
- 验证：Vitest 4 passed；`vue-tsc --noEmit` 通过

## CL-006：安装器注册服务与迁移

- 日期：2026-12-17
- 类型：feat / installer
- 状态：已完成
- 修改：`src-tauri/crates/mangodisk-privileged/src/windows/{deployment,windows}.rs`、`src-tauri/tauri.conf.json`、`src-tauri/nsis/installer-hooks.nsh`
- 验证：helper 构建成功；privileged lib 34 passed/2 ignored；宿主 cargo check 通过；配置/身份/规则/Vitest 检查通过；未做管理员安装冒烟
