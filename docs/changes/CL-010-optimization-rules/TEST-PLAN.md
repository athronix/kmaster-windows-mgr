# CL-010 测试方案

## 自动化测试

- 解析校验：加载内置 `rules/optimization/rules.toml`，验证 3 条规则均为低风险 HKLM 白名单根路径且值类型/数据匹配。
- 拒绝非法规则：非法根路径（HKCU）、空 ID、重复 ID、非法值类型、越界目标数据必须解析失败。
- 备份闭环：构造备份 JSON，验证序列化/反序列化、原始值缺失（删除恢复）与已存在值恢复字段保持。
- 协议：验证 Optimization 请求/结果边界、动作与参数匹配、任务结果校验。
- privileged：验证 OptimizationTaskHandler 注册、预演/校验路径不写注册表、空选择被拒绝。
- 前端：`vue-tsc --noEmit` 及任务服务 Vitest；任务中心展示优化结果摘要。
- 回归：宿主 `cargo check -p mangodisk --lib`。

## 安全验证

- 自动化测试不得写入真实 HKLM 注册表键值；仅在临时目录/内存中验证纯逻辑与备份序列化。
- 服务只允许规则文件声明的 HKLM 白名单根路径，拒绝 HKCU。
- 应用失败时按备份回滚已修改项；验证阶段重新读取值并与目标比较；恢复阶段按备份原样回写或删除原本不存在的值。
- 手工冒烟在管理员安装后验证 preview 不修改注册表，apply/verify/restore 可闭环。

## 验证结果（2026-12-17）

- protocol：13/13 通过。
- privileged：44 通过、2 忽略、0 失败（含 4 个优化规则/备份测试）。
- 前端：任务服务 Vitest 4/4 通过；vue-tsc --noEmit 通过。
- 宿主：cargo check -p mangodisk --lib 通过。
- 说明：未执行真实 HKLM 写入/恢复冒烟；发布前需管理员安装验证。
