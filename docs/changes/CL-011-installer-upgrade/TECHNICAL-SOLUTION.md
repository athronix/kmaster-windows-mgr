# CL-011 技术方案：安装器检测旧版本并原地更新

## 目标

- 交互式安装开始时检测现有 KMaster Windows Manager 安装。
- 检测到旧版本时，将默认安装目录设为原安装目录，自动进入更新模式，保留历史数据并覆盖安装 runtime 文件。
- 未检测到旧版本时，使用默认 `%APPDATA%\kmaster-windows-manager` 目录进行全新安装。
- 用户仍可在目录页手动修改默认路径。

## 方案

1. 在 `.onInit` 设置默认目录前检测已安装版本：
   - 读取 `SHCTX "${MANUPRODUCTKEY}"` 默认值，并验证其中存在 `KMaster.exe`。
   - 兼容读取 `SHCTX "${UNINSTKEY}" "InstallLocation"`（去除引号）作为备选。
   - 仅在当前 `$INSTDIR` 仍为占位默认值时采用历史目录，避免覆盖用户显式目录或命令行 `/D` 参数。
   - 如果未读到可执行文件，再检查是否已存在当前默认目录下的 `KMaster.exe`。
2. 检测到旧安装时设置 `$DetectedPreviousInstallDir`，把 `$INSTDIR` 指向原目录，并将 `$UpdateMode` 设为 1。
3. `PageReinstall` 在 `$UpdateMode = 1` 时直接 `Abort` 跳过卸载/重装选择页；避免旧版本卸载器删除应用数据。
4. 安装阶段继续执行 `NSIS_HOOK_PREINSTALL`，覆盖主程序、resources 和卸载器，保留 `%APPDATA%`/`%LOCALAPPDATA%` 下的历史数据（配置、缓存、优化备份等）。
5. 更新模式下的卸载器仍保留原有规则：不删除快捷方式和应用数据；仅显式勾选删除应用数据且非更新模式才清理数据。
6. 新安装保持原默认目录行为；安装目录页和 `/D` 参数继续生效。

## 安全边界

- 只验证 `KMaster.exe` 存在才认定为旧安装，避免恢复过期或失效路径。
- 不调用旧版本卸载器，避免删除历史数据。
- 不删除任何应用数据目录。
- `NSIS_HOOK_POSTINSTALL` 仍执行服务注册/更新，`NSIS_HOOK_PREUNINSTALL` 仅在真正卸载时执行，更新不会卸载服务。
