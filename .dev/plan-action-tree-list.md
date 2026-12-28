# Plan-Action Tree List

- 项目：KMaster Windows Manager 服务执行框架与 UI 展示框架升级
- 基线：`docs/architecture/service-upgrade.md`
- 模式：sequential，深度左序遍历

## T1 CL-001 调研与总体设计

- `task_uuid`: t-001
- `task_node_id`: T1
- `goal`: 固化服务化升级需求、架构、协议与验收基线
- `status`: completed
- `children`: 无

## T2 CL-002 协议 v2 模型与编解码

- `task_uuid`: t-002
- `task_node_id`: T2
- `goal`: 将 `mangodisk-privileged-protocol` 升级为 schema v2，提供强类型任务/能力/错误模型、64 KiB 帧编解码与单元测试
- `status`: completed
- `children`:
  - T2.1 任务/能力/事件/错误模型与校验
  - T2.2 帧编解码与协议测试

## T3 CL-003 服务端任务执行框架

- `task_uuid`: t-003
- `task_node_id`: T3
- `goal`: 在特权服务中实现 CapabilityRegistry、TaskManager、TaskContext、有界任务/事件缓存、并发组与取消
- `status`: completed
- `children`:
  - T3.1 TaskManager 状态机与有界缓存
  - T3.2 CapabilityRegistry 与 fake 模块测试

## T4 CL-004 服务/客户端 v2 接线

- `task_uuid`: t-004
- `task_node_id`: T4
- `goal`: 将命名管道服务端与客户端切换到协议 v2，兼容原有 Health/CpuTemperature，提供 taskSubmit/taskStatus/taskResult/taskList/taskCancel 与 typed client
- `status`: completed
- `children`:
  - T4.1 服务端 v2 调度接线
  - T4.2 客户端 typed API 与认证保持
  - T4.3 Tauri 宿主任务命令适配

## T5 CL-005 UI typed task client 与结果界面

- `task_uuid`: t-005
- `task_node_id`: T5
- `goal`: 前端新增 typed task client、任务中心/结果模型与可恢复的结果页面，接入现有 boost 能力
- `status`: completed
- `children`:
  - T5.1 typed task client 与错误码映射
  - T5.2 任务中心/结果页组件与 i18n

## T6 CL-006 安装器注册服务与迁移验证

- `task_uuid`: t-006
- `task_node_id`: T6
- `goal`: 安装阶段以受保护目录部署并注册服务，验证升级/回滚/卸载链路并更新文档
- `status`: completed
- `children`:
  - T6.1 NSIS 安装器服务注册与迁移脚本
  - T6.2 构建与验证、发布说明

## T7 CL-007 服务端一键加速与请求者身份授权

- `task_uuid`: t-007
- `task_node_id`: T7
- `goal`: 特权服务注册 Boost 任务能力，按管道客户端 SID/会话执行策略化一键加速，并隔离不同用户任务
- `status`: completed
- `children`:
  - T7.1 请求者身份、任务所有权与平台目标身份
  - T7.2 特权服务 BoostTaskHandler 接线与测试

## T8 CL-008 结构化加速结果与验证

- `task_uuid`: t-008
- `task_node_id`: T8
- `goal`: 扩展加速结果模型，提供整理前后内存/可用内存、步骤统计与验证状态
- `status`: completed
- `children`:
  - T8.1 协议与核心结果模型
  - T8.2 服务/前端结果展示适配

## T9 CL-009 进程清理候选预览与逐项确认

- `task_uuid`: t-009
- `task_node_id`: T9
- `goal`: 进程清理先列出候选及风险，用户确认选定 PID 后执行并二次校验保护名单
- `status`: completed
- `children`:
  - T9.1 候选查询与按 PID 确认执行
  - T9.2 UI/协议适配与测试

## T10 CL-010 可恢复启动项与系统优化规则

- `task_uuid`: t-010
- `task_node_id`: T10
- `goal`: 增加声明式 TOML 优化规则、预览/备份/应用/验证/恢复闭环，并接入服务任务框架
- `status`: completed
- `children`:
  - T10.1 优化规则模型、解析校验与计划生成
  - T10.2 服务能力与恢复验证

## T11 CL-011 安装器旧版本检测与原地升级

- `task_uuid`: t-011
- `task_node_id`: T11
- `goal`: 安装时检测旧版本并默认在原安装目录覆盖更新 runtime，保留历史数据；无旧版本时全新安装
- `status`: completed
- `children`:
  - T11.1 NSIS 旧版本检测与原目录选择
  - T11.2 升级流程跳过卸载并验证安装器构建


## T12 CL-012 Web 一键加速 API 与界面

- `task_uuid`: t-012
- `task_node_id`: T12
- `goal`: 将一键加速的监控、计划、执行、结果和界面能力通过局域网 Web API 与 Web 面板对外提供，体验与桌面 GUI 一致。
- `status`: completed
- `children`:
  - T12.1 Web API 与后端刷新优化
  - T12.2 Web 与 GUI 界面一致性

## T13 CL-013 Web 服务 URL 内嵌令牌与 API 优先面板

- `task_uuid`: t-013
- `task_node_id`: T13
- `goal`: Web 服务访问地址使用 http://{ip}:{port}/?token={{SECRET}}；面板移除令牌输入框仅保留业务体验；监控与按钮能力继续通过现有 HTTP API 供远程 App 自建 UI。
- `status`: completed
- `children`:
  - T13.1 URL 内嵌令牌与面板无令牌输入改造
  - T13.2 API 能力确认与验证

## T14 CL-014 Web 面板直达打开与一键加速发射动画

- `task_uuid`: t-014
- `task_node_id`: T14
- `goal`: 点击 GUI `W` 图标直接打开带令牌 Web 面板 URL；点击小飞机按钮展示发射动画（GUI 与 Web 面板一致）。
- `status`: completed
- `children`:
  - T14.1 GUI W 图标直达打开 Web 面板
  - T14.2 GUI/Web 面板飞机发射动画

## T15 CL-015 一键加速监控与结果 API 完善

- `task_uuid`: t-015
- `task_node_id`: T15
- `goal`: 扩展监控快照与一键加速结果，返回 CPU、内存容量/使用率、C 盘容量与网速上下行数据，并统一 Web API 与本地 Tauri API 供第三方调用。
- `status`: completed
- `children`:
  - T15.1 统一快照模型与本地/Web API 投影
  - T15.2 前端类型、文档与验证

## T16 CL-016 项目文档补全、移交书与台账回填

- `task_uuid`: t-016
- `task_node_id`: T16
- `goal`: 补齐产品需求/设计/功能/架构/实现/测试/使用/部署/API/接口/开发文档，产出项目移交书，并用 session-backfill 同步意图/进展台账与索引。
- `status`: completed
- `children`:
  - T16.1 全套项目文档与文档索引
  - T16.2 项目移交书与经验避坑
  - T16.3 session-backfill 意图/进展台账与文档同步

## T17 CL-017 Windows x64 / ARM64 双架构发布适配

- `task_uuid`: t-017
- `task_node_id`: T17
- `goal`: 使项目可按 `x86_64-pc-windows-msvc` 与 `aarch64-pc-windows-msvc` 双目标构建与发布，修复 ARM64 打包/安装链路中的架构假设，补充构建入口、CI 覆盖与双架构文档。
- `status`: completed
- `children`:
  - T17.1 `explorer/build.rs` MakeAppx 架构选择与 NSIS 安装器 ARM64 兼容
  - T17.2 双架构构建入口、CI `windows-11-arm` 覆盖与文档同步
  - T17.3 静态检查、测试计划与未构建/未安装冒烟限制登记

## T18 ARM64 工具链补齐、全量验证与原生安装包发布

- `task_uuid`: t-018
- `task_node_id`: T18
- `goal`: 补齐本机 ARM64 构建工具链，修复 `pnpm check` 暴露的门禁问题，完成原生 `aarch64-pc-windows-msvc` release 安装包构建、产物校验与发布记录，并如实登记未签名/未管理员安装冒烟等限制。
- `status`: completed
- `children`:
  - T18.1 补齐 pnpm/Rust/MSVC/Windows SDK/clang-cl/NSIS 工具链并修复门禁/格式/Clippy 问题
  - T18.2 执行前端门禁、Rust workspace 检查与全量测试
  - T18.3 ARM64 release helper 与 NSIS 安装包构建、架构/哈希校验、文档索引同步与发布

## T19 合并远端分支 feat/ui-primary-color-004de5

- `task_uuid`: t-019
- `task_node_id`: T19
- `goal`: 将远端分支 `feat/ui-primary-color-004de5`（UI 主题色/概览页/概览 API/特权服务加速路由/产品更名 KmasterMgr 与设计笔记）同步并合并到 `main`，解决与 CL-017 双架构及既有文档的冲突并完成验证。
- `status`: completed
- `children`:
  - T19.1 解决代码与文档合并冲突，保留双架构能力与分支新功能
  - T19.2 同步远端分支最新提交 f94e259d 与 UI 设计笔记，保持项目台账与索引一致
  - T19.3 运行 pnpm check 与 Rust 验证并提交合并结果
  - T19.4 合并 docs/ui-design/高保真 高保真设计导出（a6f48769）并登记文档索引

## T20 CL-019 UI / 导航重构与产品身份命名清理

- `task_uuid`: t-020
- `task_node_id`: T20
- `goal`: 按 UI 设计稿与功能分类导航重构侧边栏/页面标签（我的电脑、清理加速、系统工具、AI管家占位、软件管理、设置中心），新增桌面悬浮加速球与设置开关、应用卸载自动扫描与 1 天缓存，并完成产品身份/包名/文件命名清理。
- `status`: completed
- `children`:
  - T20.1 导航模型、侧边栏、页面标签栏与内存清理/软件管理页面重构
  - T20.2 桌面悬浮加速球窗口、设置开关与样式适配
  - T20.3 应用卸载自动扫描与 1 天缓存持久化
  - T20.4 产品身份与 Mangodisk 命名清理（crate/包/文件/配置）及测试验证
  - T20.5 ARM64 release helper 与 NSIS 安装包构建、架构与 SHA-256 校验
  - T20.6 修复 boost_ball_set_visible UI 线程死锁，重新打包并验证主窗口/托盘数据/退出

## T21 CL-020 高保真设计对齐与智能清理重构

- `task_uuid`: t-021
- `task_node_id`: T21
- `goal`: 按高保真设计严格对齐“我的电脑”、系统工具标签计数、桌面悬浮加速球、内存清理页，并实现一键智能加速并行工作流与启动项智能推荐安全规则。
- `status`: completed
- `children`:
  - T21.1 我的电脑页面 01.1 布局与一键加速前中后状态（01.2~01.5）
  - T21.2 系统工具隐藏第二行标签栏并把数量移入第一行对应标签
  - T21.3 桌面悬浮加速球按 06.* / 加速后设计（56×280 胶囊、盾牌、占比环、速率、CPU/温度、火箭动效与浮层）
  - T21.4 内存清理页按 02.1 设计重构（摘要、进程列表、开关、底栏）
  - T21.5 共享智能加速 store（内存清理 + 深度清理 + 启动项清理并行执行与取消/进度/结果）
  - T21.6 启动项智能推荐安全规则（仅禁用纯用户应用项并保留系统/安全/输入法/驱动/注册表等项）

## T22 CL-021 交互缺陷修复

- `task_uuid`: t-022
- `task_node_id`: T22
- `goal`: 修复一键加速/启动项切换报错、悬浮球整球拖动与右键菜单/隐藏/双击仅内存整理、内存清理方案与开关、移除 W 入口、主题颜色“经典”，并核实 CPU 温度限制。
- `status`: completed
- `children`:
  - T22.1 启动项 catalog 会话过期自动刷新并重试一次（修复 prepare_startup_change InvalidInput）
  - T22.2 悬浮球整球拖动（4px 阈值）、右键原生菜单（打开主界面/设置/隐藏悬浮球）、隐藏持久化与主窗口设置同步、双击内存环仅 releaseMemory
  - T22.3 内存清理页移除 W、清理方案状态机（智能清理/同时清理高占用进程/用户自定义）与开关交互
  - T22.4 主题颜色“经典芒果”全部 locale 改为“经典/Classic”
  - T22.5 CPU 温度采样条件与当前 ARM64 虚拟环境无传感器限制登记
  - T22.6 前端测试/门禁/构建、ARM64 release/NSIS 重建与运行时 CDP 回归


## T23 CL-022 深度清理与启动项清理修复

- `task_uuid`: t-023
- `task_node_id`: T23
- `goal`: 修复深度清理关闭应用提示与权限执行、为启动项清理增加预置方案与“待应用启动配置项”标签页、移除软件管理标签栏提示
- `status`: completed
- `children`:
  - T23.1 启动项草稿状态机/预置方案（保持当前选择/智能推荐/自定义）与单测
  - T23.2 启动项待应用列表、分批应用及清理加速/系统工具动态待应用标签
  - T23.3 深度清理确认框预选阻塞应用、关闭面板标题、结果页重试入口
  - T23.4 高权限清理助手协议/一次性 helper 与 execute_cleanup 接线及 Rust 测试
  - T23.5 软件管理标签栏提示移除、locale 更新、ARM64 打包与运行时 CDP 回归


## T24 CL-023 托盘图标与悬浮弹窗修复

- `task_uuid`: t-024
- `task_node_id`: T24
- `goal`: 去掉 Windows 指标托盘图标，仅保留品牌图标；悬浮品牌图标不显示原生 tooltip，直接显示托盘弹窗；完成版本 1.0.1 打包与发布
- `status`: completed
- `children`:
  - T24.1 `windows_desired` 仅保留品牌图标并更新单测
  - T24.2 移除 Windows 品牌图标 tooltip 与 summary 直写（非 Windows 保留）
  - T24.3 监听品牌图标 `Enter` 异步 `hover_from`，重复悬浮不切换已打开面板
  - T24.4 版本号升级 1.0.1、ARM64 release/NSIS 构建与运行时日志验证（tray_handles=1）
  - T24.5 文档/台账更新、提交 push 与 GitHub Release v1.0.1 发布


## T25 CL-024 全套产品文档与测试文档完善

- `task_uuid`: t-025
- `task_node_id`: T25
- `goal`: 生成/更新完整的 v1.0.1 产品说明（详细功能与使用说明）、产品使用手册、README 与测试文档（测试方案、测试点、测试用例）
- `status`: completed
- `children`:
  - T25.1 重写 README.md 并同步 README.zh-CN.md，其他语言 README 标注以当前文档为准
  - T25.2 完善 docs/product-features.md 与 docs/product-requirements.md/product-design.md 至 v1.0.1
  - T25.3 完善 docs/user-guide.md（安装、逐页操作、悬浮球、托盘/任务栏、设置、AI、FAQ）
  - T25.4 更新 docs/test-plan.md/test-cases.md/product-testing.md，新增 docs/test-points.md
  - T25.5 更新 docs/README.md 与 .dev 索引/状态/台账并验证链接/身份/台账


## T26 CL-025 Gitee 公共镜像仓库发布

- `task_uuid`: t-026
- `task_node_id`: T26
- `goal`: 推送 GitHub main，并创建公开 Gitee 仓库 `sanway-tech/KmasterMgr`，仅发布源码、文档与 release（排除 `.dev`/test 等研发过程文件）
- `status`: completed
- `children`:
  - T26.1 提交并 push GitHub main（文档完善提交）
  - T26.2 生成 Gitee 公开快照（过滤 `.dev`/tests/内部过程文档，加入 release 安装包与 Release Notes）
  - T26.3 创建 public 仓库并推送 main/tag v1.0.1，校验树无禁止路径与文档链接
  - T26.4 创建 Gitee Release v1.0.1 并上传 ARM64 安装包附件

## T27 CL-026 概览常驻服务 API（一键加速 + 四卡片聚合）

- `task_uuid`: t-027
- `task_node_id`: T27
- `goal`: 将“我的电脑/一键加速”按钮能力与其余 4 个卡片数据（设备状态、设备信息、启动项统计、磁盘空间）抽取为基于常驻服务的 2 个 service-api，在 Tauri 命令与内嵌 Web HTTP 同步暴露，前端接入新 API，并完成测试、验证与小版本提交
- `status`: completed
- `children`:
  - T27.1 调研现状、API 契约与 CL-026 文档（INVESTIGATION / TECHNICAL-SOLUTION / TEST-PLAN）
  - T27.2 Core 规则：启动项智能推荐/卡片统计、清理推荐规则选择、启动项缓存会话读取
  - T27.3 宿主服务层：扫描排除项读取（fail-closed）、智能加速并行状态机与取消/进度、卡片聚合与 Tauri 命令
  - T27.4 内嵌 Web HTTP 路由、health 能力与错误码（409 busy）
  - T27.5 前端接入：OverviewService、smart-boost-store、概览页卡片与刷新
  - T27.6 测试、格式化/Clippy/门禁、文档索引/台账同步与小版本提交

## T28 CL-027 API Server 绑定 IP/端口配置中心化与热应用

- `task_uuid`: t-028
- `task_node_id`: T28
- `goal`: 在设置中心配置常驻 API Server 的绑定 IP 与端口（默认 127.0.0.1:8765），持久化到 api-server.json，保存后立即热切换监听（失败回滚旧监听），启动时按配置自动监听；更新文档、索引与测试
- `status`: completed
- `children`:
  - T28.1 `api-server.json` 配置读写/校验与默认值，启动自动监听
  - T28.2 web_panel 监听生命周期改造与 `web_panel_set_config` 热应用/回滚、IPv6 URL
  - T28.3 设置中心“API 服务”分组组件、校验工具、web-panel-service 与 11 语言文案
  - T28.4 前后端测试、构建/静态门禁、文档与索引/台账同步、小版本提交

## T29 CL-029 v1.1.0 发布前文档完善

- `task_uuid`: t-029
- `task_node_id`: T29
- `goal`: 发布前完善产品说明（全部功能与使用说明）、产品使用手册、README 与产品测试文档（测试方案/测试点/测试用例/产品测试说明/测试报告），重点补充自 v1.0.1 以来的 CL-026/CL-027 变化（概览常驻服务 API、API Server 绑定配置热应用与 Token 展示），并同步 .dev 索引与台账
- `status`: completed
- `children`:
  - T29.1 审计 v1.0.1 后新增功能与现有文档差距
  - T29.2 更新 README/README.zh-CN 与产品功能详细说明（含 v1.1.0 变更、使用步骤、API/Token）
  - T29.3 更新产品使用手册（API 服务配置/令牌/curl/排障/数据位置）
  - T29.4 更新测试方案/测试点/测试用例/产品测试说明与测试报告（新增 TC-WEB-010~014）
  - T29.5 文档链接/门禁/台账校验与提交

## T30 CL-030 API 默认网卡地址与自定义/动态令牌

- `task_uuid`: t-030
- `task_node_id`: T30
- `goal`: API Server 默认绑定本地第一块已连接物理以太网卡 IPv4（无可用网卡回退 127.0.0.1）并在设置中心默认配置体现；令牌支持默认自定义令牌（内置默认值、可替换、长期有效）与动态令牌切换，两种模式当前令牌均在设置中心显示复制
- `status`: completed
- `children`:
  - T30.1 调研默认网卡探测与令牌模式/持久化方案
  - T30.2 后端实现默认以太网卡 IP、schemaVersion 2 配置、自定义/动态令牌与命令
  - T30.3 设置中心实现令牌模式/自定义令牌/展示复制/校验与错误提示，同步 11 语言
  - T30.4 补充前后端测试并更新产品/使用/API/测试文档
  - T30.5 门禁、构建与台账校验

## T31 CL-031 v1.1.1 发布与公开镜像同步

- `task_uuid`: t-031
- `task_node_id`: T31
- `goal`: 版本升至 1.1.1，构建 ARM64 未签名安装包，同步产品/技术/API/部署/使用/README/测试文档，提交推送 GitHub 并发布 tag/Release `v1.1.1`，同步源码/文档/release 到公开镜像 `KmasterMgr-public` 并推送 Gitee `sanway-tech/KmasterMgr` tag/Release `v1.1.1`
- `status`: completed
- `children`:
  - T31.1 版本号与锁文件升级、文档同步与 CL-031 变更记录
  - T31.2 ARM64 v1.1.1 构建与安装包哈希记录
  - T31.3 GitHub main/tag/Release v1.1.1 发布
  - T31.4 Gitee 公开镜像快照、tag/Release v1.1.1 发布
  - T31.5 远端与文档/台账校验
