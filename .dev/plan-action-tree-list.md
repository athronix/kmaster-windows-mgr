# Plan-Action Tree List

- 项目：KMaster Windows Manager 服务执行框架与 UI 展示框架升级
- 基线：`docs/architecture/service-upgrade.md`
- 模式：sequential，深度左序遍历

## T1 CL-001 调研与总体设计

- `task_uuid`: t-001
- `task_node_id`: T1
- `goal`: 固化服务化升级需求、架构、协议与验收基线
- `status`: completed
- `children`: 无

## T2 CL-002 协议 v2 模型与编解码

- `task_uuid`: t-002
- `task_node_id`: T2
- `goal`: 将 `mangodisk-privileged-protocol` 升级为 schema v2，提供强类型任务/能力/错误模型、64 KiB 帧编解码与单元测试
- `status`: completed
- `children`:
  - T2.1 任务/能力/事件/错误模型与校验
  - T2.2 帧编解码与协议测试

## T3 CL-003 服务端任务执行框架

- `task_uuid`: t-003
- `task_node_id`: T3
- `goal`: 在特权服务中实现 CapabilityRegistry、TaskManager、TaskContext、有界任务/事件缓存、并发组与取消
- `status`: completed
- `children`:
  - T3.1 TaskManager 状态机与有界缓存
  - T3.2 CapabilityRegistry 与 fake 模块测试

## T4 CL-004 服务/客户端 v2 接线

- `task_uuid`: t-004
- `task_node_id`: T4
- `goal`: 将命名管道服务端与客户端切换到协议 v2，兼容原有 Health/CpuTemperature，提供 taskSubmit/taskStatus/taskResult/taskList/taskCancel 与 typed client
- `status`: completed
- `children`:
  - T4.1 服务端 v2 调度接线
  - T4.2 客户端 typed API 与认证保持
  - T4.3 Tauri 宿主任务命令适配

## T5 CL-005 UI typed task client 与结果界面

- `task_uuid`: t-005
- `task_node_id`: T5
- `goal`: 前端新增 typed task client、任务中心/结果模型与可恢复的结果页面，接入现有 boost 能力
- `status`: completed
- `children`:
  - T5.1 typed task client 与错误码映射
  - T5.2 任务中心/结果页组件与 i18n

## T6 CL-006 安装器注册服务与迁移验证

- `task_uuid`: t-006
- `task_node_id`: T6
- `goal`: 安装阶段以受保护目录部署并注册服务，验证升级/回滚/卸载链路并更新文档
- `status`: completed
- `children`:
  - T6.1 NSIS 安装器服务注册与迁移脚本
  - T6.2 构建与验证、发布说明
