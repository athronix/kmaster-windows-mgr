# CL-021 交互缺陷修复调研

## 1. 反馈问题与根因

1. **一键加速与启动项开关报错“请检查所选项目 / 请求无效”**
   - 日志显示 `prepare_startup_change code=InvalidInput error="startup catalog session has expired"`。
   - 根因：Core 只保留一个全局启动项 catalog 会话；桌面悬浮球/概览页后台扫描或卸载后扫描会替换会话，而主窗口 `startupStore.catalog` 仍保留旧 `scanId`，点击开关或一键加速时用旧 scanId 预检被拒绝。
2. **CPU 温度在设备状态卡片和悬浮球显示 "—"**
   - Windows 温度读取通过可选 Windows Monitoring（PawnIO）能力并且需要 `windowsCpuTemperatureEnabled`；日志 `resident_sampling_demand task=Cpu ... temperature=false`，当前测试机（ARM64 虚拟机，CPU brand `StratoVirt`）无可用温度传感器/驱动；未安装时只能缺失。真实读数一旦可用原组件已绑定显示。
3. **桌面悬浮球交互**
   - 仅盾牌区域可拖动；单击整个球体触发完整智能加速（会扫描/深度清理/启动项清理）；缺少右键菜单隐藏入口。
   - 需求：整球可拖动、右键菜单可隐藏/打开主界面/设置；仅双击内存占用环执行安全内存整理；不再执行“我的电脑/一键加速”。
4. **内存清理页面**
   - 需要移除 W 图标；进程开关点击无反馈（需确认并确保选中态稳定刷新）；清理方案需要两个预定义方案（智能清理=仅安全整理无进程选中；同时清理高占用进程=预选高占用可清理进程）以及用户手动改动后自动出现的“用户自定义”方案并选中。
5. **设置中心主题颜色名称**
   - “经典芒果”需改为“经典”。

## 2. 约束

- Tauri API 仅可在 `src/lib/services/` 使用；页面/layout 通过服务方法访问。
- 11 个 locale 同步维护并移除未使用 key；locale chunk 预算按实测更新。
- 启动项变更保持 Core 预检与确认流程，新增过期会话自动刷新重试。
