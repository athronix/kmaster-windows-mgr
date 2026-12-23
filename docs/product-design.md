# 虚拟机管家 产品设计文档

- 版本：v1.0
- 更新：2026-12-22

## 1. 产品形态

- **桌面应用**：Tauri 2 + WebView2（Windows），主窗口 + 系统托盘 + 可选桌面悬浮窗/任务栏监控。
- **后台能力**：桌面常驻采样器（`ResidentState`）提供 CPU/内存/磁盘/网络等读数；`KMasterPrivileged` Windows 服务提供受控高权限任务。
- **远程形态**：内置 HTTP Web 面板（同机/局域网），可由浏览器或第三方 App 调用 API。
- **CLI**：`kmaster`（内部 crate `kmastermgr-cli`，随仓库保留）。

## 2. 视觉与品牌

- 品牌中文名：虚拟机管家；英文：KmasterMgr。UI 标题固定使用「虚拟机管家」，产品/包名使用 `KmasterMgr`（npm 包名 `kmastermgr`）。技术标识 `tech.sanway.kmaster`、`KMasterPrivileged`、`KMasterExplorer` 与 CLI `kmaster` 保持不变以兼容已有安装与数据。
- 主色：Sanway 蓝 `#3871ff`（深色 `#2459d9`，浅底 `#e6eeff`）；背景灰白 `#f2f2f2` / `#f7f8fa`。
- 指标等级色：正常绿 `#22a06b`、偏高黄 `#e2a400`、过高红 `#d93025`、未知灰 `#9aa0a6`。
- 图标：`public/kmaster.png`、`src-tauri/icons/*`；安装器位图位于 `src-tauri/icons/nsis`。
- 设计令牌与组件样式由 `scripts/check-style-system.mjs` 校验；图标由 `scripts/generate-resident-icons.mjs` 等生成。

## 3. 信息架构（桌面主窗口）

左侧边栏分组：

1. **存储空间**：深度清理、大文件清理、重复文件清理、磁盘空间分析。
2. **隐私与安全**：隐私清理。
3. **系统工具**：应用卸载、启动项管理、系统优化、系统维护。
4. **侧边栏底部**：
   - 一键加速卡（`md-boost-strip.vue`）：CPU/内存/C盘三个指标瓦片、飞机一键加速按钮、`W` Web 面板按钮、高级清理勾选、确认区、结果反馈。
   - 任务中心（`md-task-center.vue`）：特权任务状态/结果。
   - 操作历史、设置、收起侧边栏。

右侧主内容区由 `md-app-shell.vue` 按 `PageId` 切换页面；窗口标题栏使用自定义 overlay 样式。

## 4. 一键加速交互设计

### 4.1 指标瓦片

- 显示 CPU、内存、C盘百分比；按等级显示底部色条与提示文本（正常/偏高/过高/未知）。
- 2 秒周期刷新；加速完成后立即用响应中的 `monitor` 刷新，并延迟再次刷新。
- 值为空或非法时显示 `--`，不伪造 0。

### 4.2 飞机按钮与发射动画

- 圆形主色按钮内为飞机图标。
- 点击后进入发射动画（GUI 与 Web 面板一致）：
  - 飞机向右上方加速抬升并缩小淡出；
  - 按钮外围扩散光圈脉冲；
  - 执行期间循环播放，结束后短暂保留再停止；
  - `prefers-reduced-motion` 下关闭动画。
- 执行中按钮禁用并标记 `aria-busy`，防止重复触发；高级清理勾选时先展示确认区。

### 4.3 结果反馈

- 成功：`加速完成 · 已释放 X.X MB · 已结束 N 个进程`（按实际字段拼接，0 进程不显示）。
- 失败/忙碌/不支持：对应本地化结果文案。
- Web 面板结果区另起一行显示 `耗时：N ms`；GUI 将耗时作为后续展示扩展点（核心数据已在 `durationMs` 返回）。

## 5. `W` Web 面板按钮设计

- 按钮标识 `W`，当前开启时高亮为主色实心。
- 点击行为：
  1. 若 Web 面板未启用，调用 `web_panel_set_enabled(enabled=true, lan=true)` 启动 LAN HTTP 服务；
  2. 若已启用且有 `accessUrl`，直接复用；
  3. 通过 `LinkService.open(accessUrl)` 用系统默认浏览器打开 `http://{ip}:{port}/?token={token}`；
  4. 失败时在加速区显示失败提示。
- 桌面端仍展示完整访问 URL 文本（可选中复制），但点击已无需手动复制。

## 6. Web 面板界面设计

- 单页嵌入式 HTML（`src-tauri/src/web_panel/panel.html`），不依赖构建产物。
- 结构：
  - 顶栏：产品图标、名称、“Web 面板 · 远程加速”副标题；
  - 加速卡：CPU/内存/C盘指标、飞机按钮（带发射动画）、高级进程清理复选框；
  - 确认区（仅勾选高级清理时出现）：警告与“确认清理/取消”；
  - 提示文案与结果区；
  - 错误区（如缺少令牌、API 错误）。
- **不显示**令牌输入框或连接按钮；令牌仅从 `location.search` 的 `token` 查询参数读取。
- 无令牌访问显示“请使用带令牌的访问地址”且不轮询。
- 使用周期轮询 `monitor/snapshot`（2 秒），执行加速后立即用 `monitor` 刷新并延迟刷新。

## 7. 状态与反馈规范

| 状态 | 呈现 |
|------|------|
| 加载/未知 | `--`，等级 `unknown` |
| 执行中 | 按钮禁用、`aria-busy=true`、发射动画、Web 提示“正在加速中，请稍候” |
| 完成 | 结果摘要 + 立即/延迟刷新指标 |
| 忙碌/不支持/失败 | 结构化状态文案；不抛出未处理异常 |
| API 鉴权失败 | HTTP 401 + `{error:{code:"unauthorized"}}` |
| 监控不可用 | HTTP 500 `monitor.unavailable` 或 `monitor: null` |

## 8. 无障碍与本地化

- 按钮具备 `title`/`aria-label`；确认区 `role=alertdialog`；结果区 `aria-live=polite`。
- 动画尊重 `prefers-reduced-motion`。
- 前端所有用户文案来自 `src/locales/*.json`，11 种语言键集合一致；`pnpm check:i18n` 门禁。
- Web 面板文案为内置中文（与当前远程页面一致），如需多语言可后续接入 locale 资源。

## 9. 响应式与窗口

- 桌面主窗口最小 1000×700；侧边栏展开/收起影响加速卡显示（收起时不渲染加速卡）。
- Web 面板最大宽度 520px，移动端/窄屏自适应单列；桌面浏览器居中卡片式布局。
