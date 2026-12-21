# CL-012 测试方案

## 自动化验证

- Rust 编译检查：`CARGO_BUILD_JOBS=1 RUSTFLAGS='-C debuginfo=0' cargo check --manifest-path src-tauri/Cargo.toml -p mangodisk --lib`。
- Web API 路由测试：对 HTTP 解析/配置响应/静态资源路由增加可测试的纯函数断言（如响应结构、状态码映射）。
- 前端类型检查：`pnpm exec vue-tsc --noEmit`。
- 前端测试：`pnpm exec vitest run src/lib/services/boost src/lib/services/web-panel`，确保现有 boost/web panel 服务测试通过。
- Locale 同步检查：脚本检查 11 个 locale JSON 均包含 `boost.result.freed` 等新增 key。

## 手工冒烟关注点

1. 启动 GUI，点击小飞机后结果消息显示“加速完成 · 已释放 X MB”，监控卡片在刷新后更新。
2. 点击 W 开启局域网面板，浏览器打开 `http://<ip>:47810/`，输入 Token 连接。
3. Web UI 显示与 GUI 一致的三指标卡片、SVG 小飞机按钮、高级进程清理复选框与行内确认框。
4. Web UI 点击加速后显示释放 MB、结束进程数、耗时，并刷新指标。
5. 使用 curl 调用 `/api/v1/boost/config`、`/api/v1/monitor/snapshot`、`/api/v1/boost/run` 验证 Bearer 鉴权与 JSON 结构。
6. 进程清理默认关闭；仅在选择复选框并点击行内确认后才发送 `processCleanup: true`。
## 验证结果（2026-12-21）

- ue-tsc --noEmit 通过。
- cargo check -p mangodisk --lib 通过。
- 任务服务 Vitest 4 项通过。
- pnpm check:i18n 通过，192 条清理规则翻译完整。
- pnpm check:identity 通过。
- pnpm check:rule-sources 通过，372 个规则源文件校验通过。
- 未执行局域网 Web 面板真实访问、服务端与 Web 端联调冒烟。
