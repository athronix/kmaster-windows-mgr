# CL-001 测试方案

## 1. 测试策略

CL-001 为文档与规划基线变更，不修改可执行代码；验证重点是文档完整性、索引一致性与任务树可执行性。后续 CL 按分层测试推进。

## 2. CL-001 验证项

- [x] `docs/architecture/service-upgrade.md` 设计完整，覆盖目标、安全约束、协议、任务框架、UI、安装、阶段拆分与验收基线；
- [x] `docs/changes/CL-001-service-upgrade-design/` 三份文档齐全；
- [x] `.dev` 六个关键索引文件存在且版本一致；
- [x] `.dev/plan-action-tree-list.md` 与 `.dev/tasks-status-context.md` 初始任务树与状态一致；
- [x] `git diff --cached --name-only` 仅包含 CL-001 相关文档与 `.dev` 文件。

## 3. 后续 CL 测试矩阵

| CL | 单元测试 | 接口/集成测试 | 前端/打包验证 |
|----|----------|---------------|---------------|
| CL-002 | 协议版本、未知字段、任务模型、事件序列化 | 帧长度边界 | — |
| CL-003 | 任务排队/并发/取消/部分成功/有界清理 | fake 能力模块 | — |
| CL-004 | 协议-服务映射 | 管道请求/响应 | `cargo check` 宿主 |
| CL-005 | 错误码映射/任务恢复逻辑 | — | `pnpm exec vue-tsc --noEmit`、Vitest |
| CL-006 | 安装脚本检查 | 安装/升级/回滚 | NSIS 构建、Windows 冒烟 |
