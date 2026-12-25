# CL-029 v1.1.0 产品说明、使用手册、README 与测试文档完善

## 需求

- 发布前完善产品文档体系：
  1. 产品说明（`docs/product-features.md`）：覆盖全部详细功能与使用说明；
  2. 产品使用手册（`docs/user-guide.md`）；
  3. README（`README.md` / `README.zh-CN.md` 及多语言指引）；
  4. 产品测试文档：测试方案（`docs/test-plan.md`）、测试点（`docs/test-points.md`）、测试用例（`docs/test-cases.md`），并同步产品测试说明（`docs/product-testing.md`）与测试报告。

## 现状与差距

- `README.md` 已更新到 v1.1.0 和 API 服务，但 `README.zh-CN.md` 的 Web/API 段落仍停留在“默认关闭/47810”，构建示例仍为 1.0.1；下载段落仍写“未发布 v1.1.0”，实际 GitHub/Gitee Release v1.1.0 已发布；验证状态仍为 v1.0.1 基线（261 文件/2811 用例）。
- `docs/product-features.md` 头部仍写“CL-001 ~ CL-023”；第 3 节未描述概览常驻服务 API 与“我的电脑”4 卡片/一键加速 API 的等价关系；第 9 节设置中心缺少“API 服务”分组；第 11 节缺少访问地址/令牌展示与轮换、`api-server.json` 配置、热应用/回滚与 PowerShell/curl 完整调用说明；第 13 节仍为 v1.0.1 安装包与旧升级记录；各功能多为行为描述，使用步骤不够显式。
- `docs/user-guide.md` 第 11 节已有基础 API 说明，但缺少完整端点表（4 卡片、一键加速 status/cancel）、PowerShell 引号陷阱、401/409 排障、API 服务设置入口索引与 `api-server.json` 位置；设置中心 9.1 未列“API 服务”。
- `docs/test-plan.md` 目标仍写 v1.0.1/CL-023，发布核对命令仍为 1.0.1；`docs/test-points.md` 与 `docs/test-cases.md` 已有 CL-026 的 3 组条目，但缺少 CL-027 绑定配置/热应用/回滚/令牌展示/轮换/输入校验条目；`docs/product-testing.md` 验证基线、发布清单与文档验收仍为 v1.0.1；`docs/test-report.md` 已含 CL-026/CL-027 章节，需要补充文档完善后的最终验证记录。
- 多语言 README（ja/ko/pt-BR/ru/zh-TW）仅保留指向 `README.md`/`docs/README.md` 的说明，需保证版本指针为 v1.1.0。

## 范围

- 仅文档与 `.dev` 索引/台账更新，不修改产品源代码、API 契约或安装包。
- 统一版本与发布信息：v1.1.0、GitHub/Gitee Release v1.1.0、ARM64 未签名安装包 18,822,550 字节、SHA-256 `E0565D62441487A1B0BBBC7FE27FF5CC9F5F0A63EBA1B487C485FD34D3DC1B76`。
- 文档相对链接、版本一致性、身份/语言门禁与 `.dev` 台账校验通过。
