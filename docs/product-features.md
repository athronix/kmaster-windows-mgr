# 虚拟机管家 产品功能详细说明

- 版本：v1.0
- 更新：2026-12-22

> 说明：除标注“本项目改造”的模块外，其余功能继承上游 KMaster/MangoDisk 3.0.1，详细操作可参考上游文档 <https://mangodisk.app/zh/docs>；本文件列出本仓库当前基线中的功能全貌与关键行为。

## 1. 存储空间模块（继承上游，品牌与 Windows 适配）

### 1.1 深度清理
- 按分类扫描系统/用户缓存、应用缓存、浏览器数据、开发工具/Xcode 缓存、容器缓存、项目构建产物、AI 工具缓存与本地模型等。
- 内置 372 个清理规则源文件，经 `scripts/check-rule-sources.mjs` 校验；规则声明在 core 资源目录，文案在 locale。
- 支持智能推荐与逐项确认，清理前展示预计释放空间；执行后产生操作历史。
- AI 模型（Ollama、LM Studio、Hugging Face、ComfyUI 等）需手动选择，删除后需重新下载。

### 1.2 大文件清理
- 扫描并排序大文件，支持筛选与定位到文件管理器。

### 1.3 重复文件清理
- 按内容精确识别重复文件（`duplicates` 域），智能选择每组至少保留一份。
- 领域约束：相似图片属于未来独立相似性域，不得混入精确重复语义。

### 1.4 磁盘空间分析
- 支持矩形图/旭日图、层级控制、目录与文件列表钻取。
- 支持扫描记录与两次扫描对比（空间变化），以及 JSON 导出、排除项配置。
- 可选卷范围、Windows 绑定挂载与隐私/清理边界在 core 中处理。

## 2. 隐私与安全（继承上游）

- 隐私清理：浏览记录、搜索记录、Cookie、最近使用项目、剪贴板等；支持隐私/系统痕迹分类与安全确认。
- 清理前预览、执行校验与失败回滚语义沿用上游；隐私执行在 Windows 使用受控临时 profile/原生实现并由测试夹具验证。

## 3. 系统工具（继承上游 + 本项目强化）

### 3.1 应用卸载与残留清理
- 位于“软件管理”页第 4 个标签页（应用市场、应用分类、应用更新为暂未开放占位）。
- 进入页面无有效缓存时自动扫描；扫描结果持久化缓存 1 天，卸载、记录移除、重新扫描等行为更新缓存。
- 扫描已安装应用、关联进程与残留目录/注册表项；支持批量卸载计划、预检、取消、部分结果与历史。
- 对可能包含个人文件的内容谨慎处理。

### 3.2 启动项管理
- 管理当前用户/系统启动项，可禁用/恢复；保留备份值 `KMasterStartupRestoreV1`。
- 打开系统启动工具受控枚举（`open_windows_startup_tool`）。

### 3.3 系统优化
- 上游系统设置优化目录 + 本项目新增**受控特权优化规则**（CL-010）：
  - 规则文件：`src-tauri/crates/kmastermgr-core/rules/optimization/rules.toml`；
  - 仅允许低风险 HKLM 根路径（`HKCU` 禁止）；
  - 当前规则：`boot-optimize-enable`、`clear-pagefile-at-shutdown`、`wait-to-kill-service-timeout`；
  - 流程：预览 → 备份 → 应用 → 校验 → 恢复（备份位于 `%ProgramData%\KMaster\optimization-backup.json`）。
- 前端通过任务中心（`md-task-center.vue`）查看特权任务进度与结果。

### 3.4 系统维护
- Windows 系统维护任务目录（网络/搜索/系统修复等）；任务执行与恢复语义沿用上游。

### 3.5 Windows 右键菜单（继承上游）
- 查看/禁用/恢复/删除可管理菜单项；支持添加复制路径、打开终端等常用操作。

## 4. 系统监控与活动记录（继承上游 + 本项目扩展）

- 实时监控 CPU/GPU/内存/网络/磁盘与趋势；支持温度、功耗、电池、磁盘健康等。
- 托盘/任务栏/悬浮窗可自定义显示内容与外观（Windows 托盘仅保留虚拟机管家品牌图标，不再生成指标托盘图标；悬浮品牌图标直接打开托盘弹窗）。
- 操作历史记录清理/系统调整结果。
- 本项目新增 `ResidentState` 监控快照投影，供一键加速与 Web API 调用：
  - CPU 百分比；
  - 内存百分比、总量/已用/空闲字节；
  - 系统盘百分比、总量/已用/可用字节；
  - 网络上下行速率（字节/秒）与网卡名；
  - 风险等级（CPU/内存/磁盘按阈值映射）。

## 5. AI 解读（继承上游）

- 支持官方服务与自定义兼容提供方；官方模式使用 HMAC 签名元数据与配额；自定义模式支持自定义 endpoint/headers/模型。
- 功能覆盖深度清理、隐私、启动项、系统优化、系统维护条目解释；AI 结果不直接具有操作执行权。

## 5.1 UI 导航与桌面悬浮加速球（CL-019）

- 一级导航：我的电脑、清理加速、系统工具、AI管家（暂未开放占位）、软件管理、设置中心；操作历史保留底部入口。
- 清理加速与系统工具使用页面内标签栏汇聚原有功能页面，原有确认、执行、扫描与结果流程保持不变。
- 桌面悬浮加速球使用独立透明置顶窗口（`boost-ball`），整球可拖动；右键原生菜单提供打开主界面、设置、隐藏悬浮球；设置中心提供“隐藏桌面悬浮加速球”开关（默认显示，可重新显示）。
- 托盘弹窗、AI 解读、风险标签、鼠标提示等未设计交互保留现状或仅做主题适配。

## 5.2 高保真设计对齐与智能清理（CL-020）

- 我的电脑按高保真 01.1 布局重排为顶部加速主视觉 + 设备状态/设备信息/启动项/磁盘空间 2×2 卡片，并支持 01.2~01.5 的加速进行中/完成状态。
- 顶部“一键加速”执行并行智能加速工作流：并行执行内存清理、C 盘深度清理（安全推荐规则）与启动项清理（智能推荐安全方案），支持取消、进度与分项结果；启动项预检会话过期时自动刷新并重试。悬浮球双击内存占用环仅调用安全内存整理（`releaseMemory`），不触发磁盘/启动项清理。
- 桌面悬浮球按 06.* 设计实现 56×280 深色竖版组件（盾牌、内存占比环、上下行速率、CPU/温度、火箭点火动效与整理浮层）；CPU 温度在无可用传感器时显示“—”。
- 系统工具顶部标签直接显示待应用/分类数量，移除重复的第二行分类筛选栏。
- 内存清理页按 02.1 设计重构为摘要条 + 进程列表/开关 + 底栏清理方案（智能清理/同时清理高占用进程/用户自定义）；移除 W 入口；应用卸载缓存与原有安全确认流程保留。
- 启动项清理改为草稿模式：底栏提供“保持当前选择”（系统现状）和“智能推荐”（仅禁用智能推荐规则命中的纯用户应用启动项）两个预置清理方案；手动改动与两套预置集合不同时，方案下拉自动增加并选中“自定义”，改回一致集合后自定义消失；有待应用启动项时在清理加速与系统工具标签栏显示“待应用启动配置项”标签，点击进入待应用列表并按禁用/启用分批应用更改。
- 深度清理确认框打开时自动预选阻塞清理的运行中应用，默认按钮为“关闭 N 个应用并继续”；结果存在失败项时提供“重新清理未完成项”。非提权进程的标准深度清理通过既有受控高权限执行助手运行（首次触发 UAC 授权；已在管理员进程内或用户拒绝授权时按既有本地流程执行），保留 Core 的路径安全、排除、取消与验证边界。
- 软件管理标签栏不再显示“应用市场、分类和更新暂未开放”提示。

## 6. 一键加速（本项目核心新增）

### 6.1 策略与阈值（`rules/boost/policy.toml`）
- 风险阈值：CPU 70/85、内存 70/85、C盘 80/90（黄/红，百分比）。
- 内存整理：白名单（`lsass.exe`、`svchost.exe`、`alg.exe`、`explorer.exe`、`winlogon.exe`）与内核排除进程；最小工作集 20 MB，最多 200 进程，超时 10 秒，不跳过前台。
- 可选进程清理：最小工作集 100 MB，最多 40 进程，超时 10 秒，跳过前台；`never_kill` 保护系统关键进程及 `kmaster.exe`/`kmasterprivileged.exe`。

### 6.2 执行语义
- 默认计划仅 `memoryRelease`，通过 `EmptyWorkingSet` 类内存工作集整理实现；不会强制杀进程，也不保证 CPU 百分比下降。
- `processCleanup=true` 为高级可选项，必须显式确认；仅作用于当前用户会话/属主进程（特权服务路径按请求者 SID/会话隔离）。
- 串行互斥（全局执行锁），重复触发返回 `busy`。
- 结果 `BoostOutcome`：`schemaVersion`、`status`（completed/partial/failed/busy/unsupported）、`steps[]`（id/kind/status/observedReductionBytes/processedCount/durationMs）、`totalObservedReductionBytes`、`memory`、`durationMs`。
- 扩展响应 `BoostRunResponse`：在 `BoostOutcome` 字段基础上附加 `monitor`（操作后/响应时刻最新监控快照，不可用为 `null`）。

### 6.3 入口与反馈
- GUI 侧边栏加速卡；Web 面板加速卡。
- 点击飞机按钮播放发射动画；完成后显示结果摘要与释放 MB/进程数/耗时，并刷新指标。
- 结果与最近结果可通过 Web API `/api/v1/boost/last` 或本地 `boost_last_result` 查询。

## 7. 局域网 Web 面板与开放 API（本项目新增）

- 启用方式：GUI `W` 按钮；LAN 模式绑定主私有 IP，默认端口 `47810`；默认关闭。
- 访问 URL：`http://{ip}:{port}/?token={token}`；页面从查询参数读取 token，无输入框。
- 静态资源：`/`、`/index.html`、`/kmaster.png`、`/favicon.ico`。
- API（均需 Bearer token）：
  - `GET /api/v1/health`：服务与能力清单；
  - `GET /api/v1/monitor/snapshot`：实时资源快照；
  - `GET /api/v1/boost/config`：策略/阈值/能力；
  - `GET /api/v1/boost/plan`：默认加速计划；
  - `POST /api/v1/boost/run`：执行加速并返回清理效果、耗时与 `monitor`；
  - `GET /api/v1/boost/last`：最近结果 + 当前 `monitor`，无则 `null`。
- 本地等价 API：Tauri 命令 `boost_monitor_snapshot`、`boost_plan`、`boost_run`、`boost_last_result`、`web_panel_status`、`web_panel_set_enabled`、`web_panel_rotate_token`。
- 错误格式：`{"error":{"code":"...","message":"..."}}`；常见 401/400/404/405/500。

## 8. 特权服务与任务框架（本项目新增，CL-001 ~ CL-010）

- 服务 `KMasterPrivileged` 以 LocalSystem 运行，仅本地命名管道通信，不监听网络。
- 安装路径：`C:\Program Files\KMasterPrivileged\KMasterPrivileged.exe`；由安装器 helper 注册/迁移。
- 协议 v2：
  - 4 字节小端长度前缀 + UTF-8 JSON，单帧上限 64 KiB，`deny_unknown_fields`；
  - 操作：`health`、`cpuTemperature`、`taskList`、`taskStatus`、`taskResult`、`taskCancel`、`taskSubmit`；
  - 任务状态：queued/running/completed/partial/failed/cancelled；最多 64 任务、每任务 256 事件；
  - 结果类型：`CpuTemperature`、`Boost`、`BoostPreview`、`Operation`、`Optimization`。
- 身份与隔离：从管道客户端 PID 解析 SID/会话/路径；任务按 owner 隔离；boost 仅作用于请求者 SID 与会话中的进程。
- 回滚与降级：服务不可用/协议不兼容时 UI 明示并优雅降级。

## 9. 安装、升级与交付（本项目改造）

- NSIS 安装包（Windows x64 / ARM64 双架构），安装模式 `currentUser`，多语言安装器（16 种 UI 语言）。
- 旧版本检测：读取注册表产品键默认值与卸载项 `InstallLocation`，确认 `KmasterMgr.exe` 存在后进入 `UpdateMode`，原目录覆盖 runtime、跳过旧卸载页并保留数据。
- 全新安装默认目录：`%APPDATA%\kmaster-windows-manager`；安装时调用 helper 注册服务。
- 发布产物：`dist-installer/KmasterMgr-1.0.0-x64-setup.exe`、`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（本地副本）与 GitHub Release 资产；SHA-256 记录于测试报告/变更日志。

## 10. 日志、数据与隐私

- 主应用日志：`%LOCALAPPDATA%\tech.sanway.kmaster\logs\KMaster.log`（按大小轮转）。
- 优化备份：`%ProgramData%\KMaster\optimization-backup.json`。
- Web token 仅存内存，不落盘；日志不得记录 token/凭据/文档内容。
- 清理规则、加速策略、优化规则与 UI 本地化解耦。
