# CL-008 测试方案

## 自动化测试

- protocol：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`，覆盖合法/非法 boost 结构化结果。
- privileged：`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`，覆盖空请求、统计字段与结果映射，不触发真实清理。
- 前端：`pnpm exec vue-tsc --noEmit`；如存在任务服务单测则运行对应 Vitest。
- 回归：`node scripts/check-rule-sources.mjs`、`node scripts/check-product-identity.mjs`。

## 手工/后续验证

- 管理员服务安装后在交互会话提交加速任务，任务中心应显示前后内存、耗时与验证状态；本轮不在自动化中调用真实加速。

## 验证结果（2026-12-17）

- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol`：11 项通过。
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`：38 项通过，2 项忽略（不触发真实加速/清理）。
- `pnpm exec vue-tsc --noEmit`：通过。
- 结论：结构化加速结果字段与校验已完成；真实交互会话加速留待安装冒烟阶段。
