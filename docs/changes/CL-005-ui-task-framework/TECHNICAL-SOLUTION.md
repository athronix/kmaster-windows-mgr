# CL-005 技术方案

## 服务层

- `PrivilegedTaskError` 保留 `code/message/retryable`，页面不解析错误文本判断状态；
- `listPrivilegedTasks/getPrivilegedTaskStatus/getPrivilegedTaskResult/cancelPrivilegedTask/submitPrivilegedTask` 映射到 Tauri 命令；
- `waitForPrivilegedTask(taskId, options)` 轮询 `taskStatus`，携带 `sinceSeq` 增量更新，终态后读取 `taskResult`，超时抛出 `privileged_task_timeout`；睡眠/时钟可注入方便测试。

## 组件

- `md-task-center.vue` 以折叠按钮放入侧边栏 footer；
- 打开时拉取任务列表；点击任务读取状态和最近事件，终态读取结果，活动任务轮询更新并可取消；
- 结果摘要支持 `cpuTemperature`、`boost`、`operation` 三类结构化结果；
- 所有文案进入 locale 资源 `taskCenter.*`，11 语言同步。

## 限制

- 当前服务只注册只读 `cpuTemperature` 任务能力；`boost` 等修改类能力待后续身份认证/用户 SID 设计落地后注册，UI 已兼容 `unsupported` 结构化拒绝。
