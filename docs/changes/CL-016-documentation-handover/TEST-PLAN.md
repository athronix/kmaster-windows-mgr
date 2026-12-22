# CL-016 测试方案

## 自动化/台账校验

- `ledger.mjs validate --project <root>`：intents=14、progress=9、tree=60、errors=0、warnings=0。
- `ledger.mjs history --session ses_d82494b6bffeilUcWSIMKxwWWE --unprocessed --json`：processed=16、unprocessed=0、gap=null。
- `ledger.mjs status`：待处理作业 0。
- 文档存在性检查：本套文档中引用的相对路径均存在。

## 文档验收

- 覆盖产品需求、产品设计、功能详细说明、技术架构、技术实现、开发指南、测试方案、测试用例、测试报告、产品测试、使用说明、部署运维、API、接口与项目移交书。
- 移交书包含开发背景、当前进度、后续路线、经验与避坑、发布状态与交接检查清单。
- `.dev` 六索引与 `docs-index.md` 已登记新文档/CL-016。

## 证据限制

- 本轮仅文档与台账变更，未重新执行业务测试/安装包构建；历史验证结果引用自 `docs/test-report.md` 与 `.dev/changed-log.md`。
- `.dev/ledger/transcripts/` 为本地会话原始记录，未提交 Git（隐私与仓库卫生）。
