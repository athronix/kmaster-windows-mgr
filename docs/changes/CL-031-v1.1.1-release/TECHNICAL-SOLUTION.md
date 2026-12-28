# CL-031 技术方案与发布步骤

## 1. 版本与构建

1. 版本号升至 `1.1.1`：`Cargo.toml` workspace.package、`Cargo.lock` 中 kmastermgr 各包、`package.json`、`src-tauri/tauri.conf.json`；多语言 README 的版本指针同步更新。
2. 运行 `pnpm build:frontend` 与 ARM64 未签名 release/NSIS 构建（`KMASTERMGR_EXPLORER_SIGN_COMMAND` 占位命令，沿用 `src-tauri/resources/privileged/KMasterPrivileged.exe`）。
3. 产物复制到 `dist-installer/KmasterMgr-1.1.1-arm64-setup.exe` 并记录大小/SHA-256/签名状态。

## 2. 文档同步

- 产品：`docs/product-requirements.md`、`docs/product-design.md`、`docs/product-features.md`；
- 使用：`docs/user-guide.md`、`README.md`、`README.zh-CN.md`、历史多语言 README 指针；
- 技术方案/架构：`docs/architecture.md`、`docs/technical-implementation.md`；
- API：`docs/api/API_DOC.md`、`docs/web-api.md`、`docs/interfaces.md`；
- 部署运维：`docs/deployment-operations.md`（新增 v1.1.1 构建/发布条目）；
- 测试与验收：`docs/test-plan.md`、`docs/product-testing.md`、`docs/test-report.md`、`docs/test-points.md`、`docs/test-cases.md`；
- 文档中心与索引：`docs/README.md`、`.dev/docs-index.md`、`.dev/changed-log.md`、`.dev/plan-action-tree-list.md`、`.dev/tasks-status-context.md`。

## 3. 发布与公开镜像

1. 主仓库：`git add`/`commit`，`git push origin main`，创建并推送 tag `v1.1.1`；`gh release create v1.1.1` 上传 `KmasterMgr-1.1.1-arm64-setup.exe` 与发布说明。
2. 公开镜像 `C:\Users\User\Projects\KmasterMgr-public`：
   - 按 `git ls-files -z` 复制未排除文件（排除 `.dev/`、`.github/`、`docs/changes/`、AGENTS/CONTRIBUTING、开发指南/移交书/研究计划、vitest 配置、测试文件与 tests 目录、内部过程文件）；
   - 公开 README/docs README 移除指向被排除文档的链接；
   - `release/` 更新为 v1.1.1 安装包、`RELEASE_NOTES-v1.1.1.md`、`SHA256SUMS-v1.1.1.txt`（保留/清理旧版按 latest 约定）；
   - 提交并推送 Gitee `sanway-tech/KmasterMgr`（使用 sanway-tech 账号凭据，经 askpass/token 环境变量，不记录 token），创建 tag/Release `v1.1.1` 并上传安装包附件；
   - 校验公开文档相对链接、禁止路径与远端 main/tag/release 资产。

## 4. 回滚与限制

- 保留 v1.1.0 与 v1.0.1 Release 资产；如需回退可重新发布旧版本。
- 安装包未签名、未生成 Tauri 更新签名产物；x64 未构建；真实管理员安装/升级/卸载、服务注册与 WebView2 冒烟及桌面令牌切换实测待人工确认。
