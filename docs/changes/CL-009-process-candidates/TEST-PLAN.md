# CL-009 测试方案

## 自动化测试

- protocol：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`，验证 preview/selectedPids 规则与 BoostPreview 结果。
- privileged：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`，验证候选过滤与空请求/预览不执行真实操作。
- frontend：`pnpm exec vue-tsc --noEmit` 及任务服务 Vitest。
- 回归：宿主 `cargo check -p mangodisk --lib`（需要先有嵌入 helper 时按既有方式构建）。

## 验证结果

- protocol：13 passed（含 BoostRequest 预览/选择约束与 BoostPreview 边界校验）。
- privileged lib：40 passed，2 ignored（无自动化真实 TerminateProcess）。
- 前端：任务服务 4 passed，`vue-tsc --noEmit` 通过。
- 宿主：`cargo check -p mangodisk --lib` 通过。

## 安全验证

- 自动化测试不得调用真实 TerminateProcess；
- 手工冒烟在管理员安装后验证：preview 返回候选且无进程被结束，显式确认只结束选定 PID。
