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

## 5. 本次环境验证限制

- 当前 ARM64 虚拟机缺少 pnpm、Rust、MSVC、Windows SDK 与 NSIS，且未提权，无法执行上述构建与安装冒烟。
- 本次仅完成静态检查、配置/文档核对与台账校验；构建与安装验证列入待办，需在补齐工具链后执行并回填 `docs/test-report.md`。
