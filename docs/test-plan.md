# KMaster Windows Manager 测试方案

- 版本：v1.0
- 更新：2026-12-22
- 关联：`docs/test-cases.md`、`docs/test-report.md`、`docs/product-testing.md`

## 1. 测试目标

验证品牌身份、核心清理/分析能力、一键加速（GUI/Web/本地 API）、特权服务协议与安全边界、Web 面板鉴权与交互、安装升级流程以及发布产物一致性；确保行为、数据与文档一致。

## 2. 测试分层

| 层级 | 范围 | 工具/命令 | 通过标准 |
|------|------|-----------|----------|
| 静态门禁 | 规则源、源码语言/架构、生成 UI 边界、产品身份、i18n、样式系统 | `pnpm check:rule-sources`、`check:source-language`、`check:generated-ui`、`check:identity`、`check:i18n`、`check:style-system`、`check:source-architecture` | 全部退出 0 |
| 前端类型/构建 | Vue/TS 类型、Vite 生产构建、chunk 预算 | `pnpm exec vue-tsc --noEmit`、`pnpm build:frontend` | 类型无错；产出 chunk 在预算内 |
| 前端单元测试 | 组件/服务/工具函数 | `pnpm test`（Vitest） | 全部通过（基线 253 文件/2777 用例） |
| Core 单测 | 清理/存储/重复/应用/文件系统/监控/boost/AI 等 | `cargo test -p mangodisk-core --lib` | 全部通过；忽略项限于需真实环境/凭据的用例 |
| 特权服务/协议 | 任务运行时、能力、身份、协议编解码/校验 | `cargo test -p mangodisk-privileged-protocol --lib`、`cargo test -p mangodisk-privileged --lib` | 通过；2 个 ignored 需本机签名/PawnIO |
| 宿主单测 | Tauri 命令、监控投影、Web 面板、服务桥 | `cargo test -p mangodisk --lib` | 通过；忽略项需指定真实外部夹具 |
| 集成/接口 | Web API 鉴权/监控/加速/最近结果、本地 API | 自动化测试 + 手工 curl/浏览器 | 契约一致、401 生效、字段完整 |
| LAN 冒烟 | 新构建 app 启用 W 面板、真实浏览器访问 | 手工/自动化浏览器 | URL 直达、无输入框、指标与加速反馈正常 |
| 安装/升级 | NSIS 构建、旧版检测、原地升级、服务注册 | 构建日志 + 干净 Windows 环境手工 | 生成安装包，升级保留数据（待补管理员冒烟） |
| 双架构构建 | x64 / ARM64 目标编译、MakeAppx 选择、安装器架构分支 | `pnpm tauri build --target <triple> --no-bundle`、CI `windows-11-arm`（工作流变更待推送） | 两目标构建通过，产物/清单架构匹配，ARM64 不误判 WebView2 |
| 发布校验 | 本地产物/资产 SHA-256 一致、Release 说明 | `Get-FileHash`、`gh release view` | 哈希与大小一致 |

## 3. 测试环境

- **开发/自动化环境**：Windows 11 x64 或 ARM64（双架构发布验证需分别在对应目标环境执行），Node 24+/pnpm 11，Rust 1.99，MSVC + Windows SDK，NSIS 3；磁盘需预留至少 20GB（release/debug target 较大，双架构 target 更大）；低内存设置 `CARGO_BUILD_JOBS=1`。
- **局域网冒烟**：本机有线/虚拟网卡私有 IP（如 `172.19.0.1`），Chromium/Chrome 浏览器；token 从 GUI UIA 或日志外部变量获取，不写入仓库。
- **安装测试（待补）**：干净 Windows 10/11 VM，管理员权限，包含旧版本安装目录；验证升级保留数据、服务安装与卸载。
- **特权服务测试**：真实服务安装后使用管理员/普通用户双会话验证请求者隔离；不使用真实 HKLM 清理测试（单元测试仅解析/模拟）。

## 4. 自动化命令清单

```bash
# 前端
pnpm exec vue-tsc --noEmit
pnpm test
pnpm build:frontend
pnpm test -- --run src/lib/services/boost   # 定向（若新增测试）

# Rust
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core --lib
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged-protocol --lib
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-privileged --lib
cargo test --release --manifest-path src-tauri/Cargo.toml -p mangodisk --lib

# 双架构无 bundle 编译
pnpm tauri build --target x86_64-pc-windows-msvc --no-bundle
pnpm tauri build --target aarch64-pc-windows-msvc --no-bundle

# 门禁
pnpm check:i18n
pnpm check:identity
pnpm check:rule-sources
```

> Windows release 构建/测试需提供 Explorer 签名命令环境变量；内部未签名构建使用占位命令（见部署运维文档），仅用于开发/内部发布验证。

## 5. 风险与重点测试域

1. **安全不变量**：受保护路径/进程、reparse point、令牌鉴权、特权服务身份隔离、优化规则白名单。
2. **数据一致性**：Boost 结果字段、监控容量/网速字段的 `null` 语义、最近结果缓存、跨适配器（Web/Tauri）响应一致。
3. **安装升级**：旧目录检测与数据保留、服务升级/回滚。
4. **跨平台**：macOS/Linux 代码路径需在对应环境跑适用检查；Windows 结果不可替代其他平台验证。
5. **国际化/构建预算**：11 locale 键齐全、chunk 大小门禁。

## 6. 缺陷管理

- 发现缺陷在 `.dev/changed-log.md` / `docs/test-report.md` 记录症状、环境、复现步骤与修复提交；安全/数据风险优先处理。
- 未验证范围必须如实记录（如未签名、未做管理员安装冒烟、未在干净环境验证 HKLM apply/restore）。

## 7. 退出准则

- 所有自动化门禁与测试通过（或明确记录忽略/受限原因）。
- 核心用户路径（清理/加速/Web 面板/API）冒烟通过。
- `.dev` 索引、`docs/`、测试报告与发布说明同步更新。
