# CL-031 v1.1.1 发布与公开镜像同步调研

## 背景

CL-030 完成了 API Server 默认绑定第一块以太网卡 IPv4 与自定义/动态令牌能力，并已通过源码、测试与文档验证。用户要求：

1. 同步更新产品文档、技术方案文档、API 接口文档、部署运维文档、用户使用手册与 README；
2. 提交、推送并发布一版；
3. 同步最新源码、文档与 release 到公开仓库 `C:\Users\User\Projects\KmasterMgr-public` 并发布到 `gitee.com/sanway-tech`。

## 现状

- 源码版本仍为 `1.1.0`；已发布 GitHub/Gitee `v1.1.0` 资产为 CL-030 之前的构建，不含默认以太网卡 IP 与自定义/动态令牌能力。
- CL-030 改动当前位于工作区，尚未提交；本地测试安装包为 `1.1.0` 版本，不能与已发布 `v1.1.0` 资产混淆。
- 公开镜像仓库 `KmasterMgr-public` 当前 main 为 `a0bd61c`（v1.1.0 文档快照），`release/` 仅含 v1.1.0 资产。

## 决策

- 发布新版本 **v1.1.1**：版本号更新 `Cargo.toml`/`Cargo.lock`/`package.json`/`src-tauri/tauri.conf.json`，保留 v1.1.0 发布资产与历史记录。
- 以 v1.1.1 重新构建 ARM64 未签名 NSIS 安装包，并同步产品/技术/API/部署/使用/README/测试与发布文档。
- GitHub：提交 main、推送、创建 tag 与 Release `v1.1.1` 并上传安装包；Gitee 公开镜像按既有规范同步源码/文档/release（排除 `.dev`/tests/内部过程文件，调整公开 README 中被排除文档链接），使用 `sanway-tech` 账号推送并创建 tag/Release `v1.1.1` 上传安装包。
