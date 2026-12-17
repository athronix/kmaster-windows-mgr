# CL-010 可恢复启动项与系统优化规则：调研

## 目标

在特权服务内提供可恢复、可验证的声明式系统优化能力，避免用户态直接写 HKLM，也避免任何不可回滚的优化动作。

## 现状

- 协议 v2 已支持 `CapabilityRequest` 任务提交与结构化 `TaskResult`；服务端已注册 `cpuTemperature` 与 `boost`。
- `boost` 已按管道客户端 SID/会话过滤进程，任务结果包含验证状态。
- 参考实现 SysOptLib 含 39 条 XML 注册表规则，覆盖开关机、错误处理、文件系统、网络与速度优化；其中部分规则风险高或依赖旧系统默认值，不能直接整包照搬。
- 特权服务以 LocalSystem 运行，不能写 `HKCU` 用户配置；第一批只支持 `HKLM` 下的可逆注册表值。

## 结论

- 新增声明式 TOML 规则文件 `mangodisk-core/rules/optimization/rules.toml`，服务端通过 `include_str!` 共享同一份数据，不新增依赖环。
- 首批纳入 3 条低风险 HKLM 规则：BootOptimizeFunction、ClearPageFileAtShutdown、WaitToKillServiceTimeout。
- 提供 `preview / apply / verify / restore` 四阶段闭环；应用前保存原始值与类型到 ProgramData 备份 JSON，应用/恢复后逐项回读验证。
- 自动化测试不写真实系统注册表，只覆盖策略解析校验、备份序列化与协议校验；管理员冒烟留待发布阶段。
