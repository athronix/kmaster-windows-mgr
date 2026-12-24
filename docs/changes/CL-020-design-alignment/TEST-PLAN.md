# CL-020 测试计划与结果

## 1. 自动化检查

- 新增单元测试并通过：`src/lib/utils/startup/startup-smart-recommendation.test.ts`（启动项智能推荐禁用/保留/系统项/安全输入法驱动/更新项）、`src/pages/memory-cleanup/memory-cleanup-view.test.ts`（内存清理行分类排序）、`src/lib/utils/system-resources/memory-release-estimate.test.ts`（内存释放估算）。
- `pnpm test`：257 个测试文件 / 2791 个用例全部通过（2026-12-24）。
- `pnpm exec vitest run --coverage`：257 文件 / 2791 用例通过；覆盖率阈值通过（Statements 86.01%、Branches 83.81%、Functions 91.71%、Lines 88.01%）。
- 静态门禁：`check:source-architecture`、`check:i18n`（11 locale 全覆盖且无未使用 key）、`check:style-system`、`check:source-language`、`check:generated-ui`、`check:identity`、`check:rule-sources`、ESLint、Prettier 全部通过。
- `pnpm build:frontend`：vue-tsc 与 Vite 构建通过，`check-build-output` 验证 85 个 JS chunk / 11 个 locale chunk；按实测大小更新 locale 预算 override。
- Rust：`cargo fmt --all -- --check` 通过；ARM64 `cargo build --release` 与 NSIS 打包通过（见产物）。

## 2. 运行时验证（本地 ARM64 release exe + WebView2 DevTools）

- 我的电脑：按 01.1 渲染顶部加速主视觉（火箭主视觉遮罩过渡、发现项/预计释放/三项范围/一键加速按钮）与 2×2 卡片（设备状态、设备信息含设备名称/双列、启动项总数环与图例、磁盘空间使用率/进度条/三列容量）；后台清理与启动项扫描完成后可加速数量与预计释放更新。
- 系统工具：顶部 10 个标签显示对应数量（待应用 0、系统修复 7、网络维护 2、搜索与界面 2、性能响应 15、效率体验 39、隐私与干扰 56、存储维护 6、游戏体验 16、外观偏好 13），第二行分类筛选栏不再显示。
- 内存清理：02.1 摘要条（内存占用/说明/智能清理推荐/W 入口）、表头、说明条与底栏（已选择数量与预计释放/清理方案/立即清理）渲染正常；通过直接读取运行中应用内存列表展示进程行，开关与分类建议正常。
- 桌面悬浮加速球：56×280 深色竖版组件渲染正常（盾牌拖拽区、内存占比环、下载/上传速率、CPU 标签/占比、温度），本地截图与设计 06.2/06.6 一致；CSS min-width 重置修复了加速球被裁切的问题。
- 启动项页：顶部显示“智能推荐清理（N）”按钮；当前宿主扫描结果推荐 1 项用户启动项（启动文件夹），保留服务/注册表/系统任务等受保护项。

## 3. 产物与限制

- ARM64 未签名安装包（2026-12-24 CL-020 重建）：`dist-installer/KmasterMgr-1.0.0-arm64-setup.exe`（2026-12-24 CL-020 重建），18,657,210 字节，SHA-256 `399A77FB30423C37AFE080DFF5A8834E908742539ED462BA8B287B38C7F4B790`；`KmasterMgr.exe` 45,924,864 字节（ARM64）；安装包与二进制未签名（NotSigned）
- 说明：一键加速的端到端执行会修改宿主清理/启动项配置，本轮只验证了布局、数据加载与扫描结果，未在验证机上触发真实清理执行；Rust 全量 clippy/test 未在本轮重新执行（本轮 Rust 改动仅为 boost ball 窗口尺寸/展开命令，release 编译与 fmt 通过）。
- 未执行签名、管理员安装/升级/卸载、x64 原生构建与真实桌面人工交互冒烟（悬浮球拖拽/透明浮层/火箭动画点击）。
