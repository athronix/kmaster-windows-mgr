# CL-003 服务端任务执行框架

## 调研

服务端当前采用单进程 Tokio LocalSet + 命名管道，每个连接只处理一次同步请求。协议 v2 已定义任务状态、事件、结果与分页约束，但缺少服务端运行时、能力注册、并发互斥、取消与有界缓存实现。

## 目标

- 新增纯内存任务管理运行时，不依赖 Windows API，便于单元测试；
- 提供 `CapabilityHandler`、`CapabilityRegistry/TaskManager`、`TaskContext`；
- 支持异步任务执行线程、状态迁移、协作式取消、并发组互斥、64 任务/256 事件有界缓存、事件增量分页；
- 全部单元测试使用 fake handler，不触碰真实系统进程或文件。
