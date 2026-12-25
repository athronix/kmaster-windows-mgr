# CL-026 测试计划

## 自动化测试

### Core（Rust）

- 启动项智能推荐（`startup::recommendation` 单测，对齐前端 `startup-smart-recommendation.test.ts`）：
  - 禁用已启用、可管理的启动文件夹/计划任务/高级自动运行用户项；
  - 保留服务、注册表启动、系统作用域、systemManaged、trust=system、受保护分组；
  - 保留安全/杀毒、输入法、驱动、Windows/System32 路径目标；
  - 跳过已禁用项与受保护分组；识别更新相关项。
- 启动项卡片统计：enabled/disabled/leftover/total/recommendedDisableCount 与前端 `startupStats` 一致（含 removableOrphan、missingTarget 手工清理项、macOS 过期登录记录）。
- 清理推荐规则（`cleanup::recommendation` 单测）：推荐且可选的规则入选；未推荐/不可选/零字节排除；截断源按规则总量；完整源按可选源之和并遵循 project+requiresClose 语义。

### 宿主（Rust）

- 扫描排除项解析（`services::scan_exclusions` 单测）：
  - 缺失键 → 空排除；v2/v3 过滤 `cleanup` 作用域路径与名称排除项；
  - 非 cleanup 作用域忽略；非法 schemaVersion/条目/超限 → 返回错误（fail-closed）。
- 智能加速服务纯逻辑/状态转换单测：进度计算、总体状态判定、结果汇总（totalItems、分项字段）、JSON 序列化 camelCase。
- Web 路由/健康检查：现有 `web_panel` 单测通过；新增路由与 405/409 错误格式的代码路径通过编译与定向测试（路由集成测试以函数级覆盖）。

### 前端

- `overview-service` 服务单测：4 个方法绑定到注册的 Tauri 命令名。
- `smart-boost-store` 单测：运行调用 `smartBoostRun`、轮询 `smartBoostStatus` 更新进度、结果字段映射、取消调用 `smartBoostCancel`、失败/忙状态处理。
- 既有 Vitest 全量与 `vue-tsc`/ESLint/Prettier/i18n 门禁。

## 命令验证

```sh
cargo fmt --all -- --check
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib startup::recommendation
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib cleanup::recommendation
cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib
pnpm test
pnpm check:frontend
```

## 验收与限制

- 真机交互式一键加速（含 UAC 清理助手与真实系统启动项变更）无法在自动化环境完整端到端执行；以 Core/服务层单测、现有安全路径复用与前端定向测试验证，真实 UAC/系统级变更在测试报告中如实登记为未验证范围。
- 未默认 push，未默认构建/发布新安装包（除非用户在验证后明确要求）。
