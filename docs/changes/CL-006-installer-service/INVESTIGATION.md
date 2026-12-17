# CL-006 安装器注册服务与迁移

## 调研

- NSIS 模板已有 `NSIS_HOOK_POSTINSTALL` 与 `NSIS_HOOK_PREUNINSTALL` 扩展点；
- 特权服务 helper 通过 `scripts/build-privileged.mjs` 产出到 `src-tauri/resources/privileged/KMasterPrivileged.exe`，但未配置进 Tauri bundle resources，安装器也不调用服务注册；
- 现有 `--install-cpu-temperature` 要求 CPU 温度硬件支持，不适合作为基础服务注册入口。

## 目标

- 新增 `--install-service` 固定动作：仅部署基础服务镜像到 Program Files 受保护目录并注册/升级/启动 `KMasterPrivileged` 服务，不依赖 PawnIO 或 CPU 温度硬件；
- 安装器将 helper 作为资源打包，在 POSTINSTALL 调用 `--install-service`，失败记录 DetailPrint 而不破坏安装；
- 卸载器在 PREUNINSTALL 调用 helper `--uninstall` 移除服务并保留共享 PawnIO 驱动；
- 保持现有签名校验、受保护目录、独占锁、替换回滚与事件日志机制。
