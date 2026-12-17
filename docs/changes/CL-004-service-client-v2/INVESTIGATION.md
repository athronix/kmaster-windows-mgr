# CL-004 服务端/客户端协议 v2 接线

## 调研

协议 v2 与任务运行时已就绪，但命名管道服务端仍只处理 Health/CpuTemperature，客户端只能发送单个固定操作，Tauri 宿主没有任务查询/取消/提交入口。

## 目标

- 服务端接入 `TaskManager`，处理 taskList/taskStatus/taskResult/taskCancel/taskSubmit，坏请求返回结构化 Rejected；
- 保持 Health/CpuTemperature 现有语义与客户端认证流程；
- 注册首个安全只读能力 `cpuTemperature` 任务处理器（按需打开/释放采集器，不触碰系统修改）；
- 客户端新增 typed 请求函数与递增请求 ID；
- Tauri 宿主新增任务命令适配，供前端任务服务调用。
