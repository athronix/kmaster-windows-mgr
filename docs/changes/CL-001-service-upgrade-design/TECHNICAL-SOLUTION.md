# CL-001 技术方案：服务升级总体设计

- 变更 ID：CL-001
- 基线：`docs/architecture/service-upgrade.md`

## 1. 模块边界

| 模块 | 职责 | 依赖 |
|------|------|------|
| `mangodisk-privileged-protocol` | 协议 v2 强类型消息、任务/能力模型、校验与帧编解码 | serde / serde_json |
| `mangodisk-privileged` | Windows 服务入口、IPC 认证、任务管理、能力执行框架 | protocol、platform/core 能力模块（后续 CL）、windows-service/tokio |
| Tauri 宿主 | 用户态命令适配，调用服务客户端；不承载高权限核心逻辑 | privileged client、core 只读域 |
| Vue 前端 | 任务中心与结果页，通过 typed task service 调用宿主命令 | 宿主命令 |
| NSIS 安装器 | 注册服务、部署受保护服务目录、迁移/回滚 | 打包脚本 |

## 2. 任务与能力设计

### 2.1 协议 v2 任务模型

- `SCHEMA_VERSION = 2`，`MAX_FRAME_BYTES = 64 * 1024`；
- `Request { schemaVersion, requestId, operation }`，`Response { schemaVersion, requestId, reply }`；
- 操作：`health`、`cpuTemperature`、`taskList`、`taskStatus`、`taskResult`、`taskCancel`、`taskSubmit`；
- 任务状态：`queued`、`running`、`completed`、`partial`、`failed`、`cancelled`；
- 任务事件：`seq`（从 1 递增）、`atMs`、`stage`、可选进度；
- `reply` 结构化错误：`code`、`message`、`retryable`，禁止通过自由文本判断状态。

### 2.2 服务运行时

- `CapabilityRegistry` 登记能力名与处理器；
- `TaskManager` 维护有界任务表、事件列表、取消标志、并发组锁；
- 处理器在独立任务中运行；单元测试用内存 fake 模块验证排队、执行、部分成功、失败、取消、并发互斥；
- 事件与结果序列化受帧上限约束，超限时截断分页而非发送超大帧。

### 2.3 客户端认证

- 复用 `authenticate_server` 验证对端是受保护目录中的已注册服务；
- 服务端从命名管道读取客户端 PID，解析用户 SID/会话与镜像路径（CL-003/004 落地）；
- 修改类请求在后续 CL 加入计划 ID 与确认票据。

## 3. UI 结果框架

- 前端新增 typed task service，统一轮询策略与错误码映射；
- 结果组件接收结构化 `TaskResult`，支持结果恢复、取消与再次执行；
- 关闭窗口不终止服务任务，重新打开从 `taskList`/`taskResult` 恢复。

## 4. 安装与升级方案

- 安装阶段通过提升权限步骤把服务 exe 放入 Program Files 受保护子目录并注册；
- 用户可选安装目录仍只承载用户态程序与数据；
- 升级沿用 staged replacement、签名校验、回滚与事件日志；
- CL-006 落地并验证安装器变更。

## 5. CL 任务分解

| CL | 任务 | 验收 |
|----|------|------|
| CL-001 | 调研/总体设计/索引/任务树 | 文档与索引完整，原子提交 |
| CL-002 | 协议 v2 模型与编解码 | 协议单测全部通过 |
| CL-003 | 服务端任务执行框架 | fake 模块单测通过 |
| CL-004 | 服务/客户端 v2 接线 | 编译与增量测试通过 |
| CL-005 | UI typed task client 与结果界面 | vue-tsc 与前端测试通过 |
| CL-006 | 安装器注册服务与迁移 | Windows 构建/冒烟验证或记录限制 |
