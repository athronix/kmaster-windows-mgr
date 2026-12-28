# 虚拟机管家 部署运维文档

- 版本：v1.1.1
- 更新：2026-12-28

## 1. 环境要求

- Windows 10/11 x64 或 ARM64（构建主机与目标架构按下文选择）。
- Node.js（建议 24+）、pnpm 11.13.1。
- Rust 1.99（`rust-toolchain.toml`）、MSVC build tools、Windows SDK（含 MakeAppx）。
  - 原生 ARM64 构建：安装 ARM64 MSVC 工具与 ARM64 Windows SDK 工具；Rust 添加 `aarch64-pc-windows-msvc` 目标（ARM64 主机默认已安装）。
  - 需要同时发布 x64 时：追加安装 x64 MSVC/SDK 工具与 `rustup target add x86_64-pc-windows-msvc`。
  - 原生 ARM64 构建补充：`aws-lc-sys` 需要 LLVM `clang-cl`，设置 `CC=clang-cl`、`CXX=clang-cl` 并将 LLVM `bin` 加入 `PATH`；同时设置 `Platform=arm64`、`VSCMD_ARG_HOST_ARCH=x64`、`VSCMD_ARG_TGT_ARCH=arm64`、`VCINSTALLDIR`/`VCToolsInstallDir`/`VCToolsVersion`/`WindowsSdkDir`/`WindowsSDKVersion`/`WindowsSdkBinPath`、`INCLUDE`/`LIB` 指向 ARM64 MSVC 与 Windows SDK，并把 NSIS `makensis.exe` 所在目录加入 `PATH`。无 Visual Studio Installer 的机器可使用便携 MSVC/SDK（如 msvc-kit）并按上述变量指向其目录；构建前确认 `rustc -Vv` 与 `cargo --version` 使用 `aarch64-pc-windows-msvc` 工具链。
- WebView2 Runtime ≥ 111（ARM64 Windows 上可能仅注册在 `WOW6432Node`，安装器已同时检查两种注册表视图）。
- 磁盘预留：开发/测试建议 30GB+ 可用空间（debug+release target 可能 20GB+，双架构 target 需额外预留）；低内存主机设置 `CARGO_BUILD_JOBS=1`。

## 2. 构建与测试

```powershell
pnpm install
$env:CARGO_BUILD_JOBS='1'
pnpm build:frontend
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-privileged-protocol --lib
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-privileged --lib
cargo test --release --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib
```

低内存/低磁盘注意：测试后可用 `Remove-Item -Recurse -Force target/debug` 释放空间；release 构建会复用 `target/release`。

## 3. 正式发布构建（需签名证书）

### 发布目标架构（x64 / ARM64）

发布需同时覆盖两种 Windows 架构：

- x64：`x86_64-pc-windows-msvc`
- ARM64：`aarch64-pc-windows-msvc`（本机 ARM64 Windows 使用此原生目标）

`package.json` 提供快捷命令：

```powershell
pnpm tauri:build:x64     # tauri build --target x86_64-pc-windows-msvc --bundles nsis
pnpm tauri:build:arm64   # tauri build --target aarch64-pc-windows-msvc --bundles nsis
```

说明：

- 两种架构必须**串行**构建：`src-tauri/resources/privileged/KMasterPrivileged.exe` 是共享资源路径，构建时会按 `TAURI_ENV_TARGET_TRIPLE` 重新编译并复制对应架构 helper；构建前确认该文件与目标架构一致。
- `src-tauri/windows/explorer/build.rs` 会按“目标架构 → 主机架构 → 其余可用架构”选择 Windows SDK `MakeAppx.exe`，原生 ARM64 构建无需手工改脚本。
- 构建输出目录：`target/<target-triple>/release/bundle/nsis/`；源码树默认（不带 `--target`）仍输出到 `target/release/`。
- 自动更新端点 `https://sanway.tech/api/updates/latest?...&arch={{arch}}` 由服务端按 `arch` 返回对应架构安装包；发布时需确认服务端已提供 ARM64 与 x64 两个资产。

1. 配置代码签名（两种架构均适用）：
   - `KMASTERMGR_PRIVILEGED_SIGN_COMMAND`：JSON argv 数组，含 `{file}`，用于签名 `src-tauri/resources/privileged/KMasterPrivileged.exe`（如 `["signtool","sign","/fd","sha256","/tr","<timestamp-url>","/td","sha256","/f","<cert.pfx>","/p","<pwd>","{file}"]`）。
   - `KMASTERMGR_EXPLORER_SIGN_COMMAND`：JSON argv 数组，含 `{file}`，用于签名 `KMasterExplorer.dll` 与 `explorer_identity.msix`。
   - `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`：Tauri 更新产物签名（可选但自动更新需要）。
   - 如需要 NSIS 安装器/卸载器签名，配置 Tauri `bundle.windows.signCommand` 或 `UNINSTALLER_SIGNCOMMAND` 对应工具。
2. 执行完整打包（每个目标各执行一次）：

```powershell
pnpm tauri:build:x64
pnpm tauri:build:arm64
```

   ARM64 主机若仅需发布本机原生包，也可只执行 `pnpm tauri:build:arm64`。

3. 产物：
   - x64：`target/x86_64-pc-windows-msvc/release/bundle/nsis/KmasterMgr_1.0.0_x64-setup.exe`
   - ARM64：`target/aarch64-pc-windows-msvc/release/bundle/nsis/KmasterMgr_1.0.0_arm64-setup.exe`
4. 复制到本地产物目录并计算哈希：

```powershell
Copy-Item "target/x86_64-pc-windows-msvc/release/bundle/nsis/KmasterMgr_1.0.0_x64-setup.exe" "dist-installer/KmasterMgr-1.0.0-x64-setup.exe" -Force
Copy-Item "target/aarch64-pc-windows-msvc/release/bundle/nsis/KmasterMgr_1.0.0_arm64-setup.exe" "dist-installer/KmasterMgr-1.0.0-arm64-setup.exe" -Force
Copy-Item "dist-installer/KmasterMgr-1.0.0-x64-setup.exe" "dist-installer/kmastermgr.exe" -Force
Get-FileHash "dist-installer/KmasterMgr-1.0.0-*-setup.exe" -Algorithm SHA256
```
```

5. 发布（需用户明确授权 push/release）：
   - `git push origin main`
   - `gh release upload v1.0.0 "dist-installer/KmasterMgr-1.0.0-x64-setup.exe" "dist-installer/KmasterMgr-1.0.0-arm64-setup.exe" --clobber`
   - `gh release edit v1.0.0 --notes-file <release-notes.md>`（注明版本、改动、每个架构的 SHA-256、验证结果、已知限制）。

### 内部未签名构建（仅开发/测试）

当前无签名证书；如需内部生成安装包可（以 ARM64 为例，x64 替换三元组与路径）：

1. 先构建 release privileged helper：
   - `node scripts/build-privileged.mjs --release` 会因签名校验失败，但已在失败前复制 `KMasterPrivileged.exe` 到资源目录；或
   - 手动 `cargo build --release --locked -p kmastermgr-privileged --target aarch64-pc-windows-msvc` 后复制 `target/aarch64-pc-windows-msvc/release/KMasterPrivileged.exe` 到 `src-tauri/resources/privileged/KMasterPrivileged.exe`。
2. 创建临时 Tauri 配置覆盖 `beforeBuildCommand` 为 `pnpm build:frontend`（跳过重复测试/helper 签名校验，同时避免覆盖第 1 步的 helper）。
3. 设置 `KMASTERMGR_EXPLORER_SIGN_COMMAND='["node","-e","0","{file}"]'` 作为占位命令，执行：
   `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis --config <override.json>`（x64 用 `--target x86_64-pc-windows-msvc`）。
4. 缺 `TAURI_SIGNING_PRIVATE_KEY` 时 Tauri 会在 bundle 生成后报错退出，但 NSIS 安装包已生成；确认文件存在并记录“未签名、无更新签名产物”。
5. 此流程不得冒充已签名版本；发布说明必须注明限制。切换架构重新构建前清理/替换 `src-tauri/resources/privileged/KMasterPrivileged.exe`，不要混用两个架构的 helper。
6. 2026-12-23 实测（ARM64，未签名）：release helper 5,164,032 字节（PE ARM64）→ `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis --config <override.json>` 成功生成 `KMaster.exe`（44,190,720 字节，ARM64）、`KMasterExplorer.dll`（114,688 字节，ARM64）与 NSIS 安装包 `KMaster-Windows-Manager-1.0.0-arm64-setup.exe`（17,286,567 字节，SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`）；安装包与二进制均 `NotSigned`。当前会话未提权，未执行管理员安装/服务注册冒烟；x64 目标需另行安装 x64 MSVC/SDK 与 Rust x64 target 后按同一流程构建。
7. 2026-12-23 CL-019（虚拟机管家 / KmasterMgr）ARM64 未签名构建：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe` 17,322,161 字节，SHA-256 `32FC8B81F58276D14F5DF2CC8F36BB7F9743A2D95790EDC7AC30938DA1EF36A8`；`KmasterMgr.exe`（44,388,864 字节）、`KMasterPrivileged.exe`（5,164,032 字节）、`KMasterExplorer.dll`（114,688 字节）均为 ARM64，`explorer_identity.msix` 为 `arm64`；安装包与二进制均 `NotSigned`。
8. 2026-12-24 CL-019 启动死锁修复（`2083d307`，`boost_ball_set_visible` 改为异步工作线程）后重建 ARM64 未签名安装包：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe` 17,311,228 字节，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`；`KmasterMgr.exe` 44,426,752 字节、`KMasterPrivileged.exe` 5,164,032 字节、`KMasterExplorer.dll` 114,688 字节均为 ARM64；本地运行 release 目录 exe 验证主窗口显示、托盘弹窗数据与退出正常。
9. 2026-12-25 CL-026/CL-027 合并为 v1.1.0 ARM64 未签名测试包：`dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`；`KmasterMgr.exe` 46,511,616 字节（版本 1.1.0）。已 push GitHub `main`（`eeb195a8`）、tag/Release `v1.1.0`（附件同安装包）；Gitee 公开镜像 `gitee.com/sanway-tech/KmasterMgr`（sanway-tech 账号）快照提交 `07db9f2`、tag/Release `v1.1.0` 并上传同安装包，公开快照仅含源码/文档/release（排除 `.dev`/tests/内部过程文件）。

13. 2026-12-28 CL-030 / v1.1.1（API 默认第一以太网卡 IP + 自定义/动态令牌）ARM64 未签名构建：`dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`；`KmasterMgr.exe` 46,531,072 字节（版本 1.1.1，SHA-256 `482951151EF88D55DA13DFA6252BEFB00674D2B60E12F670D2A90245A774DF56`）；安装包与二进制均为 `NotSigned`。发布到 GitHub `main`/tag/Release `v1.1.1` 与 Gitee 公开镜像 `gitee.com/sanway-tech/KmasterMgr`（sanway-tech 账号，源码/文档/release；详细提交见测试报告与发布记录）。

## 4. 安装与运行

- 安装包需要管理员权限以安装到用户选择的目录并注册 `KMasterPrivileged` 服务。
- 架构选择：x64 Windows 使用 x64 安装包；ARM64 Windows 推荐使用原生 ARM64 安装包（x64 安装包可通过模拟运行，但任务栏 XAML 嵌入会安全降级为 free-gap，CPU 温度能力在 ARM64 上不可用）。
- WebView2 检测：安装器同时检查原生与 `WOW6432Node` 注册表视图（ARM64 Windows 仅注册于 `WOW6432Node` 时不会误触发下载）。
- 默认安装目录：`%APPDATA%\kmaster-windows-manager`（可在向导修改）。
- 旧版本升级：自动检测原安装目录（注册表产品键/卸载项 `InstallLocation`，校验 `KmasterMgr.exe`），在 `UpdateMode` 下跳过旧卸载页并覆盖 runtime，保留历史数据与自启配置。
- 安装期调用 helper 注册服务；服务文件位于 `C:\Program Files\KMasterPrivileged\KMasterPrivileged.exe`。
- 卸载：运行安装目录 `uninstall.exe`；按卸载选项处理用户数据。

## 5. 目录与日志

| 用途 | 位置 |
|------|------|
| 用户数据/配置 | 应用数据目录（Tauri Store，identifier `tech.sanway.kmaster`） |
| 主应用日志 | `%LOCALAPPDATA%\tech.sanway.kmaster\logs\KMaster.log`（10MB 轮转） |
| 优化恢复备份 | `%ProgramData%\KMaster\optimization-backup.json` |
| 本地安装包副本 | `dist-installer/`（不纳入 Git） |
| 构建产物 | `target/<target-triple>/release/`、`target/<target-triple>/release/bundle/nsis/`（不纳入 Git） |

日志包含对象、阶段、错误码与结果；不包含 token/凭据/文档内容。排查时优先查看任务中心错误与日志中的稳定错误码。

## 6. 局域网 Web 面板运维

- 启用：应用启动时自动按保存配置启动；无配置时默认绑定本机第一块已连接物理以太网卡的 IPv4（无可用网卡回退 `127.0.0.1`）与端口 `8765`；设置中心“API 服务”可修改绑定 IP/端口、令牌模式与自定义令牌并立即热应用；旧 `web_panel_set_enabled` 兼容保留。
- 默认绑定与配置：默认第一块以太网卡 IPv4:8765，属于局域网暴露面，请确保仅可信私有网络可访问；配置持久化在应用数据目录 `api-server.json`（键 `config`，schemaVersion 2：`bindIp`/`port`/`tokenMode`/`customToken`，兼容读取 v1）。
- 防火墙：不自动添加公网规则；如需局域网访问，确保 Windows 防火墙允许私有网络下该端口/应用；**禁止将端口暴露到公网**。
- 安全：HTTP 明文 + Bearer token；默认自定义令牌长期有效并明文保存在 `api-server.json`，可替换或轮换；动态令牌仅内存且每次启动重新生成；日志不记录 token；可用 `web_panel_rotate_token` 或设置中心轮换/替换。
- 排障：
  - 打不开：确认服务已启用、监听地址/端口、防火墙、URL 格式 `http://ip:port/?token=...`；
  - 401：token 过期/复制错误/轮换后需使用新 URL；
  - 404：请求路径需为 `/` 或 `/api/v1/*` 正确路由；
  - monitor.unavailable：`ResidentState` 监控未就绪/锁异常，查看日志并稍后重试。

## 7. 升级、回滚与故障处理

- **应用升级**：使用新版安装包覆盖安装；确认旧目录检测与数据保留；保留旧安装包以便回滚（未签名包需先校验 SHA-256）。
- **服务升级**：随安装包替换 `KMasterPrivileged.exe`；安装脚本包含服务替换/回滚逻辑；如服务异常，检查服务控制管理器状态与安装日志。
- **配置/数据库损坏**：备份应用数据目录与 `%ProgramData%\KMaster\optimization-backup.json` 后再修复；不要手改运行中服务文件。
- **构建失败排查**：
  - 磁盘不足（os error 112）：清理 `target/debug`、`target/release/deps` 中陈旧产物或迁移 target 目录至较大磁盘；
  - release 签名校验失败：确认签名证书/环境变量；内部测试勿伪造签名；
  - `Windows SDK MakeAppx is required`：确认目标架构或主机架构对应的 Windows SDK 工具已安装，或通过 `WindowsSdkDir` 指向正确 SDK；
  - 打包 helper 架构不符：确认每次 `tauri build --target` 前 `src-tauri/resources/privileged/KMasterPrivileged.exe` 为对应目标架构，两个架构不要并行构建；
  - locale chunk 超限：按 `scripts/check-build-output.mjs` 实测值规则调整局部预算；
  - 测试编译缺环境：release 测试需 `KMASTERMGR_EXPLORER_SIGN_COMMAND`；
  - 数据库/锁文件：确认无残留进程占用端口 8765（或设置中心配置的端口）或应用文件。
- **安全事件**：若 token 泄露，立即在设置中心替换自定义令牌或轮换动态令牌并关闭/改回回环绑定；检查日志中是否有异常访问来源（当前 HTTP 服务不记录访问日志，必要时关闭 LAN 访问）。

## 8. 发布检查清单

- [ ] `pnpm check` 或适用门禁/测试通过并记录结果（x64/ARM64 适用环境）
- [ ] 本地/Release 安装包大小与 SHA-256 一致（x64 与 ARM64 分别记录）
- [ ] ARM64 主机完成原生 ARM64 安装/服务/WebView2 检测冒烟（或注明未验证范围）
- [ ] 发布说明包含版本、功能、验证、已知限制（未签名/未管理员冒烟/架构差异）
- [ ] 自动更新服务端已按 `arch` 提供对应架构产物
- [ ] `main` 已推送（仅在用户授权发布时）
- [ ] 文档（测试报告、移交书、变更日志）同步

9. 2026-12-24 CL-020（虚拟机管家 / KmasterMgr）高保真设计对齐后 ARM64 未签名构建：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 CL-020 重建），18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`；`KmasterMgr.exe` 45,924,864 字节（ARM64）；安装包与二进制未签名（NotSigned）；`KmasterMgr.exe`、`KMasterPrivileged.exe`、`KMasterExplorer.dll` 均为 ARM64，安装包与二进制均 `NotSigned`。
10. 2026-12-24 CL-021（交互缺陷修复）ARM64 未签名构建：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,666,621 字节，SHA-256 `A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04`；`KmasterMgr.exe` 46,030,336 字节（ARM64）；安装包与二进制未签名（NotSigned）。
11. 2026-12-24 CL-022（深度清理/启动项清理修复）ARM64 未签名构建：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`；`KmasterMgr.exe` 46,119,936 字节（ARM64）；安装包与二进制未签名（NotSigned）。普通权限深度清理通过受控 elevation broker 启动一次性高权限清理助手，需用户确认 UAC；未做管理员安装/UAC 端到端冒烟。
12. 2026-12-24 CL-023 / v1.0.1（Windows 托盘仅保留品牌图标 + 悬浮直接弹出托盘面板）ARM64 未签名构建：`dist-installer/KmasterMgr-1.0.1-arm64-setup.exe`，18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`；`KmasterMgr.exe` 46,381,056 字节（版本 1.0.1，ARM64）；安装包与二进制未签名（NotSigned）；GitHub Release `v1.0.1` 资产已上传：https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1（代码提交 `18cc3ea8`）。
