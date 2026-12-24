# CL-021 测试计划

## 自动化
- `pnpm test` 全量用例（含 startup-store 会话重试、memory-cleanup-scheme/page 组件测试、i18n 测试）。
- 静态门禁：i18n/style/架构/源语言/生成 UI 边界/ESLint/Prettier。
- `pnpm build:frontend`（含 vue-tsc 与构建产物预算检查）。
- Rust：`cargo fmt --all -- --check`、ARM64 release/NSIS 构建。

## 运行时
- 一键加速（概览）无“请检查所选项目”错误；启动项开关在会话过期后自动刷新并成功应用。
- 悬浮球整球拖动、右键原生菜单（打开主界面/设置/隐藏）、“隐藏悬浮球”持久化并在主窗口设置中同步；双击内存占用环仅进行安全内存整理。
- 内存清理无 W 图标；开关点击更新选中数量；方案切换 smart/processCleanup/custom 与进度联动。
- 设置中心主题颜色显示“经典”。

## 结果

- 前端测试：`pnpm test` 259 个文件 / 2798 个用例全部通过（新增启动项过期会话重试、内存清理方案纯函数与页面开关/方案组件测试）；`pnpm test:coverage` 通过阈值（Statements 85.95%、Branches 83.81%、Functions 91.51%、Lines 87.97%）。
- 静态门禁：`pnpm check:i18n`、`check:style-system`、`check:source-language`、`check:source-architecture`、`check:generated-ui`、`check:identity`、`check:rule-sources`、ESLint（`--max-warnings 0`）、Prettier `--check` 全部通过。
- 构建：`pnpm build:frontend` 通过（vue-tsc + Vite + 81 JS chunks / 11 locale chunks；按实测更新 locale chunk 预算）；`cargo fmt --all -- --check` 通过；ARM64 release/NSIS 构建通过。
- 安装包：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`，18,666,621 字节，SHA-256 `A5A44A0CCE85F295FC94ACD86A2208060F593148D5BE87C33C789980361E3C04`；`KmasterMgr.exe` 46,030,336 字节（ARM64，未签名）。
- 运行时（本地 ARM64 release exe + WebView2 CDP）：
  - 内存清理页无 W 图标；点击进程开关后 `aria-checked` 与已选择数量更新并自动切到“用户自定义”；方案下拉选项为“智能清理/同时清理高占用进程”，选择“同时清理高占用进程”预选 4 个高占用可清理进程；手动关闭一个开关后自动选中“用户自定义”；再选“智能清理”清空进程选择（仅保留安全内存整理 1 项）。
  - 启动项页点击开关后日志记录 `startup_change_prepared` / `startup_change_execution_started`（未出现 `startup catalog session has expired` 或 `InvalidInput`），随后进入正常管理员授权流程。
  - 设置中心主题颜色显示“经典”，不再出现“经典芒果”。
  - 悬浮球内存环双击仅触发 `memory_release_finished status=Completed`（日志记录释放约 202.94 MB），显示“仅进行安全的内存整理/内存整理完成”浮层，未触发磁盘/启动项任务。
  - 悬浮球右键触发原生菜单（日志 `boost_ball_menu_open locale=zh-CN`）；隐藏动作事件路径将 `hideFloatingBoostBall=true` 写入设置并隐藏窗口，主窗口设置开关同步为开启；在设置中关闭该开关后悬浮球重新显示且设置持久化恢复为 false。
  - CPU 温度在本机 ARM64 虚拟机（StratoVirt 虚拟 CPU、无 PawnIO/服务、WMI 热区不可用）仍显示“—”，属硬件/能力限制；未伪造温度值。
- 限制：未在真实桌面逐项点击原生右键菜单的“打开主界面/设置”项（已验证菜单打开与隐藏动作事件路径）；未触发“我的电脑”一键加速的完整清理执行（会修改宿主清理与启动项状态），其启动项任务复用已验证的自动重扫重试逻辑；未执行签名、管理员安装/升级/卸载与 x64 构建。
