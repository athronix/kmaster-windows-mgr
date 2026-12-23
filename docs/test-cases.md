# KMaster Windows Manager 测试用例

- 版本：v1.0
- 更新：2026-12-22
- 说明：用例可按 `docs/test-plan.md` 分层执行；优先级 P0 为发布必过。

## 1. 一键加速与监控

| ID | 优先级 | 前置 | 步骤 | 预期 |
|----|--------|------|------|------|
| TC-BOOST-001 | P0 | 主窗口启动 | 点击左侧飞机按钮（未勾选高级清理） | 播放发射动画；执行默认内存整理；结果展示“加速完成”及释放 MB（若观测>0）与耗时；不结束普通进程 |
| TC-BOOST-002 | P0 | 勾选“同时结束后台高占用进程” | 点击飞机 → 出现确认区 → 点取消 | 不执行清理；动画正常结束；无结果误报 |
| TC-BOOST-003 | P1 | 勾选高级清理 | 点击飞机 → 点确认清理 | 仅结束当前用户会话且超过阈值/不在保护名单的进程；结果含“已结束 N 个进程”（N>0 时） |
| TC-BOOST-004 | P0 | 加速进行中 | 连续点击飞机按钮 | 第二次被禁用/忽略，返回 busy 或保持单次执行，不并发 |
| TC-BOOST-005 | P0 | 接口 `POST /api/v1/boost/run` | 发送 `{memoryRelease:true,processCleanup:false}` | 返回 `status=completed`、`steps`、`durationMs`、`totalObservedReductionBytes`、`monitor`（含 CPU/内存/C盘容量/网速字段） |
| TC-BOOST-006 | P0 | 接口 `boost_monitor_snapshot` / `GET /api/v1/monitor/snapshot` | 请求快照 | 返回 CPU/内存百分比、内存总量/已用/空闲、C盘百分比/总量/已用/可用、网速上下行与网卡名；不可用字段为 null |
| TC-BOOST-007 | P1 | `GET /api/v1/boost/last` | 未执行过/执行后分别请求 | 之前为 `null`；之后返回最近 `BoostRunResponse` 且含当前 `monitor` |
| TC-BOOST-008 | P1 | 高级清理未勾选 | 检查请求体/计划 | 默认计划只含 `memoryRelease`；`buffer/processCleanup` 不出现 |
| TC-BOOST-009 | P0 | 加速完成 | 观察指标 | 响应中的 `monitor` 立即更新读数；随后 1.2s 与周期轮询刷新不报错 |
| TC-BOOST-010 | P1 | 监控线程尚未采样/不可用 | 调用快照/加速 | 快照字段返回 null 或 500 `monitor.unavailable`；加速结果仍按 Core 返回，`monitor` 可为 null |

## 2. Web 面板与 API

| ID | 优先级 | 前置 | 步骤 | 预期 |
|----|--------|------|------|------|
| TC-WEB-001 | P0 | 面板未启用 | 点击 GUI `W` 图标 | 启用 LAN 面板；系统浏览器打开 `http://{ip}:{port}/?token=...` |
| TC-WEB-002 | P0 | 面板已启用 | 再次点击 `W` | 直接打开当前带令牌 URL，不重复绑定失败 |
| TC-WEB-003 | P0 | 浏览器打开带 token URL | 观察页面 | 不显示令牌输入框；仅业务元素（指标/加速/高级清理/结果）；监控读数加载 |
| TC-WEB-004 | P0 | 浏览器打开无 token URL | 观察页面 | 无文本输入框；显示“请使用带令牌的访问地址”；不轮询/不崩 |
| TC-WEB-005 | P0 | 浏览器面板 | 点击加速按钮 | 飞机播放发射动画；显示结果（释放 MB/耗时/状态）；指标刷新 |
| TC-WEB-006 | P0 | 无 Authorization | `GET /api/v1/health` | HTTP 401 + error code `unauthorized` |
| TC-WEB-007 | P0 | 带 Bearer 正确 token | 请求 health/monitor/config/plan/run/last | 200 且字段符合 API 文档 |
| TC-WEB-008 | P1 | 带错误 token | 请求任一 API | 401 |
| TC-WEB-009 | P1 | POST boost/run 非法 JSON | 发送 `{bad` | 400 `invalid_request` |
| TC-WEB-010 | P1 | 请求未知 API/错误方法 | 请求 `/api/v1/nope`、`GET /api/v1/boost/run` | 404 `not_found` / 405 `method_not_allowed` |
| TC-WEB-011 | P1 | 请求体 >64KiB | POST 超大 body | 400 `request_too_large` |
| TC-WEB-012 | P1 | 开启 LAN 模式在无私有地址环境 | 启用面板 | 返回错误且不绑定；安全降级 |
| TC-WEB-013 | P1 | 轮换 token | 调用 `web_panel_rotate_token` | 旧 token 立即 401；新 URL/token 可访问 |
| TC-WEB-014 | P1 | 第三方 App 仅调用两个核心 API | 按 API_DOC 示例请求 | 可完成监控读取与一键加速，响应自洽 |

## 3. 特权服务与协议

| ID | 优先级 | 前置 | 步骤 | 预期 |
|----|--------|------|------|------|
| TC-SVC-001 | P0 | 安装服务 | 调用 `health` | 返回协议版本、能力列表、服务版本 |
| TC-SVC-002 | P0 | 协议编解码 | 跑 protocol 单测 | 非法版本/未知字段/越界任务 ID/非法事件均拒绝（13 项） |
| TC-SVC-003 | P0 | 任务隔离 | 不同用户/会话提交 boost | 任务仅返回给 owner；boost 仅作用于请求者 SID/会话 |
| TC-SVC-004 | P1 | boost 任务 | 提交默认/预览/选定 PID 清理 | 状态机/事件序号/结果校验通过；不触碰真实系统（fake 单测） |
| TC-SVC-005 | P1 | 优化规则 | 解析/校验/备份/恢复单测 | 仅允许低风险 HKLM 规则；HKCU/越界拒绝；备份可恢复 |
| TC-SVC-006 | P1 | 真实服务未安装/不可用 | 客户端调用 | UI/命令返回明确错误并优雅降级 |

## 4. 继承模块与门禁

| ID | 优先级 | 用例 |
|----|--------|------|
| TC-CORE-001 | P0 | `pnpm test` 全部 Vitest 通过（含清理/分析/应用/隐私/系统设置/监控服务测试） |
| TC-CORE-002 | P0 | `cargo test -p mangodisk-core --lib` 通过（清理规则/重复文件/空间分析/boost/AI 等） |
| TC-CORE-003 | P0 | `pnpm check:identity` 产品身份一致 |
| TC-CORE-004 | P0 | `pnpm check:i18n` 11 locale 键一致且无重复键 |
| TC-CORE-005 | P0 | `pnpm check:rule-sources` 通过（当前 372 个规则源文件） |
| TC-CORE-006 | P1 | AI 签名向量 golden 与反馈流响应头测试通过（release/debug 均通过） |
| TC-CORE-007 | P1 | `pnpm build:frontend` chunk 预算通过（70 JS chunk + 11 locale） |

## 5. 安装、升级与发布

| ID | 优先级 | 前置 | 步骤 | 预期 |
|----|--------|------|------|------|
| TC-OPS-001 | P0 | 完整构建环境 | `pnpm tauri:build:x64` 或 `pnpm tauri:build:arm64` | 分别生成 `KMaster Windows Manager_1.0.0_{x64,arm64}-setup.exe`；记录大小/SHA-256 |
| TC-OPS-002 | P1 | 已有旧版本安装 | 运行新安装包 | 检测原安装目录、跳过旧卸载页、原地更新 runtime、保留数据（待干净环境手工验证） |
| TC-OPS-003 | P1 | 全新机器 | 运行安装包 | 默认 `%APPDATA%\kmaster-windows-manager` 安装；管理员权限；服务注册（待手工验证） |
| TC-OPS-004 | P1 | 安装后 | 启动应用/检查服务/日志 | 主程序可启动；服务存在；日志路径可写；无崩溃 |
| TC-OPS-005 | P0 | 发布 | 本地复制 `dist-installer/`、上传 Release | 本地/远端大小与 SHA-256 一致；Release 说明含最新变更 |
| TC-OPS-006 | P1 | 未配置证书 | 构建 | 明确记录未签名限制；不得宣称已签名或自动更新可用 |
| TC-OPS-007 | P1 | 卸载 | 运行卸载程序 | 移除程序/服务/快捷方式；用户数据保留/按选择处理（待手工验证） |
| TC-OPS-008 | P0 | ARM64 Windows + 工具链 | `pnpm tauri build --target aarch64-pc-windows-msvc --no-bundle` | 原生 ARM64 构建通过；MakeAppx 使用 ARM64/可用 SDK 工具；产物为 ARM64 |
| TC-OPS-009 | P0 | ARM64 Windows（WebView2 仅注册 WOW6432Node） | 运行 ARM64 安装器 | 不误判 WebView2 缺失、不触发下载；安装与服务注册成功 |
| TC-OPS-010 | P1 | `perMachine` 安装模式 | x64/ARM64 安装器 | 默认目录均为 `$PROGRAMFILES64`（Program Files），不因 RunningX64=false 落到 x86 目录 |
| TC-OPS-011 | P1 | ARM64 Windows | 分别运行原生 ARM64 与 x64 安装包 | 原生 ARM64：任务栏 XAML 匹配 ARM64 Explorer；x64：降级 free-gap；CPU 温度均安全返回不支持 |

## 6. 文档与台账

| ID | 优先级 | 用例 |
|----|--------|------|
| TC-DOC-001 | P0 | `docs/` 全套文档存在且相互链接有效；更新记录与当前状态一致 |
| TC-DOC-002 | P0 | `.dev` 六索引、计划树、任务状态、变更日志与文档索引同步 |
| TC-DOC-003 | P0 | `node plugins/project-ledger/scripts/ledger.mjs validate --project .` 通过；意图/进展台账、任务树、来源文档一致 |
