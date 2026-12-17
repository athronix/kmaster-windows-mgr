# 商用化改造调研与开发计划

| 项目 | 内容 |
| --- | --- |
| 目标仓库 | `kmaster-windows-mgr`（上游 `harry0703/MangoDisk` 3.0.1） |
| 改造目标 | 品牌重命名、属主替换、产品形态调整、新增「一键加速」、以 Web Service 形式对外提供能力 |
| 文档状态 | 决策已确认（2026-12-16），可进入实现计划 |
| 结论速览 | GPL-3.0 允许商用与收费，但**不允许闭源分发衍生物**；已确认走**路径 A：GPL-3.0 合规发行** |
| 产品名称 | 铠大师 Windows 系统管家（KMaster Windows System Manager） |
| 公司主体 | 晟为数科（深圳）科技有限公司（Sanway Tech Ltd.） |
| 域名 | `sanway.tech` |
| 应用标识 | `tech.sanway.kmaster` |
| Web 访问范围 | 仅局域网（不做公网中继/穿透） |

---

## 0. 摘要

1. **合规结论**：本项目为 `GPL-3.0-only`，无 CLA，版权归 10 余位贡献者共同所有。改名、加功能、换属主、做成商业产品**都允许**，但向客户分发二进制时必须整体以 GPL-3.0 授权、提供完整对应源码、标注修改、保留原版权声明，且不得附加限制。**"改名 + 加功能 + 闭源专有许可"= 侵权**，这是唯一不能走的路。若要闭源，只能与版权方签署商业再许可协议，或走 clean-room 重写。
2. **改造量评估**：品牌串共 3692 处，涉及 8 类"身份"（包名、bundle id、二进制名、数据目录、注册表/服务名、更新源、签名主体、UI 品牌）。当前通过 `scripts/check-product-identity.mjs` 强制约束一致性，改品牌必须同步改这个 gate。
3. **功能可行性**：一键加速所需的全部底层能力**已经存在**——内存整理（`EmptyWorkingSet`，含会话/属主/前台进程安全检查）、CPU/内存/磁盘采样、启动项管理、临时文件清理、颜色分级。新增工作主要是**组合用例 + 一个紧凑 UI + 一次原子执行与结果解释**，不是从零造轮子。
4. **Web Service 可行性**：可行，但有一个硬约束——**内存整理只能作用于同会话进程**。如果 Web Service 以 Windows 服务（Session 0）方式运行，将无法整理用户桌面会话的进程。因此必须采用"用户会话常驻 agent + 可选系统服务"的双进程拓扑，或限制在交互式会话内运行。
5. **已确认路径**：首版做 **GPL 合规的开源衍生物发行**（自有品牌 + 自有更新源 + 自有签名），功能范围收敛为"品牌改造 + 一键加速（桌面 + 局域网 Web 面板）"，Web 端只暴露监控与加速两类 API，不做全功能 131 个命令的 Web 化。
6. **已确认决策**：GPL 合规发行；产品名「铠大师 Windows 系统管家 / KMaster Windows System Manager」；主体「晟为数科（深圳）科技有限公司 / Sanway Tech Ltd.」；域名 `sanway.tech`；Web 仅局域网访问；品牌 logo 由甲方提供（见 §3.2.1 资产要求）。

---

## 1. 现状勘察

### 1.1 技术栈与分层

| 层 | 位置 | 职责 |
| --- | --- | --- |
| Vue 3 + TS 前端 | `src/` | 纯交互适配器，11 种语言资源（`src/locales/*.json`） |
| Tauri 宿主 | `src-tauri/src/` | 窗口/托盘/悬浮面板/131 个 `#[tauri::command]` |
| Core | `src-tauri/crates/mangodisk-core` | 领域用例：`cleanup` `storage` `applications` `startup` `system_maintenance` `system_resources` `system_settings` `privacy` `history` `reporting` |
| Platform | `src-tauri/crates/mangodisk-platform` | OS 契约与实现（Win32/AppKit/Linux） |
| CLI | `src-tauri/crates/mangodisk-cli` | 二进制 `mangodisk`，已有 `clean` 子命令与 JSON 输出 |
| 提权助手 | `src-tauri/crates/mangodisk-privileged{,-protocol}` | 独立特权进程 + 协议 v4 |
| 测试/门禁脚本 | `scripts/`, `tests/` | 身份、i18n、架构、样式、源码语言、生成物边界检查 |

关键事实：**GUI、CLI、Tauri 命令都是同一个 Core 用例的兄弟适配器**（见 `AGENTS.md`）。这为新增 Web 适配器提供了现成的架构位置，不需要发明新的分层。

### 1.2 与「一键加速」相关的既有能力

| 能力 | 现状位置 | 说明 |
| --- | --- | --- |
| 内存整理 | `core/src/system_resources/release.rs`、`platform/src/system_resources/release/windows.rs` | `EmptyWorkingSet`，校验进程会话与属主 SID，支持排除路径与"跳过前台进程" |
| 系统采样 | `core/src/system_resources/{cpu,memory_sampling,disk,readings,metrics,process_memory,process_cpu}.rs` | 已产出 CPU/内存/磁盘/进程级读数 |
| 颜色分级 | `src-tauri/src/resident/color_rules.rs`、`resident/tray_display/color_state.rs` | 纯函数 + 迟滞（hysteresis），可直接复用阈值语义 |
| 启动项管理 | `core/src/startup`、`commands/startup.rs` | 含服务启动类型、备份恢复值 `MangoDiskStartupRestoreV1` |
| 临时文件清理 | `core/src/cleanup`、`commands/cleanup.rs`、规则 TOML | 声明式规则，含 dry-run / preflight / 受保护路径 |
| 系统优化 | `src/pages/system-optimization`、`core/src/system_settings` | 已有扫描 → 变更 → 回滚的完整流程 |
| 常驻面板 | `src-tauri/src/resident/`、`src/pages/floating-monitor`、`tray-panel` | 托盘/任务栏/悬浮窗三种形态，含性能与内存页 |

### 1.3 品牌身份散点（改名必须覆盖的位置）

| 类别 | 具体位置 | 备注 |
| --- | --- | --- |
| npm 包 | `package.json` `name: "mangodisk"` | 私有包，可自由改 |
| 产品名/二进制 | `tauri.conf.json` `productName` / `mainBinaryName` / 窗口 `title` | `MangoDisk` |
| 应用标识 | `tauri.conf.json` `identifier: app.mangodisk.desktop`、`core/src/lib.rs` `APPLICATION_IDENTIFIER` | 决定数据目录、单实例锁、注册表位置 |
| Windows 组件 | `MangoDiskPrivileged`（提权助手）、`MangoDiskExplorer`（资源管理器集成） | 含服务名、安装路径、协议兼容 |
| 注册表/服务 | `MangoDiskStartupRestoreV1`、服务 `MangoDisk*` | 升级迁移时必须兼容旧值 |
| macOS | `app.mangodisk.cache-dirty-monitor`、bundle id、代码签名 | 首版若只发 Windows 可延后 |
| 前端品牌 | `src/lib/models/shell/application-shell.ts`（`APP_NAME`、`APP_ICON_PATH`、`PROJECT_LINKS`）、`src/components/icons/md-icon-mangodisk.vue`、`public/mangodisk.{png,svg}` | 单一入口，改动集中 |
| 视觉主题 | `src/assets/themes/mango.css` | 主题令牌 |
| 文案 | 11 个 locale JSON + `src/locales/modules/*.ts` | 品牌词、链接、关于页 |
| 外部端点 | 更新 `https://mangodisk.app/api/updates/latest`、反馈、AI 服务、`PROJECT_LINKS` | 上游服务不可继续使用 |
| 打包 | `src-tauri/nsis/`、`icons/nsis/*.bmp`、更新公钥 `plugins.updater.pubkey` | 需自有证书与密钥 |
| 属主字段 | `tauri.conf.json` `publisher`/`copyright`、`package.json` `author`/`homepage`/`repository`、`Cargo.toml` workspace `authors`/`repository` | 必改 |
| 门禁脚本 | `scripts/check-product-identity.mjs`（约 21 条断言） | 不同步修改会直接失败 |

### 1.4 第三方组件与外部依赖风险

- **PawnIO**：Windows 温度传感器依赖的第三方内核组件（`src-tauri/src/services/windows_monitoring.rs`，内嵌引导 + 签名校验 + 提权安装）。属于**独立第三方驱动再分发**，需单独核实其许可证、再分发与签名条款；不满足时首版直接关闭 CPU 温度能力，不影响一键加速。
- **更新公钥/端点**：`plugins.updater.pubkey` 是上游私钥对应的公钥，必须换成自有密钥对，否则无法签发更新。
- **AI 功能**：`commands/ai.rs` 依赖上游托管服务，商用发行应默认关闭或指向自有后端。

---

## 2. 合规评估

### 2.1 事实基础

| 事实 | 依据 |
| --- | --- |
| 许可证 | `LICENSE` 为 GNU GPL v3；`package.json`、`Cargo.toml`、`tauri.conf.json` 均声明 `GPL-3.0-only` |
| 无 CLA | `CONTRIBUTING.md` 未要求签署 CLA 或版权转让 |
| 版权归属 | `git log` 显示至少 10 位不同作者（harry0703、HaiYang、Eliezer Traore、Luiz Felipe Weber 等），版权由各贡献者按贡献部分共有 |
| 无商标政策文件 | 仓库未提供商标许可，`MangoDisk` 名称与 `mangodisk.app` 域名归上游 |
| README 表述 | "free, open source... All core features are free for personal and commercial use under GPL-3.0" |

### 2.2 允许 / 不允许

**允许（无需额外授权）**

- 商用：把衍生物卖给客户、提供付费支持、预装在硬件中售卖。
- 改名、换图标、换主题、加功能、删功能。
- 闭源**自用**（不向第三方分发）。
- 以 SaaS 方式在自己机房运行改造版，通过 HTTP 提供服务——GPLv3 不是 AGPL，**单纯网络使用不触发源码义务**。
- 收费分发，只要同时满足 GPLv3 的分发义务。

**不允许（会构成侵权）**

- 把改造版编译成二进制分发给客户，却以 EULA 限制用户复制、修改、再分发。
- 分发二进制但不提供完整对应源码（含你新增的 Rust/Vue 修改）。
- 声称整体著作权归你司，或删除/隐藏原版权声明与许可证文本。
- 以 `MangoDisk` 名义发行造成来源混淆，或使用其图标、域名、更新源暗示官方背书。
- 静态/动态链接 GPL 代码进闭源产品后整体闭源分发。

**GPLv3 具体条款对应**

| 条款 | 对你的要求 |
| --- | --- |
| §5 | 修改版必须显著标注"已被修改"并注明修改日期；整体仍以 GPLv3 授权 |
| §6 | 分发目标代码时，必须以某种方式提供"对应源码"（随附、书面要约、或网络服务器） |
| §7 | 不得附加额外限制（禁止加"禁止商用""禁止逆向"等条款） |
| §10 | 不得再授权（sublicense）；下游自动获得 GPLv3 |
| §11 | 贡献者专利许可随之传递 |
| §8 | 违约即终止授权；首次违约有 30 天补救期 |

### 2.3 四条路径对比

| 路径 | 做法 | 合规 | 成本 | 商业价值 | 结论 |
| --- | --- | --- | --- | --- | --- |
| **A. GPL 合规衍生发行** | 自有品牌 + 自有签名/更新源，随包提供完整源码与修改声明 | ✅ | 低（1–2 人周法务+工程） | 可卖、可收费、可预装；竞品可合法复制你的改动 | **首版推荐** |
| **B. 商业再许可** | 与全部版权人签协议，取得闭源/双许可权利 | ✅ | 中高（谈判周期不可控，需覆盖所有贡献者） | 可闭源、可做专有增值 | 若必须闭源则唯一正路 |
| **C. Clean-room 重写** | 不复制代码，只借鉴产品思路，独立实现 | ✅（但需严格隔离） | 高（6–12 人月） | 完全自主 | 长期选项 |
| **D. 仅内部使用 / SaaS** | 不分发二进制，只在自己环境运行并对外提供 API | ✅ | 低 | 无法卖给客户本地部署 | 作为过渡形态可行 |

### 2.4 推荐路线（A 为基线，B 为可选升级）

1. **首版走 A**：以自有品牌发布 GPL-3.0 衍生物，随安装包与官网提供源码包（含 `git` 历史或等价 diff 说明）、`NOTICE`/`CHANGELOG-FORK` 修改声明、完整 `LICENSE`、第三方许可证清单，并在"关于"页给出源码获取入口。
2. **同时启动 B 的谈判**：给上游主作者发正式邮件，说明商用意图，请求 (a) 商业再许可，或 (b) 对特定模块的双许可。注意：**即使主作者同意，其他贡献者的部分仍需其本人授权**，因此协议应覆盖"贡献者名单确认"或要求对方提供其已获得的贡献者授权。
3. **不要做的事**：先闭源上线再补授权；把 GPL 代码混进闭源产品线；用上游商标做市场宣传。

### 2.5 商标与品牌

- 必须全量替换 `MangoDisk` / `mangodisk` / 芒果相关视觉，避免来源混淆。
- 新名称需先做商标检索（中国商标网 + 目标市场），并注册第 9 类（计算机软件）、第 42 类（软件服务）。
- 保留"基于 MangoDisk 3.0.1 修改"的事实陈述（这是 GPLv3 §5 的要求，也有利于商誉）。
- 不得使用 `mangodisk.app` 域名、其图标、其更新源。

### 2.6 发行合规交付清单（DoD）

- [ ] `LICENSE` 保留 GPLv3 全文；新增 `COPYRIGHT` 列出上游作者与你的修改版权
- [ ] `NOTICE` / `CHANGELOG-FORK.md`：修改清单、日期、修改者
- [ ] 源码获取：安装包内 `SOURCE-OFFER.txt` + 官网下载页 + 关于页链接（三者同一版本号）
- [ ] 第三方许可证清单（`cargo deny` / `cargo about` + `pnpm licenses list` 产物）
- [ ] EULA 不含与 GPLv3 冲突的条款（须法务逐条比对 §7）
- [ ] 隐私政策覆盖：遥测、AI 调用、更新检查、反馈上传
- [ ] 软件著作权登记（如需）：仅登记你新增部分，说明衍生关系
- [ ] 代码签名证书（Windows EV/OV）+ SmartScreen 声誉积累
- [ ] 若预装或随硬件分发：确认 GPLv3 §6 "Installation Information" 是否适用

> ⚠️ 本节为工程视角的合规分析，不构成法律意见。正式发行前请法务复核，尤其是 EULA、软件著作权登记与再许可协议文本。

---

## 3. 产品改造方案

### 3.1 设计原则

1. **单一事实源**：新增 `brand/product.json`（品牌清单），所有身份字段由它派生；`check:identity` 改为校验"代码 == 清单"，而不是校验"代码 == MangoDisk"。
2. **结构化改动与行为改动分离**：品牌替换单独一个 PR（纯字符串/资源），功能开发单独 PR。否则 Review 无法判断行为差异。
3. **可升级**：`identifier` 与数据目录变更必须带迁移，不能让老用户丢历史记录。
4. **最小改造**：首版不改 Core 领域边界、不改 131 个命令、不重构 UI 信息架构。

### 3.2 品牌清单（新增 `brand/product.json`）

```json
{
  "displayName": "铠大师 Windows 系统管家",
  "shortName": "铠大师",
  "displayNameEn": "KMaster Windows System Manager",
  "shortNameEn": "KMaster",
  "legalOwner": "晟为数科（深圳）科技有限公司",
  "legalOwnerEn": "Sanway Tech Ltd.",
  "bundleIdentifier": "tech.sanway.kmaster",
  "binaryName": "KMaster",
  "cliName": "kmaster",
  "privilegedName": "KMasterPrivileged",
  "explorerIntegrationName": "KMasterExplorer",
  "startupBackupValue": "KMasterStartupRestoreV1",
  "dataDirName": "KMaster",
  "website": "https://sanway.tech",
  "supportEmail": "support@sanway.tech",
  "sourceOfferUrl": "https://sanway.tech/kmaster/source",
  "updateEndpoint": "https://sanway.tech/kmaster/updates/latest",
  "copyright": "Copyright © 2026 晟为数科（深圳）科技有限公司 (Sanway Tech Ltd.)",
  "upstreamNotice": "基于 MangoDisk 3.0.1（GPL-3.0-only）修改"
}
```

字段落点说明：

| 字段 | 落点 |
| --- | --- |
| `displayName` / `shortName` | 窗口标题、安装器、关于页、托盘提示 |
| `displayNameEn` | `package.json` `description`、安装器英文语言、README |
| `legalOwner` / `legalOwnerEn` | `publisher`、`copyright`、`author`、EULA |
| `bundleIdentifier` | Tauri `identifier`、`APPLICATION_IDENTIFIER`、数据目录、 macOS 身份 |
| `binaryName` | 主程序 exe、安装目录、NSIS 卸载注册项 |
| `cliName` | CLI bin 名（`kmaster`）与 README 命令示例 |
| `privilegedName` | 提权助手 exe / 服务名 / 协议安装路径 |
| `explorerIntegrationName` | 资源管理器扩展 |
| `startupBackupValue` | 启动项恢复的注册表值名（**迁移时需读取旧值 `MangoDiskStartupRestoreV1`**） |
| `updateEndpoint` | `plugins.updater.endpoints`；**路径需与实际部署的更新服务一致**，部署侧另需准备签名密钥对对应的私钥 |
| `sourceOfferUrl` | 关于页"获取源代码"入口、安装包 `SOURCE-OFFER.txt` |

#### 3.2.1 品牌资产要求（logo）

甲方提供的 logo 为金色圆角方形底 + 深棕盾形/六边形轮廓。工程侧需要：

1. 原始矢量或 ≥1024px 透明底 PNG，命名为 `brand/logo.png`（或 `brand/logo.svg`）放入仓库。
2. 由 `scripts/apply-brand.mjs`（或专用 `scripts/render-icons.mjs`）派生：
   - 应用图标：`32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.ico`、`icon.icns`
   - 托盘/任务栏小尺寸（16/20/24/32 px，需在深色任务栏上可辨识）
   - NSIS 安装器位图：`installer-header.bmp`、`installer-sidebar.bmp`
   - 前端：`public/kmaster.svg` / `kmaster.png`
3. 建议同时产出单色（non-color）版本用于系统托盘，避免金色在浅色任务栏上对比度不足。

> 当前 logo 仅以对话附件形式提供，尚未落盘；需要把原始文件放入 `brand/` 后才能生成上述资产。

派生脚本 `scripts/apply-brand.mjs`（一次性 + CI 校验）：

- 生成/校验 `package.json`、`tauri.conf.json`、`Cargo.toml` 的属主字段
- 生成 `src/lib/models/shell/application-shell.ts` 的品牌常量与链接
- 生成 `src-tauri/src/brand.rs`（`PRODUCT_NAME`、`PRODUCT_IDENTIFIER`、`HELPER_NAME` 等），供 Rust 侧统一引用，替换现状散落的 `MangoDisk` 字面量
- 生成 `src-tauri/nsis/brand.nsh` 与图标需求清单

### 3.3 改名执行清单（按依赖顺序）

| 步 | 动作 | 影响面 | 验收 |
| --- | --- | --- | --- |
| 1 | 新增 `brand/product.json` + `apply-brand.mjs` | 新增 2 文件 | 脚本幂等，重复运行无 diff |
| 2 | 替换 `package.json` / `Cargo.toml` / `tauri.conf.json` 属主与名称 | 3 文件 | `pnpm type-check` 通过 |
| 3 | 替换 `APPLICATION_IDENTIFIER` 与 `brand.rs` 常量 | core + 宿主 | `cargo test -p mangodisk-core` 通过 |
| 4 | 数据目录迁移：启动时检测旧 identifier 目录 → 复制/移动偏好、历史、备份 | `core`/宿主启动路径 | 新增迁移测试：旧目录存在时迁移一次且不覆盖新数据 |
| 5 | 二进制/服务/资源管理器扩展改名 | `MangoDiskPrivileged`、`MangoDiskExplorer` | 安装/卸载干净，服务名无残留 |
| 6 | 注册表兼容：读取旧 `MangoDiskStartupRestoreV1` 并迁移到新值 | `core/src/startup` | 升级后可正确恢复被禁用的启动项 |
| 7 | 视觉资源：图标（含 tray/taskbar 多尺寸）、主题令牌、安装器位图 | `src/assets`、`src-tauri/icons`、`nsis` | 三形态（托盘/任务栏/悬浮窗）显示正常 |
| 8 | 文案：11 locale 品牌词、关于页、错误码提示 | `src/locales/**` | `pnpm check:i18n` 通过，键集合一致 |
| 9 | 外部端点：更新、反馈、AI、项目链接 | 前端 + 宿主 | 无请求命中 `mangodisk.app` |
| 10 | 更新密钥：生成自有密钥对，替换 `pubkey`/`endpoints` | `tauri.conf.json` | 用旧版本能升级到新版本（签名校验通过） |
| 11 | 改写 `check-product-identity.mjs` 为清单驱动 | `scripts` | `pnpm check:identity` 通过 |
| 12 | `NOTICE` / `COPYRIGHT` / 源码包流水线 | 仓库根 + CI | 发布产物含源码获取入口 |

**风险点**：`APPLICATION_IDENTIFIER` 同时影响单实例锁与提权助手协议；助手协议 v4 会对旧请求直接拒绝（见 `CONTRIBUTING.md`）。改名后必须做一次**从旧版升级到新版**的完整回归，而不只是全新安装。

### 3.4 面貌与产品性质调整

- **产品性质**：从"磁盘清理工具"定位为"Windows 系统加速与空间治理"，首屏给出一键加速入口，磁盘清理下沉为二级能力。
- **信息架构**：首页 = 加速卡（动态图标 + 一键加速 + 最近一次结果）；现有 11 个页面保留，导航顺序调整为先"加速/清理"，后"高级"。
- **视觉**：`src/assets/themes/` 增加自有主题，保留 `mango.css` 作为可选主题以免大面积回归；改 `base-tokens.css` 的色板与圆角，不动组件结构。
- **语气**：官网/文案避免"清理注册表""深度优化注册表"等高风险承诺（见 §4.4 风险分级）。

---

## 4. 一键加速功能设计

### 4.1 交互定义

```
┌──────────────────────────────────────────────┐
│  CPU 23%     内存 78%     C: 91%      [✈]   │
│   ●绿          ●黄         ●红         一键加速│
└──────────────────────────────────────────────┘
```

- **动态图标组**：三个指标（CPU 使用率、内存使用率、系统盘使用率），每秒或每 2 秒刷新，颜色绿/黄/红。
- **颜色阈值**（建议，可配置）：`< 60%` 绿；`60%–85%` 黄；`> 85%` 红。磁盘与内存可各用一套（磁盘 70/90 更合理）。
- **点击行为**：点击飞机 → 立即执行一次"加速计划" → 执行中飞机进入旋转态、图标暂停刷新 → 完成后 800ms 内刷新读数并在下方展开一行结果摘要（释放内存量、关闭项数、清理空间）。
- **二次点击**：执行中禁止重复触发（返回 `Busy`），与现有 `memory_release` 的串行锁语义一致。
- **可展开**：点指标进入现有悬浮面板对应页（复用 `PanelPage::Cpu/Memory/Disk`）。

### 4.2 加速计划的能力映射

| 步骤 | 复用 | 新增 | 默认启用 | 可逆 |
| --- | --- | --- | --- | --- |
| 1. 内存整理 | `system_resources::release` | — | ✅ | ✅ 可逆（内存页换出） |
| 2. 临时文件清理 | `cleanup` 规则子集（用户临时目录、浏览器缓存、缩略图缓存） | 规则集合分组标记 `boost` | ✅ | ⚠️ 不可逆，需 preview |
| 3. 启动项延迟/禁用 | `startup` | 只接受"可安全禁用"白名单 | ❌ 默认关闭 | ✅ 有备份 |
| 4. 结束高占用进程 | `resident` 已有 quit/force-quit | 候选筛选 | ❌ 默认关闭，需显式勾选 | ❌ 可能丢数据 |
| 5. 系统设置优化 | `system_settings` | — | ❌ 首版不做 | ✅ 有回滚 |

**首版范围**：只做 1 + 2，且 2 只对"可安全删除"规则生效（临时目录、缓存），不碰下载目录、不碰用户文档。3/4/5 作为 P1。

### 4.3 Core 领域设计（新增 `core/src/boost`）

保持既有分层：用例在 Core，副作用在边界。

```rust
// core/src/boost/plan.rs
pub struct BoostOptions {
    pub include_memory: bool,
    pub include_temp_cleanup: bool,
    pub include_startup: bool,     // P1
    pub dry_run: bool,
}

pub enum BoostStep {
    MemoryRelease,
    TempCleanup { rule_ids: Vec<String> },
    StartupDisable { item_ids: Vec<String> }, // P1
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostPlan {
    pub schema_version: u32,
    pub steps: Vec<BoostStepPreview>,   // 名称、预计影响、是否可逆、风险级别
    pub estimated_reclaim_bytes: Option<u64>,
    pub requires_elevation: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostOutcome {
    pub schema_version: u32,
    pub status: BoostStatus,            // Completed | Partial | Cancelled | Busy | Unsupported | Failed
    pub steps: Vec<BoostStepOutcome>,   // 每步 status + observed_delta_bytes + diagnostic
    pub observed_memory_reduction_bytes: Option<u64>,
    pub reclaimed_bytes: Option<u64>,
    pub elapsed_ms: u64,
}

pub enum BoostStatus { Completed, Partial, Cancelled, Busy, Unsupported, Failed }
```

要点：

- `plan()` 是**只读**的：给预览，不执行。
- `run()` 串行加锁，逐步执行，**单步失败不中断后续可执行步骤**，最终状态为 `Partial`。
- 不伪造收益：沿用现有 `MemoryReleaseResult.observed_reduction_bytes` 的语义（系统级观测，不宣称精确归因）。
- 不把平台细节放进 Core：`EmptyWorkingSet` 仍在 `platform`。

**目录结构**（遵循 AGENTS.md：不建 `common`/`utils`，按域拆分）：

```
src-tauri/crates/mangodisk-core/src/boost/
  mod.rs            // 用例入口：plan / run
  plan.rs           // 计划构建与预览（纯计算）
  execute.rs        // 串行执行、取消、部分失败
  models.rs         // BoostPlan / BoostOutcome / 枚举
  thresholds.rs     // 绿/黄/红阈值与分级（纯函数，可测）
  tests.rs
```

### 4.4 安全与风险分级（对齐 winMgr 的经验）

| 动作 | 级别 | 需管理员 | 可逆 | 保护措施 |
| --- | --- | --- | --- | --- |
| 内存整理 | L3 可逆修改 | 否 | ✅ | 白名单 + 跳过前台 + 会话/属主校验 + 最小收益阈值 |
| 临时文件清理 | L5 不可逆删除 | 部分 | ❌ | dry-run + preflight + 受保护路径 + 规则白名单 |
| 启动项禁用 | L4 备份后修改 | 是 | ✅ | 备份值 + 只读项保护 + 恢复入口 |
| 结束进程 | L7 彻底清理 | 否 | ❌ | 显式勾选 + NEVER_KILL 名单 + 二次确认 |

**必须继承的不变量**（来自 `AGENTS.md` 与现有实现）：

1. 预览先于执行；2. 受保护路径不可触碰；3. 符号链接/重解析点不跟随；4. 执行前 preflight；5. 显式确认；6. 执行后验证；7. 能力不可用时安全降级（返回 `Unsupported`，不静默跳过）。

**内存整理白名单**（沿用上游已验证的集合，并保留现有代码中的会话/属主检查）：

```
lsass.exe  svchost.exe  alg.exe  explorer.exe  winlogon.exe
```

补充建议：`csrss.exe`、`wininit.exe`、`services.exe`、`dwm.exe`、`Registry`、本进程自身、提权助手进程。单进程最小收益阈值 20 MB，单次最多 200 个进程（避免 I/O 抖动大于收益）。

### 4.5 与 winMgr-mcp-server 的关系

| 项 | winMgr 实现 | 本项目落地方式 |
| --- | --- | --- |
| 语言/形态 | Python（`src/lib/mem_boost.py`，约 619 行；`domains/boost/logic.py` 454 行） | Rust Core 用例 + Platform 原生调用 |
| 内存整理 | `SetProcessWorkingSetSize(h,-1,-1)` | 已存在，复用 `EmptyWorkingSet` |
| 规则库 | XML 解密 → 39 项 7 类 | **不迁移**：改造成声明式 TOML 规则（符合 AGENTS.md 第 3 条），只迁移"哪些类别值得做"的判断 |
| 深度优化 | 计划任务/服务/Run 键禁用 | P1 只做启动项（已有 `startup` 域），服务与驱动**不做** |
| 结果呈现 | `ai-ux-result` 交互页 | 复用本项目 `md-*` 组件与风险弹窗 |
| 审批/分级 | L3/L4/L7 审批门 | 复用现有确认对话框 + 新增 `boost` 风险模型 |

**边界要求**：winMgr 文档中标注为"逆向得到"的产物（解密后的 `SysOptLib.xml`、基线产品白名单/记忆文件原样内容）**不得进入商用发行物**；只迁移你自己的实现逻辑与实测结论（如"整理 84 个进程释放约 1 GB""25 个因权限失败"）。

### 4.6 前端组件

```
src/components/boost/
  md-boost-strip.vue        // 三指标 + 飞机按钮（紧凑条）
  md-boost-result.vue       // 一行结果摘要 + 展开详情
src/lib/models/boost/boost.ts        // 类型（与 Rust serde 对齐）
src/lib/services/boost/boost-service.ts // 唯一传输入口
src/pages/home/                       // 首屏加速卡
```

复用现有：

- 采样：`ResidentService.reading()` / `monitoring_get_reading`（含 CPU/内存/磁盘）；
- 颜色：`resident/color_rules.rs` 的阈值语义，前端只做展示映射，不重算阈值；
- 图标：`ICON_NAMES` 体系，新增 `boost` 图标。

**无障碍与性能**：图标组使用 `aria-live="polite"` 播报变化但限流；采样在窗口不可见时降频（沿用 resident runtime 的 demand 机制）。

### 4.7 错误与降级

| 场景 | 表现 |
| --- | --- |
| 非 Windows | 隐藏飞机按钮，指标只读（`Unsupported`） |
| 无管理员权限且计划含需提权步骤 | 计划预览标注，执行时跳过该步并返回 `Partial` |
| 已有加速在执行 | `Busy`，按钮禁用 2 秒 |
| 采样失败 | 对应指标显示 `—`，不显示 0%，不弹错误 |
| 清理步骤被 preflight 拒绝 | 该步 `Failed`，其余继续，结果中说明原因（路径 + 原因码，不泄漏内容） |

---

## 5. Web Service 方案

### 5.1 目标与硬约束

**目标**：同一**局域网**内的另一产品（Web 端）远程使用"监控 + 一键加速"，体验与桌面 GUI 接近。

**范围决定**：仅局域网访问（已确认），**不做公网中继/内网穿透**；需要公网时由客户侧 VPN/网关解决，产品不承担。

**约束**：

1. **会话隔离**：`EmptyWorkingSet` 只能作用于本会话、同属主、有权限的进程。Windows 服务运行在 Session 0，无法整理用户会话进程。
2. **必须复用 Core**：不得为 Web 复制一份业务逻辑。
3. **默认最小暴露**：默认关闭；开启后默认只监听 `127.0.0.1`，"允许局域网访问"是显式开关，开启时必须：绑定指定私网网卡（不监听 `0.0.0.0` 的意外网卡）、启用 HTTPS、强制令牌。
4. **不引入第二条身份体系**：认证复用安装实例身份（`http/installation-identity-service.ts` 已有基础）。
5. **仅私网地址**：监听地址属于 RFC1918（`10/8`、`172.16/12`、`192.168/16`）或链路本地；拒绝公网地址绑定并向用户说明。

### 5.2 三种拓扑

| 方案 | 结构 | 优点 | 缺点 | 结论 |
| --- | --- | --- | --- | --- |
| **A. 纯 Web 版** | 浏览器 → 服务器（独立机器）→ 该机器上的 agent | 集中管理 | 只能管理服务器自己，不能管理用户 PC | 不符合"宿主 Windows"语义 |
| **B. 本机常驻 + 本地 API** | 每台 PC 一个托盘进程（现有 Tauri 进程）+ 内嵌 HTTP | 会话正确、体验最好、改造最小 | 需处理端口/鉴权/浏览器跨域 | **推荐（首版）** |
| **C. 系统服务 + 用户态 agent** | 服务负责提权与持久化，agent 跑在用户会话 | 支持未登录时管理 | 双进程通信、安装复杂度高 | P1（需要远程/多用户时） |

**推荐 B**：在现有 Tauri 进程中内嵌一个 axum 服务（首版不做独立 server 二进制，见 §5.3），复用同一 Core。局域网内另一产品/浏览器直接访问 `https://<pc-ip>:<port>`，无需中继。

### 5.3 代码落点

新增 crate：

```
src-tauri/crates/kmaster-server/
  src/lib.rs         // 路由装配 + serve()，供 Tauri 内嵌复用
  src/routes/mod.rs
  src/routes/health.rs
  src/routes/monitor.rs
  src/routes/boost.rs
  src/auth.rs        // 令牌、Origin/Host 校验、速率限制、配对码
  src/tls.rs         // 自签证书生成/加载（局域网 HTTPS）
  src/events.rs      // SSE 推送
```

- 依赖 `mangodisk-core` + `mangodisk-platform`，**不依赖 tauri**；首版只作为 lib 被 Tauri 宿主内嵌，不单独出二进制（P1 再考虑）。
- Tauri 侧通过 `setup` 调用 `kmaster_server::serve(bind, token, app_state)` 内嵌启动；关闭开关时不监听。
- Web 前端产物：`pnpm build:web` 复用同一套 Vue 源码，以 `VITE_TRANSPORT=http` 构建为静态资源，由内嵌服务托管（`/` → `index.html`），保证同源、免 CORS。
- 前端复用：新增 `src/lib/services/transport/`，定义 `invoke()` 与 `subscribe()` 两个抽象；Tauri 实现包装 `@tauri-apps/api`，HTTP 实现走 `fetch`/`EventSource`。**首版只让 boost + monitor 两个服务走抽象层**，其余 129 个命令保持现状，避免大爆炸式改造。

```ts
// src/lib/services/transport/transport.ts
export interface Transport {
  invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  subscribe<T>(event: string, handler: (payload: T) => void): Promise<() => void>;
}
```

### 5.4 API 契约（v1）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/v1/health` | 版本、平台、能力位（`canBoost`、`canSample`、`elevated`） |
| GET | `/api/v1/monitor/snapshot` | CPU/内存/系统盘读数 + 颜色分级 + 时间戳 |
| GET | `/api/v1/monitor/stream` | SSE，按节奏推送 snapshot（默认 2s，可 `?interval=1..10`） |
| POST | `/api/v1/boost/plan` | body: `BoostOptions` → `BoostPlan`（只读） |
| POST | `/api/v1/boost/run` | body: `BoostOptions` → `BoostOutcome`（同步返回，最长 30s；超时返回 202 + jobId） |
| GET | `/api/v1/boost/jobs/{id}` | 查询长任务结果 |
| GET | `/api/v1/boost/last` | 最近一次结果（供 Web 首屏） |

统一错误体：

```json
{ "error": { "code": "boost.busy", "message": "...", "nativeCode": null } }
```

`code` 为稳定枚举（与 AGENTS.md "不得让 UI 从自由文本推断行为"一致），前端按 code 映射文案。

### 5.5 安全模型

| 风险 | 措施 |
| --- | --- |
| 未授权访问 | 安装时生成 256-bit 实例密钥；Web 端通过"配对码"（一次性、5 分钟有效）换取短期 Bearer Token；Token 可撤销 |
| 浏览器跨站攻击 | 校验 `Origin`/`Host`（防 DNS rebinding）；`POST` 要求自定义头（触发预检）；`SameSite` 不依赖 Cookie 承载凭证 |
| 局域网暴露 | 默认 `127.0.0.1`；"允许局域网访问"为显式开关：选择私网网卡、拒绝公网/通配地址、强制令牌、Windows 防火墙规则仅放行"专用网络"配置的下行端口 |
| 明文传输 | 局域网访问必须 TLS：首次开启生成自签证书（含本机 IP SAN，存于应用数据目录），浏览器首次访问接受一次例外；支持用户导入自有证书；拒绝非回环 + 非 TLS 监听 |
| 滥用加速 | 速率限制（如 6 次/分钟）、并发 1、审计日志（时间、来源 IP、计划、结果） |
| 权限提升 | Web 侧**不**提供 UAC 触发；需提权的步骤在无权限时返回 `Partial` |
| 信息泄漏 | 快照不含进程名/路径/用户名；错误信息不含完整路径（可用文件名） |

### 5.6 部署形态

| 形态 | 说明 | 适用 |
| --- | --- | --- |
| 桌面进程内嵌 | 现有安装包内"设置 → 远程面板"开关，默认关闭；开启后可复制访问地址与一次性配对码 | **首版唯一形态** |
| 独立 server 二进制 | 不作为首版交付物 | 推迟（P1） |
| Windows 服务 + 用户 agent | 不作为首版交付物 | 推迟（P1） |

**安装与启用**：NSIS 不默认创建防火墙规则；首次开启"允许局域网访问"时由应用调用 `netsh advfirewall`（或 Windows Firewall API）添加仅限私有配置文件的入站规则，关闭时删除。开机自启沿用 `tauri-plugin-autostart`。

### 5.7 体验一致性策略

- 同一套 Vue 组件与 i18n 资源；Web 端只换"外壳"（无托盘、无原生菜单）。
- 采样节奏、颜色阈值、结果文案全部来自后端/共享常量，前端不重算。
- 差异点显式标注：Web 端不提供"结束进程""打开资源管理器"等依赖原生 UI 的能力（能力位控制隐藏，而不是报错）。

---

## 6. 开发计划

### 6.1 阶段划分（按 1–2 名工程师估算）

| 阶段 | 内容 | 产出 | 工期 | 依赖 |
| --- | --- | --- | --- | --- |
| **P0 合规与法务** | 路径 A 落地：商标检索（"铠大师/KMaster" 第 9、42 类）、EULA/隐私政策起草、第三方许可证审计（`cargo deny`/`pnpm licenses`）、PawnIO 条款核实、软著登记咨询 | 合规结论书、许可证清单、EULA/隐私政策、商标检索报告 | 1–2 周（与 P1 并行） | 法务/业务 |
| **P1 品牌改造** | 品牌清单、派生脚本、身份替换（`tech.sanway.kmaster`）、数据迁移、logo 派生资产、视觉/文案、更新密钥与端点、身份门禁改造、GPL 交付物（NOTICE/COPYRIGHT/源码包） | 可安装的「铠大师」版本，`pnpm check` 全绿 | 2 周 | logo 原图落盘 |
| **P2 Core 一键加速** | `boost` 域（plan/execute/models/thresholds）、复用 release + cleanup、单元测试与安全边界测试 | Core 用例 + CLI 子命令 `kmaster boost`（便于自动化验证） | 2.5 周 | 无（可与 P1 并行） |
| **P3 桌面 UI** | 首屏加速卡、指标条（CPU/内存/C盘 + 红黄绿）、飞机按钮与结果摘要、设置项（阈值/包含项/远程面板）、无障碍 | 桌面端可用 | 1.5 周 | P2 |
| **P4 局域网 Web 面板** | `kmaster-server`（内嵌 axum）、配对码/令牌、HTTPS 自签、SSE、`transport` 抽象、`/` 托管 Web 构建、防火墙规则开关 | 局域网内浏览器可用的监控+加速 | 3 周 | P2、P3 |
| **P5 质量与发布** | 全量测试、升级回归、Windows 代码签名、安装包、源码包与官网页面（`sanway.tech`）、发布说明 | 首个可发行版本 v1.0.0 | 2 周 | P1–P4 |

合计约 **10–12 周**（单人串行 14 周左右）。

### 6.2 里程碑与验收

| 里程碑 | 验收标准 |
| --- | --- |
| M1 品牌可安装 | 全新安装 + 从上游 3.0.1 升级均成功；用户可见界面/目录/注册表/服务无 `MangoDisk` 残留（源码中上游版权与 `NOTICE` 的引用除外）；`pnpm check` 与 `cargo test -p mangodisk-core` 通过 |
| M2 加速可用 | 冷启动后点击加速，内存读数可见下降；重复点击返回 Busy；无权限环境返回 Partial 而非崩溃；dry-run 不产生任何副作用（用文件 mtime / 内存读数验证） |
| M3 Web 可用 | 浏览器完成配对 → 看到实时指标 → 触发加速 → 结果与桌面端一致；未授权请求 401；跨站 POST 被拒 |
| M4 可发行 | 签名安装包、源码包、NOTICE、许可证清单齐备；升级后历史记录不丢 |

### 6.3 任务级拆分

**P1 品牌改造（按 PR 顺序）**

1. PR-01：`brand/product.json` + `scripts/apply-brand.mjs`（生成属主字段、`brand.rs`、`application-shell.ts` 常量）；`pnpm check:identity` 改为清单驱动
2. PR-02：logo 原图落盘 `brand/logo.png` → `scripts/render-icons.mjs` 生成全套 ico/png/icns/nsis 位图/托盘单色版；替换 `public/` 与 `md-icon-*`
3. PR-03：identifier / 二进制 / 服务 / 提权助手改名（`KMaster` / `KMasterPrivileged` / `KMasterExplorer`），保持提权协议 v4 不变
4. PR-04：数据迁移模块 + 测试（旧 `app.mangodisk.desktop` 目录 → `tech.sanway.kmaster`；旧注册表值 `MangoDiskStartupRestoreV1` → `KMasterStartupRestoreV1`）
5. PR-05：11 个 locale 品牌词/链接/关于页；新增"开源合规"区块（源码获取入口、上游声明、修改声明）
6. PR-06：更新端点与公钥替换；AI/反馈/遥测端点替换或禁用；`PROJECT_LINKS`
7. PR-07：`NOTICE`、`COPYRIGHT`、`CHANGELOG-FORK.md`、`SOURCE-OFFER.txt`、CI 源码包产物（tag → zip + 校验和）

**P2 Core 一键加速**

1. `core/src/boost/thresholds.rs` + 单测（边界 59/60/85/86）
2. `core/src/boost/plan.rs`：根据 options + 当前能力构建计划（纯函数，注入 fake capability）
3. `core/src/boost/execute.rs`：串行锁、取消、部分失败、结果聚合
4. 接入 `cleanup` 的规则子集：为规则增加 `boost` 分组标签（TOML 字段），通过 `check:rule-sources` 校验
5. CLI `boost` 子命令（`--dry-run`、`--json`），二进制名 `kmaster`
6. Tauri 命令 `boost_plan` / `boost_run` / `boost_last_result`
7. 集成测试：模拟低权限、模拟采样失败、模拟清理被拒
8. 日志：`boost_started`/`boost_step_finished`/`boost_finished`，含步骤、原因码、耗时，不含文件内容

**P3 桌面 UI**

1. `md-boost-strip.vue`（三指标 + 颜色 + 飞机按钮）及组件测试
2. 首屏加速卡接入 `ResidentService.reading()` 采样与 `boost_*` 命令
3. `md-boost-result.vue` 结果摘要与展开详情；错误码到文案映射（11 locale）
4. 设置：阈值、包含步骤、`远程面板` 分组（局域网开关/端口/配对码/证书）
5. 窗口不可见时降频采样；`aria-live` 限流播报

**P4 局域网 Web 面板**

1. `kmaster-server`：路由骨架、`health`、鉴权中间件（令牌/Origin/Host/速率限制）
2. `monitor/snapshot` + `monitor/stream`（SSE）
3. `boost/plan`、`boost/run`、`boost/last`、长任务 job 查询
4. `tls.rs`：自签证书生成（IP SAN）、加载用户证书；仅私网地址校验
5. 配对码流程：桌面端生成/展示/撤销，Web 端兑换短期 Token
6. 前端 `transport` 抽象 + HTTP 实现；`pnpm build:web`（`VITE_TRANSPORT=http`）；服务端静态托管
7. 防火墙规则开关；Web 能力位隐藏（无结束进程/无原生打开）
8. API 集成测试：401/403/预检/限流/SSE 断线重连

### 6.4 需要同步更新的门禁与文档

| 文件 | 改动 |
| --- | --- |
| `scripts/check-product-identity.mjs` | 改为读 `brand/product.json` 校验 |
| `scripts/check-source-architecture.mjs` | 加入 `boost` 域与 `kmaster-server` crate 的依赖方向规则（server 不得依赖 tauri） |
| `scripts/check-i18n-usage.mjs` | 新键 `boost.*` 纳入校验 |
| `AGENTS.md` | 新增 `boost`、`server` 域边界与验证命令 |
| `CONTRIBUTING.md` | 品牌清单与新门禁说明 |
| `README*.md` | 属主、许可证、源码获取、上游致谢 |

---

## 7. 测试与质量

| 层次 | 内容 |
| --- | --- |
| Core 单测 | 阈值边界、计划构建、结果聚合、部分失败、取消 |
| 平台测试 | 内存整理白名单/会话/属主（复用现有 `windows` 测试）；不可逆操作只在一次性 VM 上用显式 allowlist 验证 |
| 契约测试 | `BoostOutcome` JSON schema 快照，保证 Web/GUI 一致 |
| API 测试 | 401/403、Origin 校验、速率限制、SSE 断线重连 |
| 前端 | 组件测试（指标渲染、Busy 态、颜色映射）、transport 双实现同一套用例 |
| 回归 | 从上游 3.0.1 升级、旧数据目录迁移、旧注册表备份值迁移 |
| 性能 | 加速耗时（目标 < 8s）、采样对 CPU 的影响（目标 < 1%）、SSE 2s 节奏下的内存稳定 |

必跑命令：`pnpm check`、`cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core`；跨平台改动需在 macOS 与 Windows 各跑一遍，不可用时在变更说明中声明未验证范围。

---

## 8. 风险登记

| # | 风险 | 影响 | 概率 | 应对 |
| --- | --- | --- | --- | --- |
| R1 | 误判"改名即可闭源" | 法律风险（侵权、下架、索赔） | 高 | P0 出书面结论；EULA 法务复核；发行包内置源码获取 |
| R2 | Web Service 以 Session 0 运行导致加速无效 | 功能失效 | 中 | 拓扑 B；启动时检测会话并返回 `Unsupported` + 说明 |
| R3 | 内存整理收益被夸大引发投诉 | 商誉 | 中 | 只报系统级观测值，附"可能被系统立即换回"的说明 |
| R4 | 临时文件清理误删 | 数据损失 | 中 | 只启用白名单规则；dry-run 默认开启；受保护路径 |
| R5 | 改名导致升级失败/数据丢失 | 用户流失 | 中 | 迁移测试 + 双读兼容 + 灰度发布 |
| R6 | 第三方驱动（PawnIO）再分发条款不清 | 合规 | 中 | 首版关闭温度能力；核实后再启用 |
| R7 | 更新签名密钥配置错误 | 无法升级 | 低 | CI 校验签名链路 + 旧版→新版实测 |
| R8 | 端口暴露被滥用 | 安全事件 | 中 | 默认回环 + 令牌 + TLS 强制 + 审计 |
| R9 | 上游大版本变更导致合并困难 | 维护成本 | 中 | 保持改造分层（品牌层/boost 层/server 层可独立 patch），定期 rebase |

---

## 9. 决策记录

### 已确认（2026-12-16）

| # | 决策 | 结果 |
| --- | --- | --- |
| D1 | 发行合规路径 | **路径 A**：GPL-3.0 合规发行（不谈判闭源再许可；后续如需闭源另行评估） |
| D2 | 产品名称 | 铠大师 Windows 系统管家 / KMaster Windows System Manager；短名「铠大师 / KMaster」 |
| D3 | 公司主体 | 晟为数科（深圳）科技有限公司 / Sanway Tech Ltd. |
| D4 | 域名 | `sanway.tech`（官网、更新源、源码获取页均挂在此域） |
| D5 | Web 访问范围 | 仅局域网，不做公网中继/穿透 |
| D6 | 应用标识 | `tech.sanway.kmaster` |
| D7 | 品牌资产 | logo 由甲方提供（金色圆角方形 + 深棕盾形），需补交原始文件用于派生图标 |

### 仍需补充/确认（不阻塞 P1 启动）

1. **logo 源文件**：请将原始 PNG（≥1024px、透明底）或 SVG 保存到 `brand/logo.png`（或 `brand/logo.svg`）。当前仅对话附件，无法写入仓库二进制；同时建议确认单色托盘版是否接受自动生成。
2. **商标**：P0 内完成「铠大师」「KMaster」在 9/42 类的近似检索与申请（如未注册，存在被抢注/驳回风险）。
3. **更新服务部署**：`https://sanway.tech/kmaster/updates/latest` 需要实际服务与签名密钥对；若更新服务另有子域（如 `updates.sanway.tech`），修改 `brand/product.json` 即可。
4. **支持邮箱/法务文本**：暂用 `support@sanway.tech`；EULA 与隐私政策由法务定稿。
5. **首发平台**：默认仅 Windows（保留 macOS 构建配置但首版不验证、不公证）。
6. **加速默认范围**：建议首版默认「内存整理 + 临时文件清理」，启动项禁用/结束进程/系统设置优化默认关闭并标"高级"。

---

## 10. 附录：文件级改动索引

| 区域 | 文件 | 改动类型 |
| --- | --- | --- |
| 品牌清单 | `brand/product.json`（新增）、`scripts/apply-brand.mjs`（新增） | 新增 |
| 属主 | `package.json`、`Cargo.toml`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` | 修改 |
| 标识 | `src-tauri/crates/mangodisk-core/src/lib.rs`、`src-tauri/src/brand.rs`（新增） | 修改/新增 |
| 前端品牌 | `src/lib/models/shell/application-shell.ts`、`public/*`、`src/components/icons/md-icon-*.vue`、`src/assets/themes/*` | 修改 |
| 文案 | `src/locales/*.json`、`src/locales/modules/*.ts` | 修改 |
| 门禁 | `scripts/check-product-identity.mjs`、`check-source-architecture.mjs`、`check-i18n-usage.mjs` | 修改 |
| 加速 Core | `src-tauri/crates/mangodisk-core/src/boost/**`（新增）、`lib.rs` 注册 | 新增 |
| 规则标签 | `src-tauri/crates/mangodisk-core/rules/**/*.toml`（声明式规则库，schema 在 `cleanup/rules/declarative_schema.rs`） | 修改（加 `boost` 分组标签，需通过 `pnpm check:rule-sources`） |
| 桌面命令 | `src-tauri/src/commands/boost.rs`（新增）、`commands/mod.rs`、`lib.rs` invoke 注册 | 新增 |
| 桌面 UI | `src/components/boost/**`、`src/pages/home/**`、`src/lib/services/boost/**`、`src/lib/models/boost/**` | 新增 |
| Web | `src-tauri/crates/kmaster-server/**`（新增）、根 `Cargo.toml` members | 新增 |
| Web 构建 | `package.json`（`build:web` 脚本）、`vite.config.ts`（`VITE_TRANSPORT=http` 入口）、`src/main-web.ts`（新增） | 新增/修改 |
| 传输抽象 | `src/lib/services/transport/**`（新增） | 新增 |
| 合规 | `NOTICE`、`COPYRIGHT`、`CHANGELOG-FORK.md`、`SOURCE-OFFER.txt`（新增） | 新增 |
| 文档 | `AGENTS.md`、`CONTRIBUTING.md`、`README*.md` | 修改 |

---

## 11. 参考

- 上游仓库：`https://github.com/harry0703/MangoDisk`（3.0.1，`GPL-3.0-only`）
- 内部参考实现：`D:\Users\towyq\Documents\Projects\winMgr-mcp-server`
  - `src/lib/mem_boost.py`（内存整理/规则/备份）
  - `src/lib/deep_boost.py`（计划任务/服务/Run 键禁用）
  - `src/domains/boost/logic.py`（结果结构化）
  - `docs/03-功能域设计/17-一键加速实现规格.md`（白名单、阈值、风险分级、实测数据）
- 本仓库既有设计说明：`src-tauri/src/resident/architecture.md`
