# CL-018 合并远端分支技术方案

## 1. 合并方式

- 先合并分支主提交 `7c9cec35`（包含 UI 配色、概览页、概览 API、特权服务加速路由与品牌更名），解决与 `main` 冲突；
- 再同步分支最新提交 `f94e259d`（设计笔记与分支台账提交），保留 `docs/ui-design/功能分类导航.md`，`main` 台账状态保持本会话权威版本；
- 两个合并分别形成 merge commit，保留分支提交历史。

## 2. 冲突解决要点

- `src-tauri/src/commands/boost.rs`：保留分支 `last_host_outcome()` 优先返回宿主/服务最近结果逻辑，合并 `Arc`/`Mutex`/`OnceLock` 导入。
- `src-tauri/src/web_panel/mod.rs`：`405 method_not_allowed` 路由清单合并加入 `/api/v1/overview`。
- `src-tauri/src/services/native_labels.rs`：菜单测试断言采用新英文产品名 `KmasterMgr`。
- `src/components/boost/md-boost-strip.vue`、`src/components/tasks/md-task-center.vue`：保留 `main` 的 `MdTooltip` 无障碍/样式规范，采用分支的新语义颜色 token（`--control-primary`、`--usage-*`）。
- 文档冲突：保留 `main` 的 x64/ARM64 双架构构建与发布说明，采用分支的“虚拟机管家 / KmasterMgr”产品命名与 `KmasterMgr` 安装包命名。
- `.dev/ledger/`：保留 `main` 的 `inbox.jsonl`/`state.json`，跳过分支旧会话的 pending 作业；保留分支设计笔记文档。

## 3. 验证方案

- 合并后运行 `pnpm check`（规则/语言/边界/身份/前端/格式/Clippy/检查/测试）与必要的 Rust 全量测试；
- 记录实际通过结果与未验证范围到 `.dev/changed-log.md` 与 `.dev/project-dev-status.md`。
