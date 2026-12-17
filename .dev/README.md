# KMaster Windows Manager 开发说明

- 当前版本：1.0.0
- 最近基线：`82f8157 feat: rebrand to KMaster Windows Manager and add policy-driven boost`
- 开发流程：严格遵循 `ddd-skill` 七阶段文档驱动流程与 `plan-first` 计划先行任务管理。

## 目录约定

- `docs/architecture/`：架构基线与长期设计。
- `docs/changes/CL-XXX-*/`：每个原子变更的调研、技术方案、测试方案与验证记录。
- `.dev/`：六个关键索引文件 + plan-first 任务树与执行状态。

## 六/八份索引

1. `.dev/project-dir-file-index.md`
2. `.dev/docs-index.md`
3. `.dev/project-dev-status.md`
4. `.dev/changed-log.md`
5. `.dev/changing-log.md`
6. `.dev/README.md`
7. `.dev/plan-action-tree-list.md`
8. `.dev/tasks-status-context.md`

## 硬性规则

- 先文档后代码：代码变更前必须完成文档逻辑一致性检查。
- 每个 CL 必须完成调研、设计、测试方案、实现、验证、索引同步与原子提交。
- 不推送远程，除非用户明确要求。
