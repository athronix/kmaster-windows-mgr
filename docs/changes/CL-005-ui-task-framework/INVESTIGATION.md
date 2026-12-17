# CL-005 UI typed task client 与结果界面

## 调研

宿主已提供 `privileged_task_*` 命令并返回协议 v2 Reply JSON；前端尚无统一的 typed 任务客户端、错误码映射、任务轮询恢复与结果展示组件。

## 目标

- 新增 `src/lib/services/privileged/privileged-task-service.ts`：强类型 Reply/Result/Error、错误结构化映射、列表/状态/结果/取消/提交命令、带 sinceSeq 的轮询恢复函数；
- 新增 `md-task-center.vue`：任务列表、状态/进度/事件、结果摘要、取消与刷新；服务不可用/协议拒绝时显示可读错误；
- 挂载到侧边栏折叠面板，关闭重开后可通过列表与任务 ID 恢复查看结果；
- 11 个语言文件补齐 `taskCenter` 文案；
- 单元测试使用 mock invoke，不依赖真实服务。
