# CL-006 测试方案与结果

- `node scripts/build-privileged.mjs`：构建并更新嵌入 helper 成功
- `cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib`：34 passed，2 ignored
- `cargo check --manifest-path src-tauri/Cargo.toml -p mangodisk --lib`：通过
- `node -e "JSON.parse(...tauri.conf.json)"`：通过
- `node scripts/check-product-identity.mjs`、`node scripts/check-rule-sources.mjs`：通过
- `pnpm exec vitest run src/lib/services/privileged/privileged-task-service.test.ts`：4 passed
- 未执行：NSIS 安装/升级/卸载端到端冒烟与完整安装包构建（需要管理员权限、签名环境与较长构建时间），在发布阶段验证。
