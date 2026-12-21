# CL-012 技术方案：一键加速 Web API / Web 服务与 Web UI 体验对齐

## 1. Web API / Web 服务扩展

在 `src-tauri/src/web_panel/mod.rs` 保持现有鉴权与路由风格，新增：

- `GET /api/v1/boost/config`
  返回 `BoostConfigResponse`：
  - `thresholds`: CPU/内存/磁盘的黄/红阈值（来自 `boost_policy()`）
  - `memory`: 最小工作集 MB、最大进程数、超时秒数、是否跳过前台、保护名单
  - `processCleanup`: 最小工作集 MB、最大进程数、超时秒数、是否跳过前台、禁止结束名单
  - `defaults`: `{ memoryRelease: true, processCleanup: false }`
- 静态资源：`GET /kmaster.png` 返回嵌入的 `public/kmaster.png`，供 Web UI 标题/图标使用；`GET /favicon.ico` 返回 `src-tauri/icons/icon.ico`。
- `/api/v1/health` 增加 `apiVersion: "v1"`、`capabilities.canConfigureBoost` 与 `endpoints` 列表，便于远程客户端发现服务。
- `/api/v1/boost/run` 保持现有请求/响应协议，支持 `{ memoryRelease, processCleanup }`，执行完成后调用 `resident.wake()` 并在响应后由 Web UI 延迟刷新快照。
- 错误响应保持 `{ error: { code, message } }`。

## 2. Web UI 与 GUI 对齐

更新 `src-tauri/src/web_panel/panel.html`：

- 页面视觉沿用 Sanway 蓝 `#3871ff`、浅灰 `#f2f2f2`、白色卡片、8px 圆角。
- 指标区复刻 GUI Boost Strip：
  - 3 个指标块，默认灰底、底部 3px 状态色条（绿/黄/红/未知），显示标签与等宽数字百分比。
  - 指标块 hover title 使用与 GUI 相同的等级文案（正常/偏高/过高/未知）。
  - 使用内联 SVG 小飞机图标（与 GUI `md-boost-strip.vue` 完全相同的 path），圆形主色按钮。
  - 高级进程清理复选框 + 行内确认框（不是 `window.confirm`），与 GUI 文案一致。
  - 加速结果展示状态、观测释放 MB、结束进程数、耗时；失败/忙碌/不支持状态映射为中文文案。
  - 页面加载时读取 `GET /api/v1/boost/last`，刷新后展示上次结果；加速完成后延迟 900ms 再刷新一次监控快照。
  - 页面保留 Pairing Token 输入，Token 保存到 `sessionStorage`；未连接时展示明确提示。
- 保留响应式布局，适配手机/平板浏览器访问。

## 3. GUI 体验同步修复

- `src/lib/services/boost/boost-service.ts` 已含 `totalObservedReductionBytes`，无需改接口。
- `src/components/boost/md-boost-strip.vue`：
  - 完成后根据 `outcome.totalObservedReductionBytes` 拼接“已释放 X MB”文案。
  - 新增调用 `monitoring_refresh` / 延迟 900ms 刷新快照，让用户看到指标更新；同时保持 2 秒轮询。
- 在 11 个 `src/locales/*.json` 的 `boost.result` 中新增 `freed` 键（中文：“已释放 {mb} MB”，其他语言对应英文文案）。

## 4. 文档

新增 `docs/web-api.md`，描述 Web API / Web 服务启动方式、鉴权、端点、请求响应示例与安全边界。

## 5. 安全边界

- 复用既有 Bearer Token 与私有局域网绑定；不新增远程公网暴露。
- 进程清理仍为可选，Web UI 行内确认后才发送 `processCleanup: true`。
- 静态资源仅提供公开品牌图标，不暴露本地路径或敏感文件。