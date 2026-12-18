# CL-011 测试方案

## 静态与构建验证

- 校验 `src-tauri/nsis/installer.nsi` 模板占位符与 NSIS 语法可被 Tauri NSIS 打包器展开并编译。
- 构建生成默认安装目录仍为 `%APPDATA%\kmaster-windows-manager`；目录页保持可修改。

## 场景验证

1. **全新安装**：无旧版注册表键和旧目录时，`.onInit` 不设置更新模式，使用默认目录进入正常安装流程。
2. **旧版本升级**：存在旧版 `KMaster.exe` 与安装目录注册表时，`.onInit` 读取原目录，`$UpdateMode=1`，`PageReinstall` 跳过卸载/重装选择页，安装器直接覆盖 runtime 文件并保留应用数据目录。
3. **自定义目录升级**：旧版安装在自定义目录（例如 `D:\Apps\KMaster`）时，默认目录显示并安装到该目录，不丢失历史数据。
4. **失效路径保护**：旧注册表指向不存在的 `KMaster.exe` 时不采用该路径，走全新安装。
5. **显式 `/D` 或目录页修改**：用户显式选择的目录不被旧版默认路径强制覆盖。
6. **卸载回归**：正常卸载（非更新模式）仍按原行为删除 runtime 与快捷方式；应用数据默认保留，只有显式勾选删除数据才清理。

## 安全与数据保留

- 更新模式不调用旧版卸载程序，避免删除 `%APPDATA%` / `%LOCALAPPDATA%` 历史数据。
- 更新安装后 privileged 服务通过既有 `NSIS_HOOK_POSTINSTALL` 完成更新注册。
- 真实安装器冒烟验证需在测试机执行全新安装与旧版覆盖安装；本环境先完成模板语法编译验证。

## 验证结果（2026-12-18）

- 模板编译：Tauri NSIS bundler 成功展开并生成安装包（makensis 通过）。
- 构建产物：target/release/bundle/nsis/KMaster Windows Manager_1.0.0_x64-setup.exe，19,158,339 字节，SHA-256 572DA7BF1D0FE0BC1E1E30A831FA8CF763894E23CD9D8045B1567372A95261EA。
- 本地副本：dist-installer/KMaster-Windows-Manager-1.0.0-x64-setup.exe、dist-installer/kmaster-windows-manager.exe。
- 限制：未在测试机执行旧版本覆盖安装/全新安装/卸载冒烟；安装包未签名；Tauri updater 签名因缺少 TAURI_SIGNING_PRIVATE_KEY 未生成。
