# CL-017 Windows x64 / ARM64 双架构发布适配调研

## 现状

- 项目当前以 Windows x64 为主发布目标：Release 资产命名、部署文档、测试用例均只描述 `-x64-setup.exe`。
- 仓库已存在部分 ARM64 支持：
  - `src-tauri/windows/explorer/build.rs` 的 MSIX 清单按 `CARGO_CFG_TARGET_ARCH` 输出 `arm64` / `x64`；
  - `src-tauri/nsis/installer.nsi` 在 `both` 安装模式下区分 `ARCH == arm64`；
  - `scripts/build-privileged.mjs` 会读取 `TAURI_ENV_TARGET_TRIPLE` 并构建/复制对应架构的特权 helper；
  - 任务栏 XAML 桥接通过 `cc` 按目标架构编译，运行时检测 App 与 Explorer 架构匹配，不匹配时降级 free-gap；
  - CPU 温度能力在非 `x86_64` 上安全返回不支持；
  - `src-tauri/tauri.conf.json` 的更新端点已包含 `arch={{arch}}` 占位符。
- 仍有以下阻碍原生 ARM64 发布与双架构交付的问题：
  1. `src-tauri/windows/explorer/build.rs` 的 `sdk_tool()` 硬编码 `x64\makeappx.exe`，只安装 ARM64 SDK 工具时构建失败；
  2. `src-tauri/nsis/installer.nsi` 的 WebView2 注册表检测与 perMachine 默认目录依赖 `${RunningX64}`，在 ARM64 Windows 上为 false；本机实测 WebView2 仅注册于 `WOW6432Node`，可能误判未安装并触发下载；
  3. `package.json` 没有按目标架构的构建入口，文档只给出宿主默认 target；
  4. CI 仅覆盖 `windows-latest`（x64），缺少 ARM64 Windows 验证；
  5. 需求、部署、开发、测试、使用、移交等文档仍以 x64 单架构描述。

## 本机环境探测（2026-12-22）

- 系统：Windows 11 家庭版 ARM64，Build 26200，6 核，约 10GB 内存；C 盘可用约 44GB。
- WebView2 Runtime 159.x 已安装，仅注册于 `HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}`。
- 已安装支持运行的工具：Node.js v24.21.0（x64 模拟进程）。
- 缺失：pnpm 11.13.1、Rust 1.99 / rustup、MSVC Build Tools（含 ARM64/x64 目标组件）、Windows SDK（含 MakeAppx）、NSIS。
- 当前会话为 Medium 完整性，未提权；无法执行管理员安装/升级/卸载冒烟。
- 未配置 Authenticode 证书与 `TAURI_SIGNING_PRIVATE_KEY`。

## 目标

- 同一代码库可按目标三元组构建并发布两种架构：
  - x64：`x86_64-pc-windows-msvc`；
  - ARM64：`aarch64-pc-windows-msvc`。
- 修复 ARM64 打包/安装链路中的架构假设，补充构建入口、CI 覆盖与双架构文档。
- 不改变既有 x64 发布行为与安全不变量。

## 边界

- 本次不执行真实签名、不生成/发布新安装包（本机缺工具链与证书）。
- 更新服务端实现不在本仓库，只在文档中约定按 `arch` 返回对应安装包。
- 不修改特权 helper、Core 架构相关业务逻辑（已有 ARM64 兼容或安全降级）。
