# CL-020 技术方案

## 1. 概览页面（我的电脑）

- 重写 `src/pages/overview/index.vue`：hero（accel idle/running/completed 三态）+ 设备状态/设备信息/启动项/磁盘空间 2×2 卡片，移除旧清理记录卡与 `overview-history` 模块。
- 主视觉使用 `src/assets/images/overview-boost-hero.png`；指标条、启动项图例、boost 按钮颜色使用 `base-tokens.css` 中新增的设计语义 token。
- 设备状态展示 CPU/GPU/内存/温度及进度条、当前网速（下载/上传）、磁盘读写（读取/写入）；设备信息双列排布并保留复制设备信息；启动项展示总数环与已启用/已禁用/残留项；磁盘空间展示本地磁盘名称、系统盘标签、使用率、进度条与已用/可用/总容量，跳转空间分析。
- 进入页面后台触发清理扫描与启动项扫描以填充可加速项数量；不阻塞首屏。

## 2. 一键智能加速（共享工作流）

- 新增 `src/stores/smart-boost-store.ts`：
  - `run()` 通过 `Promise.allSettled` 并行执行：
    1. 内存清理：`ResidentService.releaseMemory()`；
    2. 深度清理：复用/执行标准清理扫描，按 `recommendedSelected` 重置智能推荐选中项（清空手动选择），调用 `cleanupStore.execute(false)`；
    3. 启动项清理：复用/执行启动项扫描，按智能推荐规则选择待禁用项，调用 `startupStore.prepareChange(ids,'disabled')` 与 `executeChange`。
  - 维护平滑进度（上限 94%，完成置 100%）、取消标志与最终分项结果（内存/深度项数与释放字节、启动项变更数、总项数）。
  - `cancel()` 调用当前进行中的清理扫描/执行取消与启动项扫描/变更取消。
- 概览与悬浮球共用该 store；完成后刷新托盘读数与磁盘容量。
- 待禁用规则：`src/lib/utils/startup/startup-smart-recommendation.ts`，仅选择来源为 `startupFolder`/`scheduledTask`/`advancedAutoRun`、状态 enabled、可切换且非系统/受保护的项；保留 systemItem、allUsers/machine/system scope、trust system、Windows 目录目标以及安全防护/输入法/驱动等关键词项。启动项页面新增“智能推荐清理（N）”操作按钮复用同一规则。

## 3. 系统工具标签计数

- `MdPageTabs` 支持可选 `count` 并在标签内显示。
- `MdSystemToolsTabs` 读取系统优化 store（pending 变更数/分类可用项数）与系统维护 store（分类项目数）生成每个顶部标签计数；挂载时按需触发两个 store 扫描。
- 移除 `system-optimization` 与 `system-maintenance` 页面第二行 `MdResultFilterToolbar/MdCategoryFilter`，由顶部标签直接控制分类；优化页待应用摘要按钮同步切换顶部标签类别。

## 4. 内存清理页面

- 新增 `memory-cleanup-view.ts` 将运行中的应用内存列表分类为当前应用/系统进程/高占用后台/后台进程并排序。
- 重写页面为设计 02.1 结构：摘要条（占用率、说明、智能推荐标签、保留 Web 面板快捷入口）、表头、进程行（名称/内存/建议/开关）、说明条、底栏（已选择数量与预计释放、清理方案选择、立即清理）。
- 勾选开关仅允许可退出应用；立即清理先向所选应用发送正常退出请求，再执行内存整理，完成后刷新读数并提示。
- 预计释放使用 `estimateMemoryReclaimableBytes` 的保守 20% 内存估算 + 所选应用内存占用。

## 5. 桌面悬浮加速球

- `src-tauri/src/resident/boost_ball.rs` 窗口尺寸改为 `56×280`，右侧边距 34px，垂直居中。
- 新增 `boost_ball_set_expanded` 命令：显示浮层时临时加宽 268px 并保持右边缘不变，收起时恢复并右移；注册于 `lib.rs` 与前端 `BoostBallService.setExpanded`。
- 重写 `src/pages/boost-ball/index.vue`：按设计尺寸定位盾牌拖拽区、内存占比环、下载/上传速率、CPU 标签/占比/温度；使用 `boost-ball-rocket.gif` 点火动效与左侧加速中/完成浮层；点击球体调用共享智能加速，完成后显示清理结果并可打开主界面。
- 新增 `md-boost-shield-icon.vue` 复用设计矢量盾牌。

## 6. 验证

- 新增单测：`startup-smart-recommendation.test.ts`、`memory-cleanup-view.test.ts`、`memory-release-estimate.test.ts`。
- 前端：`pnpm check:frontend`；Rust：fmt/clippy/check/测试；桌面打包后做界面与悬浮球运行时冒烟（如环境允许）。
