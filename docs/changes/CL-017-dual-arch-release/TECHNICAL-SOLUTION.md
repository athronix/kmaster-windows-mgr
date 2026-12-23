# CL-017 Windows x64 / ARM64 双架构发布技术方案

## 1. 构建脚本与工具链选择

### `src-tauri/windows/explorer/build.rs`

- `sdk_tool()` 不再硬编码 `x64` 子目录，而是按优先级选择 Windows SDK 中的 `makeappx.exe`：
  1. 目标架构（`CARGO_CFG_TARGET_ARCH`：`aarch64 -> arm64`、`x86_64 -> x64`）；
  2. 主机架构（`HOST`，避免在 ARM64 主机上不必要地走模拟）；
  3. 其余可用架构（`x64`、`arm64`）。
- 先筛选包含任一候选工具的 SDK 版本目录并取最新版本，再按优先级取实际存在的工具。
- 保留 `WindowsSdkDir` 覆盖与无 SDK 时的明确报错。

### `src-tauri/nsis/installer.nsi`

- WebView2 检测不再依赖 `${RunningX64}`：
  - `SetRegView 64` 下依次读取 `HKLM` / `HKCU` 的 `SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}` 与 `SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}` 的 `pv`；
  - 检测完成恢复 `SetRegView 32`（与 NSIS 32 位安装器默认视图一致）；
  - 版本过低时的 `EdgeUpdate` 升级路径同样检查两种视图。
- `perMachine` 默认目录按 `${ARCH}` 选择 `$PROGRAMFILES64`（x64/arm64）或 `$PROGRAMFILES`，不再依赖 `${RunningX64}`。

### `package.json`

新增按目标三元组构建安装包的入口：

- `pnpm tauri:build:x64` → `tauri build --target x86_64-pc-windows-msvc --bundles nsis`
- `pnpm tauri:build:arm64` → `tauri build --target aarch64-pc-windows-msvc --bundles nsis`

`scripts/build-privileged.mjs` 已使用 `TAURI_ENV_TARGET_TRIPLE` 构建并复制对应架构的 `KMasterPrivileged.exe`，无需改动；构建两个架构时必须串行执行并确认每次打包前 `src-tauri/resources/privileged/KMasterPrivileged.exe` 与目标架构一致。

## 2. 产物与命名

| 目标 | 目标三元组 | Tauri 产物 | 发布副本 |
|------|------------|------------|----------|
| x64 | `x86_64-pc-windows-msvc` | `target/x86_64-pc-windows-msvc/release/bundle/nsis/KMaster Windows Manager_1.0.0_x64-setup.exe` | `dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe` |
| ARM64 | `aarch64-pc-windows-msvc` | `target/aarch64-pc-windows-msvc/release/bundle/nsis/KMaster Windows Manager_1.0.0_arm64-setup.exe` | `dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe` |

- 自动更新端点为 `https://sanway.tech/api/updates/latest?target={{target}}&arch={{arch}}...`，由服务端按 `arch` 返回对应架构的更新产物与签名。
- 正式发布仍需真实 Authenticode 证书（`MANGODISK_PRIVILEGED_SIGN_COMMAND`、`MANGODISK_EXPLORER_SIGN_COMMAND`）与 `TAURI_SIGNING_PRIVATE_KEY`；内部未签名构建只能按文档生成并明确标注未签名。

## 3. CI

- `.github/workflows/cross-platform-check.yml` 的 Windows 矩阵增加 `windows-11-arm`，在原生 ARM64 runner 上执行 `pnpm check`、workspace Rust 测试和 `pnpm tauri:build:check`，覆盖 ARM64 MakeAppx 选择、C++ 扩展/任务栏桥接编译与原生链接。
- x64 专用 NSIS 钩子夹具步骤限定 `runner.arch == 'X64'`，避免在 ARM64 runner 上依赖 x64 NSIS 安装布局。
- 上述工作流变更已提交到本地分支 `ci/windows-arm64-matrix`（`61b31962`）；当前 GitHub OAuth 令牌缺少 `workflow` scope，推送被拒，因此暂未进入 `main`。

## 4. 文档同步

- `docs/product-requirements.md`、`docs/user-guide.md`：兼容范围与安装包命名；
- `docs/deployment-operations.md`：双架构前置环境、构建命令、产物路径、签名、内部未签名流程与检查清单；
- `docs/development-guide.md`、`docs/architecture.md`、`docs/product-features.md`、`docs/test-plan.md`、`docs/test-cases.md`、`docs/test-report.md`、`docs/handover.md`：开发命令、构建架构、测试覆盖与未验证范围；
- `src-tauri/windows/explorer/README.md`：MakeAppx 架构选择说明。

## 5. 未实施/后续事项

- 本机补齐工具链后执行 `pnpm check`、ARM64 原生构建与 x64 构建，记录产物大小/SHA-256。
- 在 ARM64 Windows 执行安装器 WebView2 检测、服务注册、卸载与任务栏 XAML 行为冒烟。
- 服务端更新接口按 `arch` 分发 ARM64/x64 产物。
