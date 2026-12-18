# CL-011 安装器旧版本检测与覆盖升级调研

## 需求

安装时检测本机是否已安装旧版本：

- 如果存在旧版本，安装目录默认使用原安装目录，覆盖更新运行时程序（主程序、资源、卸载器与集成组件），同时保留用户历史数据。
- 如果不存在旧版本，则按全新安装处理，使用默认安装目录 `%APPDATA%\kmaster-windows-manager`，允许用户在目录页修改。

## 现状调查

- 安装脚本模板：`src-tauri/nsis/installer.nsi`（基于 Tauri v2.12.1，使用 `src-tauri/nsis/installer-hooks.nsh`）。
- 当前 `.onInit` 在 `$INSTDIR` 为占位目录时直接设置 currentUser 默认目录 `$APPDATA\kmaster-windows-manager`，没有读取历史安装目录，也没有自动进入更新模式。
- 当前 `PageReinstall` 在交互安装时始终展示维护页；升级场景下用户若选择先卸载，旧卸载器可能清理应用数据。
- 安装段会把 `MANUPRODUCTKEY` 默认值写为 `$INSTDIR`；卸载段在 `UpdateMode=1` 时跳过快捷方式与应用数据清理。
- `NSIS_HOOK_PREINSTALL` 仅在 `UpdateMode=1` 且目标目录没有主程序时尝试旧 publisher 注册表键恢复目录，不覆盖交互安装的默认目录检测。
- `RestorePreviousInstallLocation` 函数已存在但未被调用，且只检查当前 `MANUPRODUCTKEY`。

## 结论

应在 `.onInit` 完成 `SetContext` 后、设置全新默认目录前检测历史安装目录；检测到旧版本时默认采用原目录并设置 `UpdateMode=1`，跳过旧卸载器与重装维护页，在安装段原地覆盖运行时文件，应用数据保持不变。未检测到旧版本时保持现有全新安装逻辑。
