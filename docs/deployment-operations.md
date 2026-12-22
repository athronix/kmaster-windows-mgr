# KMaster Windows Manager 部署运维文档

- 版本：v1.0
- 更新：2026-12-22

## 1. 环境要求

- Windows 10/11 x64。
- Node.js（建议 24+）、pnpm 11.13.1。
- Rust 1.99（`rust-toolchain.toml`）、MSVC build tools、Windows SDK（含 MakeAppx）。
- WebView2 Runtime ≥ 111。
- 磁盘预留：开发/测试建议 30GB+ 可用空间（debug+release target 可能 20GB+）；低内存主机设置 `CARGO_BUILD_JOBS=1`。

## 2. 构建与测试

```powershell
pnpm install
$env:CARGO_BUILD_JOBS='1'
pnpm build:frontend
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core --lib
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol --lib
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib
cargo test --release --manifest-path src-tauri/Cargo.toml -p mangodisk --lib
```

低内存/低磁盘注意：测试后可用 `Remove-Item -Recurse -Force target/debug` 释放空间；release 构建会复用 `target/release`。

## 3. 正式发布构建（需签名证书）

1. 配置代码签名：
   - `MANGODISK_PRIVILEGED_SIGN_COMMAND`：JSON argv 数组，含 `{file}`，用于签名 `src-tauri/resources/privileged/KMasterPrivileged.exe`（如 `["signtool","sign","/fd","sha256","/tr","<timestamp-url>","/td","sha256","/f","<cert.pfx>","/p","<pwd>","{file}"]`）。
   - `MANGODISK_EXPLORER_SIGN_COMMAND`：JSON argv 数组，含 `{file}`，用于签名 `KMasterExplorer.dll` 与 `explorer_identity.msix`。
   - `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`：Tauri 更新产物签名（可选但自动更新需要）。
   - 如需要 NSIS 安装器/卸载器签名，配置 Tauri `bundle.windows.signCommand` 或 `UNINSTALLER_SIGNCOMMAND` 对应工具。
2. 执行完整打包：

```powershell
pnpm tauri build --bundles nsis
```

3. 产物：`target/release/bundle/nsis/KMaster Windows Manager_1.0.0_x64-setup.exe`。
4. 复制到本地产物目录并计算哈希：

```powershell
Copy-Item "target/release/bundle/nsis/KMaster Windows Manager_1.0.0_x64-setup.exe" "dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe" -Force
Copy-Item "dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe" "dist-installer/kmaster-windows-manager.exe" -Force
Get-FileHash "dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe" -Algorithm SHA256
```

5. 发布（需用户明确授权 push/release）：
   - `git push origin main`
   - `gh release upload v1.0.0 "dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe" --clobber`
   - `gh release edit v1.0.0 --notes-file <release-notes.md>`（注明版本、改动、SHA-256、验证结果、已知限制）。

### 内部未签名构建（仅开发/测试）

当前无签名证书；如需内部生成安装包可：

1. 先构建 release privileged helper：`node scripts/build-privileged.mjs --release` 会因签名校验失败，但已在失败前复制 `KMasterPrivileged.exe` 到资源目录；或手动 `cargo build --release --locked -p mangodisk-privileged` 后复制 `target/release/KMasterPrivileged.exe` 到 `src-tauri/resources/privileged/KMasterPrivileged.exe`。
2. 创建临时 Tauri 配置覆盖 `beforeBuildCommand` 为 `pnpm build:frontend`（跳过重复测试/helper 签名校验）。
3. 设置 `MANGODISK_EXPLORER_SIGN_COMMAND='["node","-e","0","{file}"]'` 作为占位命令，执行：
   `pnpm tauri build --bundles nsis --config <override.json>`。
4. 缺 `TAURI_SIGNING_PRIVATE_KEY` 时 Tauri 会在 bundle 生成后报错退出，但 NSIS 安装包已生成；确认文件存在并记录“未签名、无更新签名产物”。
5. 此流程不得冒充已签名版本；发布说明必须注明限制。

## 4. 安装与运行

- 安装包需要管理员权限以安装到用户选择的目录并注册 `KMasterPrivileged` 服务。
- 默认安装目录：`%APPDATA%\kmaster-windows-manager`（可在向导修改）。
- 旧版本升级：自动检测原安装目录（注册表产品键/卸载项 `InstallLocation`，校验 `KMaster.exe`），在 `UpdateMode` 下跳过旧卸载页并覆盖 runtime，保留历史数据与自启配置。
- 安装期调用 helper 注册服务；服务文件位于 `C:\Program Files\KMasterPrivileged\KMasterPrivileged.exe`。
- 卸载：运行安装目录 `uninstall.exe`；按卸载选项处理用户数据。

## 5. 目录与日志

| 用途 | 位置 |
|------|------|
| 用户数据/配置 | 应用数据目录（Tauri Store，identifier `tech.sanway.kmaster`） |
| 主应用日志 | `%LOCALAPPDATA%\tech.sanway.kmaster\logs\KMaster.log`（10MB 轮转） |
| 优化恢复备份 | `%ProgramData%\KMaster\optimization-backup.json` |
| 本地安装包副本 | `dist-installer/`（不纳入 Git） |
| 构建产物 | `target/release/`、`target/release/bundle/nsis/`（不纳入 Git） |

日志包含对象、阶段、错误码与结果；不包含 token/凭据/文档内容。排查时优先查看任务中心错误与日志中的稳定错误码。

## 6. 局域网 Web 面板运维

- 启用：GUI `W` 图标（自动启用 LAN 并打开浏览器）；或调试时调用 `web_panel_set_enabled`。
- 默认端口：`47810`；仅绑定当前主私有 IP（LAN 模式）或 `127.0.0.1`（非 LAN）。
- 防火墙：不自动添加公网规则；如需局域网访问，确保 Windows 防火墙允许私有网络下该端口/应用；**禁止将端口暴露到公网**。
- 安全：HTTP 明文 + Bearer token；token 仅内存；重启后重新生成；可用 `web_panel_rotate_token` 轮换。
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
  - locale chunk 超限：按 `scripts/check-build-output.mjs` 实测值规则调整局部预算；
  - 测试编译缺环境：release 测试需 `MANGODISK_EXPLORER_SIGN_COMMAND`；
  - 数据库/锁文件：确认无残留进程占用端口 47810 或应用文件。
- **安全事件**：若 token 泄露，轮换 token 并关闭面板；检查日志中是否有异常访问来源（当前 HTTP 服务不记录访问日志，必要时关闭 LAN 模式）。

## 8. 发布检查清单

- [ ] `pnpm check` 或适用门禁/测试通过并记录结果
- [ ] 本地/Release 安装包大小与 SHA-256 一致
- [ ] 发布说明包含版本、功能、验证、已知限制（未签名/未管理员冒烟）
- [ ] `main` 已推送（仅在用户授权发布时）
- [ ] 文档（测试报告、移交书、变更日志）同步
