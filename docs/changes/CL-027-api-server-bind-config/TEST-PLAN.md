# CL-027 测试计划

## 自动化

- 后端（`web_panel` 单测）：
  - 默认绑定配置为 `127.0.0.1:8765`；
  - `parse_bind_config` 接受 IPv4/IPv6 与 1–65535 端口，拒绝非法 schemaVersion/IP/端口（0、65536）；
  - `access_url` IPv4 与 IPv6（方括号）格式正确；
  - 已有 smart boost 409/文案测试保持通过。
- 前端：
  - `api-server-config.test.ts`：默认值、IP 校验（IPv4/IPv6/非法）、草稿解析与端口范围；
  - `md-api-server-settings.test.ts`：加载当前配置、校验通过后调用 `web_panel_set_config` 并显示“立即生效”、非法草稿不调用后端、后端失败显示错误并保留草稿。
- 既有前端/宿主/Core 测试与静态门禁回归。

## 命令

```sh
cargo fmt --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib --tests -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib
pnpm exec vue-tsc --noEmit
pnpm exec vitest run src/lib/utils/settings/api-server-config.test.ts src/pages/settings/components/md-api-server-settings.test.ts
pnpm build:frontend
pnpm check:style-system && pnpm check:source-architecture && pnpm check:i18n && pnpm check:identity && pnpm check:source-language && pnpm check:generated-ui
```

## 人工/运行时（待真实桌面冒烟）

- 启动应用后默认自动监听 `127.0.0.1:8765`，`web_panel_status` 返回 `enabled=true`、`bindIp=127.0.0.1`、`port=8765` 与带 token 的 URL；
- 在设置中心修改 IP/端口并点击“应用配置”：旧地址立即停止监听、新地址立即可访问（无需重启）；绑定被占用端口时返回错误且旧监听仍可用；
- 重启应用后读取 `api-server.json` 恢复上次成功应用的地址。

## 执行结果

- Rust：`cargo fmt --all -- --check` 通过；`cargo clippy -p kmastermgr --lib --tests -- -D warnings` 通过；`cargo test -p kmastermgr --lib` 391 passed / 5 ignored（新增配置解析与 IPv6 URL 测试；原 smart boost 409 测试保留）。
- 前端：新增 `api-server-config.test.ts`（3 用例）与 `md-api-server-settings.test.ts`（4 用例）通过；设置/工具/服务/store 定向回归 19 文件 / 346 用例通过；`vue-tsc --noEmit`、ESLint、Prettier、静态门禁（style/architecture/i18n/identity/source-language/generated-ui）通过；`pnpm build:frontend` 通过（同步更新 locale chunk 实测预算；82 JS chunks / 11 locale chunks）。
- 打包：版本升级至 1.1.0；ARM64 未签名 release/NSIS 构建通过；`KmasterMgr.exe` 46,511,616 字节；`dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`，`NotSigned`。
- 限制：未在真实桌面交互式验证设置中心热切换/默认监听端口/真实 UAC 与启动项变更；x64 未构建；未 push/未发布 Release。
