# CL-016 技术方案：项目文档补全、移交书与台账回填

## 文档结构

- `docs/README.md`：文档中心与导航、上游文档边界说明。
- `docs/product-requirements.md`、`docs/product-design.md`、`docs/product-features.md`：产品需求/设计/详细功能。
- `docs/architecture.md`、`docs/technical-implementation.md`、`docs/development-guide.md`：架构、实现、开发规范与流程。
- `docs/test-plan.md`、`docs/test-cases.md`、`docs/test-report.md`、`docs/product-testing.md`：测试方案/用例/报告/产品验收。
- `docs/user-guide.md`、`docs/deployment-operations.md`：使用说明、部署运维。
- `docs/api/API_DOC.md`、`docs/interfaces.md`：API 与跨进程/跨层接口。
- `docs/handover.md`：项目移交书（背景、进度、后续计划、经验与避坑）。
- `docs/web-api.md` 保留为 Web 面板快速参考并链接完整 API 文档。

## 台账回填

- 读取 `.dev/ledger/inbox.jsonl` 全部 16 个输入；按 intent-ledger 规则识别 14 条有效意图（问句/寒暄不入台账），按 progress-audit 规则记录 9 条进展并挂载叶子节点。
- 更新任务树节点 docs 指向实际文档；`validate` 0 错误 0 警告。
- 逐项 `finish` 17 个 pending 作业；`mark-audited` 覆盖全部 16 个输入；`render` 生成 `.md` 视图。
- 更新 `.dev` 六索引与 `docs-index.md` 文档清单；不修改 `state.json`、不改动 transcript。

## 验证

- `ledger.mjs validate`、`status`、`history --unprocessed --json`。
- 文档路径/索引一致性检查。
