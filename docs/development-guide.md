# 开发指南

- 版本：v1.1
- 更新：2026-12-30
- 适用：编码代理与新贡献者

## 1. 前置环境

- Windows 10/11 x64 或 ARM64（主目标；WebView2 Runtime ≥ 111）。
- Node.js + pnpm 11.x（`packageManager: pnpm@11.13.1`）。
- Rust stable 1.99（`rust-toolchain.toml`），MSVC build tools、Windows SDK（MakeAppx/signtool 等）。
- 可选：Tauri CLI（通过 `pnpm tauri` 使用本地依赖）。

## 2. 常用命令

| 目的 | 命令 |
|------|------|
| 前端开发 | `pnpm dev`（先构建 debug privileged helper） |
| 前端类型检查 | `pnpm exec vue-tsc --noEmit` |
| 前端测试 | `pnpm test` |
| 前端完整门禁 | `pnpm check:frontend` |
| 核心/服务/协议测试 | `pnpm rust:test` / `cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr-core --lib` |
| 全量检查 | `pnpm check` |
| 前端构建+产物校验 | `pnpm build:frontend` |
| 构建安装包 | `pnpm tauri:build:x64` / `pnpm tauri:build:arm64`（release 需签名环境变量，见部署运维文档） |
| 格式 | `pnpm rust:fmt`、`pnpm format` |
| 身份/i18n/规则门禁 | `pnpm check:identity`、`pnpm check:i18n`、`pnpm check:rule-sources` |

低内存/低磁盘建议：`$env:CARGO_BUILD_JOBS='1'; $env:RUSTFLAGS='-C debuginfo=0'`；release 测试可用 `cargo test --release` 复用 release 依赖。

## 3. 文档驱动与计划先行（强制）

遵循仓库 `AGENTS.md` 与 `ddd-skill`（七阶段文档驱动开发）及 `plan-first` 约定（来源：INT-0018、INT-0053、INT-0054）：先理解、调研、设计，再实现、测试、验证并原子提交小版本；`plan-first` 任务树按深度左序遍历执行，并在 `.dev/tasks-status-context.md` 记录节点状态。

1. 每个需求先建 `.dev` 任务节点（`plan-action-tree-list.md`、`tasks-status-context.md`）与 `docs/changes/CL-xxx/`（调研/方案/测试计划）。
2. 结构性移动与行为变更尽量分提交；一次提交只做一件事，提交信息 `feat(CL-xxx): ...` / `fix(...)` / `docs(...)`。
3. 完成后更新 `.dev` 六索引（`project-dev-status.md`、`tasks-status-context.md`、`docs-index.md`、`project-dir-file-index.md`、`changed-log.md`、`changing-log.md`）并同步公开文档（`docs/README.md`、API/部署/测试文档）。
4. 不覆盖/删除用户已有改动；不提交 `dist-installer/`、`target/`、`.dev/ledger/`、生成的额外图标等未跟踪产物，除非需求明确要求。
5. 未经用户明确要求不执行 `git push`。

## 4. 编码规范

- 领域边界稳定：`cleanup`/`storage`/`duplicates`/`applications`/`filesystem`/`history`/`reporting`/`platform`/`boost`；不要造 `common`/`misc`/`manager` 聚合服务。
- 代码注释使用清晰、专业的英文，解释原因/边界；用户文案放 locale。
- 规则优先声明式 TOML，不在 Rust 写分支；规则资源与 UI 本地化解耦。
- 业务模块从具体文件导入，不加 barrel 文件。
- 保存安全不变量：dry-run/预览、受保护路径、链接/重解析点检查、显式确认、执行后验证、能力不可用时安全降级。
- 不通过 allow 属性/全局机器设置/未文档化 fallback 隐藏兼容性或性能回归。

## 5. 测试与门禁

- 前端：`pnpm test`（Vitest 253 文件/2777 用例基线）、`pnpm exec vue-tsc --noEmit`、`pnpm build:frontend`、`pnpm check:frontend`。
- Rust：`cargo test -p kmastermgr-core --lib`（1040 passed/132 ignored 基线）、`kmastermgr-privileged-protocol` 13、`kmastermgr-privileged` 44/2 ignored、宿主 `cargo test -p kmastermgr --lib`（371 passed/5 ignored）。
- 新增行为：高风险逻辑、协议兼容、持久化迁移、安全边界必须有测试；纯展示变更至少类型/构建/交互检查。
- 语言包：11 个 locale 同步，运行 `pnpm check:i18n`；新增较大文案时按 `check-build-output.mjs` 实测值调整局部预算。
- 性能/行为变更：记录测试负载、环境与可观察结果，不提交私有数据/原始机器报告。

## 6. 提交与发布清单

- [ ] `pnpm check`（或适用的最小集合）通过
- [ ] `.dev` 索引与 `docs/changes/CL-xxx` 更新
- [ ] 公开文档同步（如 API/部署/使用/移交书）
- [ ] 不包含未跟踪构建产物/私密路径/凭据
- [ ] 发布：本地安装包复制到 `dist-installer/`，计算 SHA-256，推送 `main`，更新 GitHub Release 资产与说明
- [ ] 记录未验证范围（如未签名、未做管理员安装冒烟）

## 7. 关键文件速查

- 应用配置：`src-tauri/tauri.conf.json`、`brand/product.json`
- 规则：`src-tauri/crates/kmastermgr-core/rules/boost/policy.toml`、`rules/optimization/rules.toml`
- Web 服务：`src-tauri/src/web_panel/{mod.rs,panel.html}`、`docs/web-api.md`
- 加速：`src-tauri/crates/kmastermgr-core/src/boost/`、`src-tauri/src/commands/boost.rs`、`src/components/boost/md-boost-strip.vue`
- 安装器：`src-tauri/nsis/{installer.nsi,installer-hooks.nsh}`
- 变更台账：`.dev/ledger/`、`.dev/changed-log.md`

## 8. TAPD 每小时缺陷修复分支流程

来源：INT-0066（2026-12-30）。每小时自动化缺陷修复任务按以下流程隔离工作区，避免不同小时任务互相影响：

- 先读取 `docs/bugs/repairing-log.json` 并扫描 TAPD 缺陷列表；若本轮无新缺陷或未完成缺陷，不创建缺陷修复分支、不修改源码，直接汇报“本次扫描无新缺陷”，并按下方“无缺陷打包检查”处理。
- 存在待处理缺陷时，修改任何文件前确认当前分支为 `main`，且 `git status --porcelain` 除 `.dev/ledger/jobs/pending/`、`.dev/ledger/state.json`、`.dev/ledger/inbox.jsonl` 与 `.dev/ledger/transcripts/` 自动台账元数据外无未提交/未跟踪改动；`.dev/ledger/jobs/pending/` 不纳入提交。若 `main` 正在被修改或当前不在 `main`，停止并汇报，不 stash/reset/覆盖他人的改动。
- 记录 `git rev-parse main` 后，从 `main` 创建并切换到本轮专用分支 `fix/tapd-<YYYYMMDD-HHmm>`；本轮代码、测试、文档、TAPD 状态更新与 `docs/bugs/repairing-log.json` 记录均在分支内完成，任务期间不修改 `main`。
- 只有本轮全部缺陷均完成修复或按规则拒绝并有验证证据后，才在分支提交改动并合并回 `main`；仍有未修复/未验证缺陷时保留分支并汇报，不合并。
- 合并前确认 `main` 未被他人修改：未前进时直接 `git merge --no-ff`；已前进且干净时先 rebase 到最新 `main` 并重跑受影响验证；有冲突或无法验证时停止合并、保留分支汇报，禁止强制覆盖。合并后删除已合并分支并确认 `main` 工作区干净。
- 无缺陷打包检查：无新缺陷时确认当前在 `main` 且工作区仅可能有 `.dev/ledger/jobs/pending/`、`.dev/ledger/state.json`、`.dev/ledger/inbox.jsonl`、`.dev/ledger/transcripts/` 自动台账元数据；对比 `docs/test-report.md`、`.dev/changed-log.md` 中上次 ARM64 测试包记录与 `main` 最新提交，若存在已合并但尚未打包的缺陷修复/源码改动（或测试包缺失），在 `main` 上执行一次测试包构建：`pnpm build:frontend`，使用 ARM64 工具链、PE ARM64 的 release 特权 helper、占位 `KMASTERMGR_EXPLORER_SIGN_COMMAND` 和关闭 updater 签名产物的临时 override 运行 `pnpm tauri build --target aarch64-pc-windows-msvc --bundles nsis`；复制为 `dist-installer/KmasterMgr-<version>-arm64-test-setup.exe`（保留正式发布包），校验大小、SHA-256、`NotSigned`、PE ARM64 与 NSIS 安装器测试，更新 `docs/test-report.md`/`.dev` 文档后仅提交文档记录；若测试包已覆盖最新源码则直接汇报“本次扫描无新缺陷”。默认不 push 到远端。
