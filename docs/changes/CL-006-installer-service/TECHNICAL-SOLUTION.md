# CL-006 技术方案

## 服务 helper

- `deployment::install_service_only()`：校验并读取当前 helper 镜像（发布构建校验 Authenticode），保护 `%ProgramFiles%\KMasterPrivileged` 目录并加独占安装锁，准备替换文件，停止旧服务，应用镜像，注册/更新 AutoStart 服务并启动等待 Running；失败时停止服务、回滚文件并按原状态恢复或删除服务。
- `windows.rs` 新增固定 CLI 动作 `--install-service`。

## 安装器

- `src-tauri/tauri.conf.json` 的 `bundle.resources` 增加 `resources/privileged/KMasterPrivileged.exe`；
- `src-tauri/nsis/installer-hooks.nsh`：
  - `NSIS_HOOK_POSTINSTALL` 在确认 helper 存在后执行 `--install-service`，非零退出仅 DetailPrint 记录；
  - `NSIS_HOOK_PREUNINSTALL` 在清理资源前执行 `--uninstall`，保留 PawnIO 共享驱动。

## 迁移与回滚

- 旧服务已存在时通过既有 `Replacement`、`stop_service`、`change_config` 升级，失败恢复上一镜像与运行状态；
- 新安装失败删除服务并回滚新增文件。

## 未验证范围

本轮未执行需要管理员权限的真实 NSIS 安装/升级/卸载冒烟；完整 `tauri build --bundles nsis` 依赖签名环境与较长时间，记录为后续发布验证项。已通过 helper 构建、host cargo check、JSON 配置解析与代码检查。
