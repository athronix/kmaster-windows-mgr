# 项目开发状态

- 当前版本：1.1.1
- 最后更新：2026-12-31
- 当前场景：B 项目升级 / D 功能新增 / 移交
- 当前阶段：CL-001 ~ CL-044 与 T18~T44 完成；v1.1.1 已发布 GitHub/Gitee 并同步公开镜像；ARM64 未签名发布包 `KmasterMgr-1.1.1-arm64-setup.exe` 18,854,016 字节 SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`；TAPD 累计 19 项已解决、1 项按产品设计拒绝（共 20 条记录）；CL-044 最新测试包 `dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe` 18,779,347 字节 SHA-256 `F8EE32A5252BE413469CAFEDF7CF872F4C9646B1451F44B3D3B0C9F5F50051DC`（未签名）；每小时 TAPD 任务自动台账元数据白名单已补充 `inbox.jsonl` 与 `transcripts/`；发布阶段 Authenticode 签名、更新签名产物、管理员安装冒烟、x64 原生构建与真实任务栏/WebView2 冒烟及桌面 UI 人工确认未完成

- 启动死锁修复（2026-12-24）：CL-019 部署后启动死锁（`boost_ball_set_visible` UI 线程创建 WebView）已改为异步工作线程并推送 `2083d307`；ARM64 未签名安装包已重建（17,311,228 字节，SHA-256 `BB6B0952E2C92D07EB7672D25DB6348572FB30C8386AC0DC4166778F2275DBDE`），本地运行验证主窗口渲染、托盘弹窗数据、悬浮球窗口创建与退出正常。

## 已完成基线

- 品牌/产品名迁移至 虚拟机管家 / KmasterMgr（页面标题中文“虚拟机管家”，英文包名 KmasterMgr）。
- 一键加速策略化实现（内存整理 + 可选进程清理），核心 11 项测试通过。
- 局域网 Web 面板、Windows NSIS 安装包基础配置完成。
- 基线提交：`82f8157 feat: rebrand to KMaster Windows Manager and add policy-driven boost`。

## 变更进度

| CL | 内容 | 状态 |
|----|------|------|
| CL-001 | 服务升级调研、总体设计、测试方案、.dev 索引 | 已完成 |
| CL-002 | 协议 v2 模型与编解码 | 已完成 |
| CL-003 | 服务端任务执行框架 | 已完成 |
| CL-004 | 服务/客户端 v2 接线 | 已完成 |
| CL-005 | UI typed task client 与结果界面 | 已完成 |
| CL-006 | 安装器注册服务与迁移验证 | 已完成（安装冒烟待发布阶段） |
| CL-007 | 服务端一键加速与请求者身份授权 | 已完成 |
| CL-008 | 结构化加速结果与验证 | 已完成 |
| CL-009 | 进程清理候选预览与逐项确认 | 已完成 |
| CL-010 | 可恢复启动项与系统优化规则 | 已完成 |
| CL-011 | 安装器旧版本检测与原地升级 | 已完成 |
| CL-012 | Web 一键加速 API 与界面 | 已完成 |
| CL-013 | Web 服务 URL 内嵌令牌与 API 优先面板 | 已完成 |
| CL-014 | Web 面板直达打开与一键加速发射动画 | 已完成 |
| CL-015 | 一键加速监控与结果 API 扩展 | 已完成 |
| CL-016 | 项目文档补全、移交书与台账回填 | 已完成 |
| CL-017 | Windows x64 / ARM64 双架构发布适配 | 已完成 ARM64 原生包构建并发布（未签名；x64 原生构建/安装冒烟待验证） |
| T18 | ARM64 工具链补齐、全量验证与原生安装包发布 | 已完成（未签名构建；x64 与管理员冒烟待验证） |
| CL-018 / T19 | 合并远端分支 feat/ui-primary-color-004de5（UI/概览/API/品牌更名/高保真导出） | 已完成（自动化与构建验证通过） |
| CL-019 / T20 | UI/导航重构、悬浮加速球、应用卸载自动扫描与 1 天缓存、产品命名清理 | 已完成（自动化验证通过；ARM64 安装包已构建） |
| CL-020 / T21 | 我的电脑高保真布局与加速状态、系统工具标签计数、悬浮加速球设计、内存清理页、并行智能加速、启动项智能推荐安全规则 | 已完成（前端门禁/单测/覆盖率与运行时截图验证通过；ARM64 未签名安装包已重建） |
| CL-021 / T22 | 交互缺陷修复：启动项会话过期自愈、悬浮球整球拖动/右键菜单/双击仅内存整理/隐藏同步、内存清理方案与开关、移除 W、主题颜色“经典”、CPU 温度限制 | 已完成（前端测试/门禁/构建与运行时 CDP 回归通过；ARM64 未签名安装包已重建；CPU 温度在无传感器环境保持“—”） |
| CL-022 / T23 | 深度清理关闭应用确认与高权限清理助手、启动项预置清理方案（保持当前选择/智能推荐/自定义）与“待应用启动配置项”标签页、移除软件管理标签栏提示 | 已完成（前端 261 文件/2811 用例、门禁/构建、Rust 平台协议 4 与宿主 380 passed/5 ignored、ARM64 未签名重建与运行时 CDP 回归通过；真实 UAC 高权限清理未验证） |
| CL-023 / T24 | Windows 托盘仅保留品牌图标（移除指标托盘图标）、悬浮品牌图标不显示 tooltip 并直接弹出托盘面板；版本升级 1.0.1 | 已完成并发布（Rust 测试 381 passed/5 ignored、clippy/fmt、前端 261 文件/2811 用例、ARM64 未签名安装包与运行时 tray_handles=1 验证通过；GitHub Release v1.0.1） |
| CL-024 / T25 | 完善全套产品说明（含详细功能与使用说明）、产品使用手册、README、测试方案、测试点与测试用例 | 已完成（文档 v1.0.1，2026-12-25；`pnpm check:identity`/`check:source-language` 通过） |
| CL-025 / T26 | Gitee 公共镜像仓库发布（源码/文档/release，排除 `.dev`/tests 等研发过程文件） | 已完成（Gitee public `sanway-tech/KmasterMgr`，main `87a498f`，tag/Release `v1.0.1` 含安装包附件） |
| CL-026 / T27 | 概览常驻服务 API：一键加速按钮 API（并行/进度/取消/分项结果）与我的电脑 4 卡片聚合 API（Tauri + Web HTTP），Core 智能推荐规则、扫描排除 fail-closed、前端接入 | 已完成（前端 263 文件/2818 用例、Core 1049 passed/132 ignored、宿主 390 passed/5 ignored、clippy/fmt/build:frontend/静态门禁通过；真实桌面一键加速与 UAC 冒烟未验证；未 push/未打包） |

| CL-027 / T28 | API Server 绑定 IP/端口配置中心化（默认 127.0.0.1:8765）与保存后立即热应用（失败回滚），设置中心“API 服务”分组，启动自动监听；版本 1.1.0 打包 | 已完成（宿主 391 passed/5 ignored、前端定向 19 文件/346 用例、clippy/fmt/build:frontend/静态门禁通过；ARM64 未签名包 18,822,550 字节 SHA-256 99D0EFC4...FC4C0B；真实桌面热切换/UAC 待人工验证） |

| CL-029 / T29 | v1.1.0 发布前文档完善：产品说明/使用手册/README/测试方案/测试点/测试用例/产品测试说明/测试报告，重点补充 v1.0.1 以来 CL-026/CL-027 变化 | 已完成（文档链接 99 个 0 缺失；产品说明含使用步骤与 API/Token 操作；测试点新增 TP-SVC-014~018、用例新增 TC-WEB-010~014；版本/哈希一致为 v1.1.0；未改源码/安装包） |

- CL-029 文档完善已提交 GitHub main `869f8abd` 并同步 Gitee 公开镜像 `sanway-tech/KmasterMgr`（sanway-tech 账号）main `a0bd61c`，仅更新文档与一处 locale 标点，未重建安装包。

- CL-030 已完成 API Server 默认绑定本地第一块已连接物理以太网卡 IPv4（无可用网卡回退 127.0.0.1）并在设置中心默认配置显示；默认使用内置自定义令牌（可替换/轮换），支持切换动态令牌，两种模式当前令牌均展示/复制；`api-server.json` 升级 schemaVersion 2 并兼容 v1；测试包 `dist-installer/KmasterMgr-1.1.0-arm64-setup.exe` 18,851,377 字节，SHA-256 `8512FD397137D624605DD22E52541A28BCCB1523D6A65166BABD48B9F3289914`（未签名；原 v1.1.0 发布包备份为 `KmasterMgr-1.1.0-arm64-release-setup.exe`）；未发布/未 push。

- CL-031 已发布 v1.1.1：版本 1.1.1；同步产品/技术/API/部署/使用/README/测试文档；ARM64 未签名包 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 18,854,016 字节 SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`（`KmasterMgr.exe` 46,531,072 字节 SHA-256 `48295115...A774DF56`）；GitHub main `2d4e08e1`/tag/Release `v1.1.1` 与 Gitee 公开镜像 `sanway-tech/KmasterMgr` main `a580231`/tag/Release `v1.1.1`（sanway-tech 账号，仅源码/文档/release）已同步；未签名、x64、管理员安装/真实桌面冒烟未验证。

- CL-032 首批 TAPD 缺陷修复（2026-12-30）：7 个缺陷（2441/2439/2437/2436/2434/2433/2430）全部判定为真 bug 并完成修复、定向测试与 TAPD 已解决更新；修复活动记录见 `docs/bugs/repairing-log.json`；改动已通过 `fix/tapd-20261230-115750` 分支提交并合并到 `main`（`81e86656`）；未重新打包/未 push，真实桌面端到端需新构建后复测。

- CL-033 TAPD 任务分支隔离流程（2026-12-30）：每小时自动化缺陷修复任务先确认 `main` 干净，再从 `main` 创建 `fix/tapd-<YYYYMMDD-HHmm>` 分支并在分支完成修复验证，全部完成后提交并合并回 `main`；默认不 push/不打包。已更新自动化 prompt 与 `docs/development-guide.md`。

- CL-034 第二批 TAPD 缺陷修复（2026-12-30）：2447 取消卸载 toast 清空旧描述；2445 概览加速按钮固定白色前景；2444 反馈端点恢复可用服务；2442 修正官网/GitHub/反馈/指南链接；定向测试与静态检查通过，TAPD 更新为已解决；未重新打包。

- CL-035 第三批 TAPD 缺陷处理（2026-12-30）：2453 更新 11 语言不可清理提示文案；2451 修复深度清理分类全选后无法取消；2450 判定为产品设计如此并已拒绝（by_design）；定向测试与静态检查通过；未重新打包（已由 CL-036 统一打包）。

- CL-036 缺陷修复后打包验证（2026-12-30）：在 `main` 合并 CL-034/CL-035 后执行前端构建与 ARM64 release/NSIS 打包；生成 `dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe`（18,771,583 字节，SHA-256 `BD2CABCF863BBD4440BE106B848F42DBE8CE6FB35C84EF0553E388D10389A571`，`NotSigned`）；`KmasterMgr.exe` 46,449,152 字节 PE ARM64，SHA-256 `E94CD944D1640245CC63FBA300E0F95124102C80B055F4E0AD45C25063B4D484`；NSIS 安装目录场景测试 10 passed；静默安装冒烟因当前非管理员会话触发 UAC 未完成；原 v1.1.1 发布包保留不变；未 push/未发布 Release。

- CL-037 TAPD 2454 修复（2026-12-30）：Core 的 `special.macos-universal-binaries` 仅限 macOS 条件编译加入扫描/limited 回退，Windows 不再出现“应用优化”分类；`cargo test -p kmastermgr-core --lib cleanup::cleaners::tests` 5 passed / 2 ignored，fmt/clippy 通过；TAPD 已解决。

- CL-038 无新缺陷小时任务打包检查（2026-12-30）：自动化 prompt 与 `docs/development-guide.md` 增加无缺陷时检查 main 是否干净及是否有未打包合并修复、按需在 main 构建测试包的规则；因 CL-037 合并后尚未打包，已在 main 重建 `dist-installer/KmasterMgr-1.1.1-arm64-test-setup.exe`（18,766,388 字节，SHA-256 `D4C08DC669ACA510AD9B4EBDD75990EDCC54C9BA81EB5DD80CFD67FEE5286E7C`，`NotSigned`），`KmasterMgr.exe` 46,448,640 字节 PE ARM64，NSIS hooks 10 passed；未 push/未发布 Release。

## 已知限制

- `KMasterPrivileged` 已升级为协议 v2 任务框架，注册只读 `cpuTemperature` 与修改类 `boost`/`optimization` 任务能力；boost 按管道客户端 SID/会话过滤目标进程，optimization 仅允许规则文件声明的 HKLM 白名单根路径。
- 清理/启动项/系统设置能力尚未按请求用户 SID 注册到服务，待后续 CL 注册。
- 安装器已加入安装期 helper 调用注册基础服务，但尚未执行管理员安装/升级/卸载冒烟与签名安装包构建。
- 服务二进制与安装包当前未签名（`NotSigned`），未生成 Tauri 更新签名产物；发布前需配置 Authenticode 证书与 `TAURI_SIGNING_PRIVATE_KEY`。
- ARM64 原生包（17,286,567 字节，SHA-256 `94491AAA2157B8631EEC666BD8BAFE5D8F6D6568B42967CE20E57D9DF8A5EC99`）已构建并作为 `dist-installer/KMaster-Windows-Manager-1.0.0-arm64-setup.exe` 发布；CL-019 新 ARM64 未签名包 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（17,322,161 字节，SHA-256 `32FC8B81F58276D14F5DF2CC8F36BB7F9743A2D95790EDC7AC30938DA1EF36A8`）已构建；x64 目标缺工具链未构建；真实安装/服务注册/WebView2/任务栏 XAML 冒烟未执行。
- CL-020 已按高保真设计重排我的电脑、系统工具标签计数、悬浮加速球、内存清理页并实现并行一键智能加速/启动项智能推荐规则；前端全量检查、覆盖率与运行时截图验证通过，ARM64 未签名包 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`）已重建；真实一键清理执行、签名、x64 与管理员安装冒烟仍未执行。
- CL-021 已修复一键加速/启动项切换的启动项 catalog 会话过期报错、悬浮球整球拖动与右键菜单/隐藏同步、双击仅安全内存整理、内存清理方案状态机与开关、移除 W、主题颜色“经典”；ARM64 未签名包 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（18,666,621 字节，SHA-256 `A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04`）已重建；CPU 温度需 Windows 温度能力启用且硬件支持，本 ARM64 虚拟机无传感器保持“—”。

- CL-022 已实现深度清理确认框默认预选阻塞应用、关闭提示/结果页重试入口与一次性高权限清理助手路径（受控 elevation broker，UAC 一次授权；KMasterPrivileged 仍未注册清理能力），启动项草稿方案/“待应用启动配置项”标签页与软件管理标签栏提示移除；ARM64 未签名包 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`）已重建；真实 UAC 端到端、签名/管理员安装/x64 冒烟未执行。

- CL-023 已移除 Windows 指标托盘图标，仅保留品牌图标；品牌图标不再显示原生 tooltip，悬浮直接弹出托盘面板；版本 1.0.1 ARM64 未签名包 `dist-installer/KmasterMgr-1.0.1-arm64-setup.exe`（18,839,602 字节，SHA-256 `583D9CEF19C7016090F84A44D09F3972AA731BC61E3176BDFF6173208DC4C794`）已发布 GitHub Release `v1.0.1`（https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1，提交 `18cc3ea8`）；托盘悬浮人工确认、签名/管理员安装/x64 冒烟未执行。

- CL-024 已完成全套产品文档完善：README（含 README.zh-CN.md）、产品功能详细说明、产品使用手册、PRD/产品设计、测试方案、测试点、测试用例、产品测试文档同步至 v1.0.1，并更新文档中心与 `.dev` 索引；未改变源码行为。

- CL-025 已创建公开仓库 <https://gitee.com/sanway-tech/KmasterMgr> 并推送 v1.0.1 公开快照（源码、文档、release；排除 `.dev`/test 等研发过程文件），创建 tag 与 Release 并上传 ARM64 安装包附件；GitHub main 已同步至 `4a4e6035`。

- CL-028 已推送 v1.1.0 到 GitHub（`eeb195a8`，tag/Release `v1.1.0`）并按公开镜像规范同步 Gitee `sanway-tech/KmasterMgr`（sanway-tech 账号，main `07db9f2`，tag/Release `v1.1.0`，仅源码/文档/release，含 ARM64 安装包 18,822,550 字节 SHA-256 `E0565D62...3DC1B76`）。


- CL-039 第五批 TAPD 缺陷修复（2026-12-31）：2459 强制结束提示持久化并新增 11 语言“无法结束此应用”提示，2458 修复托盘“深度清理”跳转到清理加速深度清理 tab；定向测试与前端门禁通过，TAPD 已解决；提交 cb38098d 并合并 b54282ba；未 push。
- CL-040 第六批 TAPD 缺陷修复（2026-12-31）：2460 让标准/含标准规则的自定义清理扫描与执行应用 cleanup 路径排除，前端统一校验并传递，11 语言提示更新；前端与 Core（lib 1053 passed/132 ignored，集成 7 passed）验证通过，TAPD 已解决；提交 596603b4 并合并 fc97c9ed。
- CL-041 无新缺陷小时任务打包检查（2026-12-31）：在 main 重建包含 CL-039/CL-040 的 ARM64 测试包 18,777,203 字节 SHA-256 `B1175F78EE91630F549B0C5690093F9516AB1DC1DCD1E87A309FC6C6697C4A6A`（NotSigned），NSIS hooks 10 passed；文档提交 b72fe9d9。
- CL-042 第七批 TAPD 缺陷修复（2026-12-31）：2465 卸载确认弹窗与底部已选大小识别未知大小显示“未知/Unknown”，2464 隐私历史列表带单位显示并改用隐私清理专属统计标签；11 语言、locale 预算与前端全量测试（270 文件/2851 用例）通过，TAPD 已解决；提交 46b551f6 并合并 c4686d16。
- CL-043 无新缺陷小时任务打包检查（2026-12-31）：在 main 重建包含 CL-042 的 ARM64 测试包 18,774,265 字节 SHA-256 `CD78015E6BED93B428396736F7B8C6F6E88531C6EBFC41A731E18629BD816CE8`（NotSigned），NSIS hooks 10 passed；文档提交 349e79f6。
- CL-044 用户要求重新打包（2026-12-31）：自动台账元数据工作区白名单更新（INT-0069，提交 7cf05334）后，用户批准在 main 重建 ARM64 测试包 18,779,347 字节 SHA-256 `F8EE32A5252BE413469CAFEDF7CF872F4C9646B1451F44B3D3B0C9F5F50051DC`（NotSigned），KmasterMgr.exe PE ARM64，NSIS hooks 10 passed；文档提交 a5e63114。
