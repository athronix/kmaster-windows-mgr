# CL-017 双架构发布测试方案

## 1. 静态与配置检查

- `node -e "JSON.parse(require('fs').readFileSync('package.json','utf8'))"` 与 YAML 语法检查通过。
- `installer.nsi` 中不再存在依赖 `${RunningX64}` 的 WebView2 检测或 perMachine 目录分支。
- `src-tauri/windows/explorer/build.rs` 在 `x86_64` 与 `aarch64` 目标下都能找到对应 SDK 工具（存在相应工具时）。
- 文档中安装包命名、目标三元组、产物路径与配置一致。

## 2. 工具链补齐后的构建验证

前置：Rust 1.99 + `rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc`、MSVC ARM64/x64 构建工具、Windows SDK、NSIS 3、pnpm 11.13.1。

```powershell
pnpm install
pnpm check
pnpm tauri build --target x86_64-pc-windows-msvc --no-bundle
pnpm tauri build --target aarch64-pc-windows-msvc --no-bundle
```

预期：两个目标均通过前端门禁、Rust 测试与原生链接；无 x64 工具缺失报错；ARM64 构建的 `KMaster.exe`、`KMasterPrivileged.exe`、`KMasterExplorer.dll` 与 `explorer_identity.msix` 清单均为 ARM64。

## 3. 安装器与安装冒烟

1. 在 ARM64 Windows 11（WebView2 注册在 `WOW6432Node`）运行 ARM64 安装器：不得触发 WebView2 下载/安装。
2. 安装完成后确认 `KMasterPrivileged` 服务注册并运行，helper 位于 `C:\Program Files\KMasterPrivileged\KMasterPrivileged.exe`。
3. x64 安装包在 x64 Windows 上保持原有行为：旧版本检测、原地升级、数据保留。
4. 可选：在 x64 Windows ARM 上验证 x64 安装包可安装运行，并记录任务栏降级为 free-gap 的预期行为。

## 4. 跨架构行为确认

- 原生 ARM64 构建：任务栏 XAML 架构匹配 ARM64 Explorer，可预留空间；CPU 温度能力返回结构化“不支持/不可用”而非崩溃。
- 更新端点：请求带 `arch` 参数时返回对应架构安装包与签名。
- 产物命名与哈希：`KMaster-Windows-Manager-1.0.0-x64-setup.exe`、`KMaster-Windows-Manager-1.0.0-arm64-setup.exe` 互不覆盖，记录大小与 SHA-256。

## 5. 工具链补齐前的验证限制（2026-12-22）

- 当时 ARM64 虚拟机缺少 pnpm、Rust、MSVC、Windows SDK 与 NSIS，且未提权，仅完成静态检查、配置/文档核对与台账校验。

## 6. 工具链补齐后的验证结果（2026-12-23）

- 环境：Windows 11 家庭版 ARM64（Build 26200），pnpm 11.13.1，Rust 1.99.0 `aarch64-pc-windows-msvc`，便携 MSVC 14.44.35207 + Windows SDK 10.0.26100.0，LLVM 23.1.7 `clang-cl`，NSIS 3.13；`CC=CXX=clang-cl`、`CARGO_BUILD_JOBS=1`。
- 检查/测试：`pnpm check` 全部通过（规则/语言/生成边界/身份/架构/i18n/样式门禁、ESLint、Prettier、Vitest 253 文件 2777 用例、前端构建、`cargo fmt --check`、ARM64 Clippy、`cargo check --workspace --all-targets`、Rust 测试）。Rust 结果：core lib 1040 passed/132 ignored（另有 7 集成测试通过）、privileged-protocol 13 passed、privileged 44 passed/2 ignored（main 1、setup_cli 1）、宿主 lib 371 passed/5 ignored。
- 构建：`cargo build --release --locked -p mangodisk-privileged --target aarch64-pc-windows-msvc` 通过，helper 5,164,032 字节且 PE 为 ARM64；`pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis --config <override>` 通过，`KMaster.exe` 44,190,720 字节（PE ARM64）、`KMasterExplorer.dll` 114,688 字节（PE ARM64）、`explorer_identity.msix` 清单 `ProcessorArchitecture="arm64"`；NSIS 安装包 17,286,567 字节，SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`，发布副本 `dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe`。
- 限制：本次为内部未签名构建（安装包、`KMaster.exe`、helper 均 `NotSigned`），未生成 Tauri 更新签名产物（缺 `TAURI_SIGNING_PRIVATE_KEY`）；未执行 x64 原生目标构建（本机缺 x64 MSVC/SDK 与 x64 Rust target）；未执行管理员安装/升级/卸载、服务注册与 WebView2 检测实机冒烟（会话未提权）；未在真实 Explorer 任务栏验证 XAML 预留与 CPU 温度传感器行为。
