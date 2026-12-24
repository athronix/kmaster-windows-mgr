# CL-022 测试计划

## 自动化
- 新增/更新单测：`startup-draft.test.ts`（预设、待应用、组状态、方案解析、目录刷新协调）、`startup-store.test.ts`（草稿与方案状态机）、`startup-presets-component.test.ts`（方案/待应用视图/应用触发）、`startup-notification.test.ts`（草稿开关到应用流程）、清理确认框预选测试。
- 全量 `pnpm test`、静态门禁、`pnpm build:frontend`。
- Rust：`cargo fmt --check`、`cargo check`、相关 crate 测试与 ARM64 release/NSIS 构建。

## 运行时
- 深度清理确认框默认预选运行中应用并显示“关闭 N 个应用并继续”；结果失败时可“重新清理未完成项”；高权限助手流程验证（受 UAC 约束部分如实记录）。
- 启动项清理：默认方案“保持当前选择”；选择“智能推荐”生成待停用项；手动调整自动出现/选中“自定义”，改回预设集合后自定义消失；待应用标签页在清理加速/系统工具标签栏出现并列出待改启动项；“应用 N 项更改”分批执行。
- 软件管理页标签栏不再显示“应用市场、分类和更新暂未开放”。

## 结果

- 前端测试：`pnpm test` 261 个文件 / 2811 个用例全部通过（新增 startup-draft 单测、startup-store 草稿/方案测试、startup-presets 页面组件测试、清理确认框预选测试；更新 startup-notification 流程测试）。
- 静态门禁：i18n/style/source-language/source-architecture/generated-ui/identity/rule-sources、ESLint `--max-warnings 0`、Prettier `--check` 全部通过。
- 构建：`pnpm build:frontend` 的 vue-tsc 与 Vite 构建通过（82 JS chunks / 11 locale chunks；locale chunk 预算按实测更新），`node scripts/check-build-output.mjs` 校验通过。
- Rust：`cargo fmt --all -- --check` 通过；`cargo check -p kmastermgr-platform -p kmastermgr-core -p kmastermgr` 通过；`cargo test -p kmastermgr-platform --lib elevation::protocol` 4 passed。
- Rust 测试：`cargo test -p kmastermgr-platform --lib elevation::protocol` 4 passed；`cargo test -p kmastermgr --lib` 380 passed / 5 ignored（含 cleanup_helper 4 项测试）。
- ARM64 release/NSIS 构建通过：`KmasterMgr.exe` 46,119,936 字节（ARM64），安装包 `dist-installer/KmasterMgr-1.0.0-arm64-setup.exe` 18,720,159 字节，SHA-256 `52D6E3EB797F49CD9FE50E37A2C0C77C0F3D3A1912FAE4E5D8402D9E32CA56DE`，未签名（NotSigned）。
- 运行时（本地 ARM64 release exe + WebView2 CDP）：
  - 启动项清理：默认方案“保持当前选择”；方案列表初始仅“保持当前选择/智能推荐”，本机目录选择“智能推荐”后待应用为 0 项；手动切换开关后方案自动变为并选中“自定义”（选项新增“自定义”），标签栏出现“待应用启动配置项 1”，底栏显示“应用 1 项更改”；进入待应用视图列出“Ecoengine · 计划任务 · 用户 · 待启用”；系统工具标签栏也显示“待应用启动配置项 1”并可跳转回待应用视图；改回“保持当前选择”后待应用归零、“自定义”消失、待应用标签消失。
  - 软件管理：标签栏为“应用市场/应用分类/应用更新/应用卸载”，不再显示“应用市场、分类和更新暂未开放”。
  - 深度清理：确认框标题为“需要关闭运行中的应用”，运行中的 Google Chrome 默认预选（1 个相关进程 · chrome.exe），主按钮为“关闭 1 个应用并继续”；点击“返回调整”可取消确认，未执行删除或关闭应用。
  - 高权限清理助手：受当前非管理员会话与交互式 UAC 限制，未执行真实 UAC 端到端清理；已通过协议/helper fail-closed 单测与 cargo check，启动前取消授权回退本地路径未做真实弹窗验证。
