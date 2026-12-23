# KMaster Windows Manager 测试报告

- 版本：v1.0
- 报告日期：2026-12-22
- 对应代码：`main` 分支（CL-015 提交 `33e01f4` 及之后文档提交）

## 1. 测试环境

- Windows 11 x64，Node.js v24.18.0，pnpm 11.13.1，Rust 1.99（stable），MSVC + Windows SDK。
- 低内存/磁盘约束下使用 `CARGO_BUILD_JOBS=1`；release 测试使用占位 `MANGODISK_EXPLORER_SIGN_COMMAND`（`["node","-e","0","{file}"]`）。
- 局域网冒烟：本机私有网卡 IP `172.19.0.1:47810`，Chromium/Chrome（agent-browser）。

## 2. 自动化验证结果

| 项目 | 结果 | 备注 |
|------|------|------|
| `pnpm test` | 253 files / 2777 tests passed | CL-013 发布前基线；CL-014/015 变更未触碰前端测试逻辑 |
| `pnpm build:frontend` | 通过 | `vue-tsc --build --force` + Vite + 70 JS chunk / 11 locale 校验 |
| `pnpm check:i18n` | 通过 | 11 语言键一致、192 清理规则已翻译、无重复键 |
| `pnpm check:identity` | 通过 | 产品身份一致 |
| `pnpm check:rule-sources` | 通过 | 372 个清理规则源文件 |
| `cargo test -p mangodisk-core --lib` | 核心基线 1040 passed / 132 ignored；`--lib boost` 12 passed | ignored 需真实外部环境/凭据/硬件 |
| `cargo test -p mangodisk-privileged-protocol --lib` | 13 passed | 协议 v2 |
| `cargo test -p mangodisk-privileged --lib` | 44 passed / 2 ignored | ignored 需本机签名或 PawnIO 硬件 |
| `cargo test --release -p mangodisk --lib commands::boost` | 1 passed | `monitor_snapshot_exposes_resource_details_and_network_rates` |
| `cargo test --release -p mangodisk --lib web_panel` | 1 passed | `access_url_embeds_the_token_as_a_query_parameter` |
| 面板脚本语法检查 | 通过 | `panel.html` 内嵌脚本 `new Function` 解析通过 |
| Prettier / ESLint（boost strip） | 通过（写入格式后） | `pnpm exec prettier --write` + `eslint --max-warnings 0` |

## 3. 真实 LAN 浏览器冒烟（CL-013 发布版）

- 构建产物启动后点击 GUI `W`，界面展示 `http://172.19.0.1:47810/?token=<token>`，端口监听 `172.19.0.1:47810`。
- 浏览器打开带 token URL：标题 `KMaster Windows Manager · Web 面板`；无 `text` 输入框（仅 `process-cleanup` 复选框）；指标加载 CPU/内存/C盘读数。
- 打开无 token URL：无文本输入框，显示“请使用带令牌的访问地址”。
- 面板一键加速结果：`加速完成 · 已释放 279.1 MB`、`耗时：1887 ms`；指标随后刷新（内存 87% → 70% 观测）。
- API：无鉴权 `/health` 返回 401；Bearer token 调用 `health`、`monitor/snapshot`、`boost/config`、`boost/plan`、`boost/last`、`POST boost/run` 成功；`boost/run` 返回 `status=completed, durationMs=1887, freedMB≈279.1`。
- 浏览器会话结束后关闭；测试进程已停止并恢复原运行进程。

## 4. 安装包与发布记录

### CL-014 发布包（当前最新 Release 资产）
- 文件：`dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe`
- 大小：18,640,998 字节
- SHA-256：`742D1CBB3101ED3E7BB2E4E98D81339ACFE0BC71627401E18E1D0562F03E467D`
- GitHub Release：<https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.0>（资产名 `KMaster-Windows-Manager-1.0.0-x64-setup.exe`，digest 与本地一致）

### 历史发布包
- CL-013 构建：18,641,478 字节，SHA-256 `18A785122A527AD3E876B9DBDDE97A88ACD2D5BC332A97B13C787F93070868C5`
- CL-012 构建：19,164,055 字节，SHA-256 `A1C9D71AFEE2894093A45DA12B61B0FA8C17F5628D70B3BDB9FA49AD708A236C`
- CL-011 构建：19,158,339 字节，SHA-256 `572DA7BF1D0FE0BC1E1E30A831FA8CF763894E23CD9D8045B1567372A95261EA`

## 5. 构建期间发现并修复的问题

1. **AI 签名 golden 夹具**：品牌改名只改了 origin 未重算签名，按 `https://sanway.tech` 重算三条向量。
2. **反馈流测试响应头**：测试头被改为 `X-KMaster-AI-Feedback`，与生产/协议文档 `X-MangoDisk-AI-Feedback` 不一致，已恢复。
3. **宿主机断言**：更新器 User-Agent 应为 `KMaster/`；法/德/西系统菜单“打开主窗口”应为完整产品名 `KMaster Windows Manager`。
4. **语言包 chunk 预算**：CL-012/014 新增文案导致 10 个 locale 略超旧预算，按实测值向上取整到 32 原始 / 16 gzip 字节。
5. **release 测试编译门控**：`services/feedback.rs` 中仅 debug 存在的 `loopback_feedback_endpoint` 测试缺少 `cfg(debug_assertions)`，已补充。
6. **构建环境**：未配置 Authenticode 证书与 `TAURI_SIGNING_PRIVATE_KEY`，使用占位签名命令完成内部未签名构建；`pnpm tauri build` 会因缺少更新私钥在生成签名更新产物时报错，但 NSIS 安装包已生成。

## 6. 未验证/遗留缺口

- 未在干净 Windows 环境执行管理员安装/升级/卸载冒烟。
- 未验证真实旧版本覆盖安装后的数据保留（脚本逻辑已实现并有构建验证）。
- 未验证 HKLM 优化规则在真实管理员服务下的 apply/restore。
- 安装包与二进制未签名，SmartScreen/自动更新未验证。
- CL-015 新增 API 字段仅经单元/类型/构建验证，未重新打包安装包做真实服务端到端冒烟。
- 未在 macOS/Linux 环境复跑适用检查。

## 7. CL-017 双架构发布适配（静态验证，未构建）

- 变更：`explorer/build.rs` 按目标/主机/可用架构选择 SDK MakeAppx；`installer.nsi` WebView2 检测遍历原生与 `WOW6432Node` 视图并按 `${ARCH}` 选择 perMachine 目录；`package.json` 增加 `tauri:build:x64`、`tauri:build:arm64`；CI 矩阵加入 `windows-11-arm`；文档补充双架构构建/产物/验证说明。
- 本机为 ARM64 Windows 11（Build 26200），缺失 pnpm/Rust/MSVC/Windows SDK/NSIS 且未提权：仅完成静态检查与配置核对，**未执行任何构建/安装/ARM64 运行验证**。
- 待补齐工具链后执行：`pnpm check`、双目标 `tauri build --no-bundle`、`pnpm tauri:build:x64` / `arm64`、ARM64 安装器 WebView2 检测与服务注册冒烟，并回填产物大小与 SHA-256。
