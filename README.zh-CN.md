<h1 align="center">
  <img src="public/kmaster.png" width="44" alt="虚拟机管家 应用图标"> 虚拟机管家（KmasterMgr）
</h1>

<p align="center">面向 Windows 的磁盘清理、空间分析、系统优化与实时资源监控桌面工具</p>

<p align="center">
  <b>当前版本：v1.1.1</b> · Windows ARM64（未签名内部构建）· Tauri 2 + Rust + Vue 3
</p>

> 当前版本的完整产品文档、使用手册与测试文档见 [`docs/README.md`](docs/README.md)。本文是项目总览与快速入口；历史英文/多语言 README 可能滞后，以本文件与 `docs/` 为准。

## 这是什么

虚拟机管家（英文名 **KmasterMgr**，包标识 `tech.sanway.kmaster`）是基于 MangoDisk / KMaster 3.0.1（GPL-3.0-only）改造的 Windows 桌面工具，由晟为数科（深圳）科技有限公司 / Sanway Tech Ltd. 维护。应用使用 Rust Core 负责文件系统访问、扫描、清理、启动项、监控与高权限任务边界，Vue 3 前端只负责用户交互与展示。

核心目标：

- **安全清理**：扫描默认只读，清理前展示预览与确认，执行后验证并写入操作历史；保护路径、系统关键进程与用户数据。
- **一目了然**：CPU、GPU、内存、网络、磁盘与温度/功耗/电池/磁盘健康等实时状态，支持托盘弹窗、任务栏显示、桌面悬浮窗与桌面悬浮加速球。
- **Windows 体验**：启动项清理支持预置方案与“待应用启动配置项”；深度清理支持关闭阻塞应用与受控高权限清理助手；软件卸载支持自动扫描与残留清理。
- **可验证交付**：前端 Vitest、Rust 单元/协议测试、静态门禁、ARM64 NSIS 安装包与 GitHub/Gitee Release 资产均记录大小与 SHA-256。

## 自 v1.0.1 以来的更新（v1.1.0 / v1.1.1）

### 1. 概览常驻服务 API（CL-026）

- **一键智能加速 API**：`overview_smart_boost_run` / `overview_smart_boost_status` / `overview_smart_boost_cancel`（Tauri）与 `POST /api/v1/overview/smart-boost/run`、`GET /api/v1/overview/smart-boost/status`、`POST /api/v1/overview/smart-boost/cancel`（Web HTTP）。
  - 固定执行“智能推荐”安全方案：并行内存整理 + C 盘深度清理智能推荐 + 启动项智能推荐清理；
  - 支持进度轮询、取消与分项结果（`memory`/`deepCleanup`/`startup` 与总项数）；运行中再次调用返回 HTTP 409 `operation_busy` / Tauri `operationBusy`；
  - 深度清理读取 `scanExclusionPreferences` 的 `cleanup` 作用域，偏好损坏时 fail-closed；Windows 非管理员优先走既有高权限清理助手，失败回退 Core；旧 `/api/v1/boost/*` 契约保持不变。
- **“我的电脑”4 卡片聚合 API**：`overview_get_cards`（Tauri）与 `GET /api/v1/overview/cards`（Web HTTP）。
  - 一次返回 `deviceStatus`、`deviceInfo`、`startup`（总数/已启用/已禁用/残留/推荐禁用数/catalog 元信息）、`diskSpace`（系统卷/全部卷）；
  - 缺失值为 `null`，不伪造 0；启动项统计复用 30 秒内缓存，否则只读扫描并在冲突/失败时安全回退；旧 `/api/v1/overview` 保持兼容。
- **实现落地**：Core 新增 Rust 侧启动项智能推荐/卡片统计与清理推荐规则（与前端语义一致，含单测）；`smart-boost-store` 与“我的电脑”页面改由新常驻 API 驱动；前端新增 `OverviewService` 与模型类型。

### 2. API Server 配置中心化与 Token 展示（CL-027）

- **自动监听与默认值**：API Server 随应用启动自动监听；无已保存配置时默认绑定本机第一块已连接物理以太网卡的 IPv4 地址（无可用网卡回退 `127.0.0.1`）、端口 `8765`；配置持久化在应用数据目录 `api-server.json`（`schemaVersion: 2`，`bindIp`/`port`/`tokenMode`/`customToken`，兼容读取 v1）。
- **设置中心“API 服务”**：可配置绑定 IP（IPv4/IPv6 字面量）与端口（1–65535），点击“应用配置”后**立即热切换监听，无需重启应用**；绑定失败（如端口占用）或持久化失败时回滚保留旧监听并给出本地化错误提示；旧 `web_panel_set_enabled` 保持兼容。
- **Token 获取与轮换**：设置中心同组展示并支持复制“访问地址”（`http://{bindIp}:{port}/?token=<token>`）与当前“访问令牌”；支持默认长期有效的自定义令牌（可在设置中心替换）或切换为每次启动随机生成的动态令牌，“轮换令牌”按当前模式替换并持久化自定义令牌或轮换内存动态令牌，旧 token 立即失效；日志不记录令牌。
- **文档与版本**：版本升至 `1.1.0`（后续 v1.1.1 发布 CL-030）；同步更新 API/Web/接口/架构/产品/使用/部署/测试文档与 11 种语言文案；自 v1.0.1 起新增上述 API 与配置能力，其他功能保持 v1.0.1 行为。

### 3. API 默认网卡地址与自定义/动态令牌（CL-030）

- **默认绑定第一以太网卡 IP**：无已保存配置时，API Server 默认绑定本机第一块已连接物理以太网卡的 IPv4 地址（例如本机 `172.16.100.2`），设置中心“API 服务”的默认绑定 IP 同步显示该地址；无可用以太网卡/读取失败时回退 `127.0.0.1`。
- **自定义/动态令牌**：默认使用长期有效的自定义令牌（内置默认自定义令牌，可在设置中心替换为新的自定义令牌），也支持切换为每次启动随机生成的动态令牌；两种模式下当前访问令牌都会在设置中心显示并提供复制。
- **持久化与兼容**：`api-server.json` 升级为 `schemaVersion: 2`（`bindIp`/`port`/`tokenMode`/`customToken`），兼容读取 v1 配置并默认使用自定义令牌；令牌配置保存失败时不改变当前令牌；日志不记录令牌。v1.1.1 发布包已包含 CL-030，v1.1.0 为上一版本。

## 功能总览

### 我的电脑与一键智能加速

- 顶部电脑加速主视觉：显示可加速项数量、预计释放内存与磁盘空间，提供一键加速、进行中进度与取消、完成摘要。
- 一键智能加速并行执行三项：内存清理（安全内存工作集整理）、C 盘深度清理（智能推荐安全规则）、启动项清理（智能推荐安全方案，仅禁用纯用户应用启动项，保留系统/安全/输入法/驱动/注册表等受保护项）。页面与 `overview_smart_boost_*` 常驻 API 共用同一安全流程与结果语义。
- 设备状态卡片：CPU、GPU、内存、CPU 温度、当前网速（上/下行）、磁盘读写。
- 设备信息卡片：设备名称、CPU、内存、GPU、系统版本与架构、运行时间，可一键复制。
- 启动项卡片：启动项总数、已启用/已禁用/残留项统计。
- 磁盘空间卡片：系统盘使用率、进度条、已用/可用/总容量，可进入空间分析。
- 4 个卡片数据也可通过 `overview_get_cards` / `GET /api/v1/overview/cards` 一次获取。

### 清理加速

- **内存清理**：摘要显示内存占用与可释放估算；进程列表展示内存占用、清理建议与开关；清理方案包含“智能清理”“同时清理高占用进程”“用户自定义”。当前应用、文件资源管理器与系统进程始终保留；所选进程先请求正常退出，再整理内存工作集。
- **深度清理**：按系统缓存、浏览器数据、开发工具、项目构建产物、AI 工具与本地模型等分类扫描（372 个规则源文件，规则声明式 TOML，文案多语言）。支持选择清理来源、权限/读取受限提示、AI 解读与操作历史。确认框打开时默认预选阻塞清理的运行中应用，标题为“需要关闭运行中的应用”，主按钮显示“关闭 N 个应用并继续”；结果存在失败项时提供“重新清理未完成项”。普通权限进程的标准深度清理通过受控高权限执行助手运行（首次触发一次 Windows UAC 授权；已提权进程直接本地执行；启动前取消授权或启动失败回退本地；启动后失败不重试，避免重复删除）。
- **大文件清理**：按最小文件大小、位置与文件类型筛选，扫描并排序大文件，支持定位文件与批量彻底删除（删除前确认，受保护/无法访问的文件自动跳过）。
- **重复文件清理**：按文件内容精确识别重复项（不使用文件名猜测，不混入相似图片语义）；智能选择每组至少保留一份，支持保留规则（路径最短/文件名最短/最早修改/最近修改）、受保护位置保护与批量删除确认。
- **磁盘空间分析**：矩形图 / 旭日图切换、层级深度调整、目录钻取与文件列表、大小/占比排序、选择并彻底删除、导出分析结果（格式/深度/条目上限可调）、重新扫描与扫描排除。
- **隐私数据清理**：覆盖浏览器活动/账户状态、应用活动、系统活动等分类；支持时间范围（最近 1 小时/今天/最近 7 天/全部时间）、来源与 Profile 选择、智能推荐/全部/手动选择、权限受限提示、清理确认与执行结果。
- **启动项清理**：管理启动文件夹、计划任务、注册表启动、服务、高级自动运行、商店应用任务等来源；支持全部/已启用/已禁用/残留项筛选、显示系统项、详情/复制/定位、查看配置与备份恢复（备份值 `KMasterStartupRestoreV1`）。底栏清理方案提供“保持当前选择”（系统现状）与“智能推荐”（仅禁用纯用户应用的启动文件夹、计划任务、高级自动运行及更新相关项，保留系统服务、安全防护、输入法、驱动、系统计划任务、注册表启动等）；手动调整开关与预设集合不同时自动出现并选中“自定义”，改回一致集合后“自定义”消失。存在待改动时，清理加速与系统工具标签栏动态显示“待应用启动配置项”标签页（带数量），进入待应用视图查看待启用/待停用项并按禁用/启用分批应用更改；启动项 catalog 会话过期会自动刷新重试一次。

### 系统工具

- **系统优化**：顶部标签栏包含“待应用更改配置项”、性能响应、效率体验、隐私与干扰、存储维护、游戏体验、外观偏好，并直接显示对应数量；提供保持当前设置、智能推荐、性能优先、隐私优先、自定义方案。扫描只读；应用前展示风险/高影响确认（智能推荐不会自动选择高影响项），支持管理员授权取消的已变更提示、重新检查与“恢复优化前设置”。另有受控特权优化规则（仅低风险 HKLM 白名单，备份位于 `%ProgramData%\KMaster\optimization-backup.json`）。
- **系统维护**：包含系统修复、网络维护、搜索与界面等分类；扫描只读，执行前确认与管理员授权提示，支持进度/步骤/耗时显示、取消等待、停止、重试、需重新检查提示与诊断错误信息（如工具不可用、权限不足、超时等）。

### 软件管理

- 标签页包含应用市场、应用分类、应用更新、**应用卸载**；应用市场/分类/更新为暂未开放占位，标签栏不再显示“应用市场、分类和更新暂未开放”提示。
- 应用卸载在无有效缓存时自动扫描，缓存有效期 1 天；卸载、记录移除、重新扫描等行为更新缓存。
- 支持搜索、按卸载状态筛选、按名称/状态/大小排序、查看应用与组件详情、定位文件、选择并批量卸载；卸载前预检应用是否变化、需要时先关闭运行中的应用、管理员授权提示（取消授权不会删除应用）；支持部分完成/失败结果与操作历史，以及已卸载应用残留扫描与彻底删除。

### 桌面悬浮加速球

- 独立透明置顶窗口（`boost-ball`），按高保真设计为 56×280 深色竖版胶囊：盾牌拖拽、内存占比环、下载/上传速率、CPU 占用与温度、火箭点火动效与整理浮层。
- 整球可按住拖动；双击内存占用环仅执行安全内存释放（`releaseMemory`），不触发磁盘/启动项清理；右键原生菜单可打开主界面、进入设置或隐藏悬浮球。
- 设置中心提供“隐藏桌面悬浮加速球”开关（隐藏后仍可重新显示）以及悬浮窗外观/行为设置：布局（横向/纵向）、字号、加粗、分隔线、背景、不透明度、置顶、锁定、贴边吸附、全屏隐藏、鼠标穿透（穿透后可通过托盘菜单关闭）。

### 系统监控、托盘、任务栏与托盘弹窗

- 实时监控 CPU/GPU/内存/网络/磁盘/电池与温度/功耗/风扇/磁盘健康等；不可用/未连接/已过期等状态如实显示占位，不伪造 0。
- **Windows 托盘**：仅保留虚拟机管家品牌图标，不再生成 D / 网络上下行 / M / C 等指标托盘图标；鼠标悬浮品牌图标不显示原生 tooltip 摘要，直接弹出托盘弹窗；左键点击切换弹窗；重复悬浮不会关闭已打开面板；托盘右键菜单提供打开主界面、设置、鼠标穿透开关与退出。
- **托盘弹窗**：包含概览、CPU、GPU、内存、磁盘、网络、电源等标签页（无电池时自动去掉电源页），显示资源详情、趋势、应用资源列表，并提供内存释放按钮与释放设置（自动释放开关、检查间隔、内存阈值、跳过前台应用、排除应用）、打开主界面/设置/退出入口。
- **显示与外观设置**：显示模式（Windows：任务栏/悬浮窗/两者；macOS：菜单栏/悬浮窗/两者；Linux：托盘/悬浮窗/两者）；显示项选择与拖动排序、Logo 开关；颜色提示条件与颜色规则；任务栏对齐方式（自动/靠左/靠右）、显示器选择/识别、紧凑模式、显示背景；GPU/磁盘/网络接口/风扇选择；CPU 温度 Windows 温度服务/驱动管理与安全降级（当前 ARM64 虚拟机无传感器时显示“—”）。
- Windows 任务栏布局空间不足、不受支持或 Explorer 未就绪时使用安全降级状态（不再产生指标托盘图标），可通过品牌托盘弹窗查看监控。

### 设置中心、AI、历史与反馈

- **设置中心**：界面语言（11 种语言）、显示主题（亮色/暗色/跟随系统）、主题颜色（经典/暖灰）、隐藏桌面悬浮加速球、开机启动、文件夹右键菜单集成（“使用 虚拟机管家 分析空间”）、**API 服务（默认以太网卡绑定 IP/端口、令牌模式与自定义令牌、访问地址/访问令牌展示复制、轮换令牌）**、系统状态/悬浮窗/任务栏显示配置、扫描排除、AI 功能开关与配置、忽略清理读取失败提示、完全磁盘访问权限引导、诊断日志文件夹、问题反馈、关于/版本/软件更新/项目链接/第三方许可证。
- **AI管家与 AI 解读**：左侧 AI管家 导航为暂未开放占位；AI 解读集成在深度清理、启动项、系统优化/维护等条目旁，支持官方免费服务与 OpenAI 兼容自定义服务（Base URL、模型、API Key、自定义请求头、推理模式、温度/Max Tokens），可停止生成并反馈评价；AI 仅提供解释，不直接获得执行权限，发送条目名称/用途/完整路径而不发送文件内容。
- **任务中心与操作历史**：任务中心显示特权服务任务状态（排队中/执行中/已完成/部分完成/失败/已取消），可刷新与取消；操作历史记录清理、隐私清理、大文件/重复文件/空间分析删除、应用卸载、启动项修改、系统优化等结果、预计/实际释放空间、成功/失败明细与筛选，支持清空确认。
- **通知与反馈**：后台更新检查在设置中心显示提示，关于对话框支持检查更新、下载/安装/重启（需签名/更新配置）；问题反馈可导出诊断日志归档（注意个人路径）；日志路径 `%LOCALAPPDATA%\tech.sanway.kmaster\logs\KmasterMgr.log`（按大小轮转，不含 token/密码/文档内容）。

### 局域网 Web 面板与开放 API

- 常驻 API Server 随应用启动自动监听；无配置时默认绑定本机第一块以太网卡 IPv4（例如 `172.16.100.2`，无可用网卡回退 `127.0.0.1`）与端口 `8765`；可在 **设置中心 → API 服务** 配置绑定 IP/端口，保存后**立即生效、无需重启**（绑定失败会回滚旧监听），配置持久化到 `api-server.json`（`schemaVersion: 2`）。
- 访问 URL 为 `http://{ip}:{port}/?token={token}`，页面无令牌输入框，从 URL 读取 token；当前界面已移除内存清理页的 `W` 快捷入口，旧接口 `web_panel_set_enabled` 仍保持兼容。设置中心“API 服务”可选择自定义令牌（默认长期有效，可替换）或动态令牌（每次启动随机生成、仅保存在进程内存），两种模式下当前访问地址与令牌均可查看/复制；点击“轮换令牌”旧 token 立即失效。
- 主要接口（除静态页外均需 `Authorization: Bearer <token>`）：
  - `GET /api/v1/health`：服务与能力清单；
  - `GET /api/v1/overview/cards`：我的电脑 4 卡片聚合（设备状态/设备信息/启动项统计/磁盘空间）；
  - `POST /api/v1/overview/smart-boost/run`、`GET /api/v1/overview/smart-boost/status`、`POST /api/v1/overview/smart-boost/cancel`：一键智能加速（进度/取消/分项结果）；
  - `GET /api/v1/overview`：旧概览契约（含清理历史，保持兼容）；
  - `GET /api/v1/monitor/snapshot`、`GET /api/v1/boost/config`、`GET /api/v1/boost/plan`、`POST /api/v1/boost/run`、`GET /api/v1/boost/last`：监控与旧版 boost 加速。
- PowerShell 测试示例（token 必须加引号）：

```powershell
$BASE = "http://172.16.100.2:8765"   # 按实际绑定 IP/端口替换
$TOKEN = "从设置中心复制的访问令牌"
curl.exe -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/health"
curl.exe -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/overview/cards"
curl.exe -X POST -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/overview/smart-boost/run"
```

- 错误格式 `{"error":{"code":"...","message":"..."}}`；常见 `400 invalid_request`、`401 unauthorized`、`404 not_found`、`405 method_not_allowed`、`409 operation_busy`、`500 overview.unavailable/boost.unavailable/monitor.unavailable`。完整字段与示例见 [Web API 文档](docs/web-api.md) / [API 文档](docs/api/API_DOC.md)。
- 安全建议：默认绑定本机第一块以太网卡 IPv4，请仅在可信私有网络使用并配置 Windows 防火墙，不要映射到公网；HTTP 不带 TLS；自定义令牌以明文保存在应用数据目录 `api-server.json`，动态令牌仅存进程内存，日志均不记录令牌，泄露后请立即轮换。

### Windows 右键菜单与 Explorer 集成

- 设置中心“文件夹右键菜单”开关可在文件夹右键菜单中显示“使用 虚拟机管家 分析空间”，从菜单触发后会在主窗口中排队/打开空间分析；开关失败可重试并查看日志。
- 系统优化中提供 Windows Explorer 相关选项（例如使用经典右键菜单、移除“投射到设备”等），需按风险提示逐项确认。

### CLI

仓库保留独立命令行工具 `kmaster`（crate `kmastermgr-cli`），与桌面应用共享 Core 清理引擎：

```sh
# 扫描并显示可清理内容，不修改任何文件
kmaster clean

# 使用与桌面应用一致的智能推荐执行清理
kmaster clean --apply

# 预览所有可选内容但不删除
kmaster clean --apply --selection all --dry-run

# 机器可读 JSON 输出
kmaster clean --format json --no-progress
```

非交互环境执行清理需显式传入 `--yes`；完整选项见 `kmaster clean --help`。CLI 需从源码构建：`pnpm cli:build`（产物位于 Cargo 目标目录）。

## 安全与数据边界

> [!IMPORTANT]
> 清理、彻底删除、卸载和系统优化可能不可恢复。执行前请确认所选项目并备份重要数据。

- 扫描默认只读；交互式清理/删除/卸载/系统修改前显示预览或确认；永久删除不可撤销。
- 清理规则与系统优化规则声明在 Core 资源目录；清理执行受受保护路径、排除项、reparse point/链接策略、取消与验证边界约束。
- 高权限操作：`KMasterPrivileged` Windows 服务仅通过本地命名管道通信，使用协议 v2（长度前缀 JSON 帧、能力白名单、任务隔离）；当前注册能力为 `cpuTemperature`、`boost`、`optimization`。深度清理使用受控 elevation broker 启动一次性高权限清理助手（摘要/nonce 校验、取消与父进程存活检测、Core 清理流程）；取消 UAC 或启动前失败会安全回退本地流程。
- 启动项关闭只影响以后自动启动，不会停止当前运行中的程序或服务；部分服务可能受系统权限限制无法更改。
- 不可用指标显示 `—`/`--`/`null`，不伪造 0；观测释放量为系统级前后采样差值，不代表逐进程精确相加。
- 日志不记录 token、密码或文档内容；原始机器日志与私有数据不提交仓库。

## 下载与安装

### 最新版本 v1.1.1

- GitHub Release：<https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.1.1>
- Gitee Release：<https://gitee.com/sanway-tech/KmasterMgr/releases/tag/v1.1.1>
- Gitee 公开镜像仓库：<https://gitee.com/sanway-tech/KmasterMgr>（仅源码、文档与 `release/`）
- 资产：`KmasterMgr-1.1.1-arm64-setup.exe`（Windows ARM64，内部未签名构建）
- 大小：18,854,016 字节
- SHA-256：`D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`
- 本地副本：`dist-installer/KmasterMgr-1.1.1-arm64-setup.exe`
- 本版本在 v1.1.0 基础上包含 CL-030：API Server 默认绑定本机第一块以太网卡 IPv4（无可用网卡回退 `127.0.0.1`）并在设置中心默认配置显示、默认自定义令牌（可替换/轮换）与动态令牌切换、访问令牌展示复制、`api-server.json` schemaVersion 2 兼容 v1；继续包含 CL-026 概览常驻服务 API 与 CL-027 API Server 配置/令牌展示。
- 未构建 x64 原生安装包；安装包与二进制均为 `NotSigned`，Windows 可能提示未知发布者，请先核对 SHA-256。
- 上一版本：v1.1.0（<https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.1.0>，`KmasterMgr-1.1.0-arm64-setup.exe` 18,822,550 字节，SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`）；更早版本 v1.0.1 见 <https://github.com/athronix/kmaster-windows-mgr/releases/tag/v1.0.1>。

### 安装步骤

1. 下载对应架构安装包（当前发布 ARM64 原生包）。
2. 运行安装程序，按提示完成安装（默认当前用户安装目录 `%APPDATA%\kmaster-windows-manager`）；注册 `KMasterPrivileged` 服务需要管理员权限。
3. 已有旧版本时安装器会检测原安装目录并原地更新，保留历史数据并跳过旧卸载页。
4. 启动 `KmasterMgr.exe`。主窗口左侧为一级导航（我的电脑、清理加速、系统工具、AI管家、软件管理、设置中心），底部为任务中心、操作历史与收起/展开侧边栏。
5. 按需在“设置中心”配置语言、主题、开机启动、API 服务、扫描排除、显示项与托盘/任务栏/悬浮窗行为。

### 系统要求

- Windows 10 / 11（Windows 11 ARM64 为当前验证环境，Build 26200）。
- WebView2 Runtime ≥ 111。
- 需要管理员权限的功能：服务注册、部分系统优化/维护项、启动项/服务修改、深度清理 UAC 助手等。
- 当前 ARM64 虚拟机/无温度传感器环境无法读取真实 CPU 温度，界面显示“—”；需受支持的硬件并在设置中启用 Windows 温度能力。

## 文档导航

| 文档 | 内容 |
|------|------|
| [文档中心](docs/README.md) | 文档总索引、版本与约束 |
| [产品功能详细说明](docs/product-features.md) | 全部功能模块、行为、限制与使用流程（含 v1.0.1 以来更新） |
| [产品使用手册](docs/user-guide.md) | 安装、界面、逐页操作、设置、托盘/悬浮球、Web/API、FAQ |
| [产品需求文档（PRD）](docs/product-requirements.md) | 产品目标、范围、需求与验收标准 |
| [产品设计文档](docs/product-design.md) | 信息架构、交互设计、状态与视觉规范 |
| [技术架构](docs/architecture.md) / [技术实现](docs/technical-implementation.md) | 分层、模块边界、关键实现 |
| [测试方案](docs/test-plan.md) | 测试策略、分层、环境、门禁与退出准则 |
| [测试点](docs/test-points.md) | 全产品测试点清单与优先级 |
| [测试用例](docs/test-cases.md) | 可执行测试用例与验收判据 |
| [产品测试说明](docs/product-testing.md) | 产品验收、发布前检查、回归与缺陷分级 |
| [测试报告](docs/test-report.md) | 最新验证结果、ARM64 安装包大小与 SHA-256、限制 |
| [部署运维文档](docs/deployment-operations.md) | 构建、打包、发布、安装、服务、日志与排障 |
| [Web API 文档](docs/web-api.md) / [API 文档](docs/api/API_DOC.md) | 局域网 API、Tauri 本地 API 与示例 |
| [开发指南](docs/development-guide.md) | 环境、命令、规范与提交流程 |
| [项目移交书](docs/handover.md) | 开发背景、当前状态、后续计划与避坑 |
| [变更记录](.dev/changed-log.md) | CL-001 至今的原子变更记录 |

## 构建与验证

### 环境要求

- Node.js 24 LTS、pnpm 11.13.1、Rust 1.99（`aarch64-pc-windows-msvc` 用于 ARM64）、MSVC 14.44 + Windows SDK 10.0.26100（ARM64 构建使用便携 msvc-kit 与 LLVM `clang-cl`）、NSIS 3.13。
- 低内存/磁盘环境使用 `CARGO_BUILD_JOBS=1/2`；Windows 内部未签名构建需提供占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND`（`["node","-e","0","{file}"]`），仅用于本地验证。

### 常用命令

```sh
pnpm install --frozen-lockfile
pnpm check                 # 规则/身份/语言/样式/架构门禁 + 前端测试/覆盖率/构建 + Rust fmt/clippy/check/test
pnpm test                  # 仅前端 Vitest（当前基线 265 文件 / 2833 用例）
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core

# 前端生产构建（vue-tsc + Vite + chunk 预算校验）
pnpm build:frontend

# ARM64 原生构建与 NSIS 打包（需 ARM64 MSVC/SDK/LLVM/NSIS 环境）
pnpm tauri:build:arm64
```

ARM64 产物使用 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis --config <override.json>` 并将 `target/aarch64-pc-windows-msvc/release/bundle/nsis/KmasterMgr_1.1.1_arm64-setup.exe` 复制到 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe`。更详细的构建环境、发布清单与已知坑见 [部署运维文档](docs/deployment-operations.md) 与 [开发指南](docs/development-guide.md)。

### 已验证状态（v1.1.1）

- 前端：`pnpm test` 265 文件 / 2833 用例通过（CL-026 全量 263/2818；CL-027 新增 2 文件/7 用例；CL-030 修改 API 配置与设置组件测试新增 7 用例）；`pnpm test:coverage` 通过阈值（Statements 87.58%、Branches 85.69%、Functions 92.34%、Lines 89.75%，CL-026 全量；CL-027 定向 19 文件 / 346 用例通过）；ESLint/Prettier/i18n/身份/规则源/样式/架构等门禁与 `pnpm build:frontend` 通过。
- Rust：`cargo fmt --all -- --check`、`cargo clippy -p kmastermgr-core -p kmastermgr --lib --tests -- -D warnings` 通过；`cargo test -p kmastermgr-core --lib` 1049 passed / 132 ignored；`cargo test -p kmastermgr --lib` 395 passed / 5 ignored（CL-030 web_panel 新增 4 项）；协议/服务测试按测试报告记录。
- 构建与发布：ARM64 release/NSIS 构建通过；`KmasterMgr.exe` 46,531,072 字节（版本 1.1.1，SHA-256 `482951151EF88D55DA13DFA6252BEFB00674D2B60E12F670D2A90245A774DF56`）；`KmasterMgr-1.1.1-arm64-setup.exe` 18,854,016 字节，SHA-256 `D1F5502B9078C6A9C00B22D67D929E8C0C3E9A3498ED2FD2C2A54F99DF071A55`（未签名）；GitHub/Gitee Release `v1.1.1` 均已上传该资产，Gitee 公开镜像同步源码/文档/release（tag `v1.1.1`）。
- 运行时：CL-022/CL-023 与 v1.0.1 的 CDP/日志回归见测试报告；CL-026/CL-027/CL-030 的一键智能加速真实桌面执行、真实 UAC 高权限清理、设置中心热切换/端口占用回滚/令牌切换与自定义令牌的真实桌面网络行为待人工验证（详见测试报告的未验证范围）。
- 未验证范围：安装包签名/在线更新签名、真实管理员安装/升级/卸载与服务冒烟、x64 原生构建、真实托盘悬浮人工确认等。

## 许可证与上游

- 本项目基于 MangoDisk 3.0.1 / KMaster（GPL-3.0-only）改造，保留上游版权与许可声明；详细第三方组件见应用“关于 → 第三方许可证”。
- 许可证：[GNU General Public License v3.0](LICENSE)。
- 版权：Copyright © 2026 晟为数科（深圳）科技有限公司（Sanway Tech Ltd.）；上游版权归原项目作者所有。
