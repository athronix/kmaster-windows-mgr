# CL-009 技术方案

## 协议扩展（保持 schema v2）

`BoostRequest` 新增：

- `preview: bool`（默认 false）：只读候选预览模式；
- `selected_pids: Vec<u32>`（默认空，最多 40 个、去重、非零）：显式确认要结束的候选 PID。

校验规则：

- `preview=true` 时要求 `process_cleanup=true` 且 `memory_release=false`、`selected_pids` 必须为空；
- 非预览 `process_cleanup=true` 必须提供非空 `selected_pids`，否则 `invalidRequest`；
- `selected_pids` 数量 > 40、重复或含 0 拒绝。

新增 `TaskResult::BoostPreview { candidates: Vec<BoostProcessCandidate> }`，`BoostProcessCandidate { pid: u32, name: String, working_set_bytes: u64 }`，校验最多 40 项、名称非空有界。

## 服务端

`windows/boost.rs`：

- 抽出 `collect_candidates(target, policy) -> Vec<BoostProcessCandidate>`：排序、同用户 SID/会话、工作集 ≥100 MB、排除 never_kill/kernel、当前进程、前台进程、PID<=4；上限 40。
- `run()` 在 `preview` 模式直接返回候选，不调用 EmptyWorkingSet/TerminateProcess。
- 显式清理按 `selected_pids` 逐一处理：重新打开进程句柄、重新读取目标身份、重新读取映像名、确认不在保护名单、确认不是前台/自身、工作集仍 ≥ 策略阈值；校验通过才 TerminateProcess 并等待最多 3 秒；统计 matched/terminated。
- 结果消息/处理计数沿用 CL-008 结构化字段；忽略未选中的其他候选。
- 对旧自动清理请求（无 selected_pids）直接返回 `invalidRequest`，防止绕过预览确认。

## 前端/协议适配

- `privileged-task-service.ts` 增加 `boostPreview` 结果类型与提交选项 `preview`、`selectedPids`。
- 任务中心增加预览候选列表摘要与计数显示；不在此 CL 增加复杂交互页面，后续加速面板可基于该协议实现勾选。
- 宿主 `commands/privileged_tasks.rs` 与协议能力参数保持透传（当前 submit 仅传 memoryRelease/processCleanup，需要扩展 preview/selectedPids 参数）。
- i18n 如需新标签，仅添加通用预览/候选文案到 11 个语言包。

## 测试

- protocol：预览/显式 PID 校验、非法重复/0/空选择/超限拒绝、BoostPreview 校验。
- privileged boost：候选过滤纯函数测试（使用合成候选/名单，不结束真实进程）；空请求、预览请求不触发终止。
- 前端：任务服务单测与 vue-tsc。
