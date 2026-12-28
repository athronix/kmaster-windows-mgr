# CL-030 测试计划

## 目标

验证 API Server 默认绑定本地第一以太网卡 IPv4、配置兼容迁移、自定义/动态令牌模式、设置中心展示与校验行为，且不回归既有绑定热应用/失败回滚能力。

## 自动化

1. 前端定向测试：`pnpm exec vitest run src/lib/utils/settings/api-server-config.test.ts src/pages/settings/components/md-api-server-settings.test.ts`
   - 默认模式 custom、令牌校验（空/空白/控制字符/超长/可见 ASCII）；
   - 设置中心显示探测默认 IP、自定义令牌编辑/应用、动态模式切换、非法令牌本地拦截、令牌更新失败保留草稿、轮换令牌。
2. 后端定向测试：`cargo test --manifest-path src-tauri/Cargo.toml -p kmastermgr --lib web_panel::`
   - 第一块已连接物理以太网卡 IPv4 选择（跳过虚拟/断开/链路本地/非 IPv4）；
   - schemaVersion 1 兼容读取、schemaVersion 2 读取 tokenMode/customToken、非法配置拒绝；
   - 自定义令牌校验边界、运行时模式选择、动态令牌随机性；
   - 既有 access_url/409 错误码测试。
3. 全量门禁：`pnpm check:i18n`、`pnpm check:identity`、`pnpm check:source-language`、Prettier、`vue-tsc`/`pnpm build:frontend`、Rust fmt/clippy/测试（按环境）。

## 手工冒烟（需桌面环境）

1. 清空 `%APPDATA%\tech.sanway.kmaster\api-server.json` 后启动应用，确认 `web_panel_status.bindIp` 与设置中心默认显示为本机第一块以太网卡 IPv4（本机为 `172.16.100.2`），端口 `8765`；确认监听在对应地址且本机可通过访问地址打开面板。
2. 设置中心默认显示“自定义令牌”模式，内置默认令牌展示在“访问令牌”行与“自定义令牌”输入框，可复制并用其调用 `/api/v1/health`。
3. 修改自定义令牌并“应用令牌”，立即生效无需重启；确认旧令牌 401、新令牌 200，重启后仍为自定义令牌且令牌保留；`api-server.json` 为 schemaVersion 2 且含 `tokenMode`/`customToken`。
4. 切换为“动态令牌”并应用，确认显示新的动态令牌、旧令牌 401；重启后仍为动态模式且令牌重新随机生成；切换回自定义模式恢复已保存的自定义令牌；点击轮换按钮验证两种模式下旧令牌立即失效、新令牌可复制可用。
5. 输入空/含空格/超长令牌点击“应用令牌”确认本地提示且不调用后端；模拟保存失败确认错误提示并保留草稿。
6. 无以太网卡/读取失败环境确认回退 `127.0.0.1` 并可正常启动监听。
