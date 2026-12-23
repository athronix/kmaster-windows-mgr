# CL-018 合并远端分支测试方案与结果

## 1. 检查范围

- 合并提交：`22e4eba1`（分支主提交 `7c9cec35`）与 `35b01a6e`（同步 `f94e259d`）。
- 验证冲突解决：`boost.rs` 最近结果优先、`web_panel` 405 路由含 `/api/v1/overview`、`native_labels` 新品牌断言、Vue 组件保留 `MdTooltip` 并使用分支颜色 token、双架构与产品更名文档合并。

## 2. 执行结果

- 前端门禁：规则源（372）、源码语言、生成 UI 边界、产品身份、源码架构、i18n、样式系统、ESLint、Prettier 全部通过。
- Vitest：254 文件 / 2781 用例通过。
- 前端构建：`pnpm build:frontend` 通过（74 JS chunks / 11 locale chunks）。
- Rust：`cargo fmt --all -- --check`、ARM64 `pnpm rust:clippy`、`pnpm rust:check` 通过。
- Rust 测试：`kmastermgr-core`（原 `mangodisk-core`）1040 passed / 132 ignored、`kmastermgr-privileged-protocol` 13 passed、`kmastermgr-privileged` 44 passed / 2 ignored、桌面端 `kmastermgr` 375 passed / 5 ignored；桌面端曾因分支遗漏更新 User-Agent 断言（期望 `kmaster/`，实际 `KmasterMgr/`）失败，已在 CL-019 修复为 `kmastermgr/` 并随全量验证复跑通过。
- 合并期间修复：rustfmt 格式、Clippy 告警（`needless_lifetimes`、`manual_inspect`、`field_reassign_with_default`）及清理中断后损坏的 `mangodisk-core` 构建缓存。

## 3. 限制

- 未在真实桌面人工验证新概览页/API/品牌更名后的交互与视觉；仅自动化与构建验证。
