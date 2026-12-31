# 虚拟机管家 测试报告

- 版本：v1.1.1
- 报告日期：2026-12-28
- 对应代码：`main` 分支（CL-001 ~ CL-030，v1.1.1 发布）

## 1. 测试环境

- Windows 11 家庭版 ARM64（Build 26200），Node.js v24.18.0，pnpm 11.13.1（corepack 激活），Rust 1.99.0（`aarch64-pc-windows-msvc`，含 rustfmt/clippy），便携 MSVC 14.44.35207 + Windows SDK 10.0.26100.0（msvc-kit），LLVM 23.1.7 `clang-cl`（`aws-lc-sys` 编译需要），NSIS 3.13。
- 低内存/磁盘约束下使用 `CARGO_BUILD_JOBS=1`；release 测试使用占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND`（`["node","-e","0","{file}"]`）。
- 局域网冒烟：本机私有网卡 IP `172.19.0.1:47810`，Chromium/Chrome（agent-browser）。

## 2. 自动化验证结果

| 项目 | 结果 | 备注 |
|------|------|------|
| `pnpm test` / Vitest coverage | 255 files / 2784 tests passed | ARM64 模拟环境下 V8 coverage 较慢，`vitest.config.ts` 将 `testTimeout`/`hookTimeout` 调为 20s |
| `pnpm build:frontend` | 通过 | `vue-tsc --build --force` + Vite + 82 JS chunk / 11 locale 校验 |
| `pnpm check:rule-sources` | 通过 | 372 个清理规则源文件 |
| `pnpm check:source-language` / `check:generated-ui` / `check:identity` | 通过 | 产品身份一致（修复 `check-product-identity.mjs` 多余转义） |
| `pnpm check:source-architecture` / `check:i18n` / `check:style-system` | 通过 | 11 语言键一致、192 清理规则已翻译、无重复键；Vue 样式改用语义 token 与 `MdTooltip` |
| ESLint / Prettier | 通过 | `eslint --max-warnings 0`、`prettier --check` |
| `cargo fmt --all -- --check` | 通过 | 全 workspace 格式 |
| `pnpm rust:clippy`（ARM64） | 通过 | `clippy --workspace --all-targets -- -D warnings`，`CC/CXX=clang-cl` |
| `pnpm rust:check`（ARM64） | 通过 | `cargo check --workspace --all-targets` |
| `cargo test -p kmastermgr-core --lib` | 1040 passed / 132 ignored（另有 7 个集成测试通过，其余 ignored） | ignored 需真实外部环境/凭据/硬件 |
| `cargo test -p kmastermgr-privileged-protocol --lib` | 13 passed | 协议 v2 |
| `cargo test -p kmastermgr-privileged --lib` | 44 passed / 2 ignored（main 1、setup_cli 1 通过） | ignored 需本机签名或 PawnIO 硬件 |
| `cargo test -p kmastermgr --lib` | 375 passed / 5 ignored | 宿主 Tauri 适配层与桌面常驻 UI（含 CL-019 修复后回归） |
| 面板脚本语法检查 | 通过 | `panel.html` 内嵌脚本 `new Function` 解析通过 |

## 3. 真实 LAN 浏览器冒烟（CL-013 发布版）

- 构建产物启动后点击 GUI `W`，界面展示 `http://172.19.0.1:47810/?token=<token>`，端口监听 `172.19.0.1:47810`。
- 浏览器打开带 token URL：标题 `虚拟机管家 · Web 面板`；无 `text` 输入框（仅 `process-cleanup` 复选框）；指标加载 CPU/内存/C盘读数。
- 打开无 token URL：无文本输入框，显示“请使用带令牌的访问地址”。
- 面板一键加速结果：`加速完成 · 已释放 279.1 MB`、`耗时：1887 ms`；指标随后刷新（内存 87% → 70% 观测）。
- API：无鉴权 `/health` 返回 401；Bearer token 调用 `health`、`monitor/snapshot`、`boost/config`、`boost/plan`、`boost/last`、`POST boost/run` 成功；`boost/run` 返回 `status=completed, durationMs=1887, freedMB≈279.1`。
- 浏览器会话结束后关闭；测试进程已停止并恢复原运行进程。

## 4. 安装包与发布记录

### CL-014 发布包（当前最新 Release 资产）
- 文件：`dist-installer/KmasterMgr-1.0.0-x64-setup.exe`
- 大小：18,640,998 字节
- SHA-256：`742D1CBB3101ED3E7BB2E4E98D81339ACFE0BC71627401E18E1D0562F03E467D`
- GitHub Release：<https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.0>（资产名 `KmasterMgr-1.0.0-x64-setup.exe`，digest 与本地一致）

### CL-017 ARM64 发布包（2026-12-23 原生 ARM64 未签名构建）
- 文件：`dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe`
- 大小：17,286,567 字节
- SHA-256：`94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`
- 架构校验：`KMaster.exe` ARM64（44,190,720 字节）、`KMasterPrivileged.exe` ARM64（5,164,032 字节）、`KMasterExplorer.dll` ARM64（114,688 字节）、`explorer_identity.msix` `ProcessorArchitecture="arm64"`；NSIS 存根为常规 x86 引导程序并内嵌 ARM64 负载。
- 签名状态：安装包与二进制均 `NotSigned`；无 Tauri 更新签名产物。

### 历史发布包
- CL-013 构建：18,641,478 字节，SHA-256 `18A785122A527AD3E876B9DBDDE97A88ACD2D5BC332A97B13C787F93070868C5`
- CL-012 构建：19,164,055 字节，SHA-256 `A1C9D71AFEE2894093A45DA12B61B0FA8C17F5628D70B3BDB9FA49AD708A236C`
- CL-011 构建：19,158,339 字节，SHA-256 `572DA7BF1D0FE0BC1E1E30A831FA8CF763894E23CD9D8045B1567372A95261EA`

## 5. 构建期间发现并修复的问题

1. **AI 签名 golden 夹具**：品牌改名只改了 origin 未重算签名，按 `https://sanway.tech` 重算三条向量。
2. **反馈流测试响应头**：测试头被改为 `X-KMaster-AI-Feedback`，与生产/协议文档 `X-MangoDisk-AI-Feedback` 不一致，已恢复。
3. **宿主机断言**：更新器 User-Agent 应为 `KmasterMgr/`；法/德/西系统菜单“打开主窗口”应为完整产品名 `虚拟机管家`。
4. **语言包 chunk 预算**：CL-012/014 新增文案导致 10 个 locale 略超旧预算，按实测值向上取整到 32 原始 / 16 gzip 字节。
5. **release 测试编译门控**：`services/feedback.rs` 中仅 debug 存在的 `loopback_feedback_endpoint` 测试缺少 `cfg(debug_assertions)`，已补充。
6. **构建环境**：未配置 Authenticode 证书与 `TAURI_SIGNING_PRIVATE_KEY`，使用占位签名命令完成内部未签名构建；`pnpm tauri build` 会因缺少更新私钥在生成签名更新产物时报错，但 NSIS 安装包已生成。
7. **ARM64 工具链验证修复（2026-12-22/23）**：`scripts/check-product-identity.mjs` 移除无意义反斜杠转义；`md-boost-strip.vue`、`md-task-center.vue` 改为语义主题 token 并用 `MdTooltip` 替换原生 `title`；`vitest.config.ts` 适配 ARM64 模拟环境超时；`cargo fmt --all` 对齐格式；修复 `boost/policy.rs`、`privileged/runtime.rs`、`privileged/windows/optimization.rs`、`commands/boost.rs` 的 Clippy 告警。

## 6. 未验证/遗留缺口

- 未在干净 Windows 环境执行管理员安装/升级/卸载冒烟（当前会话未提权）。
- 未验证真实旧版本覆盖安装后的数据保留（脚本逻辑已实现并有构建验证）。
- 未验证 HKLM 优化规则在真实管理员服务下的 apply/restore。
- 安装包与二进制未签名，SmartScreen/自动更新未验证。
- CL-015 新增 API 字段仅经单元/类型/构建验证，未重新打包安装包做真实服务端到端冒烟。
- 未在 macOS/Linux 环境复跑适用检查。
- 未执行 x64 目标的原生构建（本机缺 x64 MSVC/SDK 与 x64 Rust target）。
- 未在真实 ARM64 Explorer 任务栏验证 XAML 预留与 CPU 温度传感器行为。

## 7. CL-017 双架构发布适配与 ARM64 原生构建验证

- 变更：`explorer/build.rs` 按目标/主机/可用架构选择 SDK MakeAppx；`installer.nsi` WebView2 检测遍历原生与 `WOW6432Node` 视图并按 `${ARCH}` 选择 perMachine 目录；`package.json` 增加 `tauri:build:x64`、`tauri:build:arm64`；文档补充双架构构建/产物/验证说明。CI 工作流矩阵变更（新增 `windows-11-arm`）保留在本地分支 `ci/windows-arm64-matrix`（提交 `61b31962`），因当前 GitHub OAuth 令牌缺少 `workflow` scope 尚未推送。
- 2026-12-23 已补齐本机 ARM64 工具链（pnpm 11.13.1、Rust 1.99.0 `aarch64-pc-windows-msvc`、MSVC 14.44.35207 + Windows SDK 10.0.26100.0、LLVM 23.1.7 `clang-cl`、NSIS 3.13），`pnpm check` 全部门禁与 Rust 测试通过。
- ARM64 release 构建通过：helper 5,164,032 字节（ARM64）、`KMaster.exe` 44,190,720 字节（ARM64）、`KMasterExplorer.dll` 114,688 字节（ARM64）、`explorer_identity.msix` 为 `arm64`；NSIS 安装包 17,286,567 字节，SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`。
- 限制：内部未签名构建（所有二进制与安装包 `NotSigned`），无更新签名产物；x64 原生构建、管理员安装/升级/卸载、服务注册、WebView2 检测与任务栏 XAML 实机冒烟待验证。

## 8. CL-018 / CL-019 合并、UI/导航重构与命名清理验证（2026-12-23）

- CL-018：合并远端分支 `feat/ui-primary-color-004de5`（commit `7c9cec35`）并同步 `f94e259d`；修复冲突与 rustfmt/Clippy 告警；桌面端 User-Agent 断言更新为 `KmasterMgr/`（CL-019 后统一为 `kmastermgr/`）。
- CL-019：导航/标签页重构、桌面悬浮加速球、应用卸载自动扫描与 1 天缓存、`Mangodisk→KmasterMgr` crate/包/目录/配置/脚本/测试重命名；AI 签名请求头/前缀同步改为 `kmastermgr` 并重算 `tests/fixtures/ai-signature-v1.json`。
- 前端：`pnpm check:frontend` 全部通过（Vitest 255 文件 / 2784 用例，82 JS chunks / 11 locale chunks，ESLint/Prettier/i18n/样式/架构检查通过）；新增应用卸载缓存测试 3 项通过。
- Rust：`cargo fmt --all -- --check`、ARM64 `pnpm rust:clippy`、`pnpm rust:check` 通过；`pnpm rust:test` 通过：core lib 1040 passed / 132 ignored（另集成测试通过）、privileged-protocol 13 passed、privileged 44 passed / 2 ignored、宿主 `kmastermgr` 375 passed / 5 ignored。
- ARM64 未签名安装包（2026-12-24 修复启动死锁重建）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，17,311,228 字节，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`；`KmasterMgr.exe` 44,426,752 字节（ARM64）、`KMasterPrivileged.exe` 5,164,032 字节（ARM64）、`KMasterExplorer.dll` 114,688 字节（ARM64）、`explorer_identity.msix` `ProcessorArchitecture="arm64"`；二进制与安装包均 `NotSigned`。
- 启动死锁修复运行时回归（2026-12-24，本地 ARM64 虚拟机，release 构建目录运行）：主窗口“虚拟机管家”标题出现并渲染概览内容（设备状态、磁盘空间等），托盘弹窗显示 CPU 利用率与应用数据，悬浮球窗口 `boost-ball` 成功创建并可见；调用 `resident_quit` 后日志记录 `application_exit_requested exit_code=0` 且全部 KmasterMgr 进程退出。修复提交 `2083d307`（`boost_ball_set_visible` 改为异步工作线程创建窗口）。
- 限制：未做真实桌面视觉/交互人工冒烟（悬浮球拖动/透明窗口、AI 与软件管理虚化占位、页面标签切换视觉）；未重新发布 GitHub Release 或执行管理员安装冒烟。

### CL-020 高保真设计对齐与智能清理重构（2026-12-24）

- 前端：`pnpm test` 257 个文件 / 2791 个用例通过（含新增启动项智能推荐、内存清理行分类、内存释放估算单测）；`vitest run --coverage` 通过阈值（Statements 86.01%、Branches 83.81%、Functions 91.71%、Lines 88.01%）；ESLint/Prettier/i18n/style/architecture/source-language/generated-ui/identity/rule-sources 通过；`pnpm build:frontend` 通过（85 JS chunks / 11 locale chunks，locale chunk 预算按实测更新）。
- 运行时（本地 ARM64 release exe + WebView2 DevTools）：我的电脑 01.1 布局与遮罩主视觉/2×2 卡片正常，扫描完成后可加速项数量与预计释放更新；系统工具顶部标签显示对应数量且无第二行筛选栏；内存清理 02.1 布局与运行中应用列表/建议/开关/底栏正常；桌面悬浮球 56×280 深色胶囊（盾牌、占比环、上下行速率、CPU/温度）正常渲染。
- 产物：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 CL-020 重建），18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`；`KmasterMgr.exe` 45,924,864 字节（ARM64）；安装包与二进制未签名（NotSigned）（未签名）。
- 限制：未触发一键加速的真实清理执行（会修改宿主清理与启动项配置）；未执行签名、管理员安装/升级/卸载、x64 构建与真实桌面交互冒烟；本轮 Rust 改动仅 boost-ball 窗口尺寸/展开命令，release 编译与 fmt 通过，未重跑 Rust 全量 clippy/test。

### CL-021 交互缺陷修复（2026-12-24）

- 前端测试：`pnpm test` 259 个文件 / 2798 个用例通过（含启动项会话过期自动重扫重试单测、内存清理方案纯函数与页面开关/方案组件测试）；`pnpm test:coverage` 通过阈值（Statements 85.95%、Branches 83.81%、Functions 91.51%、Lines 87.97%，259 文件 / 2798 用例通过）。
- 静态门禁：i18n/style/source-language/source-architecture/generated-ui/identity/rule-sources 全部通过；ESLint `--max-warnings 0` 与 Prettier `--check` 通过。
- 构建：`pnpm build:frontend` 通过（vue-tsc + Vite + 81 JS chunks / 11 locale chunks；locale chunk 预算按实测更新）；`cargo fmt --all -- --check` 通过；ARM64 release/NSIS 构建通过。
- Rust 测试：`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib` 通过（376 passed / 5 ignored，含新增悬浮球原生菜单本地化测试 `boost_ball_menu_actions_are_localized_in_every_locale`）。
- 运行时（本地 ARM64 release exe + WebView2 CDP）：
  - 内存清理页无 W 图标；开关点击后选中状态与已选择数量更新；清理方案“智能清理/同时清理高占用进程”切换选择集，手动改动后自动出现并选中“用户自定义”。
  - 启动项开关触发 `startup_change_prepared` 与 `startup_change_execution_started`，未再出现 `startup catalog session has expired` / `InvalidInput`，并正常进入管理员授权流程。
  - 设置中心主题颜色显示“经典”。
  - 悬浮球双击内存环仅执行 `memory_release_finished status=Completed`（释放约 202.94 MB）并显示内存整理浮层；右键打开原生菜单（`boost_ball_menu_open`）；隐藏动作持久化 `hideFloatingBoostBall=true` 并隐藏窗口，主窗口设置同步；设置页重新显示悬浮球后窗口恢复显示并持久化 `false`。
  - CPU 温度在当前 ARM64 虚拟机（StratoVirt 虚拟 CPU、无 PawnIO/服务、无 WMI 热区）显示“—”；真实温度需要受支持的 x64 Intel/AMD 硬件并在设置中心启用温度能力与安装受信任驱动。
- 产物：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,666,621 字节，SHA-256 `A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04`；`KmasterMgr.exe` 46,030,336 字节（ARM64）；安装包与二进制未签名（NotSigned）。
- 限制：未在真实桌面逐项点击原生右键菜单“打开主界面/设置”项；未执行“我的电脑”一键加速的完整清理执行（避免修改宿主清理/启动项状态）；未执行签名、管理员安装/升级/卸载与 x64 构建。


### CL-022 深度清理与启动项清理修复（2026-12-24）

- 前端测试：`pnpm test` 261 个文件 / 2811 个用例通过（新增 startup-draft 纯函数测试、startup-store 草稿/方案/待应用测试、startup-presets 页面组件测试、清理确认框预选测试，更新 startup-notification 流程测试）。
- 静态门禁：i18n/style/source-language/source-architecture/generated-ui/identity/rule-sources 全部通过；ESLint `--max-warnings 0` 与 Prettier `--check` 通过。
- 构建：`pnpm build:frontend` 通过（vue-tsc + Vite + 82 JS chunks / 11 locale chunks；locale chunk 预算按实测更新），`node scripts/check-build-output.mjs` 校验通过。
- Rust：`cargo fmt --all -- --check`、`cargo check -p kmastermgr-platform -p kmastermgr-core -p kmastermgr` 通过；`cargo test -p kmastermgr-platform --lib elevation::protocol` 4 passed；`cargo test -p kmastermgr --lib` 380 passed / 5 ignored（含 cleanup_helper 4 项测试）。
- 运行时（本地 ARM64 release exe + WebView2 CDP）：
  - 启动项清理：默认“保持当前选择”；方案列表初始仅“保持当前选择/智能推荐”，选择“智能推荐”在本机目录待应用 0 项；手动切换开关后自动出现并选中“自定义”，清理加速标签栏与系统工具标签栏均出现“待应用启动配置项 1”，待应用视图列出待启用项（Ecoengine · 计划任务 · 用户），点击系统工具标签可跳转到待应用视图；切回“保持当前选择”后待应用归零、“自定义”与待应用标签消失。未点击“应用 N 项更改”以避免修改本机真实启动项。
  - 软件管理：标签栏仅“应用市场/应用分类/应用更新/应用卸载”，已移除“应用市场、分类和更新暂未开放”提示。
  - 深度清理：确认框标题为“需要关闭运行中的应用”，运行中的 Google Chrome 默认预选（1 个相关进程 · chrome.exe），主按钮显示“关闭 1 个应用并继续”；点击“返回调整”取消确认，未执行删除或关闭应用。
  - 高权限清理助手：当前采用既有受控 elevation broker 启动一次性高权限清理助手（非 KMasterPrivileged 服务能力），已在代码接入并通过 helper fail-closed/协议测试；真实 UAC 端到端清理因当前会话非管理员且 UAC 交互无法自动确认而未执行。
- 产物：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`；`KmasterMgr.exe` 46,119,936 字节（ARM64）；安装包与二进制未签名（NotSigned）。
- 限制：未执行真实 UAC 确认后的高权限深度清理成功路径与取消授权回退路径；未点击应用启动项更改；未执行结果页“重新清理未完成项”的真实失败流程（由组件/单测覆盖）；未执行签名、管理员安装/升级/卸载与 x64 构建；CPU 温度仍受当前 ARM64 虚拟机无传感器限制显示“—”。


### CL-023 托盘图标与悬浮弹窗修复（2026-12-24，v1.0.1）

- 变更：Windows 托盘仅保留虚拟机管家品牌图标，`windows_desired` 不再回退为 D/网络上下行/M/C 等指标托盘图标；品牌图标不再显示原生 tooltip 摘要；监听 Windows `TrayIconEvent::Enter`（仅品牌图标）异步调用 `panel::hover_from` 直接打开托盘面板，重复 Enter 不会关闭已打开面板。
- 前端/门禁：未改动前端 UI 源码；`pnpm test` 261 个文件 / 2811 个用例通过；`pnpm check:i18n` 与 `pnpm exec prettier --check package.json` 通过。
- Rust：`cargo fmt --all -- --check` 通过；`cargo clippy --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib -- -D warnings` 通过；`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib` 381 passed / 5 ignored（更新 `windows_tray_never_falls_back_to_metric_notification_icons` 并新增 `hover_entry_never_toggles_an_open_panel`）；顺带修复 `CleanupHelperOutcome` 大枚举变体 clippy 告警（Box<CleanupResult>）。
- 构建与运行时：ARM64 release/NSIS 构建通过；`KmasterMgr.exe` 46,381,056 字节（版本 1.0.1，ARM64）；`dist-installer/KmasterMgr-1.0.1-arm64-setup.exe` 18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`，未签名（NotSigned）。本地 release exe 启动日志确认 `application_started version=1.0.1 ... architecture=aarch64`；当前环境 `resident_taskbar_state previous=Tray current=ShellUnavailable`，运行五分钟后的 `resident_runtime_summary tray_renders=Some(0) tray_handles=1` 确认仅保留 1 个品牌托盘图标（旧版为 6 个 handle）。
- 发布：提交 `18cc3ea8` 已推送 `main`，并创建 GitHub Release `v1.0.1`（https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1），上传 `KmasterMgr-1.0.1-arm64-setup.exe`；发布说明标注内部未签名 ARM64、x64 未构建、管理员安装/UAC 清理未验证。
- 限制：系统托盘悬浮/点击交互未能在 WebView2 CDP 中自动触发（由 `TrayIconEvent::Enter` 接线与单元测试覆盖）；未执行签名、管理员安装/升级/卸载与 x64 构建；CPU 温度仍受当前 ARM64 虚拟机无传感器限制显示“—”。

## 9. CL-026 概览常驻服务 API（2026-12-25）

- 需求：新增两个常驻服务 service-api：一键加速按钮功能（`overview_smart_boost_run/status/cancel`、`POST/GET /api/v1/overview/smart-boost/{run,status,cancel}`）与我的电脑 4 卡片聚合数据（`overview_get_cards`、`GET /api/v1/overview/cards`）；旧 `/api/v1/overview`、`/api/v1/boost/*` 保持不变。
- 实现：Core 新增 `startup::recommendation`（启动项智能推荐、更新相关识别、卡片统计）与 `cleanup::recommendation`（清理推荐规则选择）及 `StartupService::catalog_snapshot`；宿主新增 `services::scan_exclusions`（读取 `settings.json` 的 `scanExclusionPreferences`，无效时 fail-closed）、`services::smart_boost`（并行内存整理/深度清理/启动项清理、进度与取消状态机、分项结果）与薄 Tauri 命令；内嵌 Web HTTP 服务增加 4 条路由、409 `operation_busy` 与 health 能力；前端新增 `overview_cards` 模型/`OverviewService` 并将 `smart-boost-store` 与概览页卡片接入新 API。
- 前端验证：`pnpm test` 263 个文件 / 2818 个用例通过（新增 `overview-service.test.ts` 4 用例、`smart-boost-store.test.ts` 3 用例）；`pnpm test:coverage` 通过阈值（Statements 87.58%、Branches 85.69%、Functions 92.34%、Lines 89.75%）；`pnpm exec vue-tsc --noEmit`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）、ESLint（改动文件 `--max-warnings 0`）、Prettier、`check:rule-sources`、`check:source-language`、`check:generated-ui`、`check:identity`、`check:i18n`、`check:style-system`、`check:source-architecture` 全部通过。
- Rust 验证：`cargo fmt --all -- --check` 通过；`cargo test -p kmastermgr-core --lib` 1049 passed / 132 ignored（新增 startup recommendation 6 项、cleanup recommendation 3 项）；`cargo test -p kmastermgr --lib` 390 passed / 5 ignored（新增 scan_exclusions 4 项、smart_boost 4 项、web_panel 1 项）；`cargo clippy -p kmastermgr-core -p kmastermgr --lib --tests -- -D warnings` 通过。
- 限制：未在真实桌面以交互方式完整执行一键智能加速（未触发真实 UAC 高权限清理助手及真实系统启动项/深度清理写入；由复用既有安全执行路径、Core/宿主单测与前端定向测试覆盖），需在真实 Windows 桌面安装包冒烟阶段人工确认；未默认 push、未构建新安装包。

## 10. CL-027 API Server 绑定 IP/端口配置中心化与热应用（2026-12-25，v1.1.0）

- 需求：API Server 绑定 IP/端口在设置中心配置（默认 `127.0.0.1:8765`）；配置保存后直接热应用生效，无需重启应用。
- 实现：新增 `api-server.json` 配置读写（schemaVersion 1，bindIp/port）与启动自动监听；`web_panel` 改为可控 `ServerRuntime` 生命周期，新增 `web_panel_set_config`（停旧监听→绑定新地址→成功持久化，失败回滚旧监听），`web_panel_status` 返回 `bindIp/port/lastError`；设置中心新增“API 服务”分组组件（绑定 IP/端口即时应用、访问地址与访问令牌展示/复制、轮换令牌）、校验工具与 11 语言文案。
- 验证：`cargo test -p kmastermgr --lib` 391 passed / 5 ignored；`cargo clippy -p kmastermgr --lib --tests -- -D warnings`、`cargo fmt --all -- --check` 通过；前端定向 19 文件 / 346 用例通过（含新增 7 用例）；`vue-tsc --noEmit`、ESLint、Prettier、静态门禁与 `pnpm build:frontend` 通过（locale chunk 预算按实测更新）。
- 打包：版本 1.1.0；ARM64 未签名 release/NSIS 构建通过；`dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`（`NotSigned`）；`KmasterMgr.exe` 46,511,616 字节。
- 限制：未在真实桌面验证默认自动监听、设置中心热切换/失败回滚的真实网络行为；x64 未构建；未 push/未发布 GitHub Release。

## 11. CL-029 v1.1.0 发布前文档完善（2026-12-25）

- 范围：完善发布前文档体系，重点补充自 v1.0.1 以来的 v1.1.0 改动（CL-026 概览常驻服务 API、CL-027 API Server 绑定 IP/端口配置热应用与访问地址/令牌展示轮换）。
- 更新内容：`README.md`/`README.zh-CN.md`（v1.1.0 更新章节、API/Token 配置与调用、GitHub/Gitee Release v1.1.0 下载与最新验证状态）；`docs/product-features.md`（自 v1.0.1 更新、概览常驻服务 API 使用、各功能使用步骤、设置中心 API 服务、完整 API 表与 v1.1.0 安装/升级/限制）；`docs/user-guide.md`（v1.1.0 变化、安装包 v1.1.0、API 服务配置/Token 获取/curl 示例/接口速查/数据位置/401/409 等 FAQ）；`docs/test-plan.md`、`docs/test-points.md`（新增 TP-SVC-014~018）、`docs/test-cases.md`（新增 TC-WEB-010~014）、`docs/product-testing.md`（v1.1.0 基线、发布前清单、文档检查）；`docs/README.md` 与 `.dev` 索引/台账。
- 附带修正：`src/locales/en-US.json` 中 `settings.apiServer.failed` 去掉末尾句点以通过 i18n 紧凑文案门禁（无行为变化）。
- 验证：`pnpm test` 全量 265 文件 / 2825 用例通过（修复前已跑出 1 个 i18n 标点失败并修正后复验）；`pnpm check:i18n`/`check:identity`/`check:source-language` 与 Prettier 通过；文档相对链接 99 个 0 缺失；`ledger.mjs validate` 通过。
- 说明：本轮仅文档与一处 locale 标点，未修改产品行为或重建安装包；v1.1.0 安装包 SHA-256 仍为 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`。

## 12. CL-030 API 默认以太网卡 IP 与自定义/动态令牌（2026-12-28）

- 需求：API Server 默认绑定 IP 改为本地第一块以太网卡 IPv4（本机 `172.16.100.2`）并通过设置中心默认配置体现，无可用网卡回退 `127.0.0.1`；令牌支持用户自定义令牌（默认启用，内置默认值，可替换，长期有效）与动态令牌切换，两种模式当前令牌均在设置中心显示并可复制。
- 实现：`src-tauri/src/web_panel/mod.rs` 新增 `resolve_default_bind_ip`/`first_ethernet_ipv4`（基于平台 `NetworkReader` 过滤连接中的物理以太网卡）、配置 schemaVersion 2（`bindIp`/`port`/`tokenMode`/`customToken`，兼容 v1）、`web_panel_set_token_config`、自定义/动态令牌运行时与持久化校验（`web_panel_rotate_token` 按模式处理）；`src-tauri/src/lib.rs` 注册新命令；前端 `api-server-config.ts`/`web-panel-service.ts`/`md-api-server-settings.vue` 增加令牌模式、自定义令牌编辑/应用、令牌展示复制与错误提示；11 种 locale 同步更新。
- 验证：前端定向测试 2 文件 / 15 用例通过；全量 `pnpm test` 265 文件 / 2833 用例通过；`vue-tsc --build --force`、`pnpm build:frontend`、ESLint、Prettier、`check:i18n`、`check:identity`、`check:source-language`、`check:source-architecture`、`check:style-system` 通过；Rust `cargo fmt --all -- --check` 通过，`cargo test -p kmastermgr --lib web_panel::` 7 passed（宿主 lib 395 passed / 5 ignored）；`cargo clippy -p kmastermgr --lib --tests -- -D warnings` 通过。
- 构建：ARM64 未签名 release/NSIS 构建通过（`KmasterMgr.exe` 46,534,656 字节，SHA-256 `17AAB015201F950CAEEF3B41F40E6B89234291E6F11B23E07771851F052175FB`）；测试安装包 `dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,851,377 字节，SHA-256 `8512FD397137D624605DD22E52541A28BCCB1523D6A65166BABD48B9F3289914`，`NotSigned`；原 v1.1.0 发布包备份为 `dist-installer/KmasterMgr-1.1.0-arm64-release-setup.exe`（18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`）。
- 说明：自定义令牌明文保存于应用数据目录 `api-server.json`（用于长期生效与设置中心展示/复制），日志不记录令牌；动态令牌仅进程内存且每次启动随机；CL-030 随后随 CL-031 发布为 v1.1.1（见第 13 节）。
## 13. CL-031 v1.1.1 发布与公开镜像同步（2026-12-28）

- 版本与范围：版本升至 `1.1.1`（`Cargo.toml`/`Cargo.lock`/`package.json`/`src-tauri/tauri.conf.json`），发布内容包含 CL-030（API 默认第一以太网卡 IP、设置中心默认显示、自定义/动态令牌、schemaVersion 2 兼容 v1、URL token percent-encoding）与既有 CL-026/CL-027。
- 文档同步：更新 `README.md`/`README.zh-CN.md` 与多语言 README 版本指针、`docs/README.md`、`docs/product-requirements.md`、`docs/product-design.md`、`docs/product-features.md`、`docs/user-guide.md`、`docs/api/API_DOC.md`、`docs/web-api.md`、`docs/interfaces.md`、`docs/architecture.md`、`docs/technical-implementation.md`、`docs/deployment-operations.md`、`docs/test-plan.md`、`docs/product-testing.md`、`docs/test-report.md` 与 `.dev` 索引。
- 构建：ARM64 未签名 release/NSIS 构建通过；`KmasterMgr.exe` 46,531,072 字节（版本 1.1.1，SHA-256 `482951151EF88D55DA13DFA6252BEFB00674D2B60E12F670D2A90245A774DF56`）；`dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`，`NotSigned`。
- 验证：前端全量 `pnpm test` 265 文件 / 2833 用例通过；`pnpm build:frontend`（82 JS chunks / 11 locale chunks）与静态门禁、ESLint/Prettier 通过；Rust 宿主 lib 395 passed / 5 ignored、`web_panel::` 7 passed、fmt/clippy 通过；发布前版本号与锁文件一致。
- 发布：GitHub `main` 与 tag/Release `v1.1.1`（资产 `KmasterMgr-1.1.1-arm64-setup.exe`）；Gitee 公开镜像 `gitee.com/sanway-tech/KmasterMgr`（sanway-tech 账号，main 快照 + tag/Release `v1.1.1`，仅源码/文档/release，排除 `.dev`/tests/内部过程文件）同步 latest；公开文档相对链接校验通过。
- 限制：安装包/二进制未签名、未生成更新签名产物；x64 未构建；真实管理员安装/升级/卸载、服务注册与 WebView2 冒烟、桌面令牌切换/热切换实测仍待人工确认。

## 14. CL-034/CL-035 缺陷修复验证与 ARM64 测试包（2026-12-30）

- 缺陷修复验证：CL-034（2447/2445/2444/2442）前端定向 Vitest 4 文件 / 121 用例通过、Rust `services::feedback::` 12 passed；CL-035（2453/2451 修复，2450 按产品设计拒绝）前端定向 Vitest 2 文件 / 18 用例通过；`vue-tsc --build --force`、定向 ESLint、Prettier、`check:i18n`、`check:source-language`、`check:style-system` 通过；官网/GitHub/指南链接实测 HTTP 200，可用反馈端点返回业务级校验响应。
- 合并：CL-034 经 `fix/tapd-20261230-1515` 提交 `a7abe881` 合并 `main` `f013d983`；CL-035 经 `fix/tapd-20261230-1616` 提交 `71024553` 合并 `main` `978f76c4`。
- 测试包构建：`pnpm build:frontend` 通过（`vue-tsc` + Vite + `check-build-output`，82 JS chunks / 11 locale chunks）；使用 ARM64 MSVC/SDK/LLVM clang-cl/NSIS 3.13 环境、现成 release `KMasterPrivileged.exe`（PE ARM64）与占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND`，执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis --config <override>`（关闭 updater 签名产物、跳过重复测试 beforeBuildCommand）；release 编译耗时约 14m51s，NSIS 打包成功。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,771,583 字节，SHA-256 `BD2CABCF863BBD4440BE106B848F42DBE8CE6FB35C84EF0553E388D10389A571`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,449,152 字节，版本 `1.1.1`，PE ARM64，SHA-256 `E94CD944D1640245CC63FBA300E0F95124102C80B055F4E0AD45C25063B4D484`。保留原 v1.1.1 发布安装包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 不变。
- 安装器脚本验证：`src-tauri/nsis/test-installer-hooks.ps1` 10 个安装目录/升级场景全部通过。
- 限制：当前会话非管理员，静默安装到临时目录的冒烟触发 UAC 未完成，未改动现有 `C:\Program Files\KmasterMgr` 安装；未 push/未发布 Release；x64 未构建。

## 15. CL-037 合并后 ARM64 测试包重建（2026-12-30）

- 触发：无新缺陷小时任务检查发现 `main` 已合并 CL-037（TAPD 2454，提交 `a148db2c`）但上一测试包构建早于该修复，按无缺陷打包流程在 `main` 上重建测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 工具链、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与关闭 updater 签名产物的临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 12m49s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,766,388 字节，SHA-256 `D4C08DC669ACA510AD9B4EBDD75990EDCC54C9BA81EB5DD80CFD67FEE5286E7C`，`NotSigned`；`KmasterMgr.exe` 46,448,640 字节，版本 `1.1.1`，PE ARM64，SHA-256 `D750294BEE71C7BE912E57943B169F19EB2C647AD71A8855CAD57167A55519C7`；原 v1.1.1 发布包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 保留未覆盖。
- 验证：NSIS 安装目录/升级场景测试 10 passed；产物与 `KmasterMgr.exe` 均确认 ARM64，签名状态 `NotSigned`；未执行管理员安装/UAC 冒烟，未 push/未发布 Release。

## 16. CL-039 TAPD 2459/2458 缺陷修复（2026-12-31）

- 修复：2458 托盘监控窗两处“深度清理”按钮目的地 `cleanup` 通过 `residentDestinationPage` 映射到 `PAGE_IDS.cleanup`，主窗口正确打开清理加速“深度清理”tab；2459 强制结束结果在应用列表层持久展示（成功 `status`、失败 `alert`），即使刷新样本移除/重建行仍可看到结果，并新增 11 种语言 `monitoring.forceQuitUnavailable` 文案明确提示无法结束受保护/跨用户会话进程。
- 验证：前端定向 Vitest 2 文件 / 140 用例通过（新增目的地映射与强制结束失败反馈回归测试）；全量 `vitest run --coverage` 268 文件 / 2845 用例通过（Statements 87.64%、Branches 85.78%、Functions 92.25%、Lines 89.79%）；`vue-tsc --build --force`、ESLint `--max-warnings 0`、Prettier、`check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）与 `check-build-output` 通过；`cargo fmt --all -- --check` 与 `cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core`（lib 1051 passed / 132 ignored，集成测试 7 passed）通过；未修改 Rust，未重新打包、未 push。

## 17. CL-040 TAPD 2460 缺陷修复（2026-12-31）

- 修复：Core 清理扫描/执行不再为声明式文件系统规则清空路径排除；标准清理与含标准规则的自定义清理在测量、预览、删除中按路径排除跳过匹配根及子目录内容（纯自定义扫描保持忽略路径排除）；包含标准规则的自定义清理会话校验路径排除变更；前端 cleanup-store 统一校验并传递 cleanup 路径排除，不再仅限 project 分类；11 种语言更新排除提示文案。
- 验证：前端全量 `pnpm test` 268 文件 / 2846 用例通过；定向 Vitest 2 文件 / 49 用例通过；ESLint、Prettier、`check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）与 `check-build-output` 通过；Rust `cargo fmt --all -- --check`、`cargo clippy -p kmastermgr-core --lib --tests -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core`（lib 1053 passed / 132 ignored，集成测试 7 passed）通过；未重新打包、未 push。

## 18. CL-039/CL-040 合并后 ARM64 测试包重建（2026-12-31）

- 触发：无新缺陷小时任务检查发现 `main`（`fc97c9ed`）已包含 CL-039/CL-040 源码修复，但上一测试包构建源码为 `a148db2c`，按无缺陷打包流程在 `main` 上重建测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 MSVC/SDK/LLVM clang-cl/NSIS 环境、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与关闭 updater 签名产物/跳过重复测试的临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 13m23s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,777,203 字节，SHA-256 `B1175F78EE91630F549B0C5690093F9516AB1DC1DCD1E87A309FC6C6697C4A6A`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64（machine 0xaa64），SHA-256 `118B0BD79C384869EB8EB5F525A808553671899D5534D5736972E6C91A8D8423`，`NotSigned`；原 v1.1.1 正式包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 保留未覆盖（18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`）。
- 验证：NSIS 安装目录/升级场景测试 10 passed；产物与 `KmasterMgr.exe` 确认 `NotSigned`，`KmasterMgr.exe` 为 PE ARM64；未执行管理员安装/UAC 冒烟，未 push/未发布 Release，x64 未构建。

## 19. CL-042 TAPD 2465/2464 缺陷修复（2026-12-31）

- 修复：2465 应用卸载确认弹窗及底部已选大小区域在选中应用包含未知大小（`totalBytes === 0`）时显示“未知/Unknown”，不再将协议未知哨兵显示为“0 B”；2464 隐私清理历史列表数值列增加单位（“7 项”“1,263 条痕迹”），详情统计卡片改用隐私类别/已清理隐私记录/未完成隐私类别专属标签，11 种语言同步并更新 locale 预算。
- 验证：前端全量 `pnpm test` 270 文件 / 2851 用例通过；定向 Vitest 5 文件 / 33 用例通过；`vue-tsc --build --force`、ESLint `--max-warnings 0`、Prettier、`check:i18n`、`check:source-language`、`check:style-system`、`check:source-architecture`、`pnpm build:frontend`（82 JS chunks / 11 locale chunks）与 `check-build-output` 通过；未修改 Rust，未重新打包、未 push。

## 20. CL-042 合并后 ARM64 测试包重建（2026-12-31）

- 触发：无新缺陷小时任务检查发现 `main`（`c4686d16`）已包含 CL-042（2465/2464）源码修复，而上一测试包构建源码为 `fc97c9ed`，按无缺陷打包流程在 `main` 上重建测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 MSVC/SDK/LLVM clang-cl/NSIS 环境、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与关闭 updater 签名产物/跳过重复测试的临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 7m54s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,774,265 字节，SHA-256 `CD78015E6BED93B428396736F7B8C6F6E88531C6EBFC41A731E18629BD816CE8`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64（machine 0xaa64），SHA-256 `68D67905717B96BF7C2A15C0381987A2756C44805C5441B8CE35A44078F4F4E7`，`NotSigned`；原 v1.1.1 正式包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 保留未覆盖（18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`）。
- 验证：NSIS 安装目录/升级场景测试 10 passed；产物与 `KmasterMgr.exe` 确认 `NotSigned`，`KmasterMgr.exe` 为 PE ARM64；未执行管理员安装/UAC 冒烟，未 push/未发布 Release，x64 未构建。

## 21. 用户要求重新打包 ARM64 测试包（2026-12-31）

- 触发：用户确认放宽自动台账元数据的工作区校验后要求重新打包；当前 `main` 为 `7cf05334`（相对上一测试包源码 `c4686d16` 仅新增规则文档提交），仍按用户明确要求重建 ARM64 测试包。
- 构建：`pnpm build:frontend` 通过（82 JS chunks / 11 locale chunks）；使用 ARM64 MSVC/SDK/LLVM clang-cl/NSIS 环境、现成 PE ARM64 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 与关闭 updater 签名产物/跳过重复测试的临时 override 执行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`，release 编译约 33m24s 通过。
- 产物：`dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,779,347 字节，SHA-256 `F8EE32A5252BE413469CAFEDF7CF872F4C9646B1451F44B3D3B0C9F5F50051DC`，`NotSigned`；`target/aarch64-pc-windows-msvc/release/KmasterMgr.exe` 46,318,592 字节，版本 `1.1.1`，PE ARM64（machine 0xaa64），SHA-256 `44D05EB2761CD45B4378340D81C87F1A5D2AE30C7DFCC1050963C1294FAD3ECF`，`NotSigned`；原 v1.1.1 正式包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 保留未覆盖（18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`）。
- 验证：NSIS 安装目录/升级场景测试 10 passed；产物与 `KmasterMgr.exe` 确认 `NotSigned`，`KmasterMgr.exe` 为 PE ARM64；未执行管理员安装/UAC 冒烟，未 push/未发布 Release，x64 未构建。
