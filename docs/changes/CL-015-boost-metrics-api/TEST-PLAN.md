# CL-015 测试方案

## 自动化验证

- `cargo test -p mangodisk-core --lib boost`：加速模型与计划/执行测试。
- `cargo test -p mangodisk --lib commands::boost`：共享监控快照映射与容量/网速字段测试。
- `cargo test -p mangodisk --lib web_panel`：Web 面板既有 URL 令牌测试。
- `pnpm build:frontend`：`vue-tsc --build --force`、Vite 构建与产物校验。
- `pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources`。

## 手工/接口验证

- 本地调用 `boost_monitor_snapshot`：返回 CPU/内存百分比、内存总量/已用/空闲、系统盘总量/已用/可用、网速上下行与网卡名。
- 远程 `GET /api/v1/monitor/snapshot`（Bearer token）：字段与本地调用一致；无 token 返回 401。
- 远程 `POST /api/v1/boost/run`：返回 `steps`、`totalObservedReductionBytes`、`memory`、`durationMs` 和 `monitor` 使用情况快照。
- 本地 `boost_run`：返回与 Web 相同结构的 `BoostRunResponse`。
- `GET /api/v1/boost/last` 与 `boost_last_result`：未执行返回 `null`，执行后返回最近结果与当前 `monitor`。
- 不可采样字段（如断开网络）返回 `null`，不伪造 0。

## 安全约束

- 所有 Web API 继续要求 `Authorization: Bearer <token>`。
- 不改变加速白名单、保护进程与确认语义。

## 验证记录

- `cargo test --release -p mangodisk-core --lib boost`：12 passed。
- `cargo test --release -p mangodisk --lib commands::boost`：1 passed（内存容量、系统盘容量、网速上下行与网卡名映射）。
- `cargo test --release -p mangodisk --lib web_panel`：1 passed。
- `pnpm build:frontend`、`pnpm check:i18n`、`pnpm check:identity`、`pnpm check:rule-sources` 通过。
- 说明：release 测试编译时补充了既有 debug-only feedback 测试的 `cfg(debug_assertions)` 门控。未在发布安装包中执行真实 API 冒烟。
